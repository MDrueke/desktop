//! Which accounts' servers have stopped answering, and when that is worth saying.
//!
//! A check that fails now and then is ordinary (a computer that just woke, a network that
//! changed, a server slow for a moment): it is tried again by itself, and nothing is said.
//! An account that has not answered for `SAY_AFTER` may be missing mail: a notice then says
//! which, and when it last answered, once until it answers again, and goes by itself when
//! it does. What only the user can mend (a sign-in that expired), and a check they asked
//! for (Reload), are said at once.

use super::*;
use std::time::Instant;

/// How long an account goes without an answer, while it is being asked, before it is said.
pub(super) const SAY_AFTER: Duration = Duration::from_secs(5 * 60);

/// How long after a failed check the mailbox is checked again, by how many failed in a row.
pub(super) const AGAIN: [Duration; 4] = [
    Duration::from_secs(15),
    Duration::from_secs(30),
    Duration::from_secs(60),
    Duration::from_secs(120),
];

/// How many accounts a notice names; the others are counted ("+2").
const NAMED: usize = 2;

/// An account whose server has not answered since `since`.
struct Behind {
    since: Instant,
    /// The last failure was the network's (`mail::Offline`), not a server slow to answer.
    offline: bool,
}

#[derive(Default)]
pub(super) struct Reached {
    /// When each account last answered, in this session.
    at_ms: HashMap<String, i64>,
    behind: HashMap<String, Behind>,
    /// The notice about them, and the accounts it was for: not said again for those once it
    /// was put away, until they have answered.
    said: Option<(SharedString, HashSet<String>)>,
    /// The accounts whose expired sign-in was said, until they answer.
    signed_out: HashSet<String>,
    /// The check under way was asked for (Reload): a failure is said at once.
    pub(super) asked: bool,
    /// Checks of the open mailbox that failed in a row, and whether the next is waited for.
    failed: usize,
    waiting: bool,
}

/// Why a check failed, for the debug log: fixed words, never the error's own text, which
/// may be the server's.
pub(super) fn why(error: &anyhow::Error) -> &'static str {
    if error.is::<crate::checking::TooSlow>() {
        "out of time"
    } else if error.is::<mail::SignedOut>() {
        "signed out"
    } else if error.is::<mail::RateLimited>() {
        "asked to slow down"
    } else if error.is::<mail::Busy>() {
        "the server is busy"
    } else if error.is::<nimbra_core::quota::Held>() {
        "given up on"
    } else if error.is::<mail::NoAnswer>() {
        "the server did not answer"
    } else if error.is::<mail::Offline>() {
        "no connection"
    } else {
        "another error"
    }
}

/// A failure that passes by itself: the server was too slow, not unreachable.
fn slow(error: &anyhow::Error) -> bool {
    error.is::<crate::checking::TooSlow>() || error.is::<mail::NoAnswer>()
}

impl Nimbra {
    /// `account`'s server answered: it is up to date, and what was said of it goes.
    pub(super) fn answered(&mut self, account: &str) {
        let now = chrono::Utc::now().timestamp_millis();
        self.reached.at_ms.insert(account.to_string(), now);
        self.no_network = false;
        self.reached.behind.remove(account);
        if self.reached.signed_out.remove(account)
            && let Some(expired) = self.sign_in_expired(account)
        {
            self.put_away(&expired);
        }
        let Some((text, accounts)) = &mut self.reached.said else {
            return;
        };
        if !accounts.remove(account) {
            return;
        }
        let (text, left) = (text.clone(), accounts.clone());
        let showing = self.is_failure(&text);
        if left.is_empty() {
            self.reached.said = None;
        }
        if showing {
            self.put_away(&text);
            self.must_show.take_if(|said| *said == text);
            if !left.is_empty() {
                self.say_unreached(left);
            }
        }
    }

    /// `account`'s server did not answer a check (`error`). A limit has its own card
    /// (`cool_down`), and a check given up on says nothing of the server.
    pub(super) fn unanswered(
        &mut self,
        account: &str,
        error: &anyhow::Error,
        cx: &mut Context<Self>,
    ) {
        if self.limited(account, error)
            || error.is::<mail::RateLimited>()
            || error.is::<mail::Busy>()
            || error.is::<nimbra_core::quota::Held>()
            || (error.is::<crate::checking::TooSlow>() && nimbra_core::quota::held_back(account))
        {
            return;
        }
        if error.is::<mail::SignedOut>() {
            self.say_signed_out(account);
            return;
        }
        let offline = error.is::<mail::Offline>() && !slow(error);
        let now = cx.background_executor().now();
        self.reached
            .behind
            .entry(account.to_string())
            .and_modify(|behind| behind.offline = offline)
            .or_insert(Behind {
                since: now,
                offline,
            });
        self.say_behind(cx);
    }

    /// Says which accounts have not answered for `SAY_AFTER`, unless that was said. When
    /// none can be reached at all, it is this computer that is offline: said once, by the
    /// Offline pill.
    fn say_behind(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let late: HashSet<String> = self
            .reached
            .behind
            .iter()
            .filter(|(id, behind)| {
                self.is_on(id) && now.saturating_duration_since(behind.since) >= SAY_AFTER
            })
            .map(|(id, _)| id.clone())
            .collect();
        if late.is_empty() || self.offline {
            return;
        }
        let unreachable = |id: &str| self.reached.behind.get(id).is_some_and(|b| b.offline);
        if self.settings.on_accounts().all(|a| unreachable(&a.id)) {
            self.went_offline(cx);
            return;
        }
        let said = self.reached.said.as_ref();
        if !said.is_some_and(|(_, accounts)| late.is_subset(accounts)) {
            self.say_unreached(late);
        }
    }

    /// Says that `accounts` were not checked, and when they last were, with Try again.
    pub(super) fn say_unreached(&mut self, accounts: HashSet<String>) {
        // In the order Settings lists them.
        let listed: Vec<_> = self
            .settings
            .accounts
            .iter()
            .filter(|a| accounts.contains(&a.id))
            .collect();
        if listed.is_empty() {
            return;
        }
        let mut names = listed
            .iter()
            .take(NAMED)
            .map(|a| a.shown_name())
            .collect::<Vec<_>>()
            .join(", ");
        if listed.len() > NAMED {
            names.push_str(&format!(" +{}", listed.len() - NAMED));
        }
        // The one longest without an answer: none of them is further behind.
        let since: Option<Vec<i64>> = listed
            .iter()
            .map(|a| self.reached.at_ms.get(&a.id).copied())
            .collect();
        let text = match since.and_then(|at| at.into_iter().min()) {
            Some(at) => t!(
                "app-mailbox-last-updated",
                account = names,
                time = crate::when::sent(at, chrono::Local::now())
            ),
            None => t!("app-mailbox-not-checked", account = names),
        };
        self.notice_action = Some((text.clone(), NoticeAction::CheckAgain));
        self.say_failure(text.clone());
        // The rest of the list coming in does not take it away.
        self.must_show = Some(text.clone());
        self.reached.said = Some((text, accounts));
    }

    /// An account not shown needs signing in to again: only the user can, so it is said at
    /// once, and once until it answers. The one shown says so in place of its mail (`fail`).
    fn say_signed_out(&mut self, account: &str) {
        let shown = account == self.account_id && !self.mailbox.is_every();
        if shown || !self.reached.signed_out.insert(account.to_string()) {
            return;
        }
        let Some(text) = self.sign_in_expired(account) else {
            return;
        };
        self.notice_action = Some((text.clone(), NoticeAction::SignInAgain(account.to_string())));
        self.say_failure(text.clone());
        self.must_show = Some(text);
    }

    /// Whether `account`'s sign-in ended: nothing is read or sent until it signs in again.
    pub(super) fn is_signed_out(&self, account: &str) -> bool {
        if account == self.account_id {
            matches!(self.status, Status::SignedOut)
        } else {
            self.reached.signed_out.contains(account)
        }
    }

    /// What is said of `account`, not the one shown, once its sign-in expired.
    fn sign_in_expired(&self, account: &str) -> Option<SharedString> {
        let whose = self.settings.accounts.iter().find(|a| a.id == account)?;
        Some(t!("app-other-sign-in-expired", whose = whose.shown_name()))
    }

    /// A check of the open mailbox failed for `error` in a way that passes by itself: with
    /// mail on screen, and not asked for, it is tried again instead of said.
    pub(super) fn quiet_check(&mut self, error: &anyhow::Error, cx: &mut Context<Self>) -> bool {
        // A search never runs again by itself.
        let search = self.mailbox.base() == View::Search;
        if search || self.reached.asked || self.status != Status::Ready || !slow(error) {
            return false;
        }
        eprintln!("nimbra: a check failed ({}); checking again", why(error));
        self.check_again(cx);
        true
    }

    /// Checks the open mailbox again by itself, later each time in a row.
    pub(super) fn check_again(&mut self, cx: &mut Context<Self>) {
        self.sync_owed = true;
        if std::mem::replace(&mut self.reached.waiting, true) {
            return;
        }
        let wait = AGAIN[self.reached.failed.min(AGAIN.len() - 1)];
        self.reached.failed += 1;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                this.reached.waiting = false;
                this.keep_up(cx);
            })
            .ok();
        })
        .detach();
    }

    /// The open mailbox was checked: the next failure is the first in a row.
    pub(super) fn check_passed(&mut self) {
        self.reached.asked = false;
        self.reached.failed = 0;
        self.forget_found_mail(&self.asked_of_group());
    }

    #[cfg(test)]
    pub(super) fn is_behind(&self, account: &str) -> bool {
        self.reached.behind.contains_key(account)
    }

    /// The computer woke, or the network came back: what failed before says nothing of now.
    pub(super) fn start_afresh(&mut self) {
        self.reached.behind.clear();
        self.reached.failed = 0;
    }

    /// Sign in again, on the notice of an account that is not shown: its own form for one
    /// with a password or token, as when it is switched to.
    pub(super) fn sign_in_from_notice(&mut self, account: String, cx: &mut Context<Self>) {
        let own_form = matches!(
            self.kind_of(&account),
            Some(AccountKind::Imap | AccountKind::Jmap)
        ) && !self.is_microsoft(&account);
        if !own_form {
            self.sign_in_again(account, cx);
        } else if account != self.account_id {
            self.switch_account(account, cx);
        }
    }
}

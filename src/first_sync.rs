//! When a mail service asks Nimbra to slow down before anything has loaded, and the first
//! time an account's mail comes down.
//!
//! A rate limit is not a failure: the first load keeps its loading screen and tries again
//! by itself, waiting longer each time (`busy_wait`). After a while the screen says why
//! (`BUSY_NOTE_AFTER`). A first load that took too long (`checking::TooSlow`: a large
//! IMAP account indexing its folders, say) is tried again the same way, for up to
//! `SLOW_GIVE_UP`; what it did so far is kept, so each try gets further. Only other errors
//! show "Something went wrong".
//!
//! An account just added gets the card at the bottom of the window that an update shows,
//! with its bar, while its mail comes down for the first time (`first_sync_pill`), until
//! the background download is done.

use super::*;

/// The first load waits this long, then twice as long each time, up to `BUSY_LONGEST`.
const BUSY_FIRST: Duration = Duration::from_secs(5);
const BUSY_LONGEST: Duration = Duration::from_secs(60);
/// Waiting longer than this, the loading screen says why.
const BUSY_NOTE_AFTER: Duration = Duration::from_secs(15);
/// A rate limit this long after the last one starts the count again.
const BUSY_FORGOTTEN: Duration = Duration::from_secs(5 * 60);
/// A server still too slow to answer after this long: the first load says it failed.
const SLOW_GIVE_UP: Duration = Duration::from_secs(20 * 60);
/// How often the first-sync card's count is read again.
const FIRST_SYNC_TICK: Duration = Duration::from_secs(2);
/// An account a limit holds back is checked again after this, twice as long each time it
/// is still held, up to `COOL_LONGEST`. Gmail's IMAP bandwidth limit can hold for hours
/// (knowledge.workspace.google.com/admin/gmail/gmail-bandwidth-limits).
const COOL_FIRST: Duration = Duration::from_secs(60);
const COOL_LONGEST: Duration = Duration::from_secs(15 * 60);
/// How long past its wait a cooldown the account has not answered (offline, say) is kept:
/// the card says it is retrying meanwhile, and a limit that comes in that time is the next
/// in a row. Then it is forgotten, so the card never stays.
const COOL_ANSWER: Duration = Duration::from_secs(2 * 60);

/// The cooldown after the `strikes`-th limit in a row (1-based): 1, 2, 4, 8, then 15 min.
pub(super) fn cool_wait(strikes: u32) -> Duration {
    COOL_FIRST
        .saturating_mul(1u32 << strikes.saturating_sub(1).min(8))
        .min(COOL_LONGEST)
}

/// A wait as the card counts it down: `4:07`.
fn clock(left: Duration) -> String {
    let secs = left.as_secs();
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// How long to wait before the `tries`-th quiet try (1-based): 5 s, 10 s, 20 s, 40 s,
/// then a minute each time.
pub(super) fn busy_wait(tries: u32) -> Duration {
    let doubled = BUSY_FIRST.saturating_mul(1u32 << tries.saturating_sub(1).min(8));
    doubled.min(BUSY_LONGEST)
}

/// A server slow to answer has held the first load (tries since `since`, the last at
/// `last`) for `SLOW_GIVE_UP`: time to say so.
fn slow_too_long(
    busy_since: Option<(std::time::Instant, std::time::Instant)>,
    now: std::time::Instant,
) -> bool {
    busy_since.is_some_and(|(since, last)| {
        now.duration_since(last) <= BUSY_FORGOTTEN && now.duration_since(since) >= SLOW_GIVE_UP
    })
}

impl Nimbra {
    /// The first load was refused for now (a rate limit) or took too long: the loading
    /// screen stays, and it is tried again by itself in a while. Returns false when it is
    /// not that case.
    pub(super) fn wait_out_busy(&mut self, error: &anyhow::Error, cx: &mut Context<Self>) -> bool {
        // Out of time while Gmail held the account back is a slow-down, not a slow server.
        let busy = self.held_by_limit(error);
        let slow = !busy && error.is::<crate::checking::TooSlow>();
        if !(busy || slow) || !self.mails.is_empty() || self.status == Status::Ready {
            return false;
        }
        let now = std::time::Instant::now();
        if slow && slow_too_long(self.busy_since, now) {
            return false;
        }
        if self
            .busy_since
            .is_none_or(|(_, last)| now.duration_since(last) > BUSY_FORGOTTEN)
        {
            self.busy_tries = 0;
            self.busy_since = Some((now, now));
        }
        if let Some((_, last)) = &mut self.busy_since {
            *last = now;
        }
        self.busy_tries += 1;
        self.busy_slow = slow;
        if self.limited(&self.account_id, error) {
            self.cool_down(&self.account_id.clone(), cx);
        }
        self.status = Status::Loading;
        let wait = busy_wait(self.busy_tries);
        let why = if slow {
            "the mail server took too long to answer"
        } else {
            "the mail service asked to slow down"
        };
        eprintln!("nimbra: {why}; trying again in {} s", wait.as_secs());
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            // The try given up on was told to stop (`checking::within`), but holds the
            // connection until its request out ends: the next waits for that, rather than
            // queue another behind it (each would keep a thread waiting).
            if slow {
                let longest = std::time::Instant::now() + SLOW_GIVE_UP;
                while crate::checking::still_going() && std::time::Instant::now() < longest {
                    cx.background_executor().timer(BUSY_FIRST).await;
                }
            }
            this.update(cx, |this, cx| {
                if this.account_gen == generation && this.status == Status::Loading {
                    this.try_again(cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    /// The mailbox shown has loaded: a wait for the server that held it is over.
    pub(super) fn loaded(&mut self) {
        self.status = Status::Ready;
        self.busy_since = None;
        self.busy_tries = 0;
    }

    /// The loading screen's line while a rate limit has held the first load for a while.
    pub(super) fn busy_note(&self) -> Option<SharedString> {
        let (since, _) = self.busy_since?;
        (self.status == Status::Loading && since.elapsed() >= BUSY_NOTE_AFTER).then(|| {
            if self.busy_slow {
                t!("app-loading-slow")
            } else {
                t!("app-loading-rate-limited")
            }
        })
    }

    /// `account` hit a limit: it is left alone for a cooldown, longer each time in a row,
    /// which the card at the bottom counts down. The first of a run is notified. One that
    /// comes while a cooldown runs (another request of the same account) changes nothing.
    pub(super) fn cool_down(&mut self, account: &str, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        let strikes = match self.cooldowns.get(account) {
            Some((_, until)) if *until > now => return,
            Some((strikes, _)) => strikes + 1,
            None => 1,
        };
        let wait = cool_wait(strikes);
        self.cooldowns
            .insert(account.to_string(), (strikes, now + wait));
        eprintln!(
            "nimbra: an account hit its mail service's limit ({strikes} in a row); checking it again in {} s",
            wait.as_secs()
        );
        if strikes == 1
            && self.settings.notifications
            && let Some(email) = self.email_of(account)
        {
            // "more": a click opens that account's inbox.
            crate::notify::show(
                &format!("acct:{account}:more"),
                &t!("app-cooldown-title"),
                &t!("app-cooldown-body", account = email, time = clock(wait)),
                false,
            );
        }
        // Its fill of older mail waits too.
        self.tend_fills(cx);
        self.count_down(cx);
        cx.notify();
    }

    /// The card counts down each second while any account has a cooldown: one loop for
    /// them all. One left unanswered `COOL_ANSWER` past its wait is forgotten.
    fn count_down(&mut self, cx: &mut Context<Self>) {
        if self.counting_down {
            return;
        }
        self.counting_down = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let running = this
                    .update(cx, |this, cx| {
                        cx.notify();
                        let now = std::time::Instant::now();
                        let before = this.cooldowns.len();
                        this.cooldowns
                            .retain(|_, (_, until)| now < *until + COOL_ANSWER);
                        if this.cooldowns.len() < before {
                            this.tend_fills(cx);
                        }
                        this.counting_down = !this.cooldowns.is_empty();
                        this.counting_down
                    })
                    .unwrap_or(false);
                if !running {
                    break;
                }
            }
        })
        .detach();
    }

    /// A check of `account`'s change feed came back, with `error` if it failed: said in the
    /// debug log (else never told anywhere), and a limit waited out.
    pub(super) fn feed_checked(
        &mut self,
        account: &str,
        error: Option<&anyhow::Error>,
        cx: &mut Context<Self>,
    ) {
        let Some(error) = error else {
            // Online: the copies in Sent it kept can be filed now.
            self.file_kept_copies(account, true, cx);
            self.answered(account);
            return self.cooled(account, cx);
        };
        self.unanswered(account, error, cx);
        // ponytail: offline is not logged: it repeats every 30 s while away and says nothing new.
        if error.is::<mail::Offline>() {
            // No limit holds it now: the card would wait on nothing.
            return self.cooled(account, cx);
        }
        eprintln!("nimbra: checking for new mail failed: {error:#}");
        if self.limited(account, error) {
            self.cool_down(account, cx);
        }
    }

    /// `account` answered, or is offline: its cooldown, if any, is over.
    pub(super) fn cooled(&mut self, account: &str, cx: &mut Context<Self>) {
        if self.cooldowns.remove(account).is_some() {
            eprintln!("nimbra: an account held back by a limit is no longer waited on");
            self.tend_fills(cx);
            cx.notify();
        }
    }

    /// What is left of `account`'s cooldown, while it runs.
    pub(super) fn cooling_left(&self, account: &str) -> Option<Duration> {
        let (_, until) = self.cooldowns.get(account)?;
        // The user flows' pictures count nothing down.
        #[cfg(test)]
        if flow_tests::playing() {
            return Some(Duration::from_secs(30));
        }
        Some(until.saturating_duration_since(std::time::Instant::now())).filter(|d| !d.is_zero())
    }

    /// The card at the bottom of the window while an account is held back by a limit:
    /// which, and how long until it is checked again (a bar that fills as it nears).
    // ponytail: one account's card at a time (the first in the list); a card each if several often cool down together.
    pub(super) fn cooldown_pill(&self) -> Option<menus::Pill> {
        self.settings.accounts.iter().find_map(|a| {
            let (strikes, _) = self.cooldowns.get(&a.id)?;
            let left = self.cooling_left(&a.id);
            let whole = cool_wait(*strikes).as_secs_f32();
            Some(menus::Pill::Cooldown {
                account: a.email.clone(),
                left: left.map(clock),
                done: 1. - left.map_or(0., |l| l.as_secs_f32() / whole),
            })
        })
    }

    /// An account was just added: its first download gets the sidebar card.
    pub(super) fn start_first_sync(&mut self, account: &str, cx: &mut Context<Self>) {
        if let Some(added) = self.settings.accounts.iter().find(|a| a.id == account) {
            eprintln!(
                "nimbra: account added ({}); downloading its mail",
                diagnostics::kind_of(added)
            );
        }
        self.first_sync = Some(account.to_string());
        let account = account.to_string();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FIRST_SYNC_TICK).await;
                let going = this
                    .update(cx, |this, cx| {
                        if this.first_sync.as_deref() != Some(account.as_str()) {
                            return false;
                        }
                        // Its conversations are all listed: their messages come in the
                        // background, as the sidebar shows (`downloading`).
                        let done = this
                            .fills
                            .get(&account)
                            .is_some_and(|fill| fill.progress().listed);
                        if done {
                            this.first_sync = None;
                            eprintln!("nimbra: the new account's first download is done");
                        }
                        cx.notify();
                        !done
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        })
        .detach();
    }

    /// The card at the bottom of the window while a new account's mail comes down for
    /// the first time, for the account shown (`menus::UpdatePill`).
    pub(super) fn first_sync_pill(&self) -> Option<menus::Pill> {
        let account = self.first_sync.as_deref()?;
        if account != self.account_id {
            return None;
        }
        // Any other account (IMAP, JMAP, Gmail over IMAP) has no name to show: its card
        // reads "Loading your mail…", a message of its own so each language can phrase it.
        let service = if self.is_microsoft(account) {
            Some("Outlook")
        } else if self.not_gmail(account) {
            None
        } else {
            Some("Gmail")
        };
        let threads = self
            .fills
            .get(account)
            .map(|fill| fill.progress().threads)
            .unwrap_or(0);
        Some(menus::Pill::FirstSync { service, threads })
    }
}

/// A mailbox left empty with more of it unfetched is asked again this many times, waiting
/// longer each time (`busy_wait`), before it says so ("Not all here yet").
const UNLISTED_TRIES: u32 = 6;

impl Nimbra {
    /// The open mailbox shows nothing, but more of it is out there that could not be
    /// fetched just now: it keeps loading (the skeleton) while it is asked again. A list
    /// with threads in it is not held: All inboxes with an account's next page still to
    /// come, as a large inbox always has, would keep its loading line on for minutes. Nor
    /// is one whose mail Unread hides: that says so itself (`unread_empty`).
    pub(super) fn holding_unlisted(&self) -> bool {
        !self.is_demo()
            && self.unlisted_tries < UNLISTED_TRIES
            && self.mailbox.base() != View::Search
            && (self.inboxes_unlisted()
                || (self.next_pages.contains_key(&self.mailbox)
                    && self.more_failed.contains(&self.mailbox)
                    && (!self.unread_only || self.all_cleared())))
            // Last: it goes through the whole list.
            && !self.any_visible()
    }

    /// An inbox or a Split Inbox tab with nothing in it on this Mac (the kept mail lists
    /// none), while it is checked or more of it is asked for: Inbox zero shows at once,
    /// waiting, instead of the skeleton.
    pub(super) fn zero_waiting(&self) -> bool {
        // An inbox or a Split Inbox tab, one account's or every account's.
        nimbra_core::listing::inbox_like(self.mailbox)
            && (self.holding_unlisted() || self.next_page_coming() || self.shows_checking())
    }

    /// Inbox zero shows, waiting, rather than the skeleton or the loading screen: an empty
    /// inbox or tab being checked; one opening to what was empty last time; or a tab opened
    /// with the mail on this Mac holding none of it (it would have shown at once), unless
    /// the account is new and its mail is still coming down for the first time, or it lists
    /// messages one by one, which may not be kept yet.
    pub(super) fn zero_while_loading(&self) -> bool {
        // Only an inbox with nothing listed: mail that is there but read, hidden by Unread,
        // is "Nothing unread", not Inbox zero, while it is checked too.
        if !self.all_cleared() {
            return false;
        }
        match self.status {
            Status::Ready => self.zero_waiting(),
            Status::Loading if self.waiting_for_keychain() => false,
            Status::Loading => {
                self.opening_to_zero()
                    || (nimbra_core::listing::inbox_like(self.mailbox)
                        && self.store.is_some()
                        && self.first_sync.is_none()
                        // Messages listed one by one are kept only once they were listed so:
                        // none of them here says nothing of the inbox.
                        && !self.messages_in(self.mailbox))
            }
            _ => false,
        }
    }

    /// All inboxes with some account's inbox not in it yet: still coming (just opened), or
    /// it did not load.
    fn inboxes_unlisted(&self) -> bool {
        self.mailbox == View::ALL_INBOXES && !self.all_inboxes_whole
    }

    /// While `holding_unlisted`, asks again in a while: what failed is let go, so the list
    /// asks for its next page by itself. Once per wait.
    pub(super) fn tend_unlisted(&mut self, cx: &mut Context<Self>) {
        if !self.holding_unlisted() {
            if !self.more_failed.contains(&self.mailbox)
                && !(self.mailbox == View::ALL_INBOXES && !self.all_inboxes_whole)
            {
                self.unlisted_tries = 0;
            }
            return;
        }
        // Still being fetched: no try is spent while it comes.
        if self.unlisted_waiting || self.fetching() {
            return;
        }
        self.unlisted_waiting = true;
        self.unlisted_tries += 1;
        let wait = busy_wait(self.unlisted_tries);
        let (view, generation) = (self.mailbox, self.account_gen);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                this.unlisted_waiting = false;
                if this.account_gen == generation && this.mailbox == view {
                    if this.inboxes_unlisted() {
                        // Every account's inbox is checked again.
                        this.refresh(cx);
                    } else {
                        this.more_failed.remove(&view);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_server_is_waited_for_up_to_twenty_minutes() {
        let start = std::time::Instant::now();
        let at = |secs: u64| start + Duration::from_secs(secs);
        assert!(!slow_too_long(None, at(0)));
        // Tried for 19 minutes, the last a minute ago: keep trying.
        assert!(!slow_too_long(Some((at(0), at(18 * 60))), at(19 * 60)));
        // Twenty minutes: give up.
        assert!(slow_too_long(Some((at(0), at(19 * 60))), at(20 * 60)));
        // The last try long ago: a new wait, not the old one's end.
        assert!(!slow_too_long(Some((at(0), at(60))), at(20 * 60)));
    }

    #[test]
    fn the_first_load_waits_longer_each_time_up_to_a_minute() {
        let secs: Vec<u64> = (1..=7).map(|n| busy_wait(n).as_secs()).collect();
        assert_eq!(secs, [5, 10, 20, 40, 60, 60, 60]);
        assert_eq!(busy_wait(0).as_secs(), 5);
        assert_eq!(busy_wait(u32::MAX).as_secs(), 60);
    }

    #[test]
    fn a_limit_is_waited_out_longer_each_time_up_to_a_quarter_hour() {
        let mins: Vec<u64> = (1..=6).map(|n| cool_wait(n).as_secs() / 60).collect();
        assert_eq!(mins, [1, 2, 4, 8, 15, 15]);
        assert_eq!(cool_wait(u32::MAX).as_secs(), 15 * 60);
        assert_eq!(clock(Duration::from_secs(247)), "4:07");
    }
}

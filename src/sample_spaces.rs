//! The sample mail with its Spaces (`NIMBRA_DEMO=1 NIMBRA_SPACES=1`), behaving as real
//! accounts in Spaces do: each account lists its own mail (`data::sample_accounts`), and
//! new mail arrives over time (`sample_accounts::ARRIVALS`; `NIMBRA_DEMO_ARRIVALS=fast`
//! every few seconds, `off` never), or at once from the palette's Deliver sample mail. An
//! arrival takes a real check's path from the point the server has answered: in the
//! lists, counted (rows, Space dots, the badge), and told about through
//! `deliver_new_mail`, so a muted Space or account stays silent.

use std::time::Instant;

use super::*;
use crate::data::sample_accounts;

/// The id an arrived sample row's notification names it by ("acct:<account>:sample-<n>",
/// n its place among the sample's rows), for a click on it (`open_sample_thread`).
const NOTIFIED: &str = "sample-";

/// The thread id `open_sample_thread` opens the sample's mail `index` by.
pub(super) fn sample_thread(index: usize) -> String {
    format!("{NOTIFIED}{index}")
}

/// The sample's arrivals: the next one's place in the schedule and when it is due.
pub(super) struct Arrivals {
    next: usize,
    due: Instant,
    fast: bool,
}

#[cfg(test)]
thread_local! {
    /// The notifications the sample showed, by id, in tests (where none is shown).
    pub(super) static TOLD: std::cell::RefCell<Vec<String>> = Default::default();
}

impl Nimbra {
    /// The sample with its Spaces: shown on the shown Space's account, its All inboxes when
    /// it has several (as switching to it lands), and its mail starting to arrive.
    pub(super) fn start_sample_spaces(&mut self, cx: &mut Context<Self>) {
        if !self.sample_with_spaces() {
            return;
        }
        let (account, mailbox) = self.sample_landing(self.settings.active_space_id());
        self.account_id = account;
        if self.mailbox == View::Inbox {
            self.mailbox = mailbox;
        }
        self.selected = self.visible().first().copied().unwrap_or(0);
        self.start_sample_arrivals(cx);
    }

    /// The sample with its Spaces put in place on a window opened without them, as
    /// `NIMBRA_DEMO=1 NIMBRA_SPACES=1` opens, but with no arrival scheduled: the tests
    /// deliver them (`deliver_sample_mail`).
    #[cfg(test)]
    pub(super) fn use_sample_spaces(&mut self) {
        spaces::sample_spaces(&mut self.settings);
        self.sample_spaces = true;
        self.mails = sample_accounts::inboxes();
        self.done = vec![false; self.mails.len()];
        self.picked.clear();
        self.forget_undo();
        let (account, mailbox) = self.sample_landing(self.settings.active_space_id());
        self.account_id = account;
        self.mailbox = mailbox;
        self.selected = self.visible().first().copied().unwrap_or(0);
    }

    pub(super) fn sample_with_spaces(&self) -> bool {
        self.is_demo() && self.sample_spaces
    }

    /// Where a sample Space opens: where it was left (`SampleSpace`), else on its first
    /// account (the default one when it is in it), under All inboxes with several.
    pub(super) fn sample_landing(&self, space: &str) -> (String, View) {
        let accounts: Vec<&str> = self
            .settings
            .accounts_in_space(space)
            .map(|a| a.id.as_str())
            .collect();
        let several = accounts.len() >= 2;
        if let Some(left) = self
            .sample_spaces_left
            .get(space)
            .filter(|l| accounts.contains(&l.account.as_str()))
        {
            // Every account's mailboxes only where there are several.
            let mailbox = if left.mailbox.is_every() && !several {
                View::Inbox
            } else {
                left.mailbox
            };
            return (left.account.clone(), mailbox);
        }
        let preferred = self
            .settings
            .default_account()
            .filter(|id| accounts.contains(id));
        let account = preferred
            .or(accounts.first().copied())
            .unwrap_or(&self.account_id)
            .to_string();
        let mailbox = if several {
            View::ALL_INBOXES
        } else {
            View::Inbox
        };
        (account, mailbox)
    }

    /// Whether the sample row `i` is listed in the mailbox shown, by whose it is: the
    /// account shown's in its own mailboxes, any account of the Space shown's in every
    /// account's mailboxes and in a search. Always, without the sample's Spaces.
    pub(super) fn sample_listed_here(&self, i: usize) -> bool {
        if !self.sample_spaces {
            return true;
        }
        let account = self.account_of(&self.mails[i]);
        if self.mailbox.is_every() || self.mailbox == View::Search {
            self.settings.space_of(account) == self.settings.active_space_id()
                && !self.settings.is_off(account)
        } else {
            account == self.account_id
        }
    }

    /// The sample with Spaces: an account's Inbox unread, from its own rows.
    pub(super) fn sample_inbox_unread(&self, id: &str) -> u32 {
        let unread = (0..self.mails.len())
            .filter(|&i| {
                self.in_sample_inbox(i)
                    && self.mails[i].unread
                    && !self.done.get(i).copied().unwrap_or(false)
                    && self.account_of(&self.mails[i]) == id
            })
            .count();
        u32::try_from(unread).unwrap_or(u32::MAX)
    }

    /// The badge's number in the sample with Spaces, as `badge_count` works it out for
    /// real accounts: every account's Inbox unread, each one "connected", but those muted or
    /// in a Space kept off the badge.
    pub(super) fn sample_badge(&self) -> u32 {
        let others: HashMap<String, u32> = self
            .settings
            .on_accounts()
            .filter(|a| a.id != self.account_id)
            .map(|a| (a.id.clone(), self.sample_inbox_unread(&a.id)))
            .collect();
        let muted = |id: &str| super::system_events::off_badge(&self.settings, id);
        nimbra_core::notifying::badge(
            self.settings.badge_count,
            &self.account_id,
            (!muted(&self.account_id)).then(|| self.sample_inbox_unread(&self.account_id)),
            &others,
            &HashMap::new(),
            |id| others.contains_key(id) && !muted(id),
        )
    }

    /// Shows another sample account, on its Inbox, as a click on its row does for a real
    /// one (`switch_account`). Undo is of the account left's rows.
    pub(super) fn switch_sample_account(&mut self, id: String, cx: &mut Context<Self>) {
        self.leave_sidebar(cx);
        if !self.settings.space_accounts().any(|a| a.id == id) {
            return;
        }
        let same = id == self.account_id;
        self.account_id = id;
        if !same {
            self.forget_undo();
            self.picked.clear();
        }
        if self.mailbox == View::Inbox {
            self.selected = self.visible().first().copied().unwrap_or(0);
            self.space_rows_stale = false;
            cx.notify();
        } else {
            self.select_mailbox(View::Inbox, cx);
        }
    }

    /// Starts the sample's schedule of arrivals (`sample_accounts::ARRIVALS`): only with its
    /// Spaces, and not with `NIMBRA_DEMO_ARRIVALS=off`; every few seconds with `fast`.
    pub(super) fn start_sample_arrivals(&mut self, cx: &mut Context<Self>) {
        if !self.sample_with_spaces() || self.sample_arrivals.is_some() {
            return;
        }
        let pace = std::env::var("NIMBRA_DEMO_ARRIVALS").unwrap_or_default();
        if pace == "off" {
            return;
        }
        let fast = pace == "fast";
        // The executor's clock, which tests move on.
        let now = cx.background_executor().now();
        self.sample_arrivals = Some(Arrivals {
            next: 0,
            due: now + sample_accounts::wait_before(0, fast),
            fast,
        });
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(Some(wait)) = this.update(cx, |this, cx| {
                    let now = cx.background_executor().now();
                    this.sample_arrivals
                        .as_ref()
                        .map(|a| a.due.saturating_duration_since(now))
                }) else {
                    break; // the window is gone
                };
                // Looked at again after waiting: Deliver sample mail may have moved it on.
                if !wait.is_zero() {
                    cx.background_executor().timer(wait).await;
                    continue;
                }
                if this
                    .update(cx, |this, cx| this.deliver_sample_mail(cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// The next of the sample's arrivals, now: the schedule's, or Deliver sample mail's
    /// (the one after then waits its own time from now). Each account it is sent to gets
    /// it as that account's check would find it. Whether there was one to deliver: only
    /// in the sample with Spaces.
    pub(super) fn deliver_sample_mail(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.sample_with_spaces() {
            return false;
        }
        let now = cx.background_executor().now();
        let arrivals = self.sample_arrivals.get_or_insert(Arrivals {
            next: 0,
            due: now,
            fast: false,
        });
        let n = arrivals.next;
        arrivals.next += 1;
        arrivals.due = now + sample_accounts::wait_before(n + 1, arrivals.fast);
        let now_ms = chrono::Utc::now().timestamp_millis();
        for (account, row) in sample_accounts::nth(n).rows(now_ms) {
            // Signed out, or turned off: it checks nothing.
            if self.settings.on_accounts().any(|a| a.id == account) {
                self.sample_arrived(account, row, cx);
            }
        }
        cx.notify();
        true
    }

    /// A new thread in a sample account's inbox: in its lists at once, so the counts, its
    /// Space's dot and the badge have it, then told about as `watch_other_accounts` tells
    /// of a real one (`deliver_new_mail`): its sender's picture looked for only when the
    /// account notifies, and nothing shown when its Space or itself is muted.
    fn sample_arrived(&mut self, account: &str, row: Mail, cx: &mut Context<Self>) {
        let index = self.mails.len();
        let summary = mail::Summary {
            id: sample_thread(index),
            sender: row.sender.clone(),
            sender_address: row.sender_address.clone(),
            brand_domain: None,
            authenticity: row.authenticity,
            proof: mail::Proof::Unread,
            subject: row.subject.clone(),
            snippet: row.snippet.clone(),
            timestamp_ms: row.timestamp_ms,
            received_ms: None,
            arrived_ms: None,
            message_count: 1,
            unread: true,
            starred: false,
            labels: vec!["INBOX".into(), "UNREAD".into()],
            message_labels: Vec::new(),
            senders: vec![row.sender_address.to_lowercase()],
            message_ids: Vec::new(),
            has_attachments: Some(false),
            has_invite: Some(false),
            people: Vec::new(),
            shapes: Vec::new(),
        };
        // In the lists first, so the notification opens a thread that is there.
        self.mails.push(row);
        self.done.push(false);
        let news = nimbra_core::notifying::NewMail {
            fresh: vec![summary.id.clone()],
            named: vec![summary],
            more: 0,
        };
        let Some(pictures) = self
            .settings
            .notifies_account(account)
            .then(|| self.notification_pictures())
        else {
            return;
        };
        let account = account.to_string();
        cx.spawn(async move |this, cx| {
            let named = news.named.clone();
            let faces = cx
                .background_executor()
                .spawn(async move { mailbox::faces_of(&named, pictures.as_ref()) })
                .await;
            this.update(cx, |this, _| this.tell_sample_mail(&account, &news, &faces))
                .ok();
        })
        .detach();
    }

    /// The notifications of a sample arrival, decided as a real account's are.
    fn tell_sample_mail(
        &self,
        account: &str,
        news: &nimbra_core::notifying::NewMail,
        faces: &[Option<Vec<u8>>],
    ) {
        #[cfg(not(test))]
        mailbox::deliver_new_mail(
            &self.settings,
            account,
            news,
            faces,
            crate::notify::show_from,
        );
        #[cfg(test)]
        mailbox::deliver_new_mail(&self.settings, account, news, faces, |id, _, _, _, _, _| {
            TOLD.with(|told| told.borrow_mut().push(id.to_string()))
        });
    }

    /// A click on a sample arrival's notification: its Space, its account and the thread,
    /// left in All inboxes when that is shown. Whether it was the sample's to open.
    pub(super) fn open_sample_thread(
        &mut self,
        account: &str,
        thread: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.sample_with_spaces() {
            return false;
        }
        let space = self.settings.space_of(account).to_string();
        if space != self.settings.active_space_id() {
            self.switch_space(&space, cx);
        }
        if account != self.account_id || !self.mailbox.is_every() {
            if account == self.account_id {
                self.select_mailbox(View::Inbox, cx);
            } else {
                self.switch_sample_account(account.to_string(), cx);
            }
        }
        self.unread_only = false;
        let index = thread
            .strip_prefix(NOTIFIED)
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|&i| i < self.mails.len() && !self.done[i]);
        if let Some(index) = index {
            self.open(index);
            self.open_selected(cx);
            self.show_list(false, cx);
        }
        cx.notify();
        true
    }
}

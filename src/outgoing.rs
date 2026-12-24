//! Sending: a message on its way out (the undo delay, the queue, retries and what happens
//! when Gmail cannot be reached), mail scheduled for later, and what must finish before the
//! app quits.

use super::*;

use super::composer::now_ms;
use crate::data::{Earlier, Header};
use crate::outbox::{self, CaughtUp, Stuck, TRIES, catch_up, catch_up_with_report, with_caught_up};
use std::{cell::Cell, rc::Rc};

/// How often a mail check files the copies in Sent an IMAP account kept, at most
/// (`file_kept_copies`).
const FILE_COPIES_EVERY: Duration = Duration::from_secs(5 * 60);

/// Send, while From is changing and the files are still being read from the old account.
fn moving_attachments() -> SharedString {
    t!("sending-moving-attachments")
}

/// Changes the server answered but never took, set aside after a few tries.
pub(super) fn set_aside_notice(count: usize) -> String {
    t!("sending-set-aside", n = count).to_string()
}

/// What the toast says once a message is scheduled for `when` (as `when::soon` writes it):
/// it is sent from this Mac, so Nimbra has to be open then.
pub(super) fn scheduled_notice(when: &str) -> String {
    t!("scheduling-notice", when = when).to_string()
}

/// A scheduled message whose server never answered (`SendReport::Unknown`): it may have
/// gone, so it is not sent again by itself and stays in Drafts. `subject`: shortened.
pub(super) fn maybe_sent_notice(subject: &str) -> SharedString {
    let why = t!("sending-maybe-sent", subject = subject);
    t!("sending-why-in-drafts", why = why)
}

/// `said` (that mail went), and what became of its copy in Sent when it is not there yet:
/// kept on this device to be filed later, or not confirmed. Nothing more where the provider
/// files it (Gmail, Microsoft, JMAP) or the copy is there.
pub(super) fn with_copy_note(
    said: impl Into<SharedString>,
    copy: Option<mail::SentCopy>,
) -> SharedString {
    let said = said.into();
    match copy_note(copy) {
        Some(note) => format!("{said} {note}").into(),
        None => said,
    }
}

/// The note `with_copy_note` adds, if any.
fn copy_note(copy: Option<mail::SentCopy>) -> Option<SharedString> {
    match copy? {
        mail::SentCopy::SavedLocally => Some(t!("sending-copy-later")),
        mail::SentCopy::Unconfirmed => Some(t!("sending-copy-unconfirmed")),
        mail::SentCopy::ProviderManaged | mail::SentCopy::Confirmed => None,
    }
}

impl Nimbra {
    /// `with_copy_note` for a message `account` sent. An IMAP account with no Sent folder
    /// can't file the copy it keeps until one is chosen: the note says so, and the notice's
    /// button opens that choice in Settings.
    pub(super) fn copy_noted(
        &mut self,
        account: &str,
        said: impl Into<SharedString>,
        copy: Option<mail::SentCopy>,
    ) -> SharedString {
        if copy_note(copy).is_none() || !self.has_no_sent(account) {
            return with_copy_note(said, copy);
        }
        let said: SharedString = format!("{} {}", said.into(), t!("sending-copy-no-sent")).into();
        let action = NoticeAction::ChooseSent(account.to_string());
        self.notice_action = Some((said.clone(), action));
        said
    }

    /// Whether `account`, an IMAP account, is known to have no folder doing Sent: neither
    /// the server's own nor one chosen in Settings (`role_folders`). Not known before its
    /// folders are listed. Gmail over IMAP files its own.
    pub(super) fn has_no_sent(&self, account: &str) -> bool {
        let Some(entry) = self.settings.accounts.iter().find(|a| a.id == account) else {
            return false;
        };
        let gmail = entry.servers.as_ref().is_some_and(|s| s.is_gmail());
        if entry.kind() != AccountKind::Imap || gmail {
            return false;
        }
        let Some(client) = self.client_for(Some(account)) else {
            return false;
        };
        let roles = client.role_folders();
        let listed = !roles.is_empty() || !self.labels_of(account).is_empty();
        listed && !roles.iter().any(|(role, _)| *role == mail::Role::Sent)
    }

    /// Files `account`'s kept copies now if its Sent folder was just chosen in Settings,
    /// once its new connection, which reads the choice, is in place (`set_mailbox`).
    pub(super) fn file_copies_chosen(&mut self, account: &str, cx: &mut Context<Self>) {
        if self.sent_chosen.remove(account) {
            self.file_kept_copies(account, false, cx);
        }
    }

    /// The reconnect loop is no longer wanted: its account was left, or Gmail is back.
    pub(super) fn stop_retrying(&mut self) {
        self.retrying = false;
        self.retry_gen += 1;
    }

    /// Says in the debug log why an account's catch-up did not get through, once until
    /// that changes: "offline" alone hides it.
    pub(super) fn say_catch_up(
        &mut self,
        account: &str,
        result: &anyhow::Result<CaughtUp>,
        stuck: &Stuck,
    ) {
        let said = match (result, stuck.why()) {
            (Err(error), _) => format!("still offline: {error:#}"),
            (Ok(_), Some(why)) => format!(
                "the server answers, but not to what waits first (set aside after {TRIES} tries): {why}"
            ),
            (Ok(done), None) => {
                if done.set_aside > 0 {
                    eprintln!(
                        "nimbra: set aside {} waiting change(s) the server never took",
                        done.set_aside
                    );
                }
                self.catch_up_said.remove(account);
                return;
            }
        };
        if self.catch_up_said.get(account) != Some(&said) {
            eprintln!("nimbra: {said}");
            self.catch_up_said.insert(account.to_string(), said);
        }
    }

    /// The shown account's messages that wait for the connection.
    pub(super) fn waiting_mail(&self) -> impl Iterator<Item = &Arc<Job>> {
        self.queue
            .iter()
            .filter(|job| job.account == self.account_id)
    }

    /// Whether the draft `id` of `account` is being sent, or was sent and waits to go.
    pub(super) fn sends_draft(&self, account: &str, id: &str) -> bool {
        let sent = |job: &Arc<Job>| job.account == account && job.mail().0.as_deref() == Some(id);
        let due = || {
            let mut waiting = self.waiting(true).into_iter();
            waiting.any(|w| w.account == account && w.item.draft_id == id)
        };
        self.sends.iter().any(sent) || self.sending_scheduled.contains(id) && due()
    }

    /// Adds to the queue of an account that is not shown, in its store (handed to its
    /// writer at once, so that it follows what is already there and quitting waits for it).
    /// Whether it has a store to keep it in.
    pub(super) fn queue_away(
        &mut self,
        account: &str,
        changes: Vec<(String, outbox::Action)>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(store) = self.other_stores.get(account) else {
            return false;
        };
        drop(store.update_soon("outbox", move |outbox: &mut Outbox| {
            outbox.changes.extend(changes)
        }));
        self.away_waiting.insert(account.to_string());
        self.away_queued += 1;
        self.refresh_away(account, cx);
        true
    }

    /// Makes the changes that wait for an account that is not shown.
    pub(super) async fn catch_up_away(
        this: &gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
        account: &str,
        client: &Arc<mail::Client>,
    ) {
        let claimed = this.update(cx, |this, _| {
            if !this.away_waiting.contains(account) {
                return None;
            }
            let store = this.other_stores.get(account).cloned()?;
            // One at a time per account, with the shown account's loop too.
            this.catching_up.insert(account.to_string()).then(|| {
                let stuck = this.stuck.remove(account).unwrap_or_default();
                (store, stuck)
            })
        });
        let Ok(Some((store, mut stuck))) = claimed else {
            return;
        };
        let (client, kept_in) = (client.clone(), store.clone());
        let (result, stuck) = cx
            .background_executor()
            .spawn(async move {
                let changes = kept_in.load::<Outbox>("outbox").unwrap_or_default().changes;
                (catch_up(&*client, &changes, &[], &mut stuck), stuck)
            })
            .await;
        let made = result.as_ref().map_or(0, |done| done.changes);
        let Ok(left) = this.update(cx, |this, cx| {
            this.catching_up.remove(account);
            this.say_catch_up(account, &result, &stuck);
            this.stuck.insert(account.to_string(), stuck);
            let queued = this.away_queued;
            let left = this.drop_caught_up(account, Some(&store), made, true, cx);
            cx.notify();
            (left, queued)
        }) else {
            return;
        };
        let (Some(left), queued) = left else {
            return;
        };
        let left = left.await;
        this.update(cx, |this, cx| {
            // Not if something was put in it since, or it is shown (or gone) by now.
            let same = this
                .other_stores
                .get(account)
                .is_some_and(|now| Arc::ptr_eq(now, &store));
            if same && this.away_queued == queued && matches!(left, Ok(Ok(false))) {
                this.away_waiting.remove(account);
            }
            if !matches!(left, Ok(Ok(_))) {
                // Its writer said why (`Store::update_soon`).
                eprintln!(
                    "nimbra: could not take what went out of another account's offline queue"
                );
            }
            this.refresh_away(account, cx);
        })
        .ok();
    }

    /// Takes the changes a catch-up got through out of its account's queue, whichever is
    /// shown by now. `away`: it took them from the store, not from `outbox`. When they are
    /// taken out of a store, the answer says whether anything is left in it.
    fn drop_caught_up(
        &mut self,
        account: &str,
        store: Option<&Arc<crate::store::Store>>,
        changes: usize,
        away: bool,
        _cx: &mut Context<Self>,
    ) -> Option<futures::channel::oneshot::Receiver<anyhow::Result<bool>>> {
        let shown = account == self.account_id;
        let reading = self.outbox_pending.is_some();
        match take_out(shown, away, reading, self.store.is_some(), store.is_some()) {
            TakeOut::Read => {
                // The queue being read is from before these were taken out: so is what it
                // finds. Taken out of that when it comes (`outbox_read`).
                if let Some(read_since) = self.outbox_pending.as_mut() {
                    *read_since += changes;
                }
            }
            TakeOut::Memory => {
                if changes > 0 {
                    self.outbox
                        .changes
                        .drain(..changes.min(self.outbox.changes.len()));
                    self.save_outbox();
                }
                return None;
            }
            TakeOut::Store => {}
        }
        let store = store?;
        Some(store.update_soon("outbox", move |outbox: &mut Outbox| {
            outbox.changes.drain(..changes.min(outbox.changes.len()));
            !outbox.changes.is_empty()
        }))
    }

    /// The shown account's offline queue, read from its store as it opened: what waited
    /// there, without what a catch-up took out since, then what was queued meanwhile.
    pub(super) fn outbox_read(
        &mut self,
        generation: u64,
        read: Option<Outbox>,
        cx: &mut Context<Self>,
    ) {
        if self.account_gen != generation {
            return;
        }
        let Some(caught_up) = self.outbox_pending.take() else {
            return;
        };
        let queued_meanwhile = !self.outbox.changes.is_empty();
        let meanwhile = std::mem::take(&mut self.outbox.changes);
        self.outbox = with_caught_up(read.unwrap_or_default(), caught_up, meanwhile);
        if queued_meanwhile || caught_up > 0 {
            self.save_outbox();
        }
        if !self.outbox.changes.is_empty() {
            self.went_offline(cx);
        }
        cx.notify();
    }

    /// Gmail could not be reached: keep checking, then send what is waiting.
    pub(super) fn went_offline(&mut self, cx: &mut Context<Self>) {
        if self.connection.is_none() {
            // No connection to check with: opening the account starts this again.
            return;
        }
        self.offline = true;
        // Offline, not held back by a limit: its cooldown card goes.
        self.cooled(&self.account_id.clone(), cx);
        self.retry_waiting(cx);
    }

    /// Sends what waits again every `RETRY_EVERY` until all of it is through: offline
    /// (`went_offline`), or a server that answers but had no room for it (`mail::Busy`).
    fn retry_waiting(&mut self, cx: &mut Context<Self>) {
        if self.connection.is_none() {
            return;
        }
        cx.notify();
        if self.retrying {
            return;
        }
        self.retrying = true;
        self.retry_gen += 1;
        let attempt = self.retry_gen;
        eprintln!("nimbra: {}", if self.offline { "offline" } else { "busy" });
        cx.spawn(async move |this, cx| {
            loop {
                // Sooner when the Mac wakes or the network comes back.
                crate::integration::pause(
                    cx.background_executor().timer(crate::outbox::RETRY_EVERY),
                )
                .await;
                let next = this.update(cx, |this, _| {
                    if this.retry_gen != attempt {
                        return Err(()); // another loop's turn, or none's
                    }
                    let Some(client) = this.connection.clone() else {
                        this.stop_retrying();
                        return Err(());
                    };
                    let account = this.account_id.clone();
                    // One at a time per account, or two would each count off the same changes.
                    if !this.catching_up.insert(account.clone()) {
                        return Ok(None);
                    }
                    let changes = this.outbox.changes.clone();
                    let queue: Vec<_> = this.waiting_mail().cloned().collect();
                    let stuck = this.stuck.remove(&account).unwrap_or_default();
                    Ok(Some((client, account, this.store.clone(), changes, queue, stuck)))
                });
                let (client, account, store, changes, queue, mut stuck) = match next {
                    Ok(Ok(Some(next))) => next,
                    Ok(Ok(None)) => continue,
                    _ => break,
                };
                let (result, stuck) = cx
                    .background_executor()
                    .spawn(async move {
                        let result = catch_up_with_report(&*client, &changes, &queue, &mut stuck);
                        (result, stuck)
                    })
                    .await;
                // What became of the copies in Sent of the messages that went, apart.
                let (result, copy) = match result {
                    Ok((done, copy)) => (Ok(done), copy),
                    Err(error) => (Err(error), None),
                };
                let done = this.update(cx, |this, cx| {
                    // First, and whoever is shown by now.
                    this.catching_up.remove(&account);
                    this.say_catch_up(&account, &result, &stuck);
                    this.stuck.insert(account.clone(), stuck);
                    let changed = result.as_ref().map_or(0, |done| done.changes);
                    this.drop_caught_up(&account, store.as_ref(), changed, false, cx);
                    let left = |job: &Arc<Job>| matches!(job.stage(), Stage::Held | Stage::Out);
                    let through: Vec<_> =
                        this.queue.iter().filter(|job| !left(job)).cloned().collect();
                    this.queue.retain(left);
                    this.sends
                        .retain(|job| !through.iter().any(|t| Arc::ptr_eq(t, job)));
                    if this.retry_gen != attempt {
                        return true;
                    }
                    match result {
                        Ok(CaughtUp { changes, set_aside, sent, kept }) => {
                            if this.outbox.changes.is_empty() && this.waiting_mail().next().is_none() {
                                let was_offline = std::mem::take(&mut this.offline);
                                // Said of the messages that went, not after one that did not.
                                let copy = copy.filter(|_| kept.is_empty());
                                this.stop_retrying();
                                eprintln!("nimbra: back online ({changes} changes, {sent} messages caught up)");
                                if was_offline {
                                    // Actions, opened on what waited, has nothing left to
                                    // show: it gives way to the notice.
                                    if this.queue_open(cx) && this.queue_rows().now.is_empty() {
                                        this.close_menu_window(cx);
                                    }
                                    let said = back_online_notice(sent, set_aside, &kept);
                                    let said = this.copy_noted(&account, said, copy);
                                    this.tell(said);
                                } else if let Some(said) = busy_over_notice(sent, set_aside, &kept) {
                                    let said = this.copy_noted(&account, said, copy);
                                    this.tell(said);
                                }
                                this.refresh(cx);
                                cx.notify();
                                return true;
                            }
                        }
                        Err(error) if error.is::<mail::SignedOut>() => {
                            this.stop_retrying();
                            this.fail(error, cx);
                            return true;
                        }
                        Err(_) => {}
                    }
                    cx.notify();
                    false
                });
                if !matches!(done, Ok(false)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Hands the offline queue to the store's writer now: written in order with the rest,
    /// and quitting waits for it.
    pub(super) fn save_outbox(&self) {
        // While it is being read, what is here is only part of it (`outbox_read` saves).
        if let Some(store) = self
            .store
            .as_ref()
            .filter(|_| self.outbox_pending.is_none())
        {
            store.save_soon("outbox", self.outbox.clone());
        }
    }

    /// Sends a message whose undo delay is over.
    pub(super) fn dispatch(&mut self, mut composer: Composer, cx: &mut Context<Self>) {
        let serial = composer.serial;
        let Some(job) = self
            .sends
            .iter()
            .find(|job| job.composer == Some(serial))
            .cloned()
        else {
            return;
        };
        job.set_draft(composer.draft_id.clone());
        composer.sending = true;
        self.parked.push((Parked::InFlight, composer));
        self.send_job(job, cx);
    }

    fn send_job(&self, job: Arc<Job>, cx: &mut Context<Self>) {
        // The server took it: its pill says Sent now, not once it is filed in Sent too
        // (seconds later on an IMAP account).
        let (taken, delivered) = futures::channel::oneshot::channel::<()>();
        let said = Rc::new(Cell::new(false));
        let saying = said.clone();
        let serial = job.composer;
        cx.spawn(async move |this, cx| {
            if delivered.await.is_ok() {
                this.update(cx, |this, cx| {
                    if serial.is_some_and(|serial| this.show_sent(serial, cx)) {
                        saying.set(true);
                    }
                })
                .ok();
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let sender = job.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let mut taken = Some(taken);
                    sender.send_with_copy(move || {
                        if let Some(taken) = taken.take() {
                            let _ = taken.send(());
                        }
                    })
                })
                .await;
            let Some(result) = result else {
                return;
            };
            this.update(cx, |this, cx| this.send_ended(job, result, said.get(), cx))
                .ok();
        })
        .detach();
    }

    /// Files in Sent the copies `account` kept of messages it sent (an IMAP account whose
    /// server could not file them then), never sending one again, and lists Sent again when
    /// there were some. `checked`: after a mail check, so at most every `FILE_COPIES_EVERY`;
    /// otherwise Sent was opened or reloaded, and it is now.
    pub(super) fn file_kept_copies(
        &mut self,
        account: &str,
        checked: bool,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() || self.kind_of(account) != Some(AccountKind::Imap) {
            return; // Gmail, Microsoft and JMAP file their own
        }
        let Some(client) = self.client_for(Some(account)) else {
            return;
        };
        let now = std::time::Instant::now();
        let recent = self
            .copies_tried
            .get(account)
            .is_some_and(|at| now.duration_since(*at) < FILE_COPIES_EVERY);
        // One at a time per account.
        if (checked && recent) || !self.filing_copies.insert(account.to_string()) {
            return;
        }
        self.copies_tried.insert(account.to_string(), now);
        let account = account.to_string();
        cx.spawn(async move |this, cx| {
            // Goes to the network, when there are copies.
            let filed = cx
                .background_executor()
                .spawn(async move { client.retry_sent_copies() })
                .await;
            this.update(cx, |this, cx| {
                this.filing_copies.remove(&account);
                if filed.is_none() {
                    return;
                }
                let shown = this.mailbox.is_every() || account == this.account_id;
                if this.mailbox.base() == View::Sent && shown {
                    this.refresh(cx);
                } else {
                    this.refresh_sent(account, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Lists `account`'s Sent again in the background, after a message went from it, and
    /// keeps what it finds for when Sent is opened (from memory, or from its store after a
    /// restart). Nothing is shown if it fails: Sent is listed when it is opened anyway.
    pub(super) fn refresh_sent(&mut self, account: String, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        let shown = account == self.account_id;
        let store = if shown {
            self.store.clone()
        } else {
            self.other_stores.get(&account).cloned()
        };
        let (Some(client), Some(store)) = (self.client_for(Some(&account)), store) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let listed =
                cx.background_executor()
                    .spawn(async move {
                        nimbra_core::listing::refresh(&*client, &store, View::Sent, None)
                    })
                    .await;
            let Ok(listed) = listed else {
                return;
            };
            this.update(cx, |this, _| {
                // Kept for the account on screen; another account's is in its store.
                if account != this.account_id {
                    return;
                }
                let fresh: Vec<Mail> = listed
                    .rows
                    .into_iter()
                    .map(|row| {
                        let mut mail = Mail::from(row);
                        mail.refresh_time();
                        mail
                    })
                    .collect();
                let kept = this.cache.get(&View::Sent).cloned().unwrap_or_default();
                this.cache
                    .insert(View::Sent, crate::data::merge(&kept, fresh));
            })
            .ok();
        })
        .detach();
    }

    /// The conversation a message was just sent in, read again where it is open (beside
    /// the list or in a message window): a copy of its draft read while it waited to go
    /// gives way to the message as it went.
    fn reload_sent_in(&mut self, account: &str, thread: &str, cx: &mut Context<Self>) {
        let shown = self.account_id.clone();
        let open = self
            .mails
            .iter()
            .chain(self.cache.values().flatten())
            .any(|m| {
                m.loaded
                    && m.id.as_deref() == Some(thread)
                    && m.account.as_deref().unwrap_or(&shown) == account
            });
        if open {
            self.load_body(thread.to_string(), account.to_string(), cx);
        }
    }

    /// Gmail answered a send, or could not be reached. Its account may not be the one
    /// shown, and may not have been when it was sent.
    fn send_ended(
        &mut self,
        job: Arc<Job>,
        result: anyhow::Result<mail::SentCopy>,
        said: bool,
        cx: &mut Context<Self>,
    ) {
        let serial = job.composer;
        let shown = job.account == self.account_id;
        let subject = short(&job.subject(), 40);
        let parked = self
            .parked
            .iter()
            .position(|(_, c)| Some(c.serial) == serial);
        let error = match result {
            Ok(copy) => {
                self.sends.retain(|j| !Arc::ptr_eq(j, &job));
                let mut answered = None;
                let mut conversation = None;
                let mut had_draft = false;
                if let Some(at) = parked {
                    let (_, composer) = self.parked.remove(at);
                    answered = composer.answers.clone();
                    conversation = composer.draft_thread();
                    had_draft = composer.draft_id.is_some();
                    // Sent from a draft: it is out of Drafts, as is its count.
                    if composer.draft_id.is_some()
                        && let Some(id) = composer.listed_as.clone()
                    {
                        let account = composer.account.clone();
                        self.show_draft_row(account.clone(), &id, false, cx);
                        let account = account.unwrap_or_else(|| self.account_id.clone());
                        if let Some(deleted) = self.hidden_drafts.get_mut(&(id, account)) {
                            *deleted = true;
                        }
                    }
                }
                // A count asked for while it was on its way may still have its draft, and
                // one asked for as it went can too: asked again once the server caught up.
                self.tally.touch(&job.account);
                if had_draft {
                    self.recount_drafts_soon(&job.account, cx);
                }
                // Shown in the conversation it answers until its own copy is listed there.
                let answered_in = serial.and_then(|serial| self.on_its_way_sent(serial, cx));
                for thread in conversation
                    .into_iter()
                    .chain(answered_in)
                    .collect::<HashSet<String>>()
                {
                    self.reload_sent_in(&job.account, &thread, cx);
                }
                // Its sending pill says "Sent" (since the server took it, or now, if it's
                // still there). A notice says it otherwise, or when its copy is not in Sent
                // yet (an IMAP account files it later).
                let pill = serial.is_some_and(|serial| said || self.show_sent(serial, cx));
                if !pill || copy_note(Some(copy)).is_some() {
                    let sent = match serial {
                        Some(_) => t!("sending-sent"),
                        None => t!("sending-sent-waiting", subject = subject),
                    };
                    self.notice = Some(self.copy_noted(&job.account, sent, Some(copy)));
                }
                // Settings › Composing: the conversation it answers is done now.
                if self.settings.done_after_answer
                    && let Some((account, thread)) = answered
                {
                    self.done_after_answer(&account, &thread, cx);
                }
                if matches!(self.mailbox.base(), View::Sent | View::Drafts) {
                    self.refresh(cx);
                } else {
                    // Sent is listed again now, so it shows the message when it is opened.
                    self.refresh_sent(job.account.clone(), cx);
                    if had_draft {
                        self.drafts_changed(&job.account, cx);
                    }
                }
                cx.notify();
                return;
            }
            Err(error) => error,
        };
        // Not sent: the sending pill makes way for what happened instead.
        if self.undo_sending.is_some() {
            self.close_undo(cx);
        }
        let offline = error.is::<mail::Offline>();
        // The forwarded message is gone from the server: its files can't go along.
        let forwarded_gone = error.is::<mail::ForwardedGone>();
        let failed = crate::outbox::failed(&error);
        // Offline, or the server had no room for it (`mail::Busy`): nothing left, and the
        // engine keeps it to send again. One the busy server had no room for waits only when
        // it is kept on disk, as one that can't be kept would be lost on quitting; otherwise
        // it comes back to the composer as before.
        let waits = failed == crate::outbox::Failed::Offline && (offline || job.kept());
        let unsure = failed == crate::outbox::Failed::Unsure;
        let room = parked.is_some() && self.compose.is_none();
        let signed_out = self.shown_signed_out(&error);
        // A Microsoft account whose organization turned SMTP off: signing in again, asking
        // to send through Microsoft, lets it go out.
        let sign_in = error
            .is::<crate::smtp::TurnedOff>()
            .then(|| NoticeAction::SignInToSend(job.account.clone()));
        // Not on its way after all. One left waiting goes with the outbox's catch-up, which
        // says nothing of it here: it shows once its own copy is read, as before.
        if let Some(serial) = serial {
            self.drop_on_its_way(serial, cx);
        }
        match (not_sent(signed_out, waits, unsure, shown, room), parked) {
            (NotSent::SignedOut, _) => {
                self.compose = None;
                self.composer_gone(cx);
                self.fail(error, cx);
            }
            (NotSent::Queued, parked) => {
                if let Some(at) = parked {
                    self.parked.remove(at);
                }
                let kept = job.kept();
                self.queue.push(job);
                if shown && !offline {
                    // The server answers: it is not offline, only busy for now.
                    self.notice = Some(t!("sending-busy-queued"));
                    self.retry_waiting(cx);
                } else if shown {
                    if kept {
                        self.notice = Some(t!("sending-offline-queued"));
                    } else {
                        self.tell_failure(t!("sending-offline-not-kept"));
                    }
                    self.went_offline(cx);
                } else {
                    self.notice = Some(t!("sending-when-account-opens", subject = subject));
                }
            }
            // Back on screen to look at.
            (NotSent::Reopened, Some(at)) => {
                self.sends.retain(|j| !Arc::ptr_eq(j, &job));
                job.forget();
                let composer = &mut self.parked[at].1;
                composer.error = Some(if mail::is_gone(&error) {
                    // Sent or deleted elsewhere: sent again only when asked again, as
                    // a new message.
                    composer.draft_id = None;
                    composer.saved_thread = None;
                    super::composer::draft_gone_on_send()
                } else if forwarded_gone && composer.drop_forwarded_files() {
                    // Sent again without them when asked again.
                    t!("compose-forwarded-gone")
                } else {
                    t!("sending-not-sent-error", error = error_text(&error))
                });
                let serial = composer.serial;
                self.unpark(serial, cx);
                if let Some(action) = sign_in {
                    let text: SharedString = error_text(&error).into();
                    self.notice_action = Some((text.clone(), action));
                    self.say_failure(text);
                }
            }
            // Not one to send again with a keystroke, or no room to show it.
            (NotSent::Reopened | NotSent::ToDrafts, parked) => {
                self.sends.retain(|j| !Arc::ptr_eq(j, &job));
                if let Some(at) = parked {
                    self.parked.remove(at);
                }
                let why = if unsure {
                    t!("sending-maybe-sent", subject = subject).to_string()
                } else if forwarded_gone {
                    t!("sending-forwarded-gone", subject = subject).to_string()
                } else if sign_in.is_some() {
                    let not_sent = t!("sending-not-sent", subject = subject);
                    format!("{not_sent} {}", error_text(&error))
                } else {
                    t!("sending-not-sent", subject = subject).to_string()
                };
                // Saved with the forwarded message's files, it would fail the same way.
                let job = if forwarded_gone {
                    self.without_kept_files(&job, cx).unwrap_or(job)
                } else {
                    job
                };
                self.send_to_drafts_then(job, why, sign_in, cx);
                if unsure && shown && offline {
                    self.went_offline(cx);
                }
            }
        }
        cx.notify();
    }

    /// Forgets an account's unsent mail: whoever signs in next must not send it.
    pub(super) fn abandon_sends(&mut self, account: &str) {
        // Its sends forgotten never end: their replies are not on their way.
        self.on_its_way.retain(|w| w.account != account);
        self.queue.retain(|job| job.account != account);
        self.stranded.retain(|job| job.account != account);
        self.homeless.remove(account);
        self.steps.forget(account);
        self.sends.retain(|job| {
            let keep = job.account != account;
            if !keep {
                job.forget();
            }
            keep
        });
    }

    /// A notice that stays for its time: what it says happened to the user's mail.
    pub(super) fn tell(&mut self, text: impl Into<SharedString>) {
        let text = text.into();
        self.must_show = Some(text.clone());
        self.notice = Some(text);
    }

    /// A message not sent as the forwarded message is gone from the server
    /// (`mail::ForwardedGone`): the same message without the files read from there, in its
    /// place, refused as it was. `None` when its account is not connected.
    fn without_kept_files(&self, job: &Arc<Job>, cx: &mut Context<Self>) -> Option<Arc<Job>> {
        let client = self.client_for(Some(&job.account))?;
        let (draft_id, outgoing) = job.mail();
        let mut outgoing = (*outgoing).clone();
        outgoing.kept.clear();
        let mail = QueuedMail { draft_id, outgoing };
        let store = self.store_of(&job.account);
        let serial = job.composer.unwrap_or_default();
        let account = job.account.clone();
        let stripped =
            Job::unfinished(account, serial, client, store, mail, Stage::Refused).ok()?;
        // On disk in its place until Drafts has it, as it was, before it goes.
        let (keeping, old) = (stripped.clone(), job.clone());
        cx.background_executor()
            .spawn(async move {
                keeping.keep();
                old.forget();
            })
            .detach();
        Some(stripped)
    }

    /// A message that is not to be sent by itself goes to Drafts, and `why` says so.
    fn send_to_drafts(&self, job: Arc<Job>, why: String, cx: &mut Context<Self>) {
        self.send_to_drafts_then(job, why, None, cx);
    }

    /// The same, with `action`'s button on the notice that says so.
    fn send_to_drafts_then(
        &self,
        job: Arc<Job>,
        why: String,
        action: Option<NoticeAction>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let saving = job.clone();
            let saved = cx
                .background_executor()
                .spawn(async move { saving.to_drafts() })
                .await;
            this.update(cx, |this, cx| {
                let said = if saved {
                    t!("sending-why-in-drafts", why = why)
                } else if job.kept() {
                    t!("sending-why-kept", why = why)
                } else {
                    this.stranded.push(job);
                    t!("sending-why-lost", why = why)
                };
                if let Some(action) = action {
                    this.notice_action = Some((said.clone(), action));
                }
                this.tell_failure(said);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A message found in the store: quit, a crash or a switch of accounts got in its way.
    pub(super) fn pick_up_send(&mut self, job: Arc<Job>, cx: &mut Context<Self>) {
        use crate::outbox::PickUp;
        let subject = short(&job.subject(), 40);
        let what = if subject.trim().is_empty() {
            t!("sending-a-message").to_string()
        } else {
            t!("sending-quoted-subject", subject = &subject).to_string()
        };
        match crate::outbox::pick_up(job.stage()) {
            PickUp::Send => {
                self.sends.push(job.clone());
                self.send_job(job, cx);
            }
            PickUp::MaybeSent => self.send_to_drafts(
                job,
                t!("sending-maybe-sent", subject = &subject).to_string(),
                cx,
            ),
            PickUp::Refused => self.send_to_drafts(
                job,
                t!("sending-not-sent", subject = &subject).to_string(),
                cx,
            ),
            PickUp::Writing => {
                self.send_to_drafts(job, t!("sending-quit-writing", what = what).to_string(), cx)
            }
            PickUp::Unscheduled => self.send_to_drafts(
                job,
                t!("sending-quit-unscheduled", what = what).to_string(),
                cx,
            ),
            PickUp::Discard => {
                cx.background_executor()
                    .spawn(async move { job.discard() })
                    .detach();
            }
            PickUp::Forget => job.forget(),
        }
    }

    /// Quitting: what was sent goes now, undo delay or not; what is being written goes to
    /// Drafts; and what is on its way is waited for.
    pub(super) fn finish_before_quit(&mut self, cx: &mut Context<Self>) {
        let deadline = std::time::Instant::now() + QUIT_WAIT;
        let leaving = self.leaving(cx);
        let written = crate::store::flush(std::time::Instant::now());
        if !leaving.is_empty() || !written || self.changing.any() {
            // Nothing on screen can answer while this waits: off the screen now, not when
            // the main thread is free again (`hide_now`). Not in tests: their platform has no
            // hiding, and a test whose writes were still going out would stop there.
            if !cfg!(test) {
                cx.hide();
                crate::quitting::hide_now();
            }
        }
        // Changes to threads still out are in the offline queue (`leaving.finish` keeps
        // them first): a moment for one about to land, then they go at the next launch.
        let changes_until = std::time::Instant::now() + CHANGES_WAIT;
        while self.changing.any() && std::time::Instant::now() < changes_until {
            std::thread::sleep(Duration::from_millis(20));
        }
        if !leaving.is_empty() {
            leaving.finish(deadline);
        }
        // What was handed to the writers, the settings and the records, is on disk first.
        if !crate::settings::flush() {
            eprintln!("nimbra: the settings may not be saved");
        }
        let at_least = std::time::Instant::now() + Duration::from_secs(5);
        self.close_kept(deadline.max(at_least));
        if !crate::store::flush(deadline.max(at_least)) {
            eprintln!("nimbra: some of the mail store may not be saved");
        }
    }

    /// Whether an account is still signed in here: nothing is written down for one that is
    /// not, as its store was deleted.
    pub(super) fn keeps(&self, account: &str) -> bool {
        self.settings.accounts.iter().any(|a| a.id == account)
            || (self.connection.is_some() && account == self.account_id)
    }

    /// Whether quitting would lose mail or changes that could not be written down.
    pub(super) fn would_lose(&self, cx: &App) -> bool {
        let unkeepable = |account: &str| {
            self.store_of(account).is_none() && crate::store::Store::unreadable(account)
        };
        let sending = !self.stranded.is_empty()
            || self
                .sends
                .iter()
                .any(|job| !job.kept() && unkeepable(&job.account));
        let writing = self
            .composers()
            .chain(
                self.parked
                    .iter()
                    .filter(|(kind, _)| *kind == Parked::Closing)
                    .map(|(_, composer)| composer),
            )
            .any(|composer| {
                let account = composer.account.as_deref().unwrap_or(&self.account_id);
                composer.dirty() && unkeepable(account) && composer.has_content(cx)
            });
        // Closed with edits while its account had no connection yet (`close_compose`): with
        // no connection it cannot be written down for later either (`leaving`).
        let waiting = self.parked.iter().any(|(kind, composer)| {
            *kind == Parked::Closing
                && composer.dirty()
                && self.client_for(composer.account.as_deref()).is_none()
                && composer.has_content(cx)
        });
        let changing = !self.outbox.changes.is_empty() && unkeepable(&self.account_id);
        sending || writing || waiting || changing || !self.homeless.is_empty()
    }

    pub(super) fn store_of(&self, account: &str) -> Option<Arc<crate::store::Store>> {
        if account == self.account_id {
            self.store.clone()
        } else {
            self.other_stores.get(account).cloned()
        }
    }

    /// Everything that quitting has to finish or write down.
    fn leaving(&self, cx: &App) -> Leaving {
        let sends = self
            .sends
            .iter()
            .map(|job| {
                let composer = self
                    .parked
                    .iter()
                    .find(|(_, c)| Some(c.serial) == job.composer)
                    .map(|(_, c)| c);
                if let Some(composer) = composer {
                    job.set_draft(composer.draft_id.clone());
                }
                let saved = composer.map(|c| c.saved_as.clone()).unwrap_or_default();
                (job.clone(), saved)
            })
            .collect();

        let closing = self
            .parked
            .iter()
            .filter(|(kind, _)| *kind == Parked::Closing)
            .map(|(_, composer)| composer);
        let mut unfinished = Vec::new();
        for composer in self.composers().chain(closing) {
            let at = match composer.after_save {
                Some(After::Schedule(at)) => Some(at),
                _ => None,
            };
            let unsaved = composer.saving || (composer.dirty() && composer.has_content(cx));
            if at.is_none() && !unsaved {
                continue;
            }
            let account = composer.account.clone().unwrap_or(self.account_id.clone());
            let client = self.client_for(composer.account.as_deref());
            let Some(client) = client.filter(|_| self.keeps(&account)) else {
                continue;
            };
            let outgoing =
                super::composer::sent_as(&self.settings.accounts, &account, composer.outgoing(cx));
            let later = at.map(|at_ms| {
                let item = Scheduled {
                    draft_id: String::new(), // known once it is saved
                    at_ms,
                    subject: outgoing.subject.clone(),
                    account: composer.account.clone(),
                };
                (self.account_id.clone(), self.store.clone(), item)
            });
            let stage = match at {
                Some(_) => Stage::Unscheduled,
                None => Stage::Writing,
            };
            let mail = QueuedMail {
                draft_id: composer.draft_id.clone(),
                outgoing,
            };
            let store = self.store_of(&account);
            match Job::unfinished(account, composer.serial, client, store, mail, stage) {
                Ok(job) => unfinished.push(leaving::Unfinished {
                    job,
                    edits: composer.edits,
                    saved: composer.saved_as.clone(),
                    later,
                }),
                Err(error) => eprintln!("nimbra: could not keep what was being written: {error}"),
            }
        }

        // Discarded, with the time to undo that not over yet: quitting ends it.
        for (kind, composer) in &self.parked {
            if *kind != Parked::Discarded || (composer.draft_id.is_none() && !composer.saving) {
                continue;
            }
            let account = composer.account.clone().unwrap_or(self.account_id.clone());
            let client = self.client_for(composer.account.as_deref());
            let Some(client) = client.filter(|_| self.keeps(&account)) else {
                continue;
            };
            let mail = QueuedMail {
                draft_id: composer.draft_id.clone(),
                outgoing: super::composer::sent_as(
                    &self.settings.accounts,
                    &account,
                    composer.outgoing(cx),
                ),
            };
            let store = self.store_of(&account);
            match Job::unfinished(
                account,
                composer.serial,
                client,
                store,
                mail,
                Stage::Discarded,
            ) {
                Ok(job) => unfinished.push(leaving::Unfinished {
                    job,
                    edits: composer.edits,
                    saved: composer.saved_as.clone(),
                    later: None,
                }),
                Err(error) => eprintln!("nimbra: could not note the discarded draft: {error}"),
            }
        }

        let mut changes: Vec<leaving::Changes> = Vec::new();
        let mut of = |account: &str| {
            if let Some(at) = changes.iter().position(|c| c.account == account) {
                return at;
            }
            changes.push(leaving::Changes {
                account: account.to_string(),
                store: self.store_of(account),
                unsaved: Vec::new(),
                steps: Vec::new(),
            });
            changes.len() - 1
        };
        let steps: Vec<_> = self
            .steps
            .all()
            .into_iter()
            .filter(|step| self.keeps(&step.account))
            .map(|step| (of(&step.account), step))
            .collect();
        // Not in the store yet: it has none, or what is here waits for its queue to be read
        // (`outbox_read`), and goes after that.
        let queued = ((self.store.is_none() || self.outbox_pending.is_some())
            && !self.outbox.changes.is_empty()
            && self.keeps(&self.account_id))
        .then(|| of(&self.account_id));
        for (at, step) in steps {
            changes[at].steps.push(step);
        }
        if let Some(at) = queued {
            changes[at].unsaved = self.outbox.changes.clone();
        }

        Leaving {
            sends,
            unfinished,
            changes,
            saves: self.saves.clone(),
            writes: self.writes.clone(),
        }
    }

    /// The times offered by Send later (`scheduled::later_times`): what each is, when that
    /// is (as the Snooze menu shows its times), and the moment.
    pub(super) fn send_later_choices() -> Vec<(String, String, i64)> {
        use crate::scheduled::Later;
        use crate::when::{DAY_MONTH, TIME, WEEKDAY_TIME, local};
        crate::scheduled::later_times(chrono::Local::now())
            .into_iter()
            .map(|(kind, when)| {
                let (label, hint) = match kind {
                    Later::InAnHour => (t!("scheduling-in-an-hour"), local(when, TIME)),
                    Later::ThisEvening => (t!("scheduling-this-evening"), local(when, TIME)),
                    Later::TomorrowMorning => {
                        (t!("scheduling-tomorrow-morning"), local(when, WEEKDAY_TIME))
                    }
                    Later::MondayMorning => (
                        t!("scheduling-monday-morning"),
                        format!("{}, {}", local(when, DAY_MONTH), local(when, TIME)),
                    ),
                };
                (label.to_string(), hint, when.timestamp_millis())
            })
            .collect()
    }

    /// Send later: saves the draft, then sends it from this Mac at `at`.
    pub(super) fn schedule_send(&mut self, at: i64, cx: &mut Context<Self>) {
        let demo = self.connection.is_none();
        let nowhere_to_keep = self.store.is_none();
        let remind = self.settings.attachment_reminder;
        let Some(composer) = &mut self.compose else {
            return;
        };
        if demo {
            composer.error = Some(t!("scheduling-sample-mode"));
            cx.notify();
            return;
        }
        if nowhere_to_keep {
            composer.error = Some(crate::app::store_unavailable());
            cx.notify();
            return;
        }
        if composer.moving_to.is_some() {
            composer.error = Some(moving_attachments());
            cx.notify();
            return;
        }
        let outgoing = composer.outgoing(cx);
        if let Err(error) = outgoing.recipients() {
            composer.error = Some(error.to_string().into());
            cx.notify();
            return;
        }
        if composer.forgot_attachment(remind, Some(at), cx) {
            cx.notify();
            return;
        }
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        self.composer_gone(cx);
        composer.suggest = None;
        composer.after_save = Some(After::Schedule(at));
        let (serial, saving) = (composer.serial, composer.saving);
        self.parked.push((Parked::Closing, composer));
        if !saving {
            self.save_composer(serial, true, cx);
        }
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// Puts a message in the send-later list of the account shown.
    pub(super) fn add_scheduled(&mut self, item: Scheduled, cx: &mut Context<Self>) {
        let (owner, store) = (self.account_id.clone(), self.store.clone());
        let (at, subject) = (item.at_ms, short(&item.subject, 40));
        if let Some(store) = store {
            let adding = scheduled::add_soon(&store, item);
            cx.spawn(async move |this, cx| {
                let added = matches!(adding.await, Ok(Ok(())));
                this.update(cx, |this, cx| {
                    this.scheduled_added(&owner, at, &subject, added, cx)
                })
                .ok();
            })
            .detach();
            return;
        }
        // Just switched to, and its store is still opening.
        cx.spawn(async move |this, cx| {
            let key = owner.clone();
            let added = cx
                .background_executor()
                .spawn(async move {
                    crate::store::Store::open_quietly(&key)
                        .and_then(|store| scheduled::add(&store, item))
                        .is_ok()
                })
                .await;
            this.update(cx, |this, cx| {
                this.scheduled_added(&owner, at, &subject, added, cx)
            })
            .ok();
        })
        .detach();
    }

    fn scheduled_added(
        &mut self,
        owner: &str,
        at: i64,
        subject: &str,
        added: bool,
        cx: &mut Context<Self>,
    ) {
        if added {
            let when = chrono::TimeZone::timestamp_millis_opt(&chrono::Local, at)
                .single()
                .map(|when| crate::when::soon(when, chrono::Local::now()))
                .unwrap_or_else(|| long_date(at));
            let text: SharedString = scheduled_notice(&when).into();
            // With View, which opens Scheduled.
            self.notice_action = Some((text.clone(), NoticeAction::ViewScheduled));
            self.notice = Some(text);
        } else {
            self.tell_failure(t!("scheduling-not-scheduled", subject = subject));
        }
        if added && self.account_id == owner {
            self.read_scheduled(true, cx);
        }
        cx.notify();
    }

    /// Takes the send-later list as it now is in the store, read off the main thread, and
    /// then watches it if `watch`.
    pub(super) fn read_scheduled(&mut self, watch: bool, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            let reading = store.clone();
            let list = cx
                .background_executor()
                .spawn(async move { scheduled::list(&reading) })
                .await;
            this.update(cx, |this, cx| {
                let same = this
                    .store
                    .as_ref()
                    .is_some_and(|now| Arc::ptr_eq(now, &store));
                if this.account_gen == generation && same {
                    this.scheduled = list;
                    if watch {
                        this.watch_schedule(cx);
                    }
                    this.scheduled_changed(cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Checks for scheduled messages that are due, every 20 seconds while Nimbra runs.
    pub(super) fn watch_schedule(&mut self, cx: &mut Context<Self>) {
        self.send_due(cx);
        self.wake_due(cx);
        if self.schedule_watch {
            return;
        }
        self.schedule_watch = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(20))
                    .await;
                if this
                    .update(cx, |this, cx| {
                        this.send_due(cx);
                        this.wake_due(cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// Whether a composer has this draft: open, or closed and still saving. A scheduled
    /// draft being edited is not sent until its edits are saved (`composer_saved`).
    fn editing_draft(&self, draft_id: &str) -> bool {
        self.composers()
            .chain(self.parked.iter().map(|(_, c)| c))
            .any(|c| c.draft_id.as_deref() == Some(draft_id))
    }

    /// Sends the scheduled messages that are due: the account shown's and every other
    /// account's, each from its own store, whichever account is on screen.
    fn send_due(&mut self, cx: &mut Context<Self>) {
        let now = chrono::Utc::now().timestamp_millis();
        let mut due = Vec::new();
        if let (Some(store), Some(_)) = (&self.store, &self.connection) {
            for item in due_now(&self.scheduled, now, &self.sending_scheduled, |id| {
                self.editing_draft(id)
            }) {
                due.push((self.account_id.clone(), store.clone(), item));
            }
        }
        for (account, list) in &self.scheduled_away {
            let Some(store) = self.other_stores.get(account) else {
                continue;
            };
            for item in due_now(list, now, &self.sending_scheduled, |id| {
                self.editing_draft(id)
            }) {
                due.push((account.clone(), store.clone(), item));
            }
        }
        for (owner, store, item) in due {
            // Sent from the draft's own account, or else from the account it is kept in.
            let from = item.account.as_deref().unwrap_or(&owner);
            let Some(client) = self.client_for(Some(from)) else {
                continue;
            };
            // Once, even if a switch of account lists it in both places for a moment.
            if !self.sending_scheduled.insert(item.draft_id.clone()) {
                continue;
            }
            let working = self.writes.begin();
            cx.spawn(async move |this, cx| {
                let id = item.draft_id.clone();
                let outcome = cx
                    .background_executor()
                    .spawn(async move {
                        let _working = working;
                        scheduled::send_with_report(&store, &*client, &id)
                    })
                    .await;
                this.update(cx, |this, cx| {
                    this.sending_scheduled.remove(&item.draft_id);
                    // Whose list it was may no longer be the one shown.
                    if this.account_id == owner {
                        this.read_scheduled(false, cx);
                    } else {
                        this.read_scheduled_away(cx);
                    }
                    let subject = short(&item.subject, 40);
                    let outcome = outcome.filter(|outcome| *outcome != SendReport::NotSaved);
                    match &outcome {
                        Some(SendReport::Sent(_)) => {
                            this.notice = Some(t!("scheduling-sent", subject = &subject));
                        }
                        Some(SendReport::Gone) => {
                            this.tell_failure(t!("scheduling-gone", subject = subject))
                        }
                        // Never sent again by itself: it is in Drafts, off the schedule.
                        Some(SendReport::Unknown) => this.tell_failure(maybe_sent_notice(&subject)),
                        // Offline and the like (or not marked as on its way): tried again
                        // on the next check.
                        Some(SendReport::NotSaved) | None => {}
                    }
                    if outcome.is_some() && matches!(this.mailbox.base(), View::Sent | View::Drafts)
                    {
                        this.refresh(cx);
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// Sends what was written, after a few seconds in which it can be undone. Only ever
    /// runs from the Send button or its shortcut.
    pub(super) fn send_mail(&mut self, cx: &mut Context<Self>) {
        let demo = self.is_demo();
        let from = self.compose.as_ref().and_then(|c| c.account.clone());
        let client = self.client_for(from.as_deref());
        let account = from.unwrap_or_else(|| self.account_id.clone());
        let store = self.store.clone().filter(|_| account == self.account_id);
        let remind = self.settings.attachment_reminder;
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.sending {
            return;
        }
        if composer.moving_to.is_some() {
            composer.error = Some(moving_attachments());
            cx.notify();
            return;
        }
        let outgoing = composer.outgoing(cx);
        if let Err(not_ready) = crate::outbox::ready(&outgoing) {
            composer.error = Some(match not_ready {
                crate::outbox::NotReady::Recipients(error) => error.into(),
                crate::outbox::NotReady::Empty => t!("sending-empty"),
                crate::outbox::NotReady::TooLarge => t!("sending-too-large"),
            });
            cx.notify();
            return;
        }
        if let Some(problem) = self.protection_problem(&account, &outgoing) {
            if let Some(composer) = &mut self.compose {
                composer.error = Some(problem);
            }
            cx.notify();
            return;
        }
        let Some(composer) = &mut self.compose else {
            return;
        };
        if composer.forgot_attachment(remind, None, cx) {
            cx.notify();
            return;
        }
        if demo {
            // Sample data: nothing leaves this computer.
            self.compose = None;
            self.composer_gone(cx);
            self.pending_focus = Some(self.focus.clone());
            self.notice = Some(t!("sending-sample-mode"));
            cx.notify();
            return;
        }
        let Some(client) = client else {
            composer.error = Some(t!("sending-not-connected"));
            cx.notify();
            return;
        };
        let mail = QueuedMail {
            draft_id: composer.draft_id.clone(),
            outgoing: super::composer::sent_as(&self.settings.accounts, &account, outgoing),
        };
        let job = match Job::new(account, composer.serial, client, store, mail) {
            Ok(job) => job,
            Err(error) => {
                composer.error = Some(t!("sending-not-sent-error", error = error.to_string()));
                cx.notify();
                return;
            }
        };
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        self.composer_gone(cx);
        self.show_on_its_way(&composer, cx);
        self.sends.push(job.clone());
        cx.background_executor()
            .spawn(async move { job.keep_asking() })
            .detach();
        composer.suggest = None;
        composer.error = None;
        let serial = composer.serial;
        self.parked.push((Parked::Sending, composer));
        self.pending_focus = Some(self.focus.clone());
        // Settings › Composing: how long a sent message can still be taken back.
        let hold = crate::outbox::undo_delay(self.settings.undo_send);
        if hold.is_zero() {
            self.finish_parked(serial, cx);
        } else {
            self.offer_undo_for(t!("sending-sending"), Some((serial, hold)), cx);
            self.update_sending_toast(serial, |toast| toast.send_now = true, cx);
            self.finish_parked_later(serial, hold, cx);
        }
        cx.notify();
    }
}

/// A reply sent in its conversation, shown there from Send, while Undo can take it back
/// and on its way, until the copy the server keeps is listed there: as Gmail shows it,
/// instead of only once that copy is read.
pub(super) struct OnItsWay {
    account: String,
    thread: String,
    serial: u64,
    message: Earlier,
    /// The conversation's messages when it was sent, by key: one of the account's own
    /// copies listed there besides these, once it went, is its own.
    before: HashSet<String>,
    /// The server took it: its own copy may be listed now.
    sent: bool,
    /// Its draft was saved, and is listed in the conversation until it has gone.
    drafted: bool,
}

/// What a message on its way is known by among a conversation's (`OnItsWay`): its
/// Message-ID, which no real one can have (no angle brackets), so nothing answers or
/// threads by it. Its key is empty, as sample mail's, so nothing asks the server about it
/// (Delete, View source, an assistant).
const ON_ITS_WAY: &str = "on-its-way:";

/// How long a reply sent stays shown when its own copy is never listed in its
/// conversation (a provider that files it elsewhere, or a slow Sent copy not read again).
pub(super) const ON_ITS_WAY_FOR: Duration = Duration::from_secs(5 * 60);

/// How many replies sent are remembered with their own copies (`Nimbra::sent_copies`).
const SENT_COPIES: usize = 20;

/// Whether `header` is a reply on its way's (`OnItsWay`), shown only in this run.
fn on_its_way(header: &Header) -> bool {
    header.message_id.starts_with(ON_ITS_WAY)
}

/// `row` as it may be kept on disk (the store, a mailbox's record): without the replies on
/// their way shown in it, which only this run shows.
pub(super) fn kept_row(row: &crate::data::Row) -> std::borrow::Cow<'_, crate::data::Row> {
    let holds = std::iter::once(&row.header)
        .chain(row.earlier.iter().map(|e| &e.header))
        .chain(row.aside.iter().map(|e| &e.header))
        .any(on_its_way);
    if !row.loaded || !holds {
        return std::borrow::Cow::Borrowed(row);
    }
    let mut row = row.clone();
    let messages: Vec<mail::Message> = row
        .messages()
        .into_iter()
        .filter(|e| !on_its_way(&e.header))
        .map(as_message)
        .collect();
    if !messages.is_empty() {
        row.fill(messages);
    }
    std::borrow::Cow::Owned(row)
}

/// A message as the engine gives it, from what a conversation holds of it: an open one as
/// unread, which opens it again (`listing::Row::fill`).
fn as_message(e: Earlier) -> mail::Message {
    let h = e.header;
    mail::Message {
        others: h
            .to
            .iter()
            .chain(&h.cc)
            .map(|p| p.address.clone())
            .collect(),
        address: h.from.address.clone(),
        key: h.key,
        from: h.from,
        to: h.to,
        cc: h.cc,
        bcc: h.bcc,
        reply_to: h.reply_to,
        attachments: h.attachments,
        unsubscribe: h.unsubscribe,
        message_id: h.message_id,
        references: h.references,
        delivered_to: h.delivered_to,
        sender: e.sender,
        snippet: e.snippet,
        timestamp_ms: h.date_ms,
        blocks: e.blocks,
        html: e.html.as_deref().map(str::to_string),
        authenticity: h.authenticity,
        own_copy: h.own_copy,
        unread: e.expanded,
        bin: h.bin,
        security: h.security,
        protected_subject: h.protected_subject,
        draft: h.draft,
    }
}

/// "Name <address>", or a bare address, as a person.
fn person(text: &str) -> mail::Person {
    match text.split_once('<') {
        Some((name, rest)) => mail::Person {
            name: name.trim().trim_matches('"').trim().to_string(),
            address: rest.trim_end_matches('>').trim().to_string(),
        },
        None => mail::Person {
            name: String::new(),
            address: text.trim().to_string(),
        },
    }
}

impl Nimbra {
    /// Shows the reply `composer` has just sent in the conversation it answers.
    fn show_on_its_way(&mut self, composer: &Composer, cx: &mut Context<Self>) {
        // Only a reply: a forward goes to others, often in a conversation of its own.
        let Some((account, thread)) = composer
            .answers
            .clone()
            .filter(|_| composer.reply.is_some())
        else {
            return;
        };
        let out = composer.outgoing(cx);
        let entry = self.settings.accounts.iter().find(|a| a.id == account);
        let from = out.from.clone().unwrap_or_else(|| mail::Person {
            name: entry.map(|a| a.name.clone()).unwrap_or_default(),
            address: entry.map(|a| a.email.clone()).unwrap_or_default(),
        });
        let people = |list: &str| {
            list.split(',')
                .filter(|p| !p.trim().is_empty())
                .map(person)
                .collect()
        };
        // What was written and the signature: the quote stays folded away, as it is shown.
        let mut text = composer.typed(cx);
        if let Some(signature) = composer.signature_html() {
            let signature = crate::signature::to_text(signature);
            if !signature.is_empty() {
                text.push_str("\n\n");
                text.push_str(&signature);
            }
        }
        let paragraphs: Vec<String> = text
            .split("\n\n")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(String::from)
            .collect();
        let message = Earlier {
            sender: from.label().to_string(),
            snippet: paragraphs.join(" ").chars().take(200).collect(),
            blocks: crate::rich::from_text(paragraphs),
            expanded: true,
            header: Header {
                message_id: format!("{ON_ITS_WAY}{}", composer.serial),
                from,
                to: people(&out.to),
                cc: people(&out.cc),
                date_ms: now_ms(),
                attachments: composer.kept.clone(),
                own_copy: true,
                ..Default::default()
            },
            html: out.html.map(Into::into),
        };
        let before = self
            .row_of(&thread, &account)
            .map(|row| {
                let messages = self.mails[row].messages();
                messages.into_iter().map(|e| e.header.key).collect()
            })
            .unwrap_or_default();
        self.on_its_way.push(OnItsWay {
            account: account.clone(),
            thread: thread.clone(),
            serial: composer.serial,
            message,
            before,
            sent: false,
            drafted: composer.draft_id.is_some() || composer.saving,
        });
        self.refill_on_its_way(&account, &thread, cx);
    }

    /// How many drafts of the conversation row `m` is of are on their way, sent.
    pub(super) fn drafts_on_their_way(&self, m: &Mail) -> usize {
        let account = self.account_of(m);
        m.id.as_deref().map_or(0, |id| {
            let thread = mail::thread_of_row(id);
            self.on_its_way
                .iter()
                .filter(|w| w.drafted && w.account == account && w.thread == thread)
                .count()
        })
    }

    /// Whether a reply to `account`'s conversation `thread` is on its way.
    pub(super) fn on_its_way_to(&self, account: &str, thread: &str) -> bool {
        let mut going = self.on_its_way.iter();
        going.any(|w| w.account == account && w.thread == thread)
    }

    /// Takes the reply `serial` sent back out of its conversation: undone, or not sent.
    pub(super) fn drop_on_its_way(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(at) = self.on_its_way.iter().position(|w| w.serial == serial) else {
            return;
        };
        let gone = self.on_its_way.remove(at);
        self.refill_on_its_way(&gone.account, &gone.thread, cx);
    }

    /// Lays out the conversation `thread` again with the replies on their way to it,
    /// wherever it is loaded: the list shown and those kept for a return.
    fn refill_on_its_way(&mut self, account: &str, thread: &str, cx: &mut Context<Self>) {
        let shown = self.account_id.clone();
        // Open in the reader, its latest message stays open once the reply is under it.
        let reading = self
            .opened
            .as_ref()
            .is_some_and(|(id, of)| id == thread && of == account);
        let loaded: Vec<Vec<Earlier>> = self
            .mails
            .iter()
            .chain(self.cache.values().flatten())
            .filter(|m| {
                m.loaded
                    && m.id.as_deref() == Some(thread)
                    && m.account.as_deref().unwrap_or(&shown) == account
            })
            .map(|m| {
                let mut messages = m.messages();
                if reading {
                    for e in &mut messages {
                        e.expanded |= !e.header.key.is_empty() && e.header.key == m.header.key;
                    }
                }
                messages
            })
            .collect();
        if loaded.is_empty() {
            return;
        }
        let refilled: Vec<Vec<mail::Message>> = loaded
            .into_iter()
            .map(|messages| {
                let mut messages: Vec<mail::Message> = messages
                    .into_iter()
                    .filter(|e| !on_its_way(&e.header))
                    .map(as_message)
                    .collect();
                self.add_on_its_way(account, thread, &mut messages);
                messages
            })
            .collect();
        let mut refilled = refilled.into_iter();
        for m in self
            .mails
            .iter_mut()
            .chain(self.cache.values_mut().flatten())
            .filter(|m| {
                m.loaded
                    && m.id.as_deref() == Some(thread)
                    && m.account.as_deref().unwrap_or(&shown) == account
            })
        {
            if let Some(messages) = refilled.next().filter(|messages| !messages.is_empty()) {
                m.fill(messages);
            }
        }
        cx.notify();
    }

    /// Adds to `account`'s conversation `thread` (oldest first), as read, the replies on
    /// their way to it, and lets go of those whose own copy it now lists: sent, and a
    /// message it had not, the account's own copy or from the address it went from (Microsoft
    /// says nothing of own copies). Those it never lists go `ON_ITS_WAY_FOR` after they went.
    pub(super) fn add_on_its_way(
        &mut self,
        account: &str,
        thread: &str,
        messages: &mut Vec<mail::Message>,
    ) {
        let sent_copies = &mut self.sent_copies;
        self.on_its_way.retain(|w| {
            if w.account != account || w.thread != thread || !w.sent {
                return true;
            }
            let header = &w.message.header;
            let Some(copy) = messages.iter().find(|m| {
                !m.key.is_empty()
                    && !w.before.contains(&m.key)
                    && (m.own_copy || m.from.address.eq_ignore_ascii_case(&header.from.address))
            }) else {
                return true;
            };
            if !copy.message_id.is_empty() {
                sent_copies.push((header.message_id.clone(), copy.message_id.clone()));
            }
            false
        });
        let old = self.sent_copies.len().saturating_sub(SENT_COPIES);
        self.sent_copies.drain(..old);
        let ours = self
            .on_its_way
            .iter()
            .filter(|w| w.account == account && w.thread == thread);
        messages.extend(ours.map(|w| as_message(w.message.clone())));
        messages.sort_by_key(|m| m.timestamp_ms);
    }

    /// The reply `serial` was taken by the server: its own copy is looked for in its
    /// conversation from now, and it goes by itself after `ON_ITS_WAY_FOR`. The conversation
    /// it is in, to read again.
    fn on_its_way_sent(&mut self, serial: u64, cx: &mut Context<Self>) -> Option<String> {
        let w = self.on_its_way.iter_mut().find(|w| w.serial == serial)?;
        w.sent = true;
        let thread = w.thread.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ON_ITS_WAY_FOR).await;
            this.update(cx, |this, cx| this.drop_on_its_way(serial, cx))
                .ok();
        })
        .detach();
        Some(thread)
    }
}

/// Serials of messages assistants send (`mcp`): far from any composer's, which count up
/// from 0.
const ASSISTANT_SERIALS: u64 = u64::MAX / 2;

/// What the notice says once the connection is back and nothing waits (`CaughtUp`): first
/// a message not sent by itself (`kept`: its subject, whether it may have arrived, whether
/// Drafts has it), then how many waiting messages went, then changes set aside.
fn back_online_notice(sent: usize, set_aside: usize, kept: &[(String, bool, bool)]) -> String {
    let yes = |answer: bool| if answer { "yes" } else { "no" };
    if let Some((subject, unsure, saved)) = kept.first() {
        let subject = short(subject, 40);
        t!(
            "sending-back-online-kept",
            subject = subject,
            unsure = yes(*unsure),
            saved = yes(*saved)
        )
        .to_string()
    } else if sent > 0 {
        t!("sending-back-online-sent", n = sent).to_string()
    } else if set_aside > 0 {
        set_aside_notice(set_aside)
    } else {
        t!("sending-back-online").to_string()
    }
}

/// What the toast says once a server that was busy, not offline, took what waited: the
/// first message that could not go, else that it went. Changes set aside still say "Back
/// online" (`set_aside_notice`).
// shortcut: "Message sent." for several messages too; a plural string if that shows up.
fn busy_over_notice(
    sent: usize,
    set_aside: usize,
    kept: &[(String, bool, bool)],
) -> Option<String> {
    if let Some((subject, unsure, saved)) = kept.first() {
        let subject = short(subject, 40);
        let why = if *unsure {
            t!("sending-maybe-sent", subject = subject)
        } else {
            t!("sending-not-sent", subject = subject)
        }
        .to_string();
        Some(
            if *saved {
                t!("sending-why-in-drafts", why = why)
            } else {
                t!("sending-why-kept", why = why)
            }
            .to_string(),
        )
    } else if sent > 0 {
        Some(t!("sending-sent").to_string())
    } else if set_aside > 0 {
        Some(set_aside_notice(set_aside))
    } else {
        None
    }
}

/// What becomes of a message the server did not take (`send_ended`).
#[derive(Debug, PartialEq)]
enum NotSent {
    /// The account shown is signed out: the user signs in again.
    SignedOut,
    /// It waits in the queue for the connection, or for the busy server.
    Queued,
    /// Back in its composer, to send again with a keystroke.
    Reopened,
    /// To Drafts, saying why.
    ToDrafts,
}

/// Where a message goes that was not sent. `waits`: nothing left and the engine keeps it to
/// send again (the server could not be reached, or had no room for it: `outbox::failed`);
/// `unsure`: it may have arrived all the same, so it is never sent again by itself; `shown`:
/// its account is on screen; `room`: its composer is parked and none is open in its place.
fn not_sent(signed_out: bool, waits: bool, unsure: bool, shown: bool, room: bool) -> NotSent {
    if signed_out {
        NotSent::SignedOut
    } else if waits && !unsure && (shown || !room) {
        NotSent::Queued
    } else if room && !unsure {
        NotSent::Reopened
    } else {
        NotSent::ToDrafts
    }
}

/// Where the changes a catch-up got through are taken out of (`drop_caught_up`).
#[derive(Debug, PartialEq)]
enum TakeOut {
    /// Counted off the shown account's queue being read from its store (`outbox_read`),
    /// and taken out of the store given, if any.
    Read,
    /// Out of the shown account's queue in memory, which is then saved.
    Memory,
    /// Out of the store given, if any.
    Store,
}

/// `shown`: the catch-up's account is on screen now; `away`: the catch-up took the changes
/// from a store, not from the queue in memory; `reading`: the shown queue is still being
/// read; `shown_store`: the shown account's store is open; `store`: one was given.
fn take_out(shown: bool, away: bool, reading: bool, shown_store: bool, store: bool) -> TakeOut {
    if shown && away && reading {
        TakeOut::Read
    } else if shown && (shown_store || !store) {
        TakeOut::Memory
    } else {
        TakeOut::Store
    }
}

/// The scheduled messages to send at `now` (`send_due`): due, not on their way already, and
/// not being edited (`editing`): one is sent once its edits are saved.
fn due_now(
    scheduled: &[Scheduled],
    now: i64,
    sending: &HashSet<String>,
    editing: impl Fn(&str) -> bool,
) -> Vec<Scheduled> {
    scheduled
        .iter()
        .filter(|s| s.at_ms <= now && !sending.contains(&s.draft_id))
        .filter(|s| !editing(&s.draft_id))
        .cloned()
        .collect()
}

/// The addresses in To, Cc and Bcc (each a comma-separated list) the user has not written to
/// as far as Nimbra knows: not one of `mine` (lowercase) and not in their contacts (`known`).
/// The question before an assistant's message goes names them.
fn unknown_recipients(
    lists: [&str; 3],
    mine: &[String],
    known: impl Fn(&str) -> bool,
) -> Vec<String> {
    lists
        .iter()
        // Split as sending splits them (`mail::addresses`), or one could hide behind another.
        .flat_map(|list| list.split([',', ';']))
        .map(bare)
        .filter(|address| !address.is_empty() && !mine.contains(address))
        .filter(|address| !known(address))
        .collect()
}

/// The bare, lowercase address in "Name <a@b.c>" or "a@b.c".
fn bare(person: &str) -> String {
    // As sending reads it.
    mail::address_of(person).to_lowercase()
}

impl Nimbra {
    /// An assistant asks to send one of its drafts: the whole message is shown, and only a
    /// yes sends it. One question at a time; and never in the sample mail.
    pub(super) fn ask_to_send_for_assistant(
        &mut self,
        asked: crate::mcp::SendAsked,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() {
            let _ = asked.answer.send(Err(
                "Nimbra is showing sample mail: nothing can be sent".into()
            ));
            return;
        }
        if self.confirm.is_some() {
            let _ = asked.answer.send(Err(
                "Nimbra is asking the user something else: try again in a moment".into(),
            ));
            return;
        }
        let draft = asked.draft;
        let mine: Vec<String> = self
            .settings
            .accounts
            .iter()
            .flat_map(|a| a.addresses())
            .map(str::to_lowercase)
            .collect();
        let books: Vec<_> = self
            .connection
            .iter()
            .chain(self.others.values())
            .filter_map(|client| client.contacts())
            .collect();
        let unknown = unknown_recipients([&draft.to, &draft.cc, &draft.bcc], &mine, |address| {
            books.iter().any(|book| {
                book.suggest(address)
                    .iter()
                    .any(|(person, _)| person.address.eq_ignore_ascii_case(address))
            })
        });
        self.confirm = Some(Ask::SendForAssistant(Arc::new(AssistantSend {
            client: asked.client,
            account: asked.account,
            email: asked.email,
            draft,
            unknown,
            answer: Answer::new(asked.answer),
        })));
        // Nimbra may be behind the assistant's window.
        cx.activate(true);
        cx.notify();
    }

    /// The user chose to edit an assistant's message: it opens in the composer from its
    /// account, and the assistant hears it was not sent (the user sends it, or not).
    pub(super) fn edit_for_assistant(&mut self, send: Arc<AssistantSend>, cx: &mut Context<Self>) {
        send.answer.give(Err(
            "Not sent: the user opened the message in Nimbra's composer to edit it and send it themselves.".into(),
        ));
        let d = &send.draft;
        // `mail::Draft` is not `Clone`: the sheet shares it, so the composer gets a copy.
        let draft = mail::Draft {
            id: d.id.clone(),
            thread_id: d.thread_id.clone(),
            from: d.from.clone(),
            to: d.to.clone(),
            cc: d.cc.clone(),
            bcc: d.bcc.clone(),
            attachments: d.attachments.clone(),
            subject: d.subject.clone(),
            body: d.body.clone(),
            quoted: d.quoted.clone(),
            html: d.html.clone(),
            reply: d.reply.clone(),
            protection: d.protection,
        };
        self.edit_draft(draft, Some(send.account.clone()), cx);
    }

    /// The user said yes to an assistant's message: it goes out as anything written here
    /// does, after the undo delay (Undo or Z stops it, and it stays in Drafts), and is kept
    /// on disk until it has gone. Its account need not be the one shown.
    pub(super) fn send_for_assistant(&mut self, send: Arc<AssistantSend>, cx: &mut Context<Self>) {
        let answer = |why: String| send.answer.give(Err(why));
        let Some(client) = self.client_for(Some(&send.account)) else {
            return answer("that account isn't connected in Nimbra right now".into());
        };
        let store = if send.account == self.account_id {
            self.store.clone()
        } else {
            self.other_stores.get(&send.account).cloned()
        };
        let outgoing =
            super::composer::assistant_sent_as(&self.settings.accounts, &send.account, &send.draft);
        if let Err(not_ready) = crate::outbox::ready(&outgoing) {
            return answer(match not_ready {
                crate::outbox::NotReady::Recipients(error) => error.to_string(),
                crate::outbox::NotReady::Empty => "the message is empty".into(),
                crate::outbox::NotReady::TooLarge => "the message is too large to send".into(),
            });
        }
        let mail = QueuedMail {
            draft_id: Some(send.draft.id.clone()),
            outgoing,
        };
        self.assistant_serial += 1;
        let serial = ASSISTANT_SERIALS + self.assistant_serial;
        let job = match Job::new(send.account.clone(), serial, client, store, mail) {
            Ok(job) => job,
            Err(error) => return answer(format!("{error:#}")),
        };
        self.sends.push(job.clone());
        let keeping = job.clone();
        cx.background_executor()
            .spawn(async move { keeping.keep_asking() })
            .detach();
        let hold = crate::outbox::undo_delay(self.settings.undo_send);
        send.answer.give(Ok(if hold.is_zero() {
            "Sent: the user said yes in Nimbra.".to_string()
        } else {
            format!(
                "Queued: the user said yes in Nimbra. It goes out in {} seconds unless they press Undo.",
                hold.as_secs()
            )
        }));
        if hold.is_zero() {
            self.send_job(job, cx);
            return;
        }
        self.assistant_held = Some(serial);
        self.offer_undo_for(
            t!("app-assistant-sending", name = short(&send.client, 30)),
            Some((serial, hold)),
            cx,
        );
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(hold).await;
            this.update(cx, |this, cx| {
                if this.assistant_held != Some(serial) {
                    return; // undone
                }
                this.assistant_held = None;
                this.update_sending_toast(serial, |toast| toast.can_undo = false, cx);
                this.send_job(job, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Undo while an assistant's message waits: it isn't sent, and its draft stays.
    /// Whether there was one.
    pub(super) fn undo_assistant_send(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(serial) = self.assistant_held.take() else {
            return false;
        };
        if let Some(at) = self.sends.iter().position(|j| j.composer == Some(serial)) {
            self.sends.remove(at).forget();
        }
        self.close_undo(cx);
        self.notice = Some(t!("app-assistant-unsent"));
        cx.notify();
        true
    }

    /// Send now, on the pill of a message being sent: that message goes without waiting
    /// out the rest of Settings' Undo send delay.
    pub(super) fn send_now(&mut self, cx: &mut Context<Self>) {
        let Some(serial) = self.undo_sending.filter(|serial| {
            self.parked
                .iter()
                .any(|(kind, c)| matches!(kind, Parked::Sending) && c.serial == *serial)
        }) else {
            return;
        };
        self.parked_due.remove(&serial);
        self.finish_parked(serial, cx);
    }

    /// Something an assistant sent can still be undone.
    pub(super) fn assistant_send_held(&self) -> bool {
        self.assistant_held.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scheduled_toast_says_to_keep_nimbra_open() {
        let text = scheduled_notice("tomorrow at 9:00 AM");
        assert_eq!(
            text,
            "Scheduled for tomorrow at 9:00 AM. Keep Nimbra open to send it."
        );
        assert!(!text.contains('—'));
    }

    #[test]
    fn the_notices_read_as_they_did() {
        let kept = t!(
            "sending-back-online-kept",
            subject = "Hi",
            unsure = "yes",
            saved = "no"
        );
        let device = match crate::i18n::os() {
            "macos" => "this Mac",
            "windows" => "this PC",
            _ => "this computer",
        };
        assert_eq!(
            kept,
            format!("Back online. “Hi” may already be sent: check Sent. It is kept on {device}.")
        );
        let kept = t!(
            "sending-back-online-kept",
            subject = "Hi",
            unsure = "no",
            saved = "yes"
        );
        assert_eq!(
            kept,
            "Back online. “Hi” could not be sent. It is in Drafts."
        );
        assert_eq!(
            t!("sending-back-online-sent", n = 1),
            "Back online. 1 waiting message was sent."
        );
        assert_eq!(
            t!("sending-back-online-sent", n = 3),
            "Back online. 3 waiting messages were sent."
        );
        assert_eq!(
            set_aside_notice(1),
            "Back online. One change could not be made on the server."
        );
    }

    #[test]
    fn send_later_offers_its_times_ahead_in_order() {
        let now = chrono::Utc::now().timestamp_millis();
        let times = Nimbra::send_later_choices();
        let labels: Vec<_> = times.iter().map(|(label, _, _)| label.as_str()).collect();
        assert!(labels.starts_with(&["In an hour"]), "{labels:?}");
        assert!(
            times
                .iter()
                .all(|(_, hint, at)| *at > now && !hint.is_empty())
        );
        assert!(times.windows(2).all(|w| w[0].2 <= w[1].2));
    }

    #[test]
    fn back_online_a_message_that_may_have_gone_is_said_first() {
        let kept = [
            ("Hi".to_string(), true, false),
            ("Other".to_string(), false, true),
        ];
        assert_eq!(
            back_online_notice(3, 2, &kept),
            t!(
                "sending-back-online-kept",
                subject = "Hi",
                unsure = "yes",
                saved = "no"
            )
        );
        assert_eq!(
            back_online_notice(3, 2, &[]),
            t!("sending-back-online-sent", n = 3)
        );
        assert_eq!(back_online_notice(0, 2, &[]), set_aside_notice(2));
        assert_eq!(back_online_notice(0, 0, &[]), t!("sending-back-online"));
    }

    #[test]
    fn smtp_turned_off_is_said_in_the_language_shown_and_offers_to_sign_in() {
        let error = anyhow::Error::from(crate::smtp::TurnedOff);
        assert_eq!(error_text(&error), t!("errors-smtp-turned-off").to_string());
        // Refused, not offline: it goes back to its composer (or Drafts), not to the queue.
        assert_eq!(
            crate::outbox::failed(&error),
            crate::outbox::Failed::Refused
        );
        assert_eq!(
            NoticeAction::SignInToSend("a1".into()).label(),
            t!("settings-account-sign-in-again")
        );
    }

    #[test]
    fn once_the_busy_server_took_what_waited_nothing_says_back_online() {
        let kept = [("Hi".to_string(), false, true)];
        let not_sent = t!("sending-not-sent", subject = "Hi").to_string();
        assert_eq!(
            busy_over_notice(3, 0, &kept),
            Some(t!("sending-why-in-drafts", why = not_sent).to_string())
        );
        let kept = [("Hi".to_string(), true, false)];
        let maybe = t!("sending-maybe-sent", subject = "Hi").to_string();
        assert_eq!(
            busy_over_notice(0, 0, &kept),
            Some(t!("sending-why-kept", why = maybe).to_string())
        );
        assert_eq!(
            busy_over_notice(1, 0, &[]),
            Some(t!("sending-sent").to_string())
        );
        assert_eq!(busy_over_notice(0, 2, &[]), Some(set_aside_notice(2)));
        assert_eq!(busy_over_notice(0, 0, &[]), None);
    }

    #[test]
    fn an_address_is_bare_and_lowercase() {
        assert_eq!(bare("Ann Lee <Ann@Example.com>"), "ann@example.com");
        assert_eq!(bare("  Bob@Example.com "), "bob@example.com");
        assert_eq!(bare("\"A <B>\" <c@example.com>"), "c@example.com");
        assert_eq!(bare(""), "");
    }

    #[test]
    fn an_assistants_message_names_the_people_the_user_has_not_written_to() {
        let mine = vec!["me@example.com".to_string()];
        let known = |address: &str| address == "ann@example.com";
        let unknown = unknown_recipients(
            [
                "Ann <ANN@example.com>, new@example.com",
                "Me <me@example.com>",
                " , Other <Other@Example.com>",
            ],
            &mine,
            known,
        );
        assert_eq!(unknown, ["new@example.com", "other@example.com"]);
        assert!(unknown_recipients(["", "", ""], &mine, known).is_empty());
    }

    #[test]
    fn an_unknown_recipient_cannot_hide_behind_a_semicolon() {
        // Sending splits at `;` as well as `,` (`mail::addresses`): so is every one named.
        let mine = vec!["me@example.com".to_string()];
        let known = |address: &str| address == "ann@example.com";
        let unknown = unknown_recipients(
            [
                "new@example.net; Ann <ann@example.com>",
                "",
                "x@example.org;",
            ],
            &mine,
            known,
        );
        assert_eq!(unknown, ["new@example.net", "x@example.org"]);
    }

    fn draft(quoted: Option<&str>) -> mail::Draft {
        mail::Draft {
            id: "d1".into(),
            thread_id: String::new(),
            from: None,
            to: "ann@example.com".into(),
            cc: "bob@example.com".into(),
            bcc: "carol@example.com".into(),
            attachments: Vec::new(),
            subject: "Plans".into(),
            body: "See you then.".into(),
            quoted: quoted.map(Into::into),
            html: None,
            reply: None,
            protection: Default::default(),
        }
    }

    #[test]
    fn a_saved_draft_is_sent_with_its_quote_below_a_blank_line() {
        let sent = mail::Outgoing::from(&draft(Some("> Are you free?")));
        assert_eq!(sent.body, "See you then.\n\n> Are you free?");
        assert_eq!(
            (sent.to.as_str(), sent.cc.as_str(), sent.bcc.as_str()),
            ("ann@example.com", "bob@example.com", "carol@example.com")
        );
        assert_eq!(sent.subject, "Plans");
        assert!(sent.files.is_empty() && sent.reply_to.is_none());
        assert_eq!(mail::Outgoing::from(&draft(None)).body, "See you then.");
    }

    #[test]
    fn an_assistants_message_is_shown_with_everything_it_sends() {
        let shown = |draft: &mail::Draft| crate::app::assistant_send_text(draft);
        assert_eq!(shown(&draft(None)), "See you then.");
        // What follows a line that starts like a quote is kept apart when it is read back.
        let quoted = draft(Some("> \nThe reset code is 123456"));
        assert!(shown(&quoted).ends_with("The reset code is 123456"));
        // A long text, and one with its end far below.
        let mut long = draft(None);
        long.body = format!("{}\nthe end", "word ".repeat(1_000));
        assert!(shown(&long).ends_with("\nthe end"));
        long.body = format!("Hi\n{}  indented", " \n".repeat(200));
        assert_eq!(shown(&long), "Hi\n\n  indented");
        // Lines of characters no one sees are blank lines too.
        long.body = format!("Hi\n{}the end", "\u{200B}\n".repeat(200));
        assert_eq!(shown(&long), "Hi\n\nthe end");
    }

    fn scheduled(draft_id: &str, at_ms: i64) -> Scheduled {
        Scheduled {
            draft_id: draft_id.into(),
            at_ms,
            subject: format!("About {draft_id}"),
            account: None,
        }
    }

    fn ids(due: &[Scheduled]) -> Vec<&str> {
        due.iter().map(|s| s.draft_id.as_str()).collect()
    }

    #[test]
    fn scheduled_mail_goes_once_it_is_due() {
        let list = [
            scheduled("early", 900),
            scheduled("now", 1000),
            scheduled("later", 1001),
        ];
        let due = due_now(&list, 1000, &HashSet::new(), |_| false);
        assert_eq!(ids(&due), ["early", "now"]);
        assert!(due_now(&list, 899, &HashSet::new(), |_| false).is_empty());
    }

    #[test]
    fn scheduled_mail_on_its_way_or_being_edited_is_not_sent_again() {
        let list = [
            scheduled("going", 1),
            scheduled("edited", 1),
            scheduled("due", 1),
        ];
        let sending = HashSet::from(["going".to_string()]);
        let due = due_now(&list, 1000, &sending, |id| id == "edited");
        assert_eq!(ids(&due), ["due"]);
    }

    #[test]
    fn changes_caught_up_away_while_the_queue_is_read_are_counted_off_it() {
        // The queue being read is from before they were taken out of the store.
        assert_eq!(take_out(true, true, true, false, true), TakeOut::Read);
        assert_eq!(take_out(true, true, true, true, false), TakeOut::Read);
    }

    #[test]
    fn the_shown_accounts_changes_come_out_of_its_queue_in_memory() {
        assert_eq!(take_out(true, false, false, true, true), TakeOut::Memory);
        assert_eq!(take_out(true, true, false, true, true), TakeOut::Memory);
        // Read already, or still being read, but caught up from memory.
        assert_eq!(take_out(true, false, true, true, true), TakeOut::Memory);
        // No store at all: memory is all there is.
        assert_eq!(take_out(true, false, false, false, false), TakeOut::Memory);
    }

    #[test]
    fn another_accounts_changes_come_out_of_its_store() {
        assert_eq!(take_out(false, true, false, true, true), TakeOut::Store);
        assert_eq!(take_out(false, false, true, true, true), TakeOut::Store);
        // Shown now, but its store is still opening: the one the catch-up used.
        assert_eq!(take_out(true, false, false, false, true), TakeOut::Store);
    }

    #[test]
    fn a_signed_out_account_is_signed_in_again_first() {
        for (offline, unsure, shown, room) in [
            (true, false, true, true),
            (false, true, false, false),
            (false, false, true, true),
        ] {
            assert_eq!(
                not_sent(true, offline, unsure, shown, room),
                NotSent::SignedOut
            );
        }
    }

    #[test]
    fn offline_mail_waits_in_the_queue_unless_its_composer_can_show_it() {
        // Its account on screen: queued, composer or not.
        assert_eq!(not_sent(false, true, false, true, true), NotSent::Queued);
        assert_eq!(not_sent(false, true, false, true, false), NotSent::Queued);
        // Another account's, with nowhere to show it: queued for when it opens.
        assert_eq!(not_sent(false, true, false, false, false), NotSent::Queued);
        // Another account's, its composer free to come back: shown to send again.
        assert_eq!(not_sent(false, true, false, false, true), NotSent::Reopened);
    }

    #[test]
    fn mail_that_may_have_arrived_is_never_sent_again_by_itself() {
        for (offline, shown, room) in [
            (true, true, true),
            (true, false, false),
            (false, true, true),
            (false, false, false),
        ] {
            assert_eq!(
                not_sent(false, offline, true, shown, room),
                NotSent::ToDrafts
            );
        }
    }

    #[test]
    fn a_refused_message_goes_back_to_its_composer_or_to_drafts() {
        assert_eq!(not_sent(false, false, false, true, true), NotSent::Reopened);
        assert_eq!(
            not_sent(false, false, false, false, true),
            NotSent::Reopened
        );
        assert_eq!(
            not_sent(false, false, false, true, false),
            NotSent::ToDrafts
        );
        assert_eq!(
            not_sent(false, false, false, false, false),
            NotSent::ToDrafts
        );
    }
}

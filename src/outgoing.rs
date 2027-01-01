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

/// How long a scheduled message the server refused waits before it is tried again.
const REFUSED_AGAIN: Duration = Duration::from_secs(5 * 60);

/// A message called back that was saved in Drafts, or could not be: the draft it had before,
/// and the one it is now.
pub(super) type ToDrafts = (Arc<Job>, Option<String>, anyhow::Result<String>);

/// Whether a message called back is saved again later: the server was not there, or its
/// answer never came.
pub(super) fn draft_waits(error: &anyhow::Error) -> bool {
    mail::retry_later(error) || outbox::failed(error) != outbox::Failed::Refused
}

/// Puts the messages of `queue` called back in Drafts, once the server answers. Blocking.
fn save_called_back(queue: Vec<Arc<Job>>, answers: bool) -> Vec<ToDrafts> {
    let called_back = |job: &Arc<Job>| answers && job.stage() == Stage::Writing;
    queue
        .into_iter()
        .filter(called_back)
        .map(|job| {
            let (before, saved) = (job.mail().0, job.save_draft());
            (job, before, saved)
        })
        .collect()
}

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

/// Leaves in Bcc only who is in `bcc`, the message as its job has it now: S/MIME sends each
/// Bcc recipient a message of their own first, and those who have theirs are not to be sent
/// another when the rest failed and Send is pressed again.
fn still_to_send(chips: &mut Vec<String>, bcc: &str) {
    let left = mail::addresses(bcc).unwrap_or_default();
    chips.retain(|chip| {
        let address = mail::address_of(chip);
        left.iter().any(|a| a.eq_ignore_ascii_case(&address))
    });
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
    /// `account` could not be reached: why, for what the pill says of what waits.
    pub(super) fn heard_why(&mut self, account: &str, error: &anyhow::Error) {
        if let Some(why) = Unreached::of(error) {
            self.unreached.insert(account.to_string(), why);
        }
    }

    pub(super) fn say_catch_up(
        &mut self,
        account: &str,
        result: &anyhow::Result<CaughtUp>,
        stuck: &Stuck,
    ) {
        match (result, stuck.why()) {
            (Err(error), _) => self.heard_why(account, error),
            // It answers, but not to what waits: why is as it was.
            (Ok(_), Some(_)) => self.no_network = false,
            (Ok(_), None) => {
                self.no_network = false;
                self.unreached.remove(account);
            }
        }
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
        self.waiting_mail_of(&self.account_id)
    }

    fn waiting_mail_of<'a>(&'a self, account: &'a str) -> impl Iterator<Item = &'a Arc<Job>> {
        self.queue.iter().filter(move |job| job.account == account)
    }

    /// Takes the waiting messages that `account`'s catch-up got through, or could not send
    /// (`result`), out of the queue, and out of their conversations: one that went gives way
    /// to its own copy there.
    fn drop_through(
        &mut self,
        account: &str,
        result: &anyhow::Result<CaughtUp>,
        cx: &mut Context<Self>,
    ) {
        let left =
            |job: &Arc<Job>| matches!(job.stage(), Stage::Held | Stage::Out | Stage::Writing);
        let through: Vec<_> = self
            .queue
            .iter()
            .filter(|job| !left(job))
            .cloned()
            .collect();
        self.queue.retain(left);
        self.sends
            .retain(|job| !through.iter().any(|t| Arc::ptr_eq(t, job)));
        // Which of them went is known by what did not. When that does not add up, none is
        // taken for sent: each shows again once its own copy is read, and never twice.
        let done = result.as_ref().ok();
        let went = |job: &Job| {
            job.account == account
                && done.is_some_and(|done| {
                    let kept = done.kept.iter();
                    !kept.map(|(of, ..)| of).any(|of| *of == job.subject())
                })
        };
        let sent = through.iter().filter(|job| went(job)).count();
        let known = done.is_some_and(|done| done.sent == sent);
        for job in through {
            let Some(serial) = job.composer else {
                continue;
            };
            if known && went(&job) {
                self.late_save_went(serial, cx);
                self.on_its_way_taken(serial, cx);
                let mut shown = self.on_its_way.iter();
                if let Some(w) = shown.find(|w| w.serial == serial) {
                    let thread = w.thread.clone();
                    self.reload_sent_in(&job.account, &thread, cx);
                }
            } else {
                self.drop_on_its_way(serial, cx);
            }
        }
    }

    /// The conversations of `account` whose changes the server never took (`CaughtUp::
    /// not_made`) are looked at again: they were moved in its lists here all the same.
    fn recheck_not_made(
        &mut self,
        account: &str,
        client: &Arc<mail::Client>,
        result: &anyhow::Result<CaughtUp>,
        cx: &mut Context<Self>,
    ) {
        for id in result.iter().flat_map(|done| &done.not_made) {
            self.recheck_kept(account, client.clone(), id.clone(), cx);
        }
    }

    /// How many messages of the account shown are still to go out: those that wait, and those
    /// on their way, which can no longer be undone.
    pub(super) fn mail_to_go(&self) -> usize {
        let not_to_go = |job: &Arc<Job>| {
            if job.stage() == Stage::Writing {
                return true; // called back
            }
            job.composer.is_some_and(|serial| {
                self.assistant_held
                    .as_ref()
                    .is_some_and(|h| h.serial == serial)
                    || self
                        .parked
                        .iter()
                        .any(|(kind, c)| *kind == Parked::Sending && c.serial == serial && !c.going)
            })
        };
        let sends = self.sends.iter();
        sends
            .filter(|job| job.account == self.account_id && !not_to_go(job))
            .count()
    }

    /// How many messages of the account shown were called back and still go to Drafts.
    pub(super) fn drafts_to_go(&self) -> usize {
        let sends = self.sends.iter();
        sends
            .filter(|job| job.account == self.account_id && job.stage() == Stage::Writing)
            .count()
    }

    /// Whether the draft `id` of `account` is a message called back that is still to be saved.
    pub(super) fn goes_to_drafts(&self, account: &str, id: &str) -> bool {
        self.sends.iter().any(|job| {
            job.account == account
                && job.stage() == Stage::Writing
                && job.mail().0.as_deref() == Some(id)
        })
    }

    /// Whether `job`, of the account shown, waits with nothing of it out: for the connection,
    /// or for a save of its draft before it goes.
    fn can_call_back(&self, job: &Arc<Job>) -> bool {
        let saving = |(kind, c): &(Parked, Composer)| {
            *kind == Parked::Sending && c.going && Some(c.serial) == job.composer
        };
        job.account == self.account_id
            && job.stage() == Stage::Held
            && (self.queue.iter().any(|q| Arc::ptr_eq(q, job)) || self.parked.iter().any(saving))
    }

    pub(super) fn can_cancel_mail(&self) -> bool {
        self.sends.iter().any(|job| self.can_call_back(job))
    }

    /// Cancel on the messages waiting to be sent: they go to Drafts instead, once there is a
    /// connection. One that goes out at this moment is sent (`Job::call_back`).
    pub(super) fn cancel_mail(&mut self, cx: &mut Context<Self>) {
        let sends = self.sends.iter();
        let called_back: Vec<Arc<Job>> = sends
            .filter(|job| self.can_call_back(job) && job.call_back())
            .cloned()
            .collect();
        if called_back.is_empty() {
            return;
        }
        for serial in called_back.iter().filter_map(|job| job.composer) {
            if self.undo_sending == Some(serial) {
                self.close_undo(cx);
            }
            self.drop_on_its_way(serial, cx);
        }
        self.notice = Some(t!("sending-called-back", n = called_back.len()));
        self.write_down(called_back, cx);
    }

    /// Messages called back are on disk as that, so a later run does not send them.
    fn write_down(&self, called_back: Vec<Arc<Job>>, cx: &mut Context<Self>) {
        let working = self.writes.begin();
        cx.background_executor()
            .spawn(async move {
                let _working = working;
                for job in called_back {
                    job.keep();
                }
            })
            .detach();
    }

    /// What became of the messages called back, once the server was there to save them.
    pub(super) fn drafts_went(&mut self, drafts: Vec<ToDrafts>, cx: &mut Context<Self>) {
        for went in drafts {
            // One closed to keep, or opened again since, is done there (`local_drafts.rs`).
            let Some((job, before, saved)) = self.local_went(went, cx) else {
                continue;
            };
            match saved {
                Ok(now) => {
                    // What was fetched ahead, or is on its way, is from before.
                    self.drafts_saved_over();
                    self.draft_resaved(&job.account, before.as_deref(), &now, cx);
                    self.drafts_changed(&job.account, cx);
                }
                Err(error) if draft_waits(&error) => continue,
                // It is on disk for the next launch, or here alone.
                Err(_) => {
                    let subject = short(&job.subject(), 40);
                    let why = t!("sending-not-sent", subject = &subject).to_string();
                    let said = if job.kept() {
                        t!("sending-why-kept", why = why)
                    } else {
                        self.stranded.push(job.clone());
                        t!("sending-why-lost", why = why)
                    };
                    self.tell_failure(said);
                }
            }
            self.queue.retain(|j| !Arc::ptr_eq(j, &job));
            self.sends.retain(|j| !Arc::ptr_eq(j, &job));
        }
    }

    /// The time to undo the message parked at `at` is over (or Send now was pressed), while
    /// a save of its draft still runs: it is on its way, and with no network it waits.
    pub(super) fn going_out_soon(&mut self, at: usize, cx: &mut Context<Self>) {
        let composer = &mut self.parked[at].1;
        composer.going = true;
        let serial = composer.serial;
        if !self.no_network {
            self.update_sending_toast(serial, |toast| toast.can_undo = false, cx);
            return;
        }
        if std::mem::replace(&mut composer.said_waiting, true) {
            return;
        }
        if self.undo_sending == Some(serial) {
            self.close_undo(cx);
        }
        let Some(job) = self.sends.iter().find(|j| j.composer == Some(serial)) else {
            return;
        };
        let (kept, shown) = (job.kept(), job.account == self.account_id);
        self.wait_on_its_way(serial, cx);
        if kept {
            self.notice = Some(t!("sending-offline-queued"));
        } else {
            self.tell_failure(t!("sending-offline-not-kept"));
        }
        if shown {
            self.unreached
                .insert(self.account_id.clone(), Unreached::Offline);
            self.went_offline(cx);
        }
        cx.notify();
    }

    /// Whether the draft `id` of `account` is being sent, or was sent and waits to go.
    pub(super) fn sends_draft(&self, account: &str, id: &str) -> bool {
        let sent = |job: &Arc<Job>| job.account == account && job.mail().0.as_deref() == Some(id);
        let due = (account.to_string(), id.to_string());
        self.sends.iter().any(sent) || self.sending_scheduled.contains(&due)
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

    /// Makes the changes, and sends the messages, that wait for an account that is not shown.
    pub(super) async fn catch_up_away(
        this: &gpui::WeakEntity<Self>,
        cx: &mut gpui::AsyncApp,
        account: &str,
        client: &Arc<mail::Client>,
    ) {
        let claimed = this.update(cx, |this, _| {
            let queue: Vec<_> = this.waiting_mail_of(account).cloned().collect();
            if !this.away_waiting.contains(account) && queue.is_empty() {
                return None;
            }
            let store = this.other_stores.get(account).cloned()?;
            // One at a time per account, with the shown account's loop too.
            this.catching_up.insert(account.to_string()).then(|| {
                this.drafts_asked(&queue);
                let stuck = this.stuck.remove(account).unwrap_or_default();
                (store, queue, stuck)
            })
        });
        let Ok(Some((store, queue, mut stuck))) = claimed else {
            return;
        };
        let (asked, kept_in) = (client.clone(), store.clone());
        let saving = queue.clone();
        let (result, stuck, drafts) = cx
            .background_executor()
            .spawn(async move {
                let changes = kept_in.load::<Outbox>("outbox").unwrap_or_default().changes;
                let result = catch_up(&*asked, &changes, &queue, &mut stuck);
                let drafts = save_called_back(queue, result.is_ok());
                (result, stuck, drafts)
            })
            .await;
        let made = result.as_ref().map_or(0, |done| done.changes);
        let Ok(left) = this.update(cx, |this, cx| {
            this.catching_up.remove(account);
            this.say_catch_up(account, &result, &stuck);
            this.stuck.insert(account.to_string(), stuck);
            let queued = this.away_queued;
            let left = this.drop_caught_up(account, Some(&store), made, true, cx);
            this.drafts_went(drafts, cx);
            this.drafts_answered(&saving, cx);
            this.drop_through(account, &result, cx);
            this.recheck_not_made(account, client, &result, cx);
            if let Ok(CaughtUp { sent, kept, .. }) = &result
                && let Some(said) = busy_over_notice(*sent, 0, kept)
            {
                this.tell_caught_up(said, kept);
            }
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
        // Held until now, as one may wait for a change in there.
        self.wake_due(cx);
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
    pub(super) fn retry_waiting(&mut self, cx: &mut Context<Self>) {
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
                    this.drafts_asked(&queue);
                    let stuck = this.stuck.remove(&account).unwrap_or_default();
                    Ok(Some((client, account, this.store.clone(), changes, queue, stuck)))
                });
                let (client, account, store, changes, queue, mut stuck) = match next {
                    Ok(Ok(Some(next))) => next,
                    Ok(Ok(None)) => continue,
                    _ => break,
                };
                let (asked, saving) = (client.clone(), queue.clone());
                let (result, stuck, drafts) = cx
                    .background_executor()
                    .spawn(async move {
                        let result = catch_up_with_report(&*asked, &changes, &queue, &mut stuck);
                        let drafts = save_called_back(queue, result.is_ok());
                        (result, stuck, drafts)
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
                    let was_slow =
                        matches!(this.unreached.get(&account), Some(Unreached::Slow(_)));
                    this.say_catch_up(&account, &result, &stuck);
                    this.stuck.insert(account.clone(), stuck);
                    let changed = result.as_ref().map_or(0, |done| done.changes);
                    this.drop_caught_up(&account, store.as_ref(), changed, false, cx);
                    this.drafts_went(drafts, cx);
                    this.drafts_answered(&saving, cx);
                    this.drop_through(&account, &result, cx);
                    this.recheck_not_made(&account, &client, &result, cx);
                    if this.retry_gen != attempt {
                        return true;
                    }
                    match result {
                        Ok(CaughtUp { changes, set_aside, sent, kept, .. }) => {
                            if this.outbox.changes.is_empty() && this.waiting_mail().next().is_none() {
                                let was_offline = std::mem::take(&mut this.offline) && !was_slow;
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
                                    this.tell_caught_up(said, &kept);
                                } else if let Some(said) = busy_over_notice(sent, set_aside, &kept) {
                                    let said = this.copy_noted(&account, said, copy);
                                    this.tell_caught_up(said, &kept);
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
        if job.stage() == Stage::Writing {
            // Called back while its draft was being saved: over that, not beside it.
            self.write_down(vec![job.clone()], cx);
            self.queue.push(job);
            self.retry_waiting(cx);
            return;
        }
        if composer.saving {
            let late = LateSave {
                job: job.clone(),
                went: false,
                saved: None,
            };
            self.late_saves.insert(serial, late);
        }
        composer.sending = true;
        self.parked.push((Parked::InFlight, composer));
        self.send_job(job, cx);
    }

    /// The save of the draft of a message sent without waiting for it ended: what it saved
    /// goes if the message went, and is the draft to use up if that still waits to go.
    pub(super) fn late_save_ended(
        &mut self,
        serial: u64,
        result: &anyhow::Result<mail::SavedDraft>,
        account: &str,
        client: &Arc<mail::Client>,
        cx: &mut Context<Self>,
    ) {
        let Some(mut late) = self.late_saves.remove(&serial) else {
            return;
        };
        let Ok(saved) = result else {
            return;
        };
        // From another account than it was sent from, it is of no use to the message.
        if late.went || account != late.job.account {
            self.drop_late_draft(saved.id.clone(), account, client.clone(), cx);
            return;
        }
        match late.job.stage() {
            // Over, but not known to have gone: a draft too many, never one too few.
            Stage::Over => {}
            // On its way without it: known once that is answered (`send_ended`).
            Stage::Out => {
                late.saved = Some((saved.id.clone(), account.to_string(), client.clone()));
                self.late_saves.insert(serial, late);
            }
            _ => late.job.set_draft(Some(saved.id.clone())),
        }
    }

    /// The message of composer `serial` went: the draft a late save made of it goes, now or
    /// once that save ends (`late_save_ended`).
    fn late_save_went(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(late) = self.late_saves.get_mut(&serial) else {
            return;
        };
        late.went = true;
        if let Some((id, account, client)) = late.saved.take() {
            self.late_saves.remove(&serial);
            self.drop_late_draft(id, &account, client, cx);
        }
    }

    /// Deletes a draft saved of a message that had gone by then (`late_save_ended`).
    fn drop_late_draft(
        &mut self,
        id: String,
        account: &str,
        client: Arc<mail::Client>,
        cx: &mut Context<Self>,
    ) {
        let account = account.to_string();
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    client.delete_draft(&id)
                })
                .await;
            if let Err(error) = result
                && !mail::is_gone(&error)
            {
                eprintln!("nimbra: a sent message's draft was left in Drafts");
            }
            this.update(cx, |this, cx| {
                this.tally.touch(&account);
                this.recount_drafts_soon(&account, cx);
                this.drafts_changed(&account, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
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
                    // Its copy may be listed before it is found in Sent (Gmail files it as
                    // it takes it): it gives way to it from now.
                    if let Some(serial) = serial {
                        this.on_its_way_taken(serial, cx);
                        // Its draft goes from Drafts now, not once its copy is in Sent too.
                        if let Some(at) = this.parked.iter().position(|(_, c)| c.serial == serial) {
                            let composer = this.parked.remove(at);
                            this.sent_from_draft(&composer.1, cx);
                            this.parked.insert(at, composer);
                        }
                    }
                })
                .ok();
            }
        })
        .detach();
        let no_network = self.no_network;
        cx.spawn(async move |this, cx| {
            let sender = job.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    if no_network {
                        return Some(Err(mail::Offline.into()));
                    }
                    let mut taken = Some(taken);
                    let began = std::time::Instant::now();
                    sender.send_with_copy(move || {
                        note_slow("handing a message to the server", began);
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

    /// `composer`'s message went: sent from a draft, the draft is out of Drafts, as is its
    /// count. Again changes nothing.
    pub(super) fn sent_from_draft(&mut self, composer: &Composer, cx: &mut Context<Self>) {
        let Some(draft) = composer.draft_id.clone() else {
            return;
        };
        // Its Drafts row: the one it was opened from or shown as, else the conversation it
        // was saved in (a reply written in its conversation, listed in Drafts by its id).
        let Some(id) = composer
            .listed_as
            .clone()
            .or_else(|| composer.saved_thread.clone())
        else {
            return;
        };
        let account = composer.account.clone();
        self.show_draft_row(account.clone(), &id, false, cx);
        let account = account.unwrap_or_else(|| self.account_id.clone());
        self.draft_row_gone(&account, &id, draft, cx);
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
        // A save of its draft that ended while it was on its way (`late_save_ended`).
        if let Some(serial) = serial {
            if result.is_ok() {
                self.late_save_went(serial, cx);
            } else if (self.late_saves.get(&serial)).is_some_and(|late| late.saved.is_some())
                && let Some((id, ..)) = self.late_saves.remove(&serial).and_then(|l| l.saved)
            {
                job.set_draft(Some(id));
            }
        }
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
                    // Its conversation's rows kept from before say Draft no more, for as
                    // long as one may still be shown before it is listed again.
                    if had_draft {
                        let answers = answered.as_ref().map(|(_, thread)| thread.clone());
                        let went: Vec<ThreadKey> = conversation
                            .iter()
                            .cloned()
                            .chain(answers)
                            .map(|t| (mail::thread_of_row(&t).to_string(), job.account.clone()))
                            .collect();
                        self.sent_drafts.extend(went.iter().cloned());
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(ON_ITS_WAY_FOR).await;
                            this.update(cx, |this, cx| {
                                for key in &went {
                                    this.sent_drafts.remove(key);
                                }
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    }
                    self.sent_from_draft(&composer, cx);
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
                let noted = copy_note(Some(copy)).is_some();
                if noted && serial.is_some() && self.undo_sending == serial {
                    // The notice says it, and more: not both.
                    self.close_undo(cx);
                }
                let pill =
                    serial.is_some_and(|serial| said || (!noted && self.show_sent(serial, cx)));
                if !pill || noted {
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
        let becomes = not_sent(signed_out, waits, unsure, shown, room);
        if let Some(serial) = serial {
            if becomes == NotSent::Queued {
                // Still in its conversation, which would look unanswered without it, until
                // the outbox's catch-up is through with it (`drop_through`).
                self.wait_on_its_way(serial, cx);
            } else {
                // Not on its way after all.
                self.drop_on_its_way(serial, cx);
            }
        }
        match (becomes, parked) {
            (NotSent::SignedOut, _) => {
                if let Some(serial) = serial {
                    self.later_unanswered(serial, cx);
                }
                self.fail(error, cx);
            }
            (NotSent::Queued, parked) => {
                let said = parked.is_some_and(|at| self.parked.remove(at).1.said_waiting);
                let kept = job.kept();
                self.queue.push(job);
                if shown && !offline {
                    // The server answers: it is not offline, only busy for now.
                    self.notice = Some(t!("sending-busy-queued"));
                    self.retry_waiting(cx);
                } else {
                    // Another account's goes at its next check (`catch_up_away`).
                    if shown {
                        self.heard_why(&self.account_id.clone(), &error);
                    }
                    if !offline {
                        self.notice = Some(t!("sending-busy-queued"));
                    } else if kept && error.is::<mail::NoAnswer>() {
                        self.notice = Some(t!("sidebar-waiting-detail"));
                    } else if said {
                        // Once: it waited for a save of its draft first.
                    } else if kept {
                        self.notice = Some(t!("sending-offline-queued"));
                    } else {
                        self.tell_failure(t!("sending-offline-not-kept"));
                    }
                    if shown {
                        self.went_offline(cx);
                    }
                }
            }
            // Back on screen to look at.
            (NotSent::Reopened, Some(at)) => {
                self.sends.retain(|j| !Arc::ptr_eq(j, &job));
                let bcc = job.mail().1.bcc.clone();
                job.forget();
                let composer = &mut self.parked[at].1;
                still_to_send(&mut composer.chips[2], &bcc);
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
                // A save of its draft still running is its composer's again.
                self.late_saves.remove(&serial);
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
                if let Some(serial) = serial {
                    self.later_unanswered(serial, cx);
                }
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
                    self.heard_why(&self.account_id.clone(), &error);
                    self.went_offline(cx);
                }
            }
        }
        cx.notify();
    }

    /// Forgets an account's unsent mail: whoever signs in next must not send it.
    pub(super) fn abandon_sends(&mut self, account: &str) {
        for job in self.sends.iter().filter(|job| job.account == account) {
            job.forget();
        }
        self.abandon_locals(account);
        self.let_go_sends(account);
    }

    /// Stops looking after an account's unsent mail. What is on disk stays there.
    pub(super) fn let_go_sends(&mut self, account: &str) {
        // Its sends forgotten never end: their replies are not on their way.
        self.on_its_way.retain(|w| w.account != account);
        self.let_go_locals(account);
        self.queue.retain(|job| job.account != account);
        self.stranded.retain(|job| job.account != account);
        self.homeless.remove(account);
        self.steps.forget(account);
        self.sends.retain(|job| job.account != account);
    }

    /// A notice that stays for its time: what it says happened to the user's mail.
    pub(super) fn tell(&mut self, text: impl Into<SharedString>) {
        let text = text.into();
        self.must_show = Some(text.clone());
        self.notice = Some(text);
    }

    /// `tell` for what a catch-up did: a failure when a message of it did not go (`kept`).
    fn tell_caught_up(&mut self, said: impl Into<SharedString>, kept: &[(String, bool, bool)]) {
        if kept.is_empty() {
            self.tell(said);
        } else {
            self.tell_failure(said);
        }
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
                .spawn(async move { (saving.mail().0, saving.save_draft()) })
                .await;
            this.update(cx, |this, cx| {
                let (before, saved) = saved;
                if let Ok(now) = &saved {
                    this.draft_resaved(&job.account, before.as_deref(), now, cx);
                }
                let said = if saved.is_ok() {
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
                self.pick_up_draft(job, t!("sending-quit-writing", what = what).to_string(), cx)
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
        self.drop_trashed_locals(cx);
        let mut leaving = self.leaving(cx);
        let listed = self.discard_listed_now();
        // Scheduled already: the entry each has now, and the time of the one its save here
        // makes, which no other has: a millisecond or so later.
        let waiting = self.waiting(true);
        let mut times: HashSet<i64> = waiting.iter().map(|w| w.item.at_ms).collect();
        let rescheduled = leaving.unfinished.iter_mut().filter_map(|item| {
            let (account, own, new) = item.later.as_mut()?;
            while !times.insert(new.at_ms) {
                new.at_ms += 1;
            }
            let old = self.waiting_for(account, &item.job.mail().0?)?;
            let keeper = self.store_of(&old.keeper)?;
            Some((new.at_ms, own.clone()?, keeper, old.item.draft_id))
        });
        let rescheduled: Vec<_> = rescheduled.collect();
        let written = crate::store::flush(std::time::Instant::now());
        if !leaving.is_empty() || listed.is_some() || !written || self.changing.any() {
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
            let discarded = self.discarded_threads(&leaving);
            leaving.finish(deadline);
            self.recheck_discarded(discarded);
        }
        let left = || deadline.saturating_duration_since(std::time::Instant::now());
        while let Some(Ok(account)) = listed.as_ref().map(|listed| listed.recv_timeout(left())) {
            self.keep_tally(&account);
        }
        // The entry each had goes once its new one is there: not when its save did not work, nor
        // when the draft kept its id, as Gmail's do, and the new one took its place.
        for (at_ms, own, keeper, old) in rescheduled {
            let one_list = Arc::ptr_eq(&own, &keeper);
            let new = |kept: &Scheduled| kept.at_ms == at_ms && !(one_list && kept.draft_id == old);
            if scheduled::list(&own).iter().any(new) {
                scheduled::remove(&keeper, &old).ok();
            }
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

    /// The discarded drafts that quitting deletes, each with the threads the kept mail may
    /// have it in: a save can put it in another one, and the store hears of that later.
    fn discarded_threads(&self, leaving: &Leaving) -> Vec<(Arc<Job>, Vec<String>)> {
        leaving
            .unfinished
            .iter()
            .filter(|item| item.job.stage() == Stage::Discarded)
            .filter_map(|item| {
                let mut parked = self.parked.iter().map(|(_, composer)| composer);
                let composer = parked.find(|c| Some(c.serial) == item.job.composer)?;
                let past = composer.past_threads.iter().cloned();
                let threads = past.chain(composer.draft_thread()).collect();
                Some((item.job.clone(), threads))
            })
            .collect()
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

    /// What is being written from `account`, whose sign-in has just expired, written down
    /// as at quit (`leaving`): its composers go with the account's mail, and signing in
    /// again puts what they had in its Drafts (`PickUp::Writing`) rather than losing it.
    /// The composers written down, by their serials.
    pub(super) fn keep_writing_of(&self, account: &str, cx: &mut Context<Self>) -> Vec<u64> {
        let shown = self.account_id.clone();
        let of = |c: &&Composer| c.account.as_deref().unwrap_or(&shown) == account;
        let closing = self
            .parked
            .iter()
            .filter(|(kind, _)| *kind == Parked::Closing)
            .map(|(_, composer)| composer);
        let jobs: Vec<_> = self
            .compose
            .iter()
            .chain(closing)
            .filter(of)
            .filter(|c| c.saving || (c.dirty() && c.has_content(cx)))
            .filter_map(|composer| {
                let client = self.client_for(composer.account.as_deref())?;
                let mail = QueuedMail {
                    draft_id: composer.draft_id.clone(),
                    outgoing: super::composer::sent_as(
                        &self.settings.accounts,
                        account,
                        composer.outgoing(cx),
                    ),
                };
                let store = self.store_of(account);
                Job::unfinished(
                    account.to_string(),
                    composer.serial,
                    client,
                    store,
                    mail,
                    Stage::Writing,
                )
                .ok()
                .map(|job| (job, composer.local_job.clone()))
            })
            .collect();
        let kept = jobs.iter().filter_map(|(job, _)| job.composer).collect();
        for (job, old) in jobs {
            cx.background_executor()
                .spawn(async move {
                    if !job.keep() {
                        eprintln!("nimbra: could not keep what was being written");
                    } else if let Some(old) = old {
                        old.forget(); // the copy kept here before
                    }
                })
                .detach();
        }
        kept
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
                    // Sent: its copy for Drafts is not to be found beside it.
                    if let Some(old) = &composer.local_job
                        && (job.kept() || job.keep())
                    {
                        old.forget();
                    }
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
                _ => composer.moved_time,
            };
            let unsaved = composer.saving || (composer.dirty() && composer.has_content(cx));
            if at.is_none() && !unsaved {
                // Emptied since it was kept here: nothing to bring back.
                if let Some(old) = &composer.local_job {
                    old.forget();
                }
                continue;
            }
            let account = composer.account.clone().unwrap_or(self.account_id.clone());
            let client = self.client_for(composer.account.as_deref());
            let Some(client) = client.filter(|_| self.keeps(&account)) else {
                continue;
            };
            let outgoing =
                super::composer::sent_as(&self.settings.accounts, &account, composer.outgoing(cx));
            // One scheduled already stays so, under the id this save gives it.
            let draft_id = composer.draft_id.clone();
            let waiting = draft_id.and_then(|id| self.waiting_for(&account, &id));
            let scheduled = waiting.is_some();
            let at = at.or(waiting.map(|w| w.item.at_ms));
            let later = at.map(|at_ms| {
                let item = Scheduled {
                    draft_id: String::new(), // known once it is saved
                    at_ms,
                    subject: outgoing.subject.clone(),
                    account: None,
                };
                (account.clone(), self.store_of(&account), item)
            });
            let stage = match at {
                Some(_) if !scheduled => Stage::Unscheduled,
                _ => Stage::Writing,
            };
            let mail = QueuedMail {
                draft_id: composer.draft_id.clone(),
                outgoing,
            };
            let store = self.store_of(&account);
            match Job::unfinished(account, composer.serial, client, store, mail, stage) {
                Ok(job) => {
                    // In place of the copy kept here already, once it is on disk.
                    if let Some(old) = &composer.local_job
                        && job.keep()
                    {
                        old.forget();
                    }
                    unfinished.push(leaving::Unfinished {
                        job,
                        edits: composer.edits,
                        saved: composer.saved_as.clone(),
                        later,
                    })
                }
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
        crate::scheduled::later_times(super::composer::now_local())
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
        if self.suggestion_first() {
            return;
        }
        let demo = self.is_demo();
        let from = self.compose_from().unwrap_or(self.account_id.clone());
        let no_client = self.client_for(Some(&from)).is_none();
        let not_connected = no_client.then(|| self.not_connected(&from));
        let nowhere_to_keep = self.store_of(&from).is_none();
        let remind = self.settings.attachment_reminder;
        let Some(composer) = &mut self.compose else {
            return;
        };
        if demo {
            composer.error = Some(t!("scheduling-sample-mode"));
            cx.notify();
            return;
        }
        if let Some(why) = not_connected {
            composer.error = Some(why);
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
            let why = recipients_problem(&outgoing);
            composer.folded = false;
            composer.error = Some(why.unwrap_or_else(|| error.to_string().into()));
            cx.notify();
            return;
        }
        if composer.has_unfilled(Some(at), cx) || composer.forgot_something(remind, Some(at), cx) {
            cx.notify();
            return;
        }
        let Some(mut composer) = self.compose.take() else {
            return;
        };
        self.composer_gone(cx);
        // Scheduled already: its time is this one from now on, not once it is saved.
        let draft_id = composer.draft_id.as_deref();
        if let Some(w) = draft_id.and_then(|id| self.waiting_for(&from, id)) {
            self.put_waiting(&from, None, Some(Self::record_of(&w, at)), cx);
        }
        composer.suggest = None;
        composer.after_save = Some(After::Schedule(at));
        let answered = self.later_answered(&composer);
        let (serial, saving) = (composer.serial, composer.saving);
        self.parked.push((Parked::Closing, composer));
        if !saving {
            self.save_composer(serial, true, cx);
        }
        self.pending_focus = Some(self.focus.clone());
        if let Some(answered) = answered {
            self.later_next(answered, cx);
        }
        cx.notify();
    }

    /// Puts a message in the send-later list of the account it is sent from.
    pub(super) fn add_scheduled(
        &mut self,
        mut item: Scheduled,
        serial: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        let owner = item.account.take().unwrap_or(self.account_id.clone());
        // Its account signed out while it was being saved: it stays in Drafts.
        if !self.keeps(&owner) {
            if let Some(serial) = serial {
                self.later_unanswered(serial, cx);
            }
            return;
        }
        let (at, subject) = (item.at_ms, short(&item.subject, 40));
        let adding = if self.store_of(&owner).is_some() {
            self.change_schedule(&owner, vec![item.draft_id.clone()], Some(item), cx)
        } else {
            // Just switched to, and its store is still opening.
            cx.background_spawn(async move {
                let store = crate::store::Store::open_quietly(&owner);
                store.and_then(|store| scheduled::add(&store, item)).is_ok()
            })
        };
        cx.spawn(async move |this, cx| {
            let added = adding.await;
            this.update(cx, |this, cx| {
                this.scheduled_added(at, &subject, added, serial, cx)
            })
            .ok();
        })
        .detach();
    }

    fn scheduled_added(
        &mut self,
        at: i64,
        subject: &str,
        added: bool,
        serial: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        if added {
            let when = chrono::TimeZone::timestamp_millis_opt(&chrono::Local, at)
                .single()
                .map(|when| crate::when::soon(when, super::composer::now_local()))
                .unwrap_or_else(|| long_date(at));
            let text: SharedString = scheduled_notice(&when).into();
            // With View, which opens Scheduled, unless that is what is shown.
            if !self.in_scheduled() {
                self.notice_action = Some((text.clone(), NoticeAction::ViewScheduled));
            }
            self.notice = Some(text);
        } else {
            if let Some(serial) = serial {
                self.later_unanswered(serial, cx);
            }
            self.tell_failure(t!("scheduling-not-scheduled", subject = subject));
        }
        self.read_scheduled(true, cx);
        self.read_scheduled_away(cx);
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
                        this.watch_subscriptions(cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// Whether a composer has this draft of `account`: open, or closed and still saving. A
    /// scheduled draft being edited is not sent until its edits are saved (`composer_saved`).
    fn editing_draft(&self, account: &str, draft_id: &str) -> bool {
        self.composers()
            .chain(self.parked.iter().map(|(_, c)| c))
            .filter(|c| c.account.as_deref().unwrap_or(&self.account_id) == account)
            .any(|c| c.draft_id.as_deref() == Some(draft_id))
    }

    /// Sends the scheduled messages that are due: the account shown's and every other
    /// account's, each from its own store, whichever account is on screen.
    fn send_due(&mut self, cx: &mut Context<Self>) {
        let now = super::composer::now_ms();
        let mut due = Vec::new();
        if let (Some(store), Some(_)) = (&self.store, &self.connection) {
            for item in due_now(&self.scheduled, now) {
                due.push((self.account_id.clone(), store.clone(), item));
            }
        }
        for (account, list) in &self.scheduled_away {
            let Some(store) = self.other_stores.get(account) else {
                continue;
            };
            for item in due_now(list, now) {
                due.push((account.clone(), store.clone(), item));
            }
        }
        let refused = &self.refused_scheduled;
        due.retain(|(owner, _, item)| {
            let from = item.account.as_deref().unwrap_or(owner);
            let at = refused.get(&(from.to_string(), item.draft_id.clone()));
            at.is_none_or(|at| at.elapsed() >= REFUSED_AGAIN)
        });
        for (owner, store, item) in due {
            // Sent from the draft's own account, or else from the account it is kept in.
            let from = item.account.as_deref().unwrap_or(&owner);
            // One being edited is sent once its edits are saved.
            if self.editing_draft(from, &item.draft_id) {
                continue;
            }
            let Some(client) = self.client_for(Some(from)) else {
                continue;
            };
            // Once, even if a switch of account lists it in both places for a moment.
            let sending = (from.to_string(), item.draft_id.clone());
            // Its last edits are still to be saved over it: it goes with them.
            if self.goes_to_drafts(&sending.0, &sending.1) {
                continue;
            }
            if !self.sending_scheduled.insert(sending.clone()) {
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
                    this.sending_scheduled.remove(&sending);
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
                        // Told once: it stays on the schedule, and may go later.
                        Some(SendReport::Refused(why)) => {
                            let now = std::time::Instant::now();
                            let again = this.refused_scheduled.insert(sending.clone(), now);
                            if again.is_none() {
                                let not_sent = t!("sending-not-sent", subject = subject);
                                this.tell_failure(format!("{not_sent} {why}"));
                            }
                        }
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
        // The menu bar's Send, over the question of a template's name.
        if self.naming_template() || self.suggestion_first() {
            return;
        }
        let demo = self.is_demo();
        let from = self.compose.as_ref().and_then(|c| c.account.clone());
        let client = self.client_for(from.as_deref());
        let account = from.unwrap_or_else(|| self.account_id.clone());
        let why_not = self.not_connected(&account);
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
                crate::outbox::NotReady::Recipients(error) => {
                    composer.folded = false;
                    recipients_problem(&outgoing).unwrap_or_else(|| error.into())
                }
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
        if composer.has_unfilled(None, cx) || composer.forgot_something(remind, None, cx) {
            cx.notify();
            return;
        }
        if demo {
            // Sample data: nothing leaves this computer.
            let answered = self
                .compose
                .take()
                .and_then(|composer| self.later_answered(&composer));
            self.composer_gone(cx);
            self.pending_focus = Some(self.focus.clone());
            self.notice = Some(t!("sending-sample-mode"));
            if let Some(answered) = answered {
                self.later_next(answered, cx);
            }
            cx.notify();
            return;
        }
        let Some(client) = client else {
            composer.error = Some(why_not);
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
        self.show_on_its_way(&composer, false, cx);
        let answered = self.later_answered(&composer);
        self.sends.push(job.clone());
        // Kept as sent, it is not kept for Drafts too (`local_drafts.rs`).
        let local = composer.local_job.clone();
        if !composer.saving {
            composer.local_job = None;
        }
        cx.background_executor()
            .spawn(async move {
                if job.keep_asking()
                    && let Some(local) = local
                {
                    local.forget();
                }
            })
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
        if let Some(answered) = answered {
            self.later_next(answered, cx);
        }
        cx.notify();
    }
}

/// A reply to show in the conversation it answers (`Nimbra::show_reply`): a composer's, or
/// a draft kept on this computer (`local_drafts.rs`).
pub(super) struct ItsReply {
    /// Its account, and the conversation.
    pub(super) answers: (String, String),
    pub(super) serial: u64,
    /// What was written and the signature.
    pub(super) text: String,
    /// Its server has a version of it as a draft.
    pub(super) has_draft: bool,
    pub(super) saving: bool,
    /// The messages it was saved as here.
    pub(super) saved_messages: Vec<String>,
    /// The files on it that its server has.
    pub(super) kept: Vec<mail::Attachment>,
}

/// Says in the log how long a request someone may be waiting on took, when that was long.
pub(super) fn note_slow(what: &str, began: std::time::Instant) {
    const SLOW: Duration = Duration::from_secs(5);
    let took = began.elapsed();
    if took >= SLOW {
        eprintln!("nimbra: {what} took {} s", took.as_secs());
    }
}

/// The save of a draft still running when its message was sent (`Nimbra::late_saves`).
pub(super) struct LateSave {
    job: Arc<Job>,
    /// The message is known to have gone.
    went: bool,
    /// What was saved, its account and that one's connection, once the save ended with the
    /// message still on its way.
    saved: Option<(String, String, Arc<mail::Client>)>,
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
    /// A reply closed to keep, not sent: it shows as its draft until the conversation lists
    /// the one saved (`sent`: saved, by key or Message-ID among `drafts`).
    draft: bool,
    /// The drafts it was saved as, by key or Message-ID (`leave_out_own_drafts`): left out
    /// while this shows in their place, as one may still be listed once it went.
    drafts: Vec<String>,
}

/// What a message on its way is known by among a conversation's (`OnItsWay`): its
/// Message-ID, which no real one can have (no angle brackets), so nothing answers or
/// threads by it. Its key is empty, as sample mail's, so nothing asks the server about it
/// (Delete, View source, an assistant).
const ON_ITS_WAY: &str = "on-its-way:";

/// After its serial there, while it waits to go out: offline, or the server is busy.
const WAITING: &str = ":waiting";

/// The composer whose draft or sent message `header` stands in for, if it does.
pub(super) fn stand_in_for(header: &crate::data::Header) -> Option<u64> {
    let serial = header.message_id.strip_prefix(ON_ITS_WAY)?;
    serial.strip_suffix(WAITING).unwrap_or(serial).parse().ok()
}

/// Whether `header` is a reply's that waits to go out (`wait_on_its_way`).
pub(super) fn waits_to_go(header: &Header) -> bool {
    on_its_way(header) && header.message_id.ends_with(WAITING)
}

/// How long a reply sent stays shown when its own copy is never listed in its
/// conversation (a provider that files it elsewhere, or a slow Sent copy not read again).
pub(super) const ON_ITS_WAY_FOR: Duration = Duration::from_secs(5 * 60);

/// How many replies sent are remembered with their own copies (`Nimbra::sent_copies`).
const SENT_COPIES: usize = 20;

/// Whether `header` is a reply on its way's (`OnItsWay`), shown only in this run.
pub(super) fn on_its_way(header: &Header) -> bool {
    header.message_id.starts_with(ON_ITS_WAY)
}

/// `row` as it may be kept on disk (the store, a mailbox's record): without the replies on
/// their way shown in it, which only this run shows.
pub(super) fn kept_row(row: &crate::data::Row) -> std::borrow::Cow<'_, crate::data::Row> {
    // A draft shown as its composer had it, not as the server has it: kept without it.
    if row.loaded && super::composer::stands_in(&row.header) {
        return std::borrow::Cow::Owned(row.without_content());
    }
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
pub(super) fn as_message(e: Earlier) -> mail::Message {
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
        one_click: h.one_click,
        message_id: h.message_id,
        references: h.references,
        delivered_to: h.delivered_to,
        sender: e.sender,
        snippet: e.snippet,
        timestamp_ms: h.date_ms,
        blocks: e.blocks,
        html: e.html.as_deref().map(str::to_string),
        authenticity: h.authenticity,
        signers: h.signers.clone(),
        enforced: h.enforced,
        proof: h.proof,
        on_list: h.on_list,
        list: None,
        size: None,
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
    /// Shows the reply `composer` has just sent in the conversation it answers, or, `draft`,
    /// the draft it was just closed to keep.
    pub(super) fn show_on_its_way(
        &mut self,
        composer: &Composer,
        draft: bool,
        cx: &mut Context<Self>,
    ) {
        // Only a reply: a forward goes to others, often in a conversation of its own.
        let Some((account, thread)) = composer
            .answers
            .clone()
            .filter(|_| composer.reply.is_some())
        else {
            return;
        };
        let out = composer.outgoing(cx);
        // What was written and the signature: the quote stays folded away, as it is shown.
        let mut text = composer.typed(cx);
        if let Some(signature) = composer.signature_html() {
            let signature = crate::signature::to_text(signature);
            if !signature.is_empty() {
                text.push_str("\n\n");
                text.push_str(&signature);
            }
        }
        let reply = ItsReply {
            answers: (account, thread),
            serial: composer.serial,
            text,
            has_draft: composer.draft_id.is_some(),
            saving: composer.saving,
            saved_messages: composer.saved_messages.clone(),
            kept: composer.kept.clone(),
        };
        self.show_reply(reply, out, draft, cx);
    }

    /// Shows `reply`, written as `out`, in its conversation (`show_on_its_way`).
    pub(super) fn show_reply(
        &mut self,
        reply: ItsReply,
        out: mail::Outgoing,
        draft: bool,
        cx: &mut Context<Self>,
    ) {
        let (account, thread) = reply.answers;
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
        let paragraphs: Vec<String> = reply
            .text
            .split("\n\n")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(String::from)
            .collect();
        // The signature's own pictures as they are sent, not by the address they are kept under.
        let html = out
            .html
            .map(|html| nimbra_core::signature_pictures::embed(&html).into_owned());
        let message = Earlier {
            sender: from.label().to_string(),
            snippet: paragraphs.join(" ").chars().take(200).collect(),
            // As its email shows it (links and all), drawn while that loads (`message_text`).
            blocks: match html.as_deref() {
                Some(html) => crate::rich::from_html(
                    &crate::quoted::split(html).map_or_else(|| html.to_string(), |(own, _)| own),
                ),
                None => crate::rich::from_text(paragraphs),
            },
            expanded: true,
            header: Header {
                message_id: format!("{ON_ITS_WAY}{}", reply.serial),
                from,
                to: people(&out.to),
                cc: people(&out.cc),
                date_ms: now_ms(),
                attachments: reply.kept,
                own_copy: true,
                draft,
                ..Default::default()
            },
            html: html.map(Into::into),
        };
        // As it is listed here, or kept for a return (sent from Drafts).
        let shown = self.account_id.clone();
        let messages = self
            .mails
            .iter()
            .chain(self.cache.values().flatten())
            .find(|m| {
                m.loaded
                    && m.id.as_deref() == Some(thread.as_str())
                    && m.account.as_deref().unwrap_or(&shown) == account
            })
            .map(|m| m.messages())
            .unwrap_or_default();
        // A draft is not among `before`: Gmail sends its message as it is, by the same key.
        // Nor is what this shows in place of (the draft it was closed to keep before).
        let (drafts, sent): (Vec<_>, Vec<_>) = messages
            .into_iter()
            .filter(|e| !on_its_way(&e.header))
            .partition(|e| e.header.draft);
        // Saved here, and the one it was opened from (Drafts), as the conversation lists it.
        let opened = reply
            .has_draft
            .then(|| drafts.into_iter().max_by_key(|e| e.header.date_ms))
            .flatten()
            .map(|e| e.header.key);
        let drafts = reply.saved_messages.into_iter().chain(opened).collect();
        // In place of the draft shown for it before; sent, of every one shown so far.
        self.on_its_way.retain(|w| {
            !(w.draft
                && (w.serial == reply.serial
                    || !draft && w.account == account && w.thread == thread))
        });
        self.on_its_way.push(OnItsWay {
            account: account.clone(),
            thread: thread.clone(),
            serial: reply.serial,
            message,
            before: sent.into_iter().map(|e| e.header.key).collect(),
            sent: false,
            drafted: !draft && (reply.has_draft || reply.saving),
            draft,
            drafts,
        });
        self.refill_on_its_way(&account, &thread, cx);
    }

    /// Whether a draft of the conversation row `m` is of was sent here, though the row may
    /// still list it (`sent_drafts`).
    pub(super) fn draft_went(&self, m: &Mail) -> bool {
        !self.sent_drafts.is_empty()
            && m.id.as_deref().is_some_and(|id| {
                let key = (
                    mail::thread_of_row(id).to_string(),
                    self.account_of(m).to_string(),
                );
                self.sent_drafts.contains(&key)
            })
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

    /// Lays out `account`'s conversation `thread` again when a reply is on its way to it:
    /// after it was filled from elsewhere than `load_body`'s fetch (the mail kept here, a
    /// read ahead), which knows nothing of it.
    pub(super) fn refill_if_on_its_way(
        &mut self,
        account: &str,
        thread: &str,
        cx: &mut Context<Self>,
    ) {
        if self
            .on_its_way
            .iter()
            .any(|w| w.account == account && w.thread == thread)
        {
            self.refill_on_its_way(account, thread, cx);
        }
    }

    /// The draft `serial` was closed to keep is saved (as `drafts`): shown until its
    /// conversation, read again now, lists it, and at most `ON_ITS_WAY_FOR`.
    pub(super) fn draft_kept(&mut self, serial: u64, drafts: Vec<String>, cx: &mut Context<Self>) {
        let Some(w) = self
            .on_its_way
            .iter_mut()
            .find(|w| w.serial == serial && w.draft)
        else {
            return;
        };
        w.drafts = drafts;
        let account = w.account.clone();
        if let Some(thread) = self.on_its_way_sent(serial, cx) {
            self.reload_sent_in(&account, &thread, cx);
        }
    }

    /// Takes the reply `serial` sent back out of its conversation: undone, or not sent (or
    /// its draft: not saved, or open again).
    pub(super) fn drop_on_its_way(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(at) = self.on_its_way.iter().position(|w| w.serial == serial) else {
            return;
        };
        let gone = self.on_its_way.remove(at);
        self.refill_on_its_way(&gone.account, &gone.thread, cx);
    }

    /// The reply `serial` waits to go out: shown so in its conversation until it does.
    fn wait_on_its_way(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(w) = self
            .on_its_way
            .iter_mut()
            .find(|w| w.serial == serial && !w.draft)
        else {
            return;
        };
        w.message.header.message_id = format!("{ON_ITS_WAY}{serial}{WAITING}");
        let (account, thread) = (w.account.clone(), w.thread.clone());
        self.refill_on_its_way(&account, &thread, cx);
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
        // Not the one a reply closed to keep was saved as: that takes its place, below.
        let sent_from = |m: &mail::Message| {
            m.draft
                && self.on_its_way.iter().any(|w| {
                    !(w.draft && w.sent)
                        && w.account == account
                        && w.thread == thread
                        && (w.drafts.contains(&m.key) || w.drafts.contains(&m.message_id))
                })
        };
        messages.retain(|m| !sent_from(m));
        let sent_copies = &mut self.sent_copies;
        self.on_its_way.retain(|w| {
            if w.account != account || w.thread != thread || !w.sent {
                return true;
            }
            if w.draft {
                let saved = |m: &&mail::Message| {
                    m.draft && (w.drafts.contains(&m.key) || w.drafts.contains(&m.message_id))
                };
                return !messages.iter().any(|m| saved(&m));
            }
            let header = &w.message.header;
            // A draft still listed once it went is never its copy.
            let Some(copy) = messages.iter().find(|m| {
                !m.key.is_empty()
                    && !m.draft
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
        // One discarded there, while Undo can still bring it back.
        let key = (thread.to_string(), account.to_string());
        let gone = self.discarded.get(&key).and_then(|d| d.serial());
        let ours = self
            .on_its_way
            .iter()
            .filter(|w| w.account == account && w.thread == thread)
            .filter(|w| gone != Some(w.serial));
        messages.extend(ours.map(|w| as_message(w.message.clone())));
        messages.sort_by_key(|m| m.timestamp_ms);
    }

    /// The server took the reply `serial`, which is still being looked for in Sent: a copy
    /// of it its conversation already lists takes its place now.
    fn on_its_way_taken(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(w) = self.on_its_way.iter().find(|w| w.serial == serial) else {
            return;
        };
        let (account, thread) = (w.account.clone(), w.thread.clone());
        self.on_its_way_sent(serial, cx);
        self.refill_on_its_way(&account, &thread, cx);
    }

    /// The reply `serial` was taken by the server: its own copy is looked for in its
    /// conversation from now, and it goes by itself after `ON_ITS_WAY_FOR`. The conversation
    /// it is in, to read again.
    fn on_its_way_sent(&mut self, serial: u64, cx: &mut Context<Self>) -> Option<String> {
        let w = self.on_its_way.iter_mut().find(|w| w.serial == serial)?;
        let thread = w.thread.clone();
        if std::mem::replace(&mut w.sent, true) {
            return Some(thread);
        }
        // It waits no more.
        w.message.header.message_id = format!("{ON_ITS_WAY}{serial}");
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
/// Why an account's server took nothing (`Nimbra::unreached`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unreached {
    /// It could not be reached.
    Offline,
    /// It was reached, but did not answer in time (`mail::NoAnswer`): its name.
    Slow(String),
}

impl Unreached {
    fn of(error: &anyhow::Error) -> Option<Self> {
        if let Some(slow) = error.downcast_ref::<mail::NoAnswer>() {
            Some(Unreached::Slow(server_name(&slow.host)))
        } else {
            error.is::<mail::Offline>().then_some(Unreached::Offline)
        }
    }
}

/// What people call the server at `host`: "Gmail" for imap.gmail.com, its address for one
/// without a name of its own.
fn server_name(host: &str) -> String {
    let host = host.to_ascii_lowercase();
    let at = |domain: &str| {
        host.strip_suffix(domain)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    };
    if at("gmail.com") || at("googlemail.com") || at("googleapis.com") {
        "Gmail".into()
    } else if at("outlook.com") || at("office365.com") {
        "Outlook".into()
    } else if at("mail.me.com") {
        "iCloud".into()
    } else {
        host
    }
}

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

/// What is wrong with who `outgoing` goes to, in the app's language: what the engine refuses
/// (`Outgoing::recipients`) and says in English.
fn recipients_problem(outgoing: &mail::Outgoing) -> Option<SharedString> {
    let addresses: Vec<String> = [&outgoing.to, &outgoing.cc, &outgoing.bcc]
        .into_iter()
        .flat_map(|list| list.split([',', ';']))
        .filter(|part| !part.trim().is_empty())
        .map(mail::address_of)
        .collect();
    if addresses.is_empty() {
        return Some(t!("sending-no-recipient"));
    }
    addresses.iter().find_map(|address| wrong_address(address))
}

/// Says that `address` is not one, or `None` when it is.
pub(super) fn wrong_address(address: &str) -> Option<SharedString> {
    if mail::is_address(address) {
        return None;
    }
    // Only what an address is made of: nothing in it that could draw as something else.
    let shown: String = address
        .chars()
        .filter(|c| c.is_alphanumeric() || " _-.@+".contains(*c))
        .take(80)
        .collect();
    Some(t!("sending-wrong-address", address = shown))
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

/// The scheduled messages due at `now` (`send_due`).
fn due_now(scheduled: &[Scheduled], now: i64) -> Vec<Scheduled> {
    let due = scheduled.iter().filter(|s| s.at_ms <= now);
    due.cloned().collect()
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

/// `mail::Draft` is not `Clone`: the question shares it, so the composer gets a copy.
fn copy_of(d: &mail::Draft) -> mail::Draft {
    mail::Draft {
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
    }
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
        if asked.answer.is_canceled() || std::time::Instant::now() >= asked.until {
            return;
        }
        // The pill of the one before is still up: the next question waits, so nothing an
        // assistant asks can cut that Undo short.
        if send_window::on() && self.assistant_held.is_some() {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                this.update(cx, |this, cx| this.ask_to_send_for_assistant(asked, cx))
                    .ok();
            })
            .detach();
            return;
        }
        if self.asking(cx) {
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
        let send = Arc::new(AssistantSend {
            client: asked.client,
            account: asked.account,
            email: asked.email,
            draft,
            was: asked.was,
            edited: asked.edited,
            delete: asked.delete,
            unknown,
            until: asked.until,
            answer: Answer::new(asked.answer),
            ended: Answer::new(asked.ended),
        });
        if send_window::on() && self.ask_in_window(send.clone(), cx) {
            return;
        }
        self.ask_in_sheet(Ask::SendForAssistant(send.clone()));
        let shown = Arc::downgrade(&send);
        self.close_unanswered(
            send.answer.clone(),
            send.until,
            move |this, _| {
                let still = matches!(&this.confirm, Some(Ask::SendForAssistant(send))
                    if std::ptr::eq(Arc::as_ptr(send), shown.as_ptr()));
                if still {
                    this.confirm = None;
                }
            },
            cx,
        );
        // Nimbra may be behind the assistant's window, and its own closed.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        cx.notify();
    }

    /// Nimbra is asking the user something, in the main window's sheet or an assistant's
    /// question in its window, or a yes is being looked at: another question comes back
    /// later, and none takes the place of one on screen.
    pub(super) fn asking(&self, cx: &App) -> bool {
        self.confirm.is_some() || self.assistant_checking || self.assistant_asking(cx)
    }

    /// The question about an assistant's message is up in its window.
    pub(super) fn assistant_asking(&self, cx: &App) -> bool {
        // The pill has the message's sending held: another question waits for it.
        self.assistant_held.is_none()
            && self
                .assistant_window
                .is_some_and(|handle| handle.read(cx).is_ok())
    }

    /// The user brought Nimbra forward while an assistant's question is up: the question
    /// takes the keyboard, once. It never does by itself (`send_window`).
    pub(super) fn question_takes_keys(&self, cx: &mut Context<Self>) {
        if let Some(handle) = self.assistant_window.filter(|_| self.assistant_asking(cx)) {
            cx.defer(move |cx| {
                handle
                    .update(cx, |question, window, cx| question.take_keys(window, cx))
                    .ok();
            });
        }
    }

    /// A question is up in its window: the command palette then offers to answer it, the
    /// keyboard's way to it with Nimbra in front already.
    pub(super) fn question_waits(&self) -> bool {
        self.assistant_window.is_some() && self.assistant_held.is_none()
    }

    /// The user asked for the question in the palette: it takes the keyboard, each time.
    pub(super) fn answer_question(&self, cx: &mut Context<Self>) {
        if let Some(handle) = self.assistant_window.filter(|_| self.question_waits()) {
            cx.defer(move |cx| {
                handle
                    .update(cx, |question, window, cx| question.give_keys(window, cx))
                    .ok();
            });
        }
    }

    /// Asks in a small window over the app the user is in. Whether it could.
    fn ask_in_window(&mut self, send: Arc<AssistantSend>, cx: &mut Context<Self>) -> bool {
        let place = send_window::Place::at_pointer(cx);
        let this = cx.weak_entity();
        // Not held on to: the window closing drops the question, which is its no.
        let asked = Arc::downgrade(&send);
        let tell: send_window::Tell = Rc::new(move |did, window, cx| {
            this.update(cx, |this, cx| {
                this.close_question(window, cx);
                let Some(send) = asked.upgrade() else {
                    return;
                };
                match did {
                    send_window::Did::Send => this.send_for_assistant(send, Some(place), cx),
                    send_window::Did::Edit => {
                        this.edit_for_assistant(send, cx);
                        cx.activate(true);
                        cx.defer(crate::show_main_window);
                    }
                    send_window::Did::Cancel | send_window::Did::Undo => {}
                }
                cx.notify();
            })
            .ok();
        });
        let (answer, until) = (send.answer.clone(), send.until);
        let opened = send_window::ask(send, place, self.draft_room(), tell, cx);
        let Ok(handle) = opened else {
            return false;
        };
        self.assistant_window = Some(handle);
        self.close_unanswered(
            answer,
            until,
            move |this, cx| this.close_question(handle, cx),
            cx,
        );
        true
    }

    /// The user pressed something in the emails an assistant shows (`mcp::choices`): the
    /// small window asks, and only a yes there does it. Letting a sender in or blocking them
    /// is done here; the server does the rest.
    pub(super) fn ask_about_mail_for_assistant(
        &mut self,
        asked: crate::mcp::choices::ChoiceAsked,
        cx: &mut Context<Self>,
    ) {
        use crate::mcp::choices::Choice;
        let no = |why: &str| Err(why.to_string());
        if self.is_demo() {
            let _ = asked.answer.send(no("Nimbra is showing sample mail"));
            return;
        }
        if !send_window::on() {
            let _ = asked.answer.send(no("Do it in Nimbra on this computer"));
            return;
        }
        if asked.answer.is_canceled() || std::time::Instant::now() >= asked.until {
            return;
        }
        // Behind the pill of a message on its way, as for a send.
        if self.assistant_held.is_some() {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                this.update(cx, |this, cx| this.ask_about_mail_for_assistant(asked, cx))
                    .ok();
            })
            .detach();
            return;
        }
        if self.asking(cx) {
            let _ = asked.answer.send(no("Nimbra is asking you something else"));
            return;
        }
        let sender = asked.people.first().map(|(_, address)| address.clone());
        let (Choice::LetIn, Some(address)) = (&asked.choice, sender) else {
            return self.ask_choice_in_window(asked, cx);
        };
        // The checks first: a warning is there as the question opens, as over the list.
        let account = asked.account.clone();
        let then = move |this: &mut Self,
                         found: Option<crate::mcp::choices::ChoiceWarning>,
                         cx: &mut Context<Self>| {
            let mut asked = asked;
            asked.warning = found
                .into_iter()
                .chain(asked.warning)
                .max_by_key(|warning| warning.strong);
            if this.asking(cx) || this.assistant_held.is_some() {
                let _ = asked.answer.send(no("Nimbra is asking you something else"));
                return;
            }
            this.ask_choice_in_window(asked, cx);
        };
        self.with_sender_warning(&account, &address, then, cx);
    }

    fn ask_choice_in_window(
        &mut self,
        asked: crate::mcp::choices::ChoiceAsked,
        cx: &mut Context<Self>,
    ) {
        use crate::mcp::choices::Choice;
        let choice = Arc::new(super::AssistantChoice {
            choice: asked.choice,
            account: asked.account,
            emails: asked.emails,
            people: asked.people,
            warning: asked.warning,
            until: asked.until,
            answer: Answer::new(asked.answer),
        });
        let place = send_window::Place::at_pointer(cx);
        let this = cx.weak_entity();
        // Not held on to: the window closing drops the question, which is its no.
        let asked = Arc::downgrade(&choice);
        let tell: send_window::Tell = Rc::new(move |did, window, cx| {
            this.update(cx, |this, cx| {
                this.close_question(window, cx);
                let Some(asked) = asked.upgrade() else {
                    return;
                };
                if did != send_window::Did::Send || !asked.answer.wanted(asked.until) {
                    return;
                }
                let let_in = asked.choice == Choice::LetIn;
                if (let_in || asked.choice == Choice::Block)
                    && let Some((name, address)) = asked.people.first()
                {
                    let address = mail::address_of(address).trim().to_lowercase();
                    let answer = asked.answer.clone();
                    let tell = move |done| answer.give(done);
                    let name = short(name, 40);
                    this.answer_and_tell(&asked.account, &address, &name, let_in, tell, cx);
                    return;
                }
                asked.answer.give(Ok(()));
                cx.notify();
            })
            .ok();
        });
        let (answer, until) = (choice.answer.clone(), choice.until);
        let Ok(handle) = send_window::ask_choice(choice, place, tell, cx) else {
            return;
        };
        self.assistant_window = Some(handle);
        self.close_unanswered(
            answer,
            until,
            move |this, cx| this.close_question(handle, cx),
            cx,
        );
    }

    /// Closes a question (`close`) once the assistant has stopped waiting for its answer, at
    /// `until` at the latest: a yes after it would do nothing.
    pub(super) fn close_unanswered<T: Send + 'static>(
        &self,
        answer: Answer<T>,
        until: std::time::Instant,
        close: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let left = until.saturating_duration_since(std::time::Instant::now());
        // Without the answer itself: the question closed drops it, its no.
        let given_up = Box::pin(answer.given_up());
        cx.spawn(async move |this, cx| {
            let late = cx.background_executor().timer(left);
            futures::future::select(given_up, late).await;
            this.update(cx, |this, cx| {
                close(this, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Closes this window of a question or pill, never one opened since.
    fn close_question(
        &mut self,
        handle: gpui::WindowHandle<send_window::SendWindow>,
        cx: &mut Context<Self>,
    ) {
        if self.assistant_window == Some(handle) {
            self.assistant_window = None;
            cx.defer(move |cx| remove_popup(handle, cx));
        }
    }

    fn close_assistant_window(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.assistant_window {
            self.close_question(handle, cx);
        }
    }

    /// The pill that counts down to an assistant's message going, where the question was.
    fn count_down_in_window(
        &mut self,
        hold: Duration,
        place: send_window::Place,
        cx: &mut Context<Self>,
    ) {
        let this = cx.weak_entity();
        let tell: send_window::Tell = Rc::new(move |_, _, cx| {
            this.update(cx, |this, cx| this.undo_assistant_send(cx))
                .ok();
        });
        self.assistant_window = send_window::leaving(hold, place, tell, cx).ok();
    }

    /// Sends the assistant's message that waits, without the rest of its Undo delay.
    fn send_held_now(&mut self, cx: &mut Context<Self>) {
        let Some(held) = self.assistant_held.take() else {
            return;
        };
        self.update_sending_toast(held.serial, |toast| toast.can_undo = false, cx);
        if held.place.is_some() {
            self.close_assistant_window(cx);
        }
        let mut sends = self.sends.iter();
        if let Some(job) = sends.find(|j| j.composer == Some(held.serial)).cloned() {
            self.send_job(job, cx);
            held.ended.give(crate::mcp::SendEnded::Left);
        }
    }

    /// An assistant asks to make or delete a filter: it is shown, and only a yes does it.
    /// One question at a time, as for a send, and never in the sample mail.
    pub(super) fn ask_about_filter_for_assistant(
        &mut self,
        asked: crate::mcp::FilterAsked,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() || self.asking(cx) {
            let _ = asked.answer.send(false);
            return;
        }
        if asked.answer.is_canceled() || std::time::Instant::now() >= asked.until {
            return;
        }
        let filter = Arc::new(AssistantFilter {
            client: asked.client,
            email: asked.email,
            filter: asked.filter,
            delete: asked.delete,
            labels: asked.labels,
            until: asked.until,
            answer: Answer::new(asked.answer),
        });
        let (answer, until) = (filter.answer.clone(), filter.until);
        // Not held on to: closing the sheet drops the question, which is its no.
        let asked = Arc::downgrade(&filter);
        self.ask_in_sheet(Ask::FilterForAssistant(filter));
        self.close_unanswered(
            answer,
            until,
            move |this, _| {
                let still = matches!(&this.confirm, Some(Ask::FilterForAssistant(shown))
                    if std::ptr::eq(Arc::as_ptr(shown), asked.as_ptr()));
                if still {
                    this.confirm = None;
                }
            },
            cx,
        );
        // Nimbra may be behind the assistant's window, or Settings in front of the sheet's.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        cx.notify();
    }

    /// The user opens Nimbra from the emails shown in the conversation: on the inbox of the
    /// account shown there, or as it was.
    pub(super) fn open_for_assistant(&mut self, account: Option<String>, cx: &mut Context<Self>) {
        let known = account.filter(|id| self.settings.on_accounts().any(|a| a.id == *id));
        // A message being written is left alone.
        if let Some(id) = known
            && self.compose.is_none()
        {
            self.open_inbox_of(&id, cx);
        }
        // Nimbra may be behind the assistant's window, and its own closed.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        cx.notify();
    }

    /// The user opens an assistant's draft from the conversation: in the composer, from its
    /// account, or forward where it is open already.
    pub(super) fn open_draft_for_assistant(
        &mut self,
        asked: crate::mcp::OpenAsked,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo() || self.asking(cx) {
            let _ = asked.answer.send(Err(
                "Nimbra can't open it right now: look at what it is showing".into(),
            ));
            return;
        }
        // What the user is writing there is never put away for it.
        let held = self.draft_holder(&asked.account, &asked.draft.id).is_some();
        if !held && !self.draft_room() {
            let _ = asked.answer.send(Err(
                "Nimbra has something else open: finish or close it, then open this draft".into(),
            ));
            return;
        }
        let id = asked.draft.id.clone();
        let opened = if held {
            self.edit_draft(asked.draft, Some(asked.account), cx) // forward where it is
        } else {
            self.open_assistants_draft(asked.draft, asked.account, cx)
        };
        if opened && asked.edited {
            // Opening it changes nothing on the server.
            self.on_draft(&id, cx, |this, _| this.composer_unsaved());
        }
        // Nimbra may be behind the assistant's window, and its own closed.
        cx.activate(true);
        cx.defer(crate::show_main_window);
        // Open there already, as it is there: forward is all that was asked, unless there
        // were changes to bring.
        let _ = asked.answer.send(if opened || !asked.edited {
            Ok(())
        } else {
            Err(
                "Nimbra has this draft open or on its way already: your changes are still here"
                    .into(),
            )
        });
        cx.notify();
    }

    /// The user chose to edit an assistant's message: it opens in the composer from its
    /// account, and the assistant hears it was not sent (the user sends it, or not).
    pub(super) fn edit_for_assistant(&mut self, send: Arc<AssistantSend>, cx: &mut Context<Self>) {
        if !self.may_edit(&send, cx) {
            return;
        }
        let client = self.client_for(Some(&send.account));
        let Some(client) = client.filter(|_| !self.no_network) else {
            return self.edit_read(send, Err(anyhow::anyhow!("offline")), cx);
        };
        // It may have changed since the question was asked: what is there now is never saved
        // over with what was read then.
        self.assistant_checking = true;
        cx.spawn(async move |this, cx| {
            let id = send.draft.id.clone();
            let now = cx
                .background_executor()
                .spawn(async move { client.draft(&id) })
                .await;
            this.update(cx, |this, cx| {
                this.assistant_checking = false;
                if this.may_edit(&send, cx) {
                    this.edit_read(send, now, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the draft can open for `edit_for_assistant`: something else may have been
    /// opened there since the question came. Both the user and who asked are told.
    fn may_edit(&mut self, send: &AssistantSend, cx: &mut Context<Self>) -> bool {
        let held = self.draft_holder(&send.account, &send.draft.id).is_some();
        let may = held || self.draft_room();
        if !may {
            send.answer.give(Err(
                "Not sent: the user wants to edit it, but is writing another message in Nimbra. The draft is as it was.".into(),
            ));
            self.tell(t!("app-assistant-edit-busy"));
            cx.notify();
        }
        may
    }

    /// `edit_for_assistant`, with its draft read again (`now`).
    fn edit_read(
        &mut self,
        send: Arc<AssistantSend>,
        now: anyhow::Result<mail::Draft>,
        cx: &mut Context<Self>,
    ) {
        const OPENED: &str = "Not sent: the user opened the message in Nimbra's composer to edit it and send it themselves.";
        let account = send.account.clone();
        // Taken up here meanwhile: forward where it is, as it is there.
        if self.draft_holder(&account, &send.draft.id).is_some() {
            send.answer.give(Err(OPENED.into()));
            self.edit_draft(copy_of(&send.draft), Some(account), cx);
            return;
        }
        let read = now.is_ok();
        match now {
            Err(error) if mail::is_gone(&error) => {
                send.answer.give(Err(
                    "Not sent: the draft is gone, sent or deleted since the user was asked.".into(),
                ));
                self.tell(t!("mcp-view-gone"));
            }
            Ok(now) if crate::mcp::says(&now) != send.was => {
                send.answer.give(Err(
                    "Not sent: the draft had changed since the user was asked. The user opened the message in Nimbra's composer as it is now.".into(),
                ));
                if self.open_assistants_draft(now, account, cx) && send.edited {
                    self.tell(t!("app-assistant-edit-changed"));
                }
            }
            _ => {
                send.answer.give(Err(OPENED.into()));
                let opened = self.open_assistants_draft(copy_of(&send.draft), account, cx);
                if opened && send.edited {
                    self.on_draft(&send.draft.id, cx, |this, cx| match read {
                        // Saved as any change made there.
                        true => this.composer_changed(cx),
                        // Not by itself, over a draft that couldn't be read.
                        false => this.composer_unsaved(),
                    });
                }
            }
        }
        cx.notify();
    }

    /// Runs `f` with the composer of the draft `id` in use, if one has it.
    fn on_draft(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Self, &mut Context<Self>),
    ) {
        let mut open = self.composers();
        let its = open.find(|c| c.draft_id.as_deref() == Some(id));
        let serial = its.map(|c| c.serial);
        drop(open);
        if let Some(serial) = serial {
            self.on_serial(serial, cx, f);
        }
    }

    /// The user said yes to an assistant's message: it goes out as anything written here
    /// does, after the undo delay (Undo or Z stops it, and it stays in Drafts), and is kept
    /// on disk until it has gone. Its account need not be the one shown.
    /// Asked in its own window (`send_window`), it counts down there, in `place`.
    pub(super) fn send_for_assistant(
        &mut self,
        send: Arc<AssistantSend>,
        place: Option<send_window::Place>,
        cx: &mut Context<Self>,
    ) {
        if !send.wanted() {
            return; // nobody waits for it any more
        }
        if self.taken_up(&send) {
            return;
        }
        if send.delete {
            // Who asked does it (`mcp::write`).
            return send.answer.give(Ok("Yes".into()));
        }
        let client = self.client_for(Some(&send.account));
        let Some(client) = client.filter(|_| !self.no_network) else {
            return self.queue_for_assistant(send, place, cx);
        };
        // The draft may have been changed and closed in Nimbra, or elsewhere, since the
        // question was asked: what goes is what the user said yes to, or nothing. One that
        // can't be read (the server isn't reached) goes to the outbox as anything sent
        // offline: a change made here meanwhile would still be here (`draft_holder`).
        self.assistant_checking = true;
        cx.spawn(async move |this, cx| {
            let id = send.draft.id.clone();
            let now = cx
                .background_executor()
                .spawn(async move { client.draft(&id).map(|d| crate::mcp::says(&d)) })
                .await;
            this.update(cx, |this, cx| {
                this.assistant_checking = false;
                let refused = |why: &str| send.answer.give(Err(why.into()));
                match now {
                    Ok(now) if now != send.was => refused(
                        "the draft has changed since the user was asked: read it again, then ask again",
                    ),
                    Err(error) if mail::is_gone(&error) => refused(
                        "the draft is gone: it was sent or deleted since the user was asked",
                    ),
                    _ if send.wanted() && !this.taken_up(&send) => {
                        this.queue_for_assistant(send, place, cx)
                    }
                    _ => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the user has taken up the draft themselves while the question was there (it
    /// would go twice, or be deleted under them): who asked is told.
    fn taken_up(&self, send: &AssistantSend) -> bool {
        let taken = self.leaving_later(&send.account).contains(&send.draft.id)
            || self.draft_holder(&send.account, &send.draft.id).is_some();
        if taken {
            send.answer.give(Err(
                "the user has opened or scheduled this draft in Nimbra since".into(),
            ));
        }
        taken
    }

    /// `send_for_assistant`, once its draft is known to be as it was: it is kept and waits
    /// out the undo delay.
    fn queue_for_assistant(
        &mut self,
        send: Arc<AssistantSend>,
        place: Option<send_window::Place>,
        cx: &mut Context<Self>,
    ) {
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
            send.ended.give(crate::mcp::SendEnded::Left);
            return;
        }
        // One waits at a time: the one before goes.
        self.send_held_now(cx);
        match place {
            Some(place) => self.count_down_in_window(hold, place, cx),
            None => self.offer_undo_for(
                t!("app-assistant-sending", name = short(&send.client, 30)),
                Some((serial, hold)),
                cx,
            ),
        }
        self.assistant_held = Some(AssistantHeld {
            serial,
            draft_id: send.draft.id.clone(),
            edited: send.edited,
            place,
            mark: self.undo_mark(), // after its own pill
            ended: send.ended.clone(),
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(hold).await;
            this.update(cx, |this, cx| {
                if this
                    .assistant_held
                    .as_ref()
                    .is_some_and(|h| h.serial == serial)
                {
                    this.send_held_now(cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Undo while an assistant's message waits: it isn't sent, and its draft stays, with
    /// what the user changed in the conversation.
    /// Whether there was one.
    pub(super) fn undo_assistant_send(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(held) = self.assistant_held.take() else {
            return false;
        };
        let serial = held.serial;
        let mut sends = self.sends.iter();
        if let Some(job) = sends.find(|j| j.composer == Some(serial)).cloned() {
            if held.edited && job.call_back() {
                self.save_unsent(job, held.ended, held.draft_id, cx);
            } else {
                self.sends.retain(|j| !Arc::ptr_eq(j, &job));
                job.forget();
                held.ended.give(crate::mcp::SendEnded::Back(held.draft_id));
            }
        }
        match held.place {
            // Said where Undo was, not in the main window, which may be behind.
            Some(place) => {
                self.close_assistant_window(cx);
                cx.defer(move |cx| send_window::unsent(place, cx));
            }
            None => {
                // The pill may be something else's by now.
                if self.undo_sending == Some(serial) {
                    self.close_undo(cx);
                }
                self.notice = Some(t!("app-assistant-unsent"));
            }
        }
        cx.notify();
        true
    }

    /// Puts an assistant's message called back over its draft (`draft_id`). It stays in
    /// `sends` until that works, so nothing else opens or sends the draft; when the server
    /// isn't there, it waits with the other messages called back (`cancel_mail`).
    fn save_unsent(
        &mut self,
        job: Arc<Job>,
        ended: Answer<crate::mcp::SendEnded>,
        draft_id: String,
        cx: &mut Context<Self>,
    ) {
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let saving = job.clone();
            let (before, saved) = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    // Never sent by a later run, whatever becomes of the save.
                    saving.keep_called_back();
                    (saving.mail().0, saving.save_draft())
                })
                .await;
            this.update(cx, |this, cx| {
                let now = saved.as_ref().ok().cloned().unwrap_or(draft_id);
                let waits = saved.as_ref().is_err_and(draft_waits);
                this.drafts_went(vec![(job.clone(), before, saved)], cx);
                if waits && this.sends.iter().any(|j| Arc::ptr_eq(j, &job)) {
                    this.queue.push(job);
                    this.retry_waiting(cx);
                }
                ended.give(crate::mcp::SendEnded::Back(now));
                cx.notify();
            })
            .ok();
        })
        .detach();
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_that_comes_back_keeps_only_the_bcc_recipients_not_sent_theirs() {
        let all = ["ana@x.test", "Ben <ben@x.test>", "carl@x.test"].map(String::from);
        let left = |bcc: &str| {
            let mut chips = all.to_vec();
            still_to_send(&mut chips, bcc);
            chips
        };
        assert_eq!(left("Ana@x.test, ben@x.test, carl@x.test"), all);
        assert_eq!(left("ben@x.test, carl@x.test"), all[1..]);
        assert!(left("").is_empty());
    }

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
    fn what_is_wrong_with_the_recipients_is_said_by_the_app() {
        let to = |to: &str, bcc: &str| mail::Outgoing {
            to: to.into(),
            bcc: bcc.into(),
            ..Default::default()
        };
        // Whatever the engine refuses, and nothing else.
        for (out, said) in [
            (to("", " , ;"), Some(t!("sending-no-recipient"))),
            (
                to("Mira <mira@example.com>; ana", ""),
                Some(t!("sending-wrong-address", address = "ana")),
            ),
            (
                to("mira@example.com", "x\u{202e}y"),
                Some(t!("sending-wrong-address", address = "xy")),
            ),
            (to("Mira <mira@example.com>", "ana@example.com"), None),
        ] {
            assert_eq!(out.recipients().is_err(), said.is_some());
            assert_eq!(recipients_problem(&out), said);
        }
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
        let due = due_now(&list, 1000);
        assert_eq!(ids(&due), ["early", "now"]);
        assert!(due_now(&list, 899).is_empty());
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
    fn a_server_goes_by_the_name_people_know() {
        for (host, name) in [
            ("imap.gmail.com", "Gmail"),
            ("SMTP.gmail.com", "Gmail"),
            ("outlook.office365.com", "Outlook"),
            ("imap.mail.me.com", "iCloud"),
            ("imap.notgmail.com", "imap.notgmail.com"),
            ("mail.example.com", "mail.example.com"),
        ] {
            assert_eq!(server_name(host), name);
        }
        assert_eq!(Unreached::of(&anyhow::anyhow!("no")), None);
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

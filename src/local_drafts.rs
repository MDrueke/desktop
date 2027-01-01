//! Drafts kept on this computer while their server can't take them (offline, or no answer).
//! One that is closed waits in the queue messages wait in (`outgoing.rs`), as a job on disk,
//! and is saved again until the server has it. It is listed in Drafts meanwhile, and Edit
//! draft makes its composer again from that job. One still open is written down too, so a
//! crash can't lose it, and is saved again by its own composer.

use super::composer::Composer;
use super::outgoing::ToDrafts;
use super::*;
use nimbra_core::sending::QueuedMail;

/// A closed draft its server has not taken yet.
pub(super) struct LocalDraft {
    pub(super) job: Arc<Job>,
    /// The composer it was closed from, by which its conversation shows it (`on_its_way`).
    pub(super) serial: u64,
    /// Its row in Drafts, by id, and whether that was made up for it.
    pub(super) row: String,
    pub(super) made_up: bool,
    /// The conversation it is a reply in.
    pub(super) thread: Option<String>,
    /// Why the server said no to it: it is kept, and not saved again by itself.
    pub(super) refused: Option<SharedString>,
    /// Deleted in Drafts, while Undo can still bring it back.
    pub(super) trashed: bool,
}

/// Splits a draft's text into what was written and the earlier message it quotes, as the
/// engine does for a draft read from its server.
fn split_quote(text: &str) -> (String, Option<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let Some(mut start) = lines.iter().position(|line| {
        let line = line.trim();
        line.starts_with('>')
            || (line.starts_with("On ") && line.ends_with("wrote:"))
            || line.contains("Forwarded message")
            || line.starts_with("-----Original Message")
    }) else {
        return (text.trim_end().to_string(), None);
    };
    // "Ana wrote:" goes with its quote, also when "On …" is on the line above it.
    let above = lines[..start]
        .iter()
        .rposition(|line| !line.trim().is_empty());
    if let Some(last) = above.filter(|at| lines[*at].trim_end().ends_with("wrote:")) {
        let wrapped = last > 0 && lines[last - 1].trim_start().starts_with("On ");
        start = if wrapped { last - 1 } else { last };
    }
    let join = |part: &[&str]| part.join("\n").trim_end().to_string();
    let quoted = Some(join(&lines[start..])).filter(|q| !q.is_empty());
    (join(&lines[..start]), quoted)
}

/// `outgoing` as the draft it would be read back as from its server.
pub(super) fn as_draft(id: Option<String>, outgoing: &mail::Outgoing) -> mail::Draft {
    // Written here, its quote is in a block of its own. `editor::draft_parts` also finds the
    // quotes of other apps, by their look, and would take a line typed with ">" for one.
    let html_quotes = |html: &String| nimbra_core::composing::own_html(html).is_some();
    // A formatted one says itself whether it quotes: a line typed with ">" is not a quote.
    let quotes = outgoing.html.as_ref().is_none_or(html_quotes);
    let (body, quoted) = if quotes {
        split_quote(&outgoing.body)
    } else {
        (outgoing.body.clone(), None)
    };
    let thread = outgoing.reply.as_ref().map(|r| r.thread_id.clone());
    mail::Draft {
        id: id.unwrap_or_default(),
        thread_id: thread.unwrap_or_default(),
        from: outgoing.from.clone(),
        to: outgoing.to.clone(),
        cc: outgoing.cc.clone(),
        bcc: outgoing.bcc.clone(),
        attachments: outgoing.kept.clone(),
        subject: outgoing.subject.clone(),
        body,
        quoted,
        html: outgoing.html.clone(),
        reply: outgoing.reply.clone(),
        protection: outgoing.protection,
    }
}

/// Deletes from its server a draft that was discarded here. Not reached, it is noted on disk
/// and deleted at the next launch (`PickUp::Discard`).
fn delete_draft(
    job: &Arc<Job>,
    id: String,
    client: Arc<mail::Client>,
    store: Option<Arc<crate::store::Store>>,
) {
    let mail = QueuedMail {
        draft_id: Some(id),
        outgoing: Default::default(),
    };
    let serial = job.composer.unwrap_or_default();
    let account = job.account.clone();
    if let Ok(gone) = Job::unfinished(account, serial, client, store, mail, Stage::Discarded) {
        gone.keep();
        gone.discard();
    }
}

impl Nimbra {
    fn job_at(&self, job: &Arc<Job>) -> Option<usize> {
        self.local_drafts
            .iter()
            .position(|d| Arc::ptr_eq(&d.job, job))
    }

    /// The closed draft kept here that row `m` of Drafts is.
    fn local_at(&self, m: &Mail) -> Option<usize> {
        let id = m.id.as_deref()?;
        self.local_row(id, self.account_of(m))
    }

    /// The closed draft kept here that composer `serial` left, not deleted.
    pub(super) fn local_by(&self, serial: u64) -> Option<usize> {
        let its = |d: &LocalDraft| !d.trashed && d.serial == serial;
        self.local_drafts.iter().position(its)
    }

    /// Lets go of the closed draft kept here that composer `serial` left, deleted or about
    /// to be. Whether there was one.
    pub(super) fn drop_local_by(&mut self, serial: u64, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.local_drafts.iter().position(|d| d.serial == serial) else {
            return false;
        };
        let (draft, _) = self.take_local(at);
        self.drop_local(draft, cx);
        true
    }

    fn local_row(&self, id: &str, account: &str) -> Option<usize> {
        self.local_drafts
            .iter()
            .position(|d| !d.trashed && d.row == id && d.job.account == account)
    }

    /// The closed draft kept here that Edit draft on row `m` opens: that row of Drafts, or a
    /// reply in its conversation.
    pub(super) fn local_to_edit(&self, m: &Mail) -> Option<usize> {
        if self.in_drafts() {
            return self.local_at(m);
        }
        let thread = mail::thread_of_row(m.id.as_deref()?);
        let account = self.account_of(m);
        let its = |d: &LocalDraft| {
            !d.trashed
                && d.job.account == account
                && d.thread.as_deref().map(mail::thread_of_row) == Some(thread)
        };
        self.local_drafts.iter().rposition(its)
    }

    /// Whether row `m` (in Drafts) is a draft its server has not taken yet, open or closed.
    pub(super) fn kept_locally(&self, m: &Mail) -> bool {
        let account = self.account_of(m);
        let shown = self.account_id.as_str();
        self.local_at(m).is_some()
            || self.composers().any(|c| {
                c.local
                    && c.listed_as.is_some()
                    && c.listed_as == m.id
                    && c.account.as_deref().unwrap_or(shown) == account
            })
    }

    /// Whether row `m`'s conversation has a reply written here that its server has not taken
    /// yet, open or closed.
    pub(super) fn local_draft_in(&self, m: &Mail) -> bool {
        let Some(id) = m.id.as_deref() else {
            return false;
        };
        let thread = mail::thread_of_row(id);
        let account = self.account_of(m);
        let shown = self.account_id.as_str();
        let closed = self.local_drafts.iter().any(|d| {
            !d.trashed
                && d.job.account == account
                && d.thread.as_deref().map(mail::thread_of_row) == Some(thread)
        });
        closed
            || self.composers().any(|c| {
                c.local
                    && c.account.as_deref().unwrap_or(shown) == account
                    && c.draft_thread()
                        .is_some_and(|t| mail::thread_of_row(&t) == thread)
            })
    }

    /// Whether Drafts of the account shown, or of every one, has a closed draft kept here.
    pub(super) fn lists_local(&self) -> bool {
        self.local_drafts.iter().any(|d| !d.trashed)
    }

    /// Writes composer `serial`'s draft, as it is now, to this computer's store in place of
    /// the copy written before: that one goes once the new one is there. The same job while
    /// nothing changed. `None` with no connection to save it through.
    pub(super) fn write_local(&mut self, serial: u64, cx: &mut Context<Self>) -> Option<Arc<Job>> {
        let shown = self.account_id.clone();
        let composer = self.composer_mut(serial)?;
        let from = composer.account.clone();
        let account = from.clone().unwrap_or(shown);
        let (edits, draft_id) = (composer.edits, composer.draft_id.clone());
        let old = composer.local_job.clone();
        if let Some(job) = &old
            && composer.local_edits == edits
            && job.stage() == Stage::Writing
            && job.account == account
            && job.mail().0 == draft_id
        {
            return old;
        }
        let outgoing = composer.outgoing(cx);
        let outgoing = super::composer::sent_as(&self.settings.accounts, &account, outgoing);
        let client = self.client_for(from.as_deref())?;
        let store = self.store_of(&account);
        let mail = QueuedMail { draft_id, outgoing };
        let job = Job::unfinished(account, serial, client, store, mail, Stage::Writing).ok()?;
        let composer = self.composer_mut(serial)?;
        composer.local_job = Some(job.clone());
        composer.local_edits = edits;
        let (writing, working) = (job.clone(), self.writes.begin());
        cx.background_executor()
            .spawn(async move {
                let _working = working;
                if writing.keep()
                    && let Some(old) = old
                {
                    old.forget();
                }
            })
            .detach();
        Some(job)
    }

    /// The save of composer `serial`, closed, did not reach its server (`error`): its draft
    /// waits with the messages that wait to go, and its composer is let go.
    pub(super) fn wait_as_job(
        &mut self,
        serial: u64,
        error: &anyhow::Error,
        cx: &mut Context<Self>,
    ) {
        if let Some(job) = self.keep_here(serial, None, cx) {
            self.wait_for_server(job, error, cx);
        }
    }

    /// The draft of composer `serial`, closed, was refused by its server (`why`), and
    /// another message is open where it would come back to say so: kept in Drafts on this
    /// computer, where it says why when it is opened.
    pub(super) fn keep_refused(&mut self, serial: u64, why: SharedString, cx: &mut Context<Self>) {
        if let Some(job) = self.keep_here(serial, Some(why), cx)
            && let Some(at) = self.job_at(&job)
        {
            let row = self.local_drafts[at].row.clone();
            self.pending.hold(View::Drafts, &job.account, &row);
        }
        cx.notify();
    }

    /// Lets the closed composer `serial` go, its draft kept on this computer and listed in
    /// Drafts (`refused`: why its server said no). `None` when there is no connection to
    /// save it through: it stays parked, and is saved once its account connects
    /// (`save_waiting_drafts`).
    fn keep_here(
        &mut self,
        serial: u64,
        refused: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Option<Arc<Job>> {
        let unlisted = |c: &mut Composer| c.listed_as.is_none();
        if self.composer_mut(serial).is_some_and(unlisted) {
            self.show_in_drafts(serial, cx);
        }
        let job = self.write_local(serial, cx)?;
        let at = self.parked.iter().position(|(_, c)| c.serial == serial)?;
        let (_, composer) = self.parked.remove(at);
        self.local_drafts.push(LocalDraft {
            job: job.clone(),
            serial,
            row: composer.listed_as.clone().unwrap_or_default(),
            made_up: composer.listed_new,
            thread: composer.draft_thread(),
            refused,
            trashed: false,
        });
        self.keep_replaced(composer);
        Some(job)
    }

    /// Puts `job` with what waits for its account's server, which was not reached (`error`).
    fn wait_for_server(&mut self, job: Arc<Job>, error: &anyhow::Error, cx: &mut Context<Self>) {
        self.requeue(&job);
        // Another account's is saved at its next check (`catch_up_away`).
        if job.account != self.account_id {
            return;
        }
        self.heard_why(&job.account, error);
        if error.is::<mail::Offline>() {
            self.went_offline(cx);
        } else {
            self.retry_waiting(cx);
        }
    }

    /// Back among what waits, its row in Drafts shown for as long as it does.
    fn requeue(&mut self, job: &Arc<Job>) {
        if let Some(at) = self.job_at(job) {
            let row = self.local_drafts[at].row.clone();
            self.pending.hold(View::Drafts, &job.account, &row);
        }
        for list in [&mut self.sends, &mut self.queue] {
            if !list.iter().any(|j| Arc::ptr_eq(j, job)) {
                list.push(job.clone());
            }
        }
    }

    fn unqueue(&mut self, job: &Arc<Job>) {
        self.sends.retain(|j| !Arc::ptr_eq(j, job));
        self.queue.retain(|j| !Arc::ptr_eq(j, job));
    }

    /// A draft an earlier run left on disk (`Stage::Writing`): shown in Drafts, and in its
    /// conversation, at once, while it is saved.
    pub(super) fn pick_up_draft(&mut self, job: Arc<Job>, why: String, cx: &mut Context<Self>) {
        self.composer_serial += 1;
        let serial = self.composer_serial;
        let (draft_id, outgoing) = job.mail();
        let account = job.account.clone();
        let listed = draft_id
            .as_ref()
            .and_then(|_| self.draft_row_like(&account, &outgoing));
        let made_up = listed.is_none();
        let row = listed.unwrap_or_else(|| format!("{}{serial}", super::composer::MADE_UP));
        let reply = outgoing.reply.as_ref();
        let thread = reply.map(|r| r.thread_id.clone());
        self.local_drafts.push(LocalDraft {
            job: job.clone(),
            serial,
            row: row.clone(),
            made_up,
            thread: thread.clone().filter(|t| !t.is_empty()),
            refused: None,
            trashed: false,
        });
        if made_up {
            self.shift_counts(&account, &[("DRAFT".to_string(), 0, 1)]);
        }
        self.list_draft(
            super::composer::ListedDraft {
                serial,
                id: row.clone(),
                account: account.clone(),
                new: made_up,
                in_conversation: thread.is_some(),
                confirmed: false,
                kept: outgoing.kept.clone(),
            },
            &outgoing,
            cx,
        );
        self.pending.hold(View::Drafts, &account, &row);
        if let Some(thread) = thread.filter(|t| !t.is_empty()) {
            let text = as_draft(None, &outgoing).body;
            self.show_reply(
                super::outgoing::ItsReply {
                    answers: (account, thread),
                    serial,
                    text,
                    has_draft: draft_id.is_some(),
                    saving: false,
                    saved_messages: Vec::new(),
                    kept: outgoing.kept.clone(),
                },
                (*outgoing).clone(),
                true,
                cx,
            );
        }
        self.local_asked.push((job.clone(), false));
        cx.spawn(async move |this, cx| {
            let saving = job.clone();
            let (before, saved) = cx
                .background_executor()
                .spawn(async move { (saving.mail().0, saving.save_draft()) })
                .await;
            this.update(cx, |this, cx| {
                let here = this
                    .job_at(&job)
                    .is_some_and(|at| !this.local_drafts[at].trashed);
                let said = match &saved {
                    _ if !here => None,
                    Ok(_) => Some(t!("sending-why-in-drafts", why = why)),
                    Err(error) if super::outgoing::draft_waits(error) => {
                        this.wait_for_server(job.clone(), error, cx);
                        Some(t!("sending-why-saved-locally", why = why))
                    }
                    Err(_) => None, // said by `local_went`
                };
                this.drafts_went(vec![(job.clone(), before, saved)], cx);
                this.drafts_answered(std::slice::from_ref(&job), cx);
                if let Some(said) = said {
                    this.tell_failure(said);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Takes the closed draft at `at` out of what waits, and whether a save of it is on its
    /// way at this moment.
    fn take_local(&mut self, at: usize) -> (LocalDraft, bool) {
        let draft = self.local_drafts.remove(at);
        self.unqueue(&draft.job);
        let asked = self.is_asked(&draft.job);
        (draft, asked)
    }

    fn is_asked(&self, job: &Arc<Job>) -> bool {
        self.local_asked.iter().any(|(j, _)| Arc::ptr_eq(j, job))
    }

    /// Edit draft on a closed draft kept here: its composer, made from what is on disk as it
    /// would be from the server's copy.
    pub(super) fn open_local(&mut self, at: usize, in_window: bool, cx: &mut Context<Self>) {
        let shown = self.shown_draft();
        let (draft, asked) = self.take_local(at);
        let (draft_id, outgoing) = draft.job.mail();
        let account = draft.job.account.clone();
        let opening = as_draft(draft_id.clone(), &outgoing);
        let body = opening.body.clone();
        if !self.edit_draft(opening, Some(account.clone()), cx) {
            let (job, waits) = (draft.job.clone(), draft.refused.is_none());
            self.local_drafts.push(draft);
            if waits {
                self.requeue(&job);
            }
            return;
        }
        if !in_window {
            self.dock_draft(&draft.row, &account, shown);
        }
        self.drop_on_its_way(draft.serial, cx);
        if let Some(replaced) = &mut self.replaced
            && replaced.serial == draft.serial
        {
            replaced.kept = None;
        }
        if let Some(composer) = &mut self.compose {
            // What its editor has once it is shown, so that a save before then has the text.
            if let Some(html) = composer.load.clone() {
                composer.html = html;
            }
            composer.text = match (&composer.signature, body.rsplit_once("\n\n-- \n")) {
                (Some(_), Some((own, _))) => own.to_string(),
                _ => body,
            };
            composer.files = outgoing.files.clone();
            composer.draft_id = draft_id.clone();
            composer.listed_as = Some(draft.row);
            composer.listed_new = draft.made_up;
            // Not on the server: unsaved until a save gets through.
            composer.edits = composer.saved_edits + 1;
            composer.saved = false;
            composer.save_failed = draft.refused.is_some();
            composer.local = draft.refused.is_none();
            composer.error = draft.refused;
            composer.local_edits = composer.edits;
            composer.local_job = Some(draft.job);
            // Its answer goes to this composer (`drafts_went`).
            composer.saving = asked;
        }
        if let Some(id) = &draft_id {
            self.opening_scheduled_draft(&account, id);
        }
        if in_window {
            self.detach_compose(cx);
        }
        self.retry_local_later(cx);
        cx.notify();
    }

    /// Undo brings back the composer `serial`, whose draft waits here since: it is that
    /// composer's again.
    pub(super) fn take_back_local(&mut self, serial: u64) {
        let Some(at) = self.local_drafts.iter().position(|d| d.serial == serial) else {
            return;
        };
        let (draft, asked) = self.take_local(at);
        if let Some(composer) = self.composer_mut(serial) {
            composer.local_job = Some(draft.job);
            composer.saving = asked;
        }
    }

    /// The jobs of `queue` for Drafts are being saved now, if the server answers.
    pub(super) fn drafts_asked(&mut self, queue: &[Arc<Job>]) {
        let writing = queue.iter().filter(|job| job.stage() == Stage::Writing);
        self.local_asked.extend(writing.map(|j| (j.clone(), false)));
    }

    /// The composer a draft kept here was opened in while a save of it was on its way, with
    /// the edits that save has.
    fn opened_meanwhile(&self, job: &Arc<Job>) -> Option<(u64, u64)> {
        self.composers()
            .chain(self.parked.iter().map(|(_, c)| c))
            .find(|c| c.local_job.as_ref().is_some_and(|j| Arc::ptr_eq(j, job)))
            .map(|c| (c.serial, c.local_edits))
    }

    /// The answer to a save of a draft kept here (`outgoing::drafts_went`). Gives it back
    /// when it is not one, or waits on.
    pub(super) fn local_went(
        &mut self,
        went: ToDrafts,
        cx: &mut Context<Self>,
    ) -> Option<ToDrafts> {
        let (job, before, saved) = went;
        let asked = self
            .local_asked
            .iter()
            .position(|(j, _)| Arc::ptr_eq(j, &job));
        let trashed = asked.is_some_and(|at| self.local_asked.remove(at).1);
        if trashed {
            // Deleted while it was being saved: what that save made goes too.
            let client = self.client_for(Some(&job.account));
            if let (Ok(id), Some(client)) = (saved, client) {
                let (store, working) = (self.store_of(&job.account), self.writes.begin());
                cx.background_executor()
                    .spawn(async move {
                        let _working = working;
                        delete_draft(&job, id, client, store);
                    })
                    .detach();
            }
            return None;
        }
        if let Some((serial, edits)) = self.opened_meanwhile(&job) {
            let Some(client) = self.client_for(Some(&job.account)) else {
                if let Some(composer) = self.composer_mut(serial) {
                    composer.saving = false;
                }
                return None;
            };
            let saved = saved.map(|id| mail::SavedDraft {
                id,
                message_id: String::new(),
                thread_id: String::new(),
            });
            let saved_in = (job.account.clone(), client);
            self.composer_saved(serial, edits, false, saved, saved_in, cx);
            return None;
        }
        let Some(at) = self.job_at(&job) else {
            return Some((job, before, saved));
        };
        match saved {
            Ok(now) => {
                let (draft, _) = self.take_local(at);
                self.pending.forget(View::Drafts, &job.account, &draft.row);
                self.tally.touch(&job.account);
                self.drafts_saved_over();
                self.draft_kept(draft.serial, Vec::new(), cx);
                self.draft_resaved(&job.account, before.as_deref(), &now, cx);
                self.drafts_changed(&job.account, cx);
                // Its row showed what was written: read as the server has it now.
                let open = self.mails.get(self.selected);
                if self.in_drafts() && open.is_some_and(|m| m.id.as_ref() == Some(&draft.row)) {
                    self.load_selected(cx);
                }
                None
            }
            Err(error) if super::outgoing::draft_waits(&error) => Some((job, before, Err(error))),
            // Saved the same way it would only fail again: it stays in Drafts, on disk, and
            // says why when it is opened.
            Err(error) => {
                let why = crate::app::error_text(&error);
                let refused = t!("compose-not-saved", error = why);
                self.unqueue(&job);
                self.local_drafts[at].refused = Some(refused.clone());
                let subject = short(&job.subject(), 40);
                self.tell_failure(t!(
                    "compose-needs-attention",
                    subject = subject,
                    error = refused.to_string()
                ));
                None
            }
        }
    }

    /// The saves of `jobs` are over: one opened meanwhile that got no answer (the server was
    /// not reached) is its composer's to save again.
    pub(super) fn drafts_answered(&mut self, jobs: &[Arc<Job>], cx: &mut Context<Self>) {
        for job in jobs {
            if self.is_asked(job)
                && (self.opened_meanwhile(job).is_some() || self.job_at(job).is_none())
            {
                let before = job.mail().0;
                self.local_went((job.clone(), before, Err(mail::Offline.into())), cx);
            }
            self.local_asked.retain(|(j, _)| !Arc::ptr_eq(j, job));
        }
    }

    /// Saves the open drafts kept here again every `RETRY_EVERY` (sooner when the network
    /// comes back), once their server answers, until it has them all. Asked first whether it
    /// answers: a save whose answer is lost can leave a copy there each time.
    pub(super) fn retry_local_later(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.local_retrying, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                let every = cx.background_executor().timer(crate::outbox::RETRY_EVERY);
                crate::integration::pause(every).await;
                let Ok(open) = this.update(cx, |this, _| {
                    let open = this.composers().filter(|c| c.local);
                    let open: Vec<_> = open.map(|c| (c.serial, c.account.clone())).collect();
                    this.local_retrying = !open.is_empty();
                    open.into_iter()
                        .map(|(serial, account)| (serial, this.client_for(account.as_deref())))
                        .collect::<Vec<_>>()
                }) else {
                    return;
                };
                if open.is_empty() {
                    return;
                }
                let answered: Vec<u64> = cx
                    .background_executor()
                    .spawn(async move {
                        let there = |client: &Arc<mail::Client>| client.profile().is_ok();
                        open.into_iter()
                            .filter(|(_, client)| client.as_ref().is_some_and(there))
                            .map(|(serial, _)| serial)
                            .collect()
                    })
                    .await;
                this.update(cx, |this, cx| {
                    for serial in answered {
                        this.save_composer(serial, false, cx);
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    /// `row` of `account` was deleted in Drafts, and Undo may bring it back: not saved
    /// meanwhile, or the server would have it again.
    pub(super) fn trash_local(&mut self, row: &str, account: &str) {
        let Some(at) = self.local_row(row, account) else {
            return;
        };
        let draft = &mut self.local_drafts[at];
        draft.trashed = true;
        let job = draft.job.clone();
        self.unqueue(&job);
    }

    /// Trash on a row made up for a closed draft kept here, and its Undo: the draft goes once
    /// the time for that is over. Whether the row at `index` is one.
    pub(super) fn sync_local(
        &mut self,
        index: usize,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mail) = self.mails.get(index).cloned() else {
            return false;
        };
        let (Some(row), account) = (mail.id.clone(), self.account_of(&mail).to_string()) else {
            return false;
        };
        let its = |d: &LocalDraft| d.made_up && d.row == row && d.job.account == account;
        if !self.local_drafts.iter().any(its) {
            return false;
        }
        match change {
            mail::Change::Trash => {
                self.pending.remove(View::Drafts, &account, &row);
                self.trash_local(&row, &account);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(UNDO_DELAY).await;
                    this.update(cx, |this, cx| {
                        if let Some(draft) = this.trashed_local(&row, &account) {
                            this.drop_local(draft, cx);
                        }
                    })
                    .ok();
                })
                .detach();
            }
            mail::Change::Untrash => {
                self.pending.forget(View::Drafts, &account, &row);
                self.untrash_local(&row, &account, Some(&mail), cx);
            }
            _ => {}
        }
        true
    }

    /// Undo of that: it waits again, `mail` its row in Drafts.
    pub(super) fn untrash_local(
        &mut self,
        row: &str,
        account: &str,
        listed: Option<&Mail>,
        cx: &mut Context<Self>,
    ) {
        let trashed = |d: &&mut LocalDraft| d.trashed && d.row == row && d.job.account == account;
        let Some(draft) = self.local_drafts.iter_mut().find(trashed) else {
            return;
        };
        draft.trashed = false;
        let (job, waits) = (draft.job.clone(), draft.refused.is_none());
        if let Some(mail) = listed.filter(|_| draft.made_up) {
            self.pending.add(View::Drafts, account, mail);
            self.pending.hold(View::Drafts, account, &draft.row);
        }
        if waits && job.stage() == Stage::Writing {
            self.requeue(&job);
            if account == self.account_id {
                self.retry_waiting(cx);
            }
        }
    }

    /// The time to undo that is over: the draft kept here for `row`, to let go of (`forget`)
    /// once the server's copy is gone.
    pub(super) fn trashed_local(&mut self, row: &str, account: &str) -> Option<LocalDraft> {
        let at = self
            .local_drafts
            .iter()
            .position(|d| d.trashed && d.row == row && d.job.account == account)?;
        Some(self.local_drafts.remove(at))
    }

    /// The server did not delete its copy of `draft`, which is in Drafts again: so are the
    /// edits kept here.
    pub(super) fn keep_trashed(&mut self, mut draft: LocalDraft) {
        draft.trashed = false;
        let (job, waits) = (draft.job.clone(), draft.refused.is_none());
        self.local_drafts.push(draft);
        if waits && job.stage() == Stage::Writing {
            self.requeue(&job);
        }
    }

    /// Lets go of a draft kept here that was deleted: from this computer, and from its server
    /// when that has an earlier version of it.
    pub(super) fn drop_local(&mut self, draft: LocalDraft, cx: &mut Context<Self>) {
        let job = draft.job;
        self.unqueue(&job);
        self.drop_on_its_way(draft.serial, cx);
        job.forget();
        // One on its way at this moment is deleted once it is answered (`local_went`).
        for (asked, trashed) in &mut self.local_asked {
            *trashed |= Arc::ptr_eq(asked, &job);
        }
        self.tally.touch(&job.account);
        let Some(id) = job.mail().0.filter(|_| !self.is_asked(&job)) else {
            return;
        };
        self.draft_used(&job.account, &id, cx);
        if let Some(client) = self.client_for(Some(&job.account)) {
            let (store, working) = (self.store_of(&job.account), self.writes.begin());
            cx.background_executor()
                .spawn(async move {
                    let _working = working;
                    delete_draft(&job, id, client, store);
                })
                .detach();
        }
    }

    /// Trash on a made-up row that is a closed draft kept here. Whether it was one.
    pub(super) fn trash_local_now(&mut self, row: &str, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.local_drafts.iter().position(|d| d.row == row) else {
            return false;
        };
        let (draft, _) = self.take_local(at);
        self.pending.forget(View::Drafts, &draft.job.account, row);
        self.drop_local(draft, cx);
        cx.notify();
        true
    }

    /// Quitting ends the time to undo a delete in Drafts: those kept here go now.
    pub(super) fn drop_trashed_locals(&mut self, cx: &mut Context<Self>) {
        while let Some(at) = self.local_drafts.iter().position(|d| d.trashed) {
            let draft = self.local_drafts.remove(at);
            let key = (draft.row.clone(), draft.job.account.clone());
            // The server's copy goes with `discard_listed_now` when it was deleted there.
            if draft.made_up || !self.discarding.contains(&key) {
                self.discarding.remove(&key);
                self.drop_local(draft, cx);
            } else {
                draft.job.forget();
            }
        }
    }

    /// Forgets the drafts kept here for `account`, on disk too: it is signed out or removed.
    pub(super) fn abandon_locals(&mut self, account: &str) {
        for draft in &self.local_drafts {
            if draft.job.account == account {
                draft.job.forget();
            }
        }
        let parked = self.parked.iter().map(|(_, c)| c.serial);
        let open: Vec<u64> = self.composers().map(|c| c.serial).chain(parked).collect();
        for serial in open {
            if let Some(composer) = self.composer_mut(serial)
                && composer
                    .local_job
                    .as_ref()
                    .is_some_and(|job| job.account == account)
            {
                composer.forget_local();
            }
        }
    }

    /// Stops looking after `account`'s drafts kept here. What is on disk stays there, for
    /// when the account is back.
    pub(super) fn let_go_locals(&mut self, account: &str) {
        while let Some(at) = self
            .local_drafts
            .iter()
            .position(|d| d.job.account == account)
        {
            self.take_local(at);
        }
        self.local_asked.retain(|(job, _)| job.account != account);
    }

    /// How many drafts, open or closed, wait on this computer for their server.
    #[cfg(test)]
    pub(super) fn local_waiting(&self) -> usize {
        let closed = self.local_drafts.iter().filter(|d| !d.trashed).count();
        closed + self.composers().filter(|c| c.local).count()
    }
}

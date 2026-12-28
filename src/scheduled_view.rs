//! Scheduled on screen: its rows (each scheduled message, from its list and its draft), the
//! actions on the open one (Send now, Change time, Cancel schedule), and keeping the
//! sidebar and the list in step with the send-later lists in the accounts' stores.

use super::*;
use crate::scheduled_box::{self, Waiting};

/// How the ids of Scheduled's rows start: never a provider's thread id, so nothing on a
/// row is ever asked of the provider as a thread (`client_at`).
pub(super) const SCHEDULED_ROW: &str = "nimbra-scheduled-";

/// Whether a row is one of Scheduled's.
pub(super) fn scheduled_row(id: &str) -> bool {
    id.starts_with(SCHEDULED_ROW)
}

impl Nimbra {
    /// Every message waiting to be sent, for the account shown or (`every`) for all of them,
    /// soonest first.
    pub(super) fn waiting(&self, every: bool) -> Vec<Waiting> {
        let shown = self.account_id.as_str();
        let lists = std::iter::once((shown, self.scheduled.as_slice())).chain(
            self.scheduled_away
                .iter()
                .filter(|(keeper, _)| keeper.as_str() != shown)
                .map(|(keeper, list)| (keeper.as_str(), list.as_slice())),
        );
        let mut found = scheduled_box::waiting(lists, shown, every);
        // Not one of an account signed out, kept with the account shown as it was written.
        found.retain(|w| w.account == shown || self.keeps(&w.account));
        found
    }

    /// The drafts of `account` set to go out later: those waiting, and those still being
    /// saved to wait (`After::Schedule`).
    pub(super) fn leaving_later(&self, account: &str) -> Vec<String> {
        let saving = self
            .parked
            .iter()
            .map(|(_, composer)| composer)
            .filter(|c| matches!(c.after_save, Some(After::Schedule(_))))
            .filter(|c| c.account.as_deref().unwrap_or(&self.account_id) == account)
            .filter_map(|c| c.draft_id.clone());
        self.waiting(true)
            .into_iter()
            .filter(|w| w.account == account)
            .map(|w| w.item.draft_id)
            .chain(saving)
            .collect()
    }

    /// What Scheduled lists: `waiting`, of every account of the Space shown only (sending
    /// goes by `waiting` itself, whatever Space is shown).
    pub(super) fn waiting_listed(&self, every: bool) -> Vec<Waiting> {
        let mut found = self.waiting(every);
        if every && self.settings.spaces_on() {
            let shown = self.settings.active_space_id();
            found.retain(|w| self.settings.space_of(&w.account) == shown);
        }
        found
    }

    /// How many the sidebar's Scheduled counts: the account shown's, or under All inboxes
    /// every account's. Scheduled is listed only while this is more than zero.
    pub(super) fn waiting_count(&self) -> usize {
        self.waiting_listed(self.every_mode()).len()
    }

    /// What is waiting, as it changes: a change to this redraws Scheduled.
    fn waiting_sig(&self) -> Vec<(String, String, i64)> {
        self.waiting(true)
            .into_iter()
            .map(|w| (w.account, w.item.draft_id, w.item.at_ms))
            .collect()
    }

    /// Scheduled's rows, soonest first.
    pub(super) fn scheduled_rows(&self) -> Vec<Mail> {
        let every = self.mailbox.is_every();
        self.waiting_listed(every)
            .iter()
            .map(|w| self.scheduled_mail(w, every))
            .collect()
    }

    fn scheduled_mail(&self, w: &Waiting, every: bool) -> Mail {
        let draft = self
            .scheduled_drafts
            .get(&(w.account.clone(), w.item.draft_id.clone()));
        let mut row = crate::data::Row {
            id: Some(format!("{SCHEDULED_ROW}{}", w.item.draft_id)),
            subject: w.item.subject.clone(),
            // Drawn from what is here: there is nothing to fetch for it.
            loaded: true,
            timestamp_ms: w.item.at_ms,
            labels: vec![SCHEDULED_LABEL.to_string()],
            ..Default::default()
        };
        if every || w.account != self.account_id {
            row.account = Some(w.account.clone());
        }
        // The sample's own address with sample data, never the real account's.
        let (my_name, me) = if self.is_demo() {
            ("Luan Gjokaj".to_string(), "luan@example.com".to_string())
        } else {
            (String::new(), self.email_of(&w.account).unwrap_or_default())
        };
        match draft {
            Some(draft) => {
                if !draft.subject.trim().is_empty() {
                    row.subject = draft.subject.clone();
                }
                row.sender = scheduled_box::to_line(&draft.to, &draft.cc);
                row.snippet = scheduled_box::preview(&draft.body);
                let html = draft
                    .html
                    .clone()
                    .unwrap_or_else(|| crate::editor::text_to_html(&draft.body));
                row.body = rich::from_html(&html).into();
                row.html = Some(html.into());
                row.header = crate::data::Header {
                    from: mail::Person {
                        name: my_name,
                        address: me,
                    },
                    to: people(&draft.to),
                    cc: people(&draft.cc),
                    own_copy: true,
                    ..Default::default()
                };
                row.header.attachments = draft.attachments.clone();
            }
            None => {
                row.sender = t!("scheduling-to-unknown").to_string();
                row.header.own_copy = true;
            }
        }
        row.participants = row.sender.clone();
        let first = row
            .header
            .to
            .first()
            .map(|p| {
                if p.name.is_empty() {
                    p.address.clone()
                } else {
                    p.name.clone()
                }
            })
            .unwrap_or_default();
        let mut mail = Mail::from(row);
        mail.initials = crate::data::initials(&first).into();
        let address = mail.header.to.first().map_or("", |p| p.address.as_str());
        mail.tone = crate::data::tone_of(address, &first);
        mail.time = scheduled_box::sends(w.item.at_ms).into();
        mail.age = crate::when::Age::Today;
        mail
    }

    /// The scheduled message the open row stands for.
    pub(super) fn open_waiting(&self) -> Option<Waiting> {
        let mail = self.mails.get(self.selected)?;
        let draft_id = mail.id.as_deref()?.strip_prefix(SCHEDULED_ROW)?;
        let account = self.account_of(mail).to_string();
        self.waiting(true)
            .into_iter()
            .find(|w| w.account == account && w.item.draft_id == draft_id)
    }

    /// When the draft in this row of Drafts is scheduled to send, if it is: its row says so,
    /// and opening it keeps the time (`composer_saved`).
    pub(super) fn scheduled_draft_at(&self, mail: &Mail) -> Option<i64> {
        if self.mailbox.base() != View::Drafts || self.is_demo() {
            return None;
        }
        let thread = mail.id.as_deref()?;
        let account = self.account_of(mail);
        let by_id = self
            .saved_drafts
            .get(&(message_window::key_of(mail), account.to_string()))
            .cloned();
        self.waiting(true)
            .into_iter()
            .find(|w| {
                w.account == account
                    && (by_id.as_deref() == Some(w.item.draft_id.as_str())
                        || self
                            .scheduled_drafts
                            .get(&(w.account.clone(), w.item.draft_id.clone()))
                            .is_some_and(|d| d.thread_id == thread))
            })
            .map(|w| w.item.at_ms)
    }

    /// Whether Scheduled is the open mailbox.
    pub(super) fn in_scheduled(&self) -> bool {
        self.mailbox.base() == View::Scheduled
    }

    /// The lists changed (read again, a message sent, its time changed): Scheduled shows
    /// them as they are now, and goes away (to the Inbox) once nothing waits there.
    pub(super) fn scheduled_changed(&mut self, cx: &mut Context<Self>) {
        let sig = self.waiting_sig();
        let changed = sig != self.waiting_shown;
        self.waiting_shown = sig;
        self.fetch_scheduled_drafts(cx);
        if !changed {
            return;
        }
        if self.in_scheduled() {
            let left = self.waiting_listed(self.mailbox.is_every()).len();
            if scheduled_box::leaves(true, left) {
                let inbox = if self.mailbox.is_every() {
                    View::ALL_INBOXES
                } else {
                    View::Inbox
                };
                self.select_mailbox(inbox, cx);
            } else {
                self.show_scheduled(cx);
            }
        }
        cx.notify();
    }

    /// Puts Scheduled's rows on screen, keeping the open one.
    pub(super) fn show_scheduled(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            // The sample's rows are part of its one list (`shows`): ones no longer waiting
            // are taken out of it.
            let waiting: HashMap<String, i64> = self
                .waiting(true)
                .into_iter()
                .map(|w| (format!("{SCHEDULED_ROW}{}", w.item.draft_id), w.item.at_ms))
                .collect();
            for (i, mail) in self.mails.iter_mut().enumerate() {
                let Some(id) = mail.id.clone().filter(|id| scheduled_row(id)) else {
                    continue;
                };
                match waiting.get(&id) {
                    // Its time may have changed.
                    Some(&at) => {
                        mail.timestamp_ms = at;
                        mail.time = scheduled_box::sends(at).into();
                        self.done[i] = false;
                    }
                    None => self.done[i] = true,
                }
            }
            if self.done.get(self.selected) == Some(&true) {
                self.selected = self.visible().first().copied().unwrap_or(0);
            }
            cx.notify();
            return;
        }
        let said = self.said_now();
        let rows = self.scheduled_rows();
        self.install(rows, cx);
        // Listing clears what was said; what was just done here is still worth saying.
        self.say_again(said);
    }

    /// The drafts behind what is waiting, fetched once each (for the rows' recipients and
    /// text). One that cannot be fetched keeps its row from the list alone.
    pub(super) fn fetch_scheduled_drafts(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        for w in self.waiting(true) {
            let key = (w.account.clone(), w.item.draft_id.clone());
            if self.scheduled_drafts.contains_key(&key) || self.scheduled_fetching.contains(&key) {
                continue;
            }
            let Some(client) = self.client_for(Some(&w.account)) else {
                continue;
            };
            self.scheduled_fetching.insert(key.clone());
            let generation = self.account_gen;
            cx.spawn(async move |this, cx| {
                let id = key.1.clone();
                // Goes to the network.
                let fetched = cx
                    .background_executor()
                    .spawn(async move { client.draft(&id) })
                    .await;
                this.update(cx, |this, cx| {
                    this.scheduled_fetching.remove(&key);
                    if this.account_gen != generation {
                        return;
                    }
                    if let Ok(draft) = fetched {
                        this.scheduled_drafts.insert(key, draft);
                        if this.in_scheduled() {
                            this.show_scheduled(cx);
                        }
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    /// The other accounts' send-later lists, read off the main thread (for Scheduled under
    /// All inboxes, and a draft of the shown account kept in another's list).
    pub(super) fn read_scheduled_away(&mut self, cx: &mut Context<Self>) {
        let stores: Vec<(String, Arc<crate::store::Store>)> = self
            .other_stores
            .iter()
            .filter(|(account, _)| **account != self.account_id)
            .map(|(account, store)| (account.clone(), store.clone()))
            .collect();
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            let mut lists = cx
                .background_executor()
                .spawn(async move {
                    stores
                        .into_iter()
                        .map(|(account, store)| (account, scheduled::list(&store)))
                        .collect::<HashMap<_, _>>()
                })
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen == generation {
                    // Not one signed out or turned off meanwhile.
                    lists.retain(|account, _| this.other_stores.contains_key(account));
                    this.scheduled_away = lists;
                    // Sent when due whichever account is shown, as soon as Nimbra opens.
                    if this.scheduled_away.values().any(|list| !list.is_empty()) {
                        this.watch_schedule(cx);
                    }
                    this.scheduled_changed(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The lists in every store read again, after a change made here.
    pub(super) fn reread_scheduled(&mut self, cx: &mut Context<Self>) {
        self.read_scheduled(false, cx);
        self.read_scheduled_away(cx);
    }

    /// Runs `work`, which changes send-later lists on disk, on a thread of its own (a keychain
    /// can hang), then reads the lists again: what it moved may be due already.
    pub(super) fn change_lists(
        &self,
        cx: &mut Context<Self>,
        work: impl FnOnce() + Send + 'static,
    ) {
        let (done, changed) = futures::channel::oneshot::channel();
        // Quitting gives it a moment: cut short at a sign-out, a message kept for another
        // account would go with the one signed out.
        let working = self.changing.begin();
        std::thread::spawn(move || {
            let _working = working;
            work();
            done.send(()).ok();
        });
        cx.spawn(async move |this, cx| {
            changed.await.ok();
            this.update(cx, |this, cx| {
                this.read_scheduled(true, cx);
                this.read_scheduled_away(cx);
            })
            .ok();
        })
        .detach();
    }

    /// The record of a waiting message, as its account's own list has it.
    pub(super) fn record_of(w: &Waiting, at_ms: i64) -> Scheduled {
        Scheduled {
            draft_id: w.item.draft_id.clone(),
            at_ms,
            subject: w.item.subject.clone(),
            account: None,
        }
    }

    /// Changes the send-later lists, in memory at once and on disk: the messages of `account`
    /// whose drafts are `gone` leave whichever list has them, and `item` goes in its own,
    /// first, so that quitting in between loses nothing. All through the writer's queue, so
    /// in the order asked. Whether it was written.
    pub(super) fn change_schedule(
        &mut self,
        account: &str,
        gone: Vec<String>,
        item: Option<Scheduled>,
        cx: &mut Context<Self>,
    ) -> gpui::Task<bool> {
        let demo = self.is_demo();
        if !demo && item.is_some() && self.store_of(account).is_none() {
            return gpui::Task::ready(false);
        }
        let theirs = |w: &Waiting| w.account == account && gone.contains(&w.item.draft_id);
        let elsewhere = self.waiting(true).into_iter().filter(theirs);
        let elsewhere = elsewhere.map(|w| w.keeper).filter(|id| id != account);
        let keepers: Vec<_> = std::iter::once(account.to_string())
            .chain(elsewhere)
            .collect();
        let (mut stores, mut writes) = (Vec::new(), Vec::new());
        for keeper in keepers {
            let item = item.clone().filter(|_| keeper == account);
            let (account, gone, by) = (account.to_string(), gone.clone(), keeper.clone());
            let change = move |list: &mut Vec<Scheduled>| {
                list.retain(|kept| {
                    *kept.account.as_ref().unwrap_or(&by) != account
                        || !gone.contains(&kept.draft_id)
                });
                list.extend(item.clone());
            };
            if keeper == self.account_id {
                change(&mut self.scheduled);
            } else {
                change(self.scheduled_away.entry(keeper.clone()).or_default());
            }
            if let Some(store) = self.store_of(&keeper) {
                writes.push(store.update_soon("scheduled", change));
                stores.push(store);
            }
        }
        // Then synced, or a power cut could bring a cancelled one back. On a thread of its
        // own: servers that hang can have all of the executor's.
        let writing = self.writes.begin();
        std::thread::spawn(move || {
            let _writing = writing;
            stores.iter().for_each(|store| drop(synced(store)));
        });
        self.scheduled_changed(cx);
        cx.spawn(async move |_, _| {
            let mut written = demo || !writes.is_empty();
            for write in writes {
                written &= matches!(write.await, Ok(Ok(())));
            }
            written
        })
    }

    /// Puts `item` in `account`'s list, in place of the draft it was (`before`), or takes that
    /// off the schedule. Told when it could not be written.
    pub(super) fn put_waiting(
        &mut self,
        account: &str,
        before: Option<&str>,
        item: Option<Scheduled>,
        cx: &mut Context<Self>,
    ) {
        let failed = match item {
            Some(_) => t!("scheduling-not-saved"),
            None => t!("scheduling-not-cancelled"),
        };
        let mut gone: Vec<_> = before.map(String::from).into_iter().collect();
        gone.extend(item.as_ref().map(|item| item.draft_id.clone()));
        let changing = self.change_schedule(account, gone, item, cx);
        if self.is_demo() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let written = changing.await;
            this.update(cx, |this, cx| {
                if !written {
                    this.tell_failure(failed);
                }
                this.reread_scheduled(cx);
                this.watch_schedule(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Cancel schedule: the open message stays in Drafts, unsent. Undo (Z) schedules it
    /// again for the same time.
    pub(super) fn cancel_schedule(&mut self, cx: &mut Context<Self>) {
        let Some(w) = self.open_waiting() else {
            return;
        };
        if self.is_going(&w) {
            self.tell(t!("scheduling-being-sent"));
            cx.notify();
            return;
        }
        let record = Self::record_of(&w, w.item.at_ms);
        self.drop_schedule(&w, cx);
        self.offer_undo(t!("scheduling-cancelled"), cx);
        // After the pill: offering it forgets what Z did before.
        self.undo_unscheduled = Some((w.account.clone(), record));
        cx.notify();
    }

    /// Takes a message off the schedule; its draft stays.
    pub(super) fn drop_schedule(&mut self, w: &Waiting, cx: &mut Context<Self>) {
        self.put_waiting(&w.account, Some(&w.item.draft_id), None, cx);
    }

    /// Whether a waiting message is being sent.
    fn is_going(&self, w: &Waiting) -> bool {
        let sending = (w.account.clone(), w.item.draft_id.clone());
        self.sending_scheduled.contains(&sending)
    }

    /// The waiting message whose draft this is, if any.
    pub(super) fn waiting_for(&self, account: &str, draft_id: &str) -> Option<Waiting> {
        self.waiting(true)
            .into_iter()
            .find(|w| w.account == account && w.item.draft_id == draft_id)
    }

    /// A scheduled draft opened from Drafts: the notice says its edits keep the time.
    pub(super) fn opening_scheduled_draft(&mut self, account: &str, draft_id: &str) {
        if let Some(w) = self.waiting_for(account, draft_id) {
            self.notice = Some(t!(
                "scheduling-opened-draft",
                when = long_date(w.item.at_ms)
            ));
        }
    }

    /// A draft was saved (`composer_saved`): when it is a scheduled one, its schedule follows
    /// it to the id the save gave it (IMAP saves a new message), and its row is read again.
    pub(super) fn draft_resaved(
        &mut self,
        account: &str,
        before: Option<&str>,
        now: &str,
        cx: &mut Context<Self>,
    ) {
        let w = before
            .and_then(|id| self.waiting_for(account, id))
            .or_else(|| self.waiting_for(account, now));
        // Turned off meanwhile: its store is closed, so the entry stays in the list it is in.
        if let Some(before) = before.filter(|id| *id != now)
            && self.store_of(account).is_none()
            && self.keeps(account)
        {
            let keeper = w.map_or_else(|| account.to_string(), |w| w.keeper);
            let store = self.store_of(&keeper);
            let [account, before, now] = [account, before, now].map(String::from);
            let writing = self.writes.begin();
            self.change_lists(cx, move || {
                let _writing = writing;
                if rename_draft(&keeper, store, &account, &before, &now).is_err() {
                    eprintln!("nimbra: could not save the send-later list");
                }
            });
            return;
        }
        let Some(w) = w else {
            return;
        };
        if w.item.draft_id != now {
            let mut record = Self::record_of(&w, w.item.at_ms);
            record.draft_id = now.to_string();
            self.put_waiting(account, Some(&w.item.draft_id), Some(record), cx);
        }
        // Its edits show in Scheduled.
        let key = (account.to_string(), now.to_string());
        self.scheduled_drafts.remove(&key);
        self.scheduled_drafts
            .remove(&(account.to_string(), w.item.draft_id.clone()));
        self.scheduled_fetching.remove(&key);
        self.fetch_scheduled_drafts(cx);
    }

    /// A draft sent from the composer or deleted: it has no schedule any more.
    pub(super) fn draft_used(&mut self, account: &str, draft_id: &str, cx: &mut Context<Self>) {
        if let Some(w) = self.waiting_for(account, draft_id) {
            self.drop_schedule(&w, cx);
        }
    }

    /// Z after Cancel schedule: scheduled again, for the time it had.
    pub(super) fn undo_cancel_schedule(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((account, item)) = self.undo_unscheduled.take() else {
            return false;
        };
        self.put_waiting(&account, None, Some(item), cx);
        true
    }

    /// Send now: the open message goes at once, from its own account.
    pub(super) fn send_scheduled_now(&mut self, cx: &mut Context<Self>) {
        let Some(w) = self.open_waiting() else {
            return;
        };
        if self.is_demo() {
            self.notice = Some(t!("scheduling-sample-mode-send"));
            cx.notify();
            return;
        }
        if self.is_going(&w) {
            return; // on its way already
        }
        let store = self.store_of(&w.keeper);
        let (Some(store), Some(client)) = (store, self.client_for(Some(&w.account))) else {
            self.tell(t!("scheduling-not-connected"));
            cx.notify();
            return;
        };
        let sending = (w.account.clone(), w.item.draft_id.clone());
        self.sending_scheduled.insert(sending.clone());
        let working = self.writes.begin();
        let subject = short(&w.item.subject, 40);
        cx.spawn(async move |this, cx| {
            let id = w.item.draft_id.clone();
            // Goes to the network.
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    scheduled::send_with_report(&store, &*client, &id)
                })
                .await;
            this.update(cx, |this, cx| {
                this.sending_scheduled.remove(&sending);
                let outcome = outcome.filter(|outcome| *outcome != SendReport::NotSaved);
                match &outcome {
                    Some(SendReport::Sent(_)) => {
                        this.notice = Some(t!("scheduling-sent-now", subject = &subject))
                    }
                    Some(SendReport::Gone) => {
                        this.tell_failure(t!("scheduling-gone", subject = &subject))
                    }
                    // Never sent again by itself: it is in Drafts, off the schedule.
                    Some(SendReport::Unknown) => {
                        this.tell_failure(super::outgoing::maybe_sent_notice(&subject))
                    }
                    Some(SendReport::Refused(_) | SendReport::NotSaved) | None => {
                        this.tell_failure(t!("scheduling-not-sent", subject = &subject))
                    }
                }
                this.reread_scheduled(cx);
                if outcome.is_some() {
                    this.refresh_sent(w.account.clone(), cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// A new time was picked in Change time's menu: the open message sends then instead.
    pub(super) fn reschedule_picked(&mut self, at: i64, cx: &mut Context<Self>) {
        self.snooze_window = None;
        let Some((account, draft_id)) = self.rescheduling.take() else {
            return;
        };
        if at <= super::composer::now_ms() {
            return;
        }
        let Some(w) = self
            .waiting(true)
            .into_iter()
            .find(|w| w.account == account && w.item.draft_id == draft_id)
        else {
            self.tell(t!("scheduling-no-longer"));
            return;
        };
        if self.is_going(&w) {
            self.tell(t!("scheduling-being-sent"));
            return;
        }
        let record = Self::record_of(&w, at);
        self.put_waiting(&w.account, None, Some(record), cx);
        self.notice = Some(t!("scheduling-rescheduled", when = long_date(at)));
        cx.notify();
    }

    /// The reading pane's toolbar for a scheduled message, after the list button: Send now,
    /// Change time and Cancel schedule (also ⇧⌘S, H and ⌫), and when it sends.
    pub(super) fn scheduled_actions(
        &self,
        bar: Div,
        t: &Theme,
        pane: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        use super::reading::{action_button, button_width, rule, toolbar_rule, worded_action};
        let waiting = self.open_waiting();
        let sending = waiting.as_ref().is_some_and(|w| self.is_going(w));
        let when = waiting
            .as_ref()
            .map(|w| t!("scheduling-sends", when = long_date(w.item.at_ms)))
            .unwrap_or_default();
        let send = if sending {
            t!("scheduling-sending")
        } else {
            t!("scheduling-send-now")
        };
        // What the pane has room for past the list button, Send now, the spaces, the line and
        // the gaps: the actions as words and the whole date, the date as its row says it, no
        // date (its row has it), then the actions as icons.
        let room = pane
            - 2. * (LIST_RIGHT - 7.)
            - crate::csd::reserve()
            - 30.
            - 2. * 6.
            - button_width(&send, cx)
            - rule(7., 9.)
            - 8. * 2.;
        let words = worded_action(&t!("scheduling-change-time"), cx)
            + worded_action(&t!("scheduling-cancel"), cx);
        let brief: SharedString = waiting
            .as_ref()
            .map(|w| crate::scheduled_box::sends(w.item.at_ms).into())
            .unwrap_or_default();
        let date = |text: &str| mono_width(text, cx) + 7.;
        let (narrow, shown) = [
            (false, Some(when.clone())),
            (false, Some(brief.clone())),
            (false, None),
            (true, Some(brief)),
        ]
        .into_iter()
        .find(|(narrow, shown)| {
            let actions = if *narrow { 2. * 30. } else { words };
            actions + shown.as_ref().map_or(0., |shown| date(shown)) <= room
        })
        .unwrap_or((true, None));
        let anchor = self.snooze_anchor.clone();
        let send_key = crate::shortcuts::label("send-scheduled-now");
        let time_key = crate::shortcuts::label("snooze");
        let cancel_key = crate::shortcuts::label("trash");
        bar.child(div().w(dp(6.)))
            .child(
                button(t, ButtonKind::Primary, &send, None)
                    .id("send-scheduled-now")
                    .press_soft()
                    .when(sending, |b| b.opacity(0.6))
                    .role(gpui::Role::Button)
                    .aria_disabled(sending)
                    .labelled_tip(t.dark, t!("scheduling-send-it-now"), send_key)
                    .on_click(cx.listener(|this, _, _, cx| this.send_scheduled_now(cx))),
            )
            .child(div().w(dp(6.)))
            .child(toolbar_rule(t, 7., if narrow { 7. } else { 9. }))
            .child(
                action_button(t, "clock", &t!("scheduling-change-time"), !narrow)
                    .id("change-time")
                    .relative()
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("scheduling-change-time-tip"), time_key)
                    // Where Change time's menu drops from, also when opened with H.
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| {
                                anchor.set(Some(gpui::point(
                                    bounds.left(),
                                    bounds.bottom() + to_screen(6.),
                                )))
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_reschedule_menu(this.snooze_anchor.get(), window, cx)
                    })),
            )
            .child(
                action_button(t, "x", &t!("scheduling-cancel"), !narrow)
                    .id("cancel-schedule")
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("scheduling-cancel-tip"), cancel_key)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_schedule(cx))),
            )
            .child(div().flex_1())
            .children(shown.map(|shown| {
                div()
                    .id("scheduled-when")
                    .role(gpui::Role::Label)
                    .aria_label(when)
                    .flex_none()
                    .pr(dp(7.))
                    .child(mono(shown, t.text3))
            }))
    }

    /// When the scheduled message `m` goes out, as its row says it ("Sends Mon 9:00 AM"), or
    /// the time alone where `room` has none for all of it: who it goes to comes first. Any
    /// other row's time as it is.
    pub(super) fn scheduled_time(&self, m: &Mail, room: f32, cx: &App) -> SharedString {
        let waits = m.id.as_deref().is_some_and(scheduled_row);
        if !waits || mono_width(&m.time, cx) <= room {
            return m.time.clone();
        }
        crate::scheduled_box::when(m.timestamp_ms).into()
    }

    /// What a notice's button does: the Send later notice's View, a failed send's Sign in
    /// again, or Choose Sent folder for an account with none.
    pub(super) fn notice_acted(&mut self, action: NoticeAction, cx: &mut Context<Self>) {
        // The notice's own, or a failure's under it.
        if let Some(text) = self.said_with(&action) {
            self.put_away(&text);
        }
        match action {
            NoticeAction::ViewScheduled => {
                if self.waiting_count() > 0 {
                    let every = self.every_mode();
                    self.leave_sidebar(cx);
                    self.select_mailbox(
                        if every {
                            View::every(View::Scheduled)
                        } else {
                            View::Scheduled
                        },
                        cx,
                    );
                }
            }
            NoticeAction::SignInToSend(account) => self.sign_in_again_to_send(account, cx),
            NoticeAction::ChooseSent(account) => self.open_sent_setting(account, cx),
            NoticeAction::RestoreNote(key, note) => self.restore_note(key, note),
            NoticeAction::CheckAgain => self.reload(cx),
            NoticeAction::SignInAgain(account) => self.sign_in_from_notice(account, cx),
        }
        cx.notify();
    }

    /// The sample data's two scheduled messages, so Scheduled shows with NIMBRA_DEMO=1.
    pub(super) fn seed_sample_scheduled(&mut self) {
        let now = chrono::Local::now();
        let at = |days: i64, hour: u32| {
            use chrono::TimeZone;
            let date = now.date_naive() + chrono::Duration::days(days);
            chrono::Local
                .from_local_datetime(&date.and_hms_opt(hour, 0, 0).unwrap_or_default())
                .earliest()
                .map_or(0, |when| when.timestamp_millis())
        };
        let samples = crate::data::sample_scheduled();
        for (n, (draft, days, hour)) in samples.into_iter().enumerate() {
            let item = Scheduled {
                draft_id: draft.id.clone(),
                at_ms: at(days, hour) + n as i64,
                subject: draft.subject.clone(),
                account: None,
            };
            self.scheduled_drafts
                .insert((self.account_id.clone(), draft.id.clone()), draft);
            self.scheduled.push(item);
        }
        let rows: Vec<Mail> = self
            .waiting(false)
            .iter()
            .map(|w| self.scheduled_mail(w, false))
            .collect();
        self.done.extend(std::iter::repeat_n(false, rows.len()));
        self.mails.extend(rows);
        self.waiting_shown = self.waiting_sig();
    }
}

/// A recipients field as the reader's header lists them.
fn people(field: &str) -> Vec<mail::Person> {
    scheduled_box::people(field)
        .into_iter()
        .map(|(name, address)| mail::Person { name, address })
        .collect()
}

/// The label the sample data keeps Scheduled's rows apart by (`shows`).
pub(super) const SCHEDULED_LABEL: &str = "NIMBRA_SCHEDULED";

/// What the engine's records of sends on their way start with (`send_with_report`).
pub(super) const SENDING: &str = "due-";

/// Gives the messages that the list of `gone`, an account signed out, keeps for the `others`
/// (with their stores, when open) to their own lists, with the records of sends cut short: up
/// to 0.1.85 the account shown kept every message. Blocking (keychain, disk).
pub(super) fn hand_over(
    gone: &str,
    others: &[(String, Option<Arc<crate::store::Store>>)],
) -> anyhow::Result<()> {
    use crate::store::Store;
    let from = Store::open_quietly(gone)?;
    for item in scheduled::list(&from) {
        let own = others
            .iter()
            .find(|(id, _)| item.account.as_ref() == Some(id));
        let Some((id, store)) = own else {
            continue;
        };
        let open = || Store::open_quietly(id).map(Arc::new);
        let Ok(own) = store.clone().map_or_else(open, Ok) else {
            continue;
        };
        for name in from.names(SENDING) {
            if let Some(begun) = from.load::<serde_json::Value>(&name) {
                own.save(&name, &begun)?;
            }
        }
        scheduled::add(
            &own,
            Scheduled {
                account: None,
                ..item
            },
        )?;
        synced(&own)?;
    }
    Ok(())
}

/// Gives the message of `account` whose draft was `before` the draft's new id, `now`, in the
/// list of `keeper` (with its store, when open). Blocking (keychain, disk).
fn rename_draft(
    keeper: &str,
    store: Option<Arc<crate::store::Store>>,
    account: &str,
    before: &str,
    now: &str,
) -> anyhow::Result<()> {
    let open = || crate::store::Store::open_quietly(keeper).map(Arc::new);
    let store = store.map_or_else(open, Ok)?;
    let its = |kept: &Scheduled| {
        kept.draft_id == before && kept.account.as_deref().unwrap_or(keeper) == account
    };
    if !scheduled::list(&store).iter().any(its) {
        return Ok(());
    }
    store.update("scheduled", |list: &mut Vec<Scheduled>| {
        for kept in list.iter_mut().filter(|kept| its(kept)) {
            kept.draft_id = now.to_string();
        }
    })?;
    synced(&store)
}

/// Writes a list as it is once the writer is done with it, and syncs it, as the engine does
/// when it removes one: no draft has an empty id. Blocking.
fn synced(store: &crate::store::Store) -> anyhow::Result<()> {
    scheduled::remove(store, "")
}

//! The Screener's mailbox: mail from senders the user does not know, waiting for a yes or a
//! no (`nimbra_core::screener` holds it back and says which waits). It is listed, over the
//! other mailboxes, only while something waits. Off until turned on in Settings › Privacy &
//! Security, for each account.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{PoisonError, RwLock};
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gpui::{Context, Div, SharedString, Window, div, prelude::*};
use nimbra_core::mail::{self, View};
use nimbra_core::screener::{self, Gate};

use super::{Nimbra, inbox_like, short};
use crate::a11y::Accessible as _;
use crate::data::{Mail, Row};
use crate::theme::Theme;
use crate::ui::{ButtonKind, Press as _, button, dp, icon};

/// An answer Z can take back.
pub(super) struct Answered {
    account: String,
    address: String,
    /// What waited from the sender.
    rows: Vec<Row>,
    let_in: bool,
    /// It was taken back, perhaps before it was saved.
    undone: Rc<Cell<bool>>,
    /// Says when it is carried out, and whether it was: Undo waits for it, or a block still
    /// moving their mail would go on after it.
    carried_out: oneshot::Receiver<bool>,
}

/// How long what was done here to waiting mail stands over what the store says, which
/// follows the server.
const SETTLES: Duration = Duration::from_secs(120);

/// What was done here to a conversation that waits.
pub(super) struct Done {
    /// As it is now.
    row: Row,
    /// It left the inbox (Done, Delete, Snooze, Spam).
    left: bool,
    at: Instant,
}

/// The addresses the signed-in accounts send from (lowercase), as of `read_screeners`.
static OWN: RwLock<Vec<String>> = RwLock::new(Vec::new());

/// Whether a saved contact, or one of the user's own accounts, has the address (lowercase),
/// for `screener::set_saved_contacts`.
pub(super) fn is_saved_contact(address: &str) -> bool {
    let own = OWN.read().unwrap_or_else(PoisonError::into_inner);
    own.iter().any(|own| own == address)
        || crate::system_contacts::book().is_some_and(|book| book.name_of(address).is_some())
}

impl Nimbra {
    pub(super) fn in_screener(&self) -> bool {
        self.mailbox.base() == View::Screener
    }

    /// Whether the account's Screener is on, as last read.
    pub(super) fn screener_on(&self, account: &str) -> bool {
        self.screeners.get(account).is_some_and(|gate| gate.on)
    }

    /// Reads every account's Screener from its store, off the main thread, and shows what
    /// changed.
    pub(super) fn read_screeners(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        *OWN.write().unwrap_or_else(PoisonError::into_inner) = self
            .settings
            .accounts
            .iter()
            .flat_map(|a| a.addresses())
            .map(|address| address.trim().to_lowercase())
            .collect();
        let stores: Vec<_> = self
            .settings
            .accounts
            .iter()
            .filter_map(|a| Some((a.id.clone(), self.store_of(&a.id)?)))
            .collect();
        self.screeners_asked += 1;
        let asked = self.screeners_asked;
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    stores
                        .into_iter()
                        .map(|(id, store)| (id, screener::load(&store)))
                        .collect::<HashMap<String, Gate>>()
                })
                .await;
            this.update(cx, |this, cx| {
                // Asked again, or answered, meanwhile: the later look is the one to show.
                if this.screeners_asked == asked {
                    this.take_screeners(read, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn take_screeners(&mut self, mut read: HashMap<String, Gate>, cx: &mut Context<Self>) {
        self.keep_screened_changes(&mut read);
        let signature = |gates: &HashMap<String, Gate>| {
            let mut all: Vec<_> = gates
                .iter()
                .map(|(id, gate)| {
                    let rows: Vec<_> = gate
                        .waiting
                        .iter()
                        .map(|row| (row.id.clone(), row.timestamp_ms, row.unread))
                        .collect();
                    (id.clone(), gate.on, rows)
                })
                .collect();
            all.sort();
            all
        };
        let changed = signature(&self.screeners) != signature(&read);
        let anchor = self.list_anchor().filter(|_| changed);
        // Who waited and was found to be known: their mail is in the inbox now.
        let let_through: Vec<String> = self
            .screeners
            .iter()
            .filter(|(id, old)| {
                read.get(*id).is_some_and(|gate| {
                    old.waiting.iter().any(|row| {
                        let sender = mail::address_of(&row.sender_address);
                        let known = gate.known.contains(&sender.trim().to_lowercase())
                            || (row.id.as_ref()).is_some_and(|id| gate.passed.contains_key(id));
                        gate.on && known && !gate.waiting.iter().any(|w| w.id == row.id)
                    })
                })
            })
            .map(|(id, _)| id.clone())
            .collect();
        self.screeners = read;
        if changed {
            // The inbox on screen was counted with what waited before.
            self.count_listed();
            self.screeners_changed(cx);
            self.hold(anchor);
        }
        for account in let_through {
            self.relist_inbox(&account, cx);
        }
    }

    /// Mail came into an account's inbox, or left it, with nothing new on the server: its
    /// lists are listed again, as the change feed says nothing of it.
    fn relist_inbox(&mut self, account: &str, cx: &mut Context<Self>) {
        let open = self.mailbox;
        self.cache
            .retain(|view, _| *view == open || !inbox_like(*view));
        if account == self.account_id {
            for view in std::iter::once(View::Inbox).chain(super::mailbox::SPLIT_TABS) {
                let record = self.record_for(view);
                self.synced_to.remove(&record);
            }
        }
        if !inbox_like(open) || !(open.is_every() || account == self.account_id) {
            return;
        }
        if self.compose.is_some() {
            // Once the message is written (`keep_up`).
            self.sync_owed = true;
        } else {
            self.refresh(cx);
        }
    }

    /// The new senders over the list came, went or changed in number: a list scrolled down stays put.
    fn hold(&self, anchor: Option<(super::ThreadKey, f32)>) {
        if let Some(anchor) = anchor {
            self.hold_anchor(anchor);
        }
    }

    /// Puts what was done here a moment ago over what the stores say.
    fn keep_screened_changes(&self, read: &mut HashMap<String, Gate>) {
        for ((account, id), done) in &self.screened_changes {
            let Some(gate) = read
                .get_mut(account)
                .filter(|_| done.at.elapsed() < SETTLES)
            else {
                continue;
            };
            gate.waiting.retain_mut(|row| {
                // A newer message in it is news.
                if row.id.as_ref() != Some(id) || row.timestamp_ms > done.row.timestamp_ms {
                    return true;
                }
                row.unread = done.row.unread;
                !done.left
            });
        }
    }

    /// `change` was made here to `mail`: if it waits in the Screener, it is read or gone
    /// there too, and back with Undo.
    pub(super) fn changed_waiting(&mut self, account: &str, mail: &Mail, change: mail::Change) {
        use mail::Change::*;
        let Some(id) = mail.id.as_deref().map(mail::thread_of_row) else {
            return;
        };
        let Some(gate) = self.screeners.get_mut(account).filter(|gate| gate.on) else {
            return;
        };
        let key = (account.to_string(), id.to_string());
        let at = gate
            .waiting
            .iter()
            .position(|row| row.id.as_deref() == Some(id));
        let (row, left) = match (change, at) {
            (MarkRead | MarkUnread, Some(at)) => {
                gate.waiting[at].unread = change == MarkUnread;
                (gate.waiting[at].clone(), false)
            }
            (Archive | Trash | Spam, Some(at)) => (gate.waiting.remove(at), true),
            (Unarchive | Untrash | NotSpam, None) => {
                let Some(done) = self.screened_changes.remove(&key).filter(|d| d.left) else {
                    return;
                };
                gate.waiting.push(done.row.clone());
                gate.waiting
                    .sort_by_key(|row| std::cmp::Reverse(row.timestamp_ms));
                (done.row, false)
            }
            _ => return,
        };
        // A look at the stores begun before this is old.
        self.screeners_asked += 1;
        let at = Instant::now();
        self.screened_changes.insert(key, Done { row, left, at });
    }

    fn screeners_changed(&mut self, cx: &mut Context<Self>) {
        if self.in_screener() {
            if self.screened_count() == 0 {
                // Everyone is answered.
                let inbox = if self.mailbox.is_every() {
                    View::ALL_INBOXES
                } else {
                    View::Inbox
                };
                self.select_mailbox(inbox, cx);
            } else {
                self.show_screener(cx);
            }
        }
        self.update_badge();
        cx.notify();
    }

    /// The Screener's rows, newest first: the account shown's, or under All inboxes every
    /// account's of the Space shown.
    pub(super) fn screener_rows(&self, every: bool) -> Vec<Mail> {
        let mut rows: Vec<Mail> = Vec::new();
        for account in self.settings.space_accounts() {
            if !every && account.id != self.account_id {
                continue;
            }
            for row in self.waiting_from(&account.id) {
                let mut mail = Mail::from(row.clone());
                if every {
                    mail.account = Some(account.id.clone());
                }
                rows.push(mail);
            }
        }
        rows.sort_by_key(|m| std::cmp::Reverse(m.timestamp_ms));
        rows
    }

    pub(super) fn waiting_from(&self, account: &str) -> &[Row] {
        self.screeners
            .get(account)
            .filter(|gate| gate.on)
            .map_or(&[], |gate| gate.waiting.as_slice())
    }

    /// Whether the conversation waits in the account's Screener.
    pub(super) fn waits(&self, account: &str, id: &str) -> bool {
        let id = mail::thread_of_row(id);
        self.waiting_from(account)
            .iter()
            .any(|row| row.id.as_deref() == Some(id))
    }

    /// How many conversations wait where the sidebar's Screener would list them.
    pub(super) fn screened_count(&self) -> usize {
        let every = self.every_mode();
        self.settings
            .space_accounts()
            .filter(|a| every || a.id == self.account_id)
            .map(|a| self.waiting_from(&a.id).len())
            .sum()
    }

    /// The unread mail that waits in the Screener and that the server counts in `view`: the
    /// inbox does not show it, so its number leaves it out.
    pub(super) fn screened_unread(&self, account: &str, view: View) -> u32 {
        self.screeners
            .get(account)
            .filter(|gate| gate.on)
            .map_or(0, |gate| gate.unread(view))
    }

    /// Puts the Screener's rows on screen, keeping the open one.
    pub(super) fn show_screener(&mut self, cx: &mut Context<Self>) {
        let said = self.said_now();
        let rows = self.screener_rows(self.mailbox.is_every());
        self.install(rows, cx);
        self.say_again(said);
    }

    /// The Screener opened: what waits is listed again from the servers.
    pub(super) fn check_screener(&mut self, cx: &mut Context<Self>) {
        let checks: Vec<_> = self
            .settings
            .space_accounts()
            .filter(|a| self.screener_on(&a.id))
            .filter_map(|a| Some((self.client_for(Some(&a.id))?, self.store_of(&a.id)?)))
            .collect();
        for (client, store) in checks {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .spawn(async move { screener::check(&*client, &store) })
                    .await;
                this.update(cx, |this, cx| this.read_screeners(cx)).ok();
            })
            .detach();
        }
    }

    /// Settings › Privacy & Security › Screener, for one account. Off, what waited shows in
    /// the inbox, as unread as it was.
    pub(super) fn set_screener(&mut self, account: &str, on: bool, cx: &mut Context<Self>) {
        let Some(store) = self.store_of(account) else {
            self.tell(crate::app::store_unavailable());
            cx.notify();
            return;
        };
        let waited: Vec<Row> = self.waiting_from(account).to_vec();
        // Shown at once; read again once it is saved.
        self.screeners_asked += 1;
        let gate = self.screeners.entry(account.to_string()).or_default();
        gate.on = on;
        gate.waiting.clear();
        self.screeners_changed(cx);
        let account = account.to_string();
        let working = self.writes.begin();
        let now = crate::when::now_ms();
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    screener::set_on(&store, on, now)
                })
                .await;
            this.update(cx, |this, cx| {
                if saved.is_err() {
                    this.tell_failure(t!("screener-not-saved"));
                } else if !on {
                    this.show_in_inbox(&account, waited, cx);
                }
                this.read_screeners(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Mail that waited is in the inbox now: its lists show it as they do new mail.
    fn show_in_inbox(&mut self, account: &str, rows: Vec<Row>, cx: &mut Context<Self>) {
        if !rows.is_empty() {
            self.arrived(account, rows.into_iter().map(Mail::from).collect(), cx);
            // What waited are conversations, which a list of messages is never given.
            if self.messages_in(View::Inbox) {
                self.relist_inbox(account, cx);
            }
        }
    }

    /// The account's filters, on mail just let in (`rows`): they leave alone what waits.
    /// Nothing is asked of the server without any.
    fn filter_let_in(&mut self, account: &str, rows: Vec<Row>, cx: &mut Context<Self>) {
        let (Some(client), Some(store)) = (self.client_for(Some(account)), self.store_of(account))
        else {
            return;
        };
        let account = account.to_string();
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let changed = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    nimbra_core::filters::sweep(&*client, &store)
                })
                .await;
            if changed > 0 {
                this.update(cx, |this, cx| {
                    // Not put back in the inbox when a filter took them out of it.
                    this.forget_arrived(&account, &rows);
                    this.relist_inbox(&account, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    /// Yes (`let_in`) or No to the sender of row `index`. Yes: everything of theirs that
    /// waits goes to the inbox, now and from now on. No: they are blocked, as Block does.
    pub(super) fn answer_sender(&mut self, index: usize, let_in: bool, cx: &mut Context<Self>) {
        let Some(mail) = self.mails.get(index).filter(|_| self.in_screener()) else {
            return;
        };
        let account = self.account_of(mail).to_string();
        let address = mail::address_of(&mail.sender_address).trim().to_lowercase();
        let name = short(&mail.sender, 40);
        self.answer(&account, &address, &name, let_in, cx);
    }

    /// `answer_sender`, for whoever waits in `account` from `address` (bare, lowercase).
    pub(super) fn answer(
        &mut self,
        account: &str,
        address: &str,
        name: &str,
        let_in: bool,
        cx: &mut Context<Self>,
    ) {
        self.answer_and_tell(account, address, name, let_in, |_| {}, cx);
    }

    /// `answer`, and `tell` hears whether it was done, or why not.
    pub(super) fn answer_and_tell(
        &mut self,
        account: &str,
        address: &str,
        name: &str,
        let_in: bool,
        tell: impl FnOnce(Result<(), String>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let (account, address) = (account.to_string(), address.to_string());
        let anchor = self.list_anchor();
        let (Some(client), Some(store)) =
            (self.client_for(Some(&account)), self.store_of(&account))
        else {
            return tell(Err(
                "that account isn't connected in Nimbra right now".into()
            ));
        };
        if !let_in && self.offline {
            // Their mail is moved, which needs the server.
            self.notice = Some(t!("screener-offline"));
            cx.notify();
            tell(Err(t!("screener-offline").to_string()));
            return;
        }
        let rows = self.take_waiting_from(&account, &address);
        if !let_in {
            self.recount_screened(&account, &rows, -1);
        }
        self.offer_undo(
            if let_in {
                t!("screener-let-in", name = name)
            } else {
                t!("labels-blocked", name = name)
            },
            cx,
        );
        let undone = Rc::new(Cell::new(false));
        let (says, carried_out) = oneshot::channel();
        // After the pill: offering it forgets what Z did before.
        self.undo_answered = Some(Answered {
            account: account.clone(),
            address: address.clone(),
            rows: rows.clone(),
            let_in,
            undone: undone.clone(),
            carried_out,
        });
        self.screeners_changed(cx);
        self.hold(anchor);
        let working = self.writes.begin();
        let waited = rows.clone();
        cx.spawn(async move |this, cx| {
            let done = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    let done = if let_in {
                        screener::allow(&store, &address)
                    } else {
                        let blocked = crate::blocking::block(&*client, &store, &address);
                        // Said to have failed, it leaves nobody blocked: they wait again.
                        if blocked.is_err()
                            && (crate::blocking::set(&store, &address, false).is_err()
                                || screener::ask_again(&store, &address, &waited).is_err())
                        {
                            eprintln!("nimbra: could not save the blocked senders");
                        }
                        blocked.map(|_| ())
                    };
                    let _ = says.send(done.is_ok());
                    done
                })
                .await;
            tell(done.as_ref().map(|_| ()).map_err(|e| format!("{e:#}")));
            this.update(cx, |this, cx| {
                match done {
                    // Undone meanwhile: it waits again.
                    Ok(()) if let_in && !undone.get() => {
                        this.show_in_inbox(&account, rows.clone(), cx);
                        this.filter_let_in(&account, rows, cx);
                    }
                    Ok(()) => {}
                    // Undone meanwhile, which put the counts back.
                    Err(_) if undone.get() => {}
                    Err(error) => {
                        if !let_in {
                            this.recount_screened(&account, &rows, 1);
                        }
                        // Something else may be there to undo by now.
                        let last = this.undo_answered.as_ref();
                        if last.is_some_and(|last| Rc::ptr_eq(&last.undone, &undone)) {
                            this.undo_answered = None;
                            this.close_undo(cx);
                        }
                        this.fail(error, cx);
                    }
                }
                this.read_screeners(cx);
            })
            .ok();
        })
        .detach();
    }

    /// What waited left the server's inbox (`by` -1, blocked) or came back to it (1): its
    /// counts follow at once, not at the server's next answer.
    fn recount_screened(&mut self, account: &str, rows: &[Row], by: i32) {
        let shown = account == self.account_id;
        for row in rows.iter().filter(|row| row.unread) {
            let counts = if shown {
                &mut self.counts
            } else {
                self.account_counts.entry(account.to_string()).or_default()
            };
            for label in &row.labels {
                if label == "INBOX" || label.starts_with("CATEGORY_") {
                    crate::tally::shift(counts, label, by, by);
                }
            }
            if !shown && let Some(unread) = self.account_unread.get_mut(account) {
                *unread = unread.saturating_add_signed(by);
            }
        }
        self.tally.touch(account);
    }

    /// Takes a sender's rows out of those waiting, at once.
    fn take_waiting_from(&mut self, account: &str, address: &str) -> Vec<Row> {
        self.screeners_asked += 1;
        let Some(gate) = self.screeners.get_mut(account) else {
            return Vec::new();
        };
        let (theirs, left) = std::mem::take(&mut gate.waiting)
            .into_iter()
            .partition(|row| {
                mail::address_of(&row.sender_address)
                    .trim()
                    .eq_ignore_ascii_case(address)
            });
        gate.waiting = left;
        theirs
    }

    /// Z after Yes or No: the sender waits for an answer again.
    pub(super) fn undo_answer(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(answer) = self.undo_answered.take() else {
            return false;
        };
        let Answered {
            account,
            address,
            rows,
            let_in,
            undone,
            carried_out,
        } = answer;
        undone.set(true);
        let (Some(client), Some(store)) =
            (self.client_for(Some(&account)), self.store_of(&account))
        else {
            return true;
        };
        if let_in {
            self.take_out_of_inbox(&account, &rows, cx);
        } else {
            self.recount_screened(&account, &rows, 1);
        }
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let undone = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    let carried_out = carried_out.await.unwrap_or(true);
                    // A block that failed moved nothing, and was taken back.
                    if !let_in && carried_out {
                        let label = crate::blocking::known_label(&store);
                        let leave: Vec<&str> = label.iter().map(String::as_str).collect();
                        for row in &rows {
                            let Some(id) = &row.id else { continue };
                            // As unread as it was: blocking marked it read.
                            let back: &[&str] = if row.unread {
                                &["INBOX", "UNREAD"]
                            } else {
                                &["INBOX"]
                            };
                            client.relabel(id, back, &leave)?;
                        }
                        crate::blocking::set(&store, &address, false)?;
                    }
                    screener::ask_again(&store, &address, &rows)?;
                    screener::check(&*client, &store);
                    anyhow::Ok(())
                })
                .await;
            this.update(cx, |this, cx| {
                if let Err(error) = undone {
                    this.fail(error, cx);
                }
                this.read_screeners(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// Rows let in a moment ago are no longer put in the inbox's lists (`arrived`): the
    /// server's say whether they are there.
    fn forget_arrived(&mut self, account: &str, rows: &[Row]) {
        for id in rows.iter().filter_map(|row| row.id.as_deref()) {
            self.pending.forget(View::Inbox, account, id);
            for split in super::mailbox::SPLIT_TABS {
                self.pending.forget(split, account, id);
            }
        }
    }

    /// Rows let in a moment ago leave every inbox list again.
    fn take_out_of_inbox(&mut self, account: &str, rows: &[Row], cx: &mut Context<Self>) {
        self.forget_arrived(account, rows);
        let ids: Vec<&str> = rows.iter().filter_map(|row| row.id.as_deref()).collect();
        let shown = self.account_id.clone();
        let theirs = |m: &Mail| {
            m.account.as_deref().unwrap_or(&shown) == account
                && m.id
                    .as_deref()
                    .is_some_and(|id| ids.contains(&mail::thread_of_row(id)))
        };
        for (view, list) in self.cache.iter_mut() {
            if inbox_like(*view) {
                list.retain(|m| !theirs(m));
            }
        }
        if inbox_like(self.mailbox) {
            let mut list = crate::data::flatten_mails(self.listed());
            list.retain(|m| !theirs(m));
            self.install(list, cx);
        }
    }

    /// Over a conversation open in the Screener: who it is from, and the two answers.
    pub(super) fn screener_card(&self, t: &Theme, m: &Mail, cx: &mut Context<Self>) -> Div {
        let answer = |id: &'static str, kind, label: SharedString, tip: SharedString, let_in| {
            button(t, kind, &label, None)
                .id(id)
                .a11y_button(label)
                .aria_description(tip.clone())
                .press_soft()
                .tooltip(crate::ui::tip(t.dark, tip, ""))
                .on_click(cx.listener(move |this, _, _: &mut Window, cx| {
                    this.answer_sender(this.selected, let_in, cx)
                }))
        };
        super::reading::notice(t, None)
            .flex_wrap()
            .items_center()
            .text_size(dp(13.))
            .line_height(dp(18.))
            .child(icon("hat-glasses", 16., t.text3))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(160.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_color(t.text)
                            .child(t!("screener-ask", name = short(&m.sender, 40))),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_color(t.text3)
                            .child(m.sender_address.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(dp(8.))
                    .child(answer(
                        "screener-no",
                        ButtonKind::Secondary,
                        t!("screener-no"),
                        t!("screener-no-tip"),
                        false,
                    ))
                    .child(answer(
                        "screener-yes",
                        ButtonKind::Primary,
                        t!("screener-yes"),
                        t!("screener-yes-tip"),
                        true,
                    )),
            )
    }
}

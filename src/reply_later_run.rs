//! The Reply later pile in the window (`reply_later.rs`): put on it and taken off, listed,
//! and answered one after another, each reply opening the next.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{App, Context, Div, FocusHandle, FontWeight, SharedString, Window, div, prelude::*};
use nimbra_core::mail::{self, View};

use super::composer::{ComposeKind, Composer};
use super::finder::Scope;
use super::kept::kept_mail;
use super::list::{LIST_LEFT, LIST_RIGHT};
use super::{Nimbra, Status};
use crate::a11y::Accessible as _;
use crate::data::Mail;
use crate::reply_later;
use crate::theme::Theme;
use crate::ui::{ButtonKind, Press as _, button, dp};

/// The pile in this window.
#[derive(Default)]
pub(super) struct Later {
    /// Answering one after another: a reply sent opens the next.
    running: bool,
    /// True while `skip_later` closes the current reply so closing it does not end the run.
    skipping: bool,
    /// Focus handles for Answer in a row, Skip and Stop, created on first draw.
    focus: RefCell<HashMap<&'static str, FocusHandle>>,
    /// The conversations a reply just sent took off the pile, by its composer's serial: Undo
    /// puts them back.
    answered: Vec<(u64, (String, String))>,
}

impl Later {
    fn focus(&self, id: &'static str, cx: &App) -> FocusHandle {
        self.focus
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }
}

/// How many replies sent are remembered for Undo.
const REMEMBERED: usize = 8;

impl Nimbra {
    /// The pile is what is listed.
    pub(super) fn later_shown(&self) -> bool {
        self.mailbox.base() == View::Search && self.query == reply_later::SEARCH
    }

    /// Whether what is listed has a name of its own, a smart mailbox's or the pile's, and is
    /// no search the user typed.
    pub(super) fn named_list(&self) -> bool {
        self.smart_shown().is_some() || self.later_shown()
    }

    /// Whether `mail`'s conversation is on the pile.
    pub(super) fn is_later(&self, mail: &Mail) -> bool {
        reply_later::has(self.account_of(mail), super::message_window::key(mail))
    }

    /// Whether the list shows `mail` as far as the pile goes: one taken off leaves it at once.
    pub(super) fn later_takes(&self, mail: &Mail) -> bool {
        !self.later_shown() || self.is_later(mail)
    }

    /// Whether its row says so: not among the pile's own, all on it.
    pub(super) fn marks_later(&self, mail: &Mail) -> bool {
        !self.later_shown() && self.is_later(mail)
    }

    /// Whether an Answer in a row run is active.
    pub(super) fn later_running(&self) -> bool {
        self.later.running
    }

    /// Ends an Answer in a row run (ignored while `skip_later` closes the current reply).
    pub(super) fn end_later_run(&mut self) {
        if !self.later.skipping {
            self.later.running = false;
        }
    }

    /// Keeps an Answer in a row run active across an internal composer swap (such as Undo).
    pub(super) fn resume_later_run(&mut self) {
        self.later.running = true;
    }

    /// How many are on the pile, in the accounts shown together.
    pub(super) fn later_count(&self) -> usize {
        if self.settings.space_accounts().next().is_none() && self.is_demo() {
            return reply_later::count(std::iter::once(self.account_id.as_str()));
        }
        reply_later::count(self.settings.space_accounts().map(|a| a.id.as_str()))
    }

    /// Lists the pile, of every account.
    pub(super) fn open_later(&mut self, cx: &mut Context<Self>) {
        self.later.running = false;
        self.finder_scope = Some(if self.several_accounts() {
            Scope::All
        } else {
            Scope::Account(self.account_id.clone())
        });
        self.search_anywhere = false;
        // Read again from this computer first (`list_later_kept`).
        self.server_search = None;
        self.search_unkept(reply_later::SEARCH, None, cx);
    }

    /// Lists the pile, when it is what is shown, from the mail kept on this computer: at once,
    /// and offline too. The servers are asked only for what is not kept here
    /// (`server_search`), which then goes in beside it. Whether it was listed so.
    pub(super) fn list_later_kept(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.later_shown() || self.is_demo() || self.server_search.as_ref() == Some(&self.query)
        {
            return false;
        }
        let view = self.mailbox;
        let every = view.is_every();
        let shown = self.account_id.clone();
        let asked: Vec<_> = (self.settings.space_accounts())
            .filter(|account| every || account.id == shown)
            .map(|account| (account.id.clone(), self.db_of(&account.id)))
            .collect();
        let generation = self.account_gen;
        if self.mails.is_empty() {
            self.status = Status::Loading;
        }
        cx.spawn(async move |this, cx| {
            let read = cx.background_spawn(async move {
                let (mut mails, mut whole) = (Vec::new(), true);
                for (account, db) in asked {
                    let (rows, all) = reply_later::found_kept(db.as_deref(), &account);
                    let mark = (every || account != shown).then_some(account.as_str());
                    mails.extend(rows.into_iter().map(|row| kept_mail(row, mark)));
                    whole &= all;
                }
                mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                (mails, whole)
            });
            let (mails, whole) = read.await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation || this.mailbox != view || !this.later_shown() {
                    return;
                }
                if whole || !mails.is_empty() {
                    this.install(mails, cx);
                    this.status = Status::Ready;
                }
                if !whole {
                    this.server_search = Some(this.query.clone());
                    this.fetch_inbox(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// Puts the open (or picked) conversations on the pile, or, all on it already, takes
    /// them off.
    pub(super) fn toggle_later(&mut self, cx: &mut Context<Self>) {
        let rows = self.targets();
        self.toggle_later_of(&rows, cx);
    }

    pub(super) fn toggle_later_of(&mut self, rows: &[usize], cx: &mut Context<Self>) {
        if rows.is_empty() || self.in_drafts() || self.in_scheduled() {
            return;
        }
        let on = !rows.iter().all(|&i| self.is_later(&self.mails[i]));
        let next = rows.last().and_then(|&row| self.row_after(row));
        let mut changed = 0usize;
        for &row in rows {
            let mail = &self.mails[row];
            if reply_later::set(self.account_of(mail), super::message_window::key(mail), on) {
                changed += 1;
            }
        }
        if changed == 0 {
            return;
        }
        self.notice = Some(if on {
            t!("reply-later-added", n = changed)
        } else {
            t!("reply-later-removed", n = changed)
        });
        if !on && self.later_shown() {
            self.picked.clear();
            self.leave_later_row(next, cx);
            if self.visible().is_empty() {
                self.later.running = false;
            }
        }
        self.notify_sidebar(cx);
        cx.notify();
    }

    /// Puts one conversation (`account`, `key`) on the pile, or takes it off: used from a
    /// conversation's own window, which may not be listed in the main window.
    pub(super) fn toggle_later_key(&mut self, account: &str, key: &str, cx: &mut Context<Self>) {
        let on = !reply_later::has(account, key);
        if !reply_later::set(account, key, on) {
            return;
        }
        self.notice = Some(if on {
            t!("reply-later-added", n = 1)
        } else {
            t!("reply-later-removed", n = 1)
        });
        if !on && self.later_shown() {
            let row = (self.mails.iter()).position(|m| self.is_thread(m, account, key));
            if let Some(row) = row {
                let next = self.row_after(row);
                self.picked.remove(&row);
                if row == self.selected {
                    self.leave_later_row(next, cx);
                }
            }
            if self.visible().is_empty() {
                self.later.running = false;
            }
        }
        self.notify_sidebar(cx);
        cx.notify();
    }

    /// The open conversation left the pile's list: `next` opens in its place, else the first.
    fn leave_later_row(&mut self, next: Option<usize>, cx: &mut Context<Self>) {
        match next.filter(|&row| self.is_later(&self.mails[row])) {
            Some(row) => {
                self.open(row);
                if self.no_split() && self.later.running {
                    self.show_list(false, cx);
                }
                self.open_selected(cx);
            }
            None if self.select_first() => {
                if self.no_split() && self.later.running {
                    self.show_list(false, cx);
                }
                self.load_selected(cx);
            }
            None if self.no_split() => self.show_list(true, cx),
            None => {}
        }
    }

    /// A reply is on its way (sent, or scheduled): its conversation leaves the pile, and when
    /// answering one after another, the next one opens with its reply.
    pub(super) fn later_answered(&mut self, composer: &Composer) -> Option<(String, String)> {
        // A forward answers no one.
        composer.reply.as_ref()?;
        let answers = composer.answers.clone()?;
        let (account, thread) = &answers;
        if !reply_later::has(account, thread) {
            return None;
        }
        self.later.answered.push((composer.serial, answers.clone()));
        let excess = self.later.answered.len().saturating_sub(REMEMBERED);
        self.later.answered.drain(..excess);
        Some(answers)
    }

    /// After `later_answered`, once the reply is put away.
    pub(super) fn later_next(
        &mut self,
        (account, thread): (String, String),
        cx: &mut Context<Self>,
    ) {
        let open = self.later_shown()
            && (self.mails.get(self.selected))
                .is_some_and(|m| self.is_thread(m, &account, &thread));
        let next = self.row_after(self.selected);
        reply_later::set(&account, &thread, false);
        self.notify_sidebar(cx);
        if !open {
            return;
        }
        self.leave_later_row(next, cx);
        if self.later.running {
            self.answer_later(cx);
        }
    }

    /// A reply did not go (undone, or refused): its conversation is on the pile again. While
    /// another reply is being written, that one stays open.
    pub(super) fn later_unanswered(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(at) = self.later.answered.iter().position(|(s, _)| *s == serial) else {
            return;
        };
        let (_, (account, thread)) = self.later.answered.remove(at);
        reply_later::set(&account, &thread, true);
        // Its row was only hidden: it shows again, and is the one being answered.
        if self.later_shown()
            && self.compose.is_none()
            && let Some(row) =
                (self.mails.iter()).position(|m| self.is_thread(m, &account, &thread))
        {
            self.open(row);
            self.load_selected(cx);
        }
        self.notify_sidebar(cx);
    }

    /// Whether `mail` is `account`'s conversation `thread`.
    fn is_thread(&self, mail: &Mail, account: &str, thread: &str) -> bool {
        self.account_of(mail) == account
            && mail::thread_of_row(super::message_window::key(mail)) == mail::thread_of_row(thread)
    }

    /// Answers the pile one after another, from the open conversation or the first.
    pub(super) fn start_later(&mut self, cx: &mut Context<Self>) {
        let open = self.visible().contains(&self.selected) && !self.reader_idle;
        if !open && !self.select_first() {
            return;
        }
        self.later.running = true;
        if self.no_split() {
            self.show_list(false, cx);
        }
        self.open_selected(cx);
        self.answer_later(cx);
    }

    /// Opens a reply to the open conversation; with none left, that was the last.
    fn answer_later(&mut self, cx: &mut Context<Self>) {
        if self.visible().is_empty() {
            self.later.running = false;
            self.notice = Some(t!("reply-later-all-answered"));
        } else {
            self.open_compose(ComposeKind::Reply, cx);
        }
        cx.notify();
    }

    /// Leaves the open one on the pile and goes on to the next below it, or stops at the end.
    fn skip_later(&mut self, cx: &mut Context<Self>) {
        self.answer_on_load.take_if(|a| a.here.is_none());
        let rows = self.shown_rows();
        let at = rows.iter().position(|&row| row == self.selected);
        let next = at.and_then(|at| rows.get(at + 1)).copied();
        // What is written in the reply skipped is kept as its draft, as closing it does.
        if self.compose.is_some() {
            self.later.skipping = true;
            self.close_compose(cx);
            self.later.skipping = false;
        }
        let Some(next) = next else {
            self.later.running = false;
            cx.notify();
            return;
        };
        self.open(next);
        if self.no_split() {
            self.show_list(false, cx);
        }
        self.open_selected(cx);
        self.answer_later(cx);
    }

    fn stop_later(&mut self, cx: &mut Context<Self>) {
        self.later.running = false;
        self.answer_on_load.take_if(|a| a.here.is_none());
        if self.compose.is_some() {
            self.close_compose(cx);
        }
        cx.notify();
    }

    /// The ids of the buttons currently shown in `later_heading`.
    fn later_button_ids(&self) -> &'static [&'static str] {
        if !self.later_shown()
            || self.visible().is_empty()
            || (!self.list_open && !self.later.running)
        {
            return &[];
        }
        if self.later.running {
            &["later-stop", "later-skip"]
        } else {
            &["later-start"]
        }
    }

    /// Whether one of the Reply later heading buttons has the keyboard.
    pub(super) fn later_has_focus(&self, window: &Window) -> bool {
        let handles = self.later.focus.borrow();
        self.later_button_ids()
            .iter()
            .any(|id| handles.get(id).is_some_and(|h| h.is_focused(window)))
    }

    /// Moves keyboard focus into or along the Reply later heading buttons. Returns false
    /// when there are no buttons shown or focus stepped past either end.
    pub(super) fn step_later_focus(
        &self,
        forward: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let ids = self.later_button_ids();
        if ids.is_empty() {
            return false;
        }
        let handles: Vec<FocusHandle> = ids.iter().map(|id| self.later.focus(id, cx)).collect();
        let at = handles.iter().position(|h| h.is_focused(window));
        let next = match (at, forward) {
            (None, true) => Some(0),
            (None, false) => Some(handles.len() - 1),
            (Some(i), true) => (i + 1 < handles.len()).then_some(i + 1),
            (Some(i), false) => i.checked_sub(1),
        };
        let Some(next) = next else {
            return false;
        };
        crate::ui::set_keyboard_focus(true);
        window.focus(&handles[next], cx);
        true
    }

    /// The pile's line over its list: how many there are, and the buttons to answer them.
    pub(super) fn later_heading(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        if !self.later_shown() || self.visible().is_empty() {
            return None;
        }
        let small = |id: &'static str,
                     kind: ButtonKind,
                     words: SharedString,
                     run: fn(&mut Self, &mut Context<Self>)| {
            let focus = self.later.focus(id, cx);
            button(t, kind, &words, None)
                .relative()
                .py(dp(4.))
                .text_size(dp(12.))
                .id(id)
                .debug_selector(move || id.into())
                .track_focus(&focus)
                .key_context(super::reader_keys::STOP)
                .child(super::keyboard_menus::focus_ring(focus, 9., t.focus))
                .a11y_button(words)
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| run(this, cx)))
        };
        let buttons = if self.later.running {
            vec![
                small(
                    "later-stop",
                    ButtonKind::Ghost,
                    t!("reply-later-stop"),
                    Self::stop_later,
                ),
                small(
                    "later-skip",
                    ButtonKind::Secondary,
                    t!("reply-later-skip"),
                    Self::skip_later,
                ),
            ]
        } else {
            vec![small(
                "later-start",
                ButtonKind::Primary,
                t!("reply-later-start"),
                Self::start_later,
            )]
        };
        Some(
            div()
                .debug_selector(|| "later-heading".into())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(8.))
                .h(dp(44.))
                .pl(dp(LIST_LEFT))
                .pr(dp(LIST_RIGHT))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .text_size(dp(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text2)
                        .child(t!("reply-later-count", n = self.visible().len())),
                )
                .children(buttons),
        )
    }
}

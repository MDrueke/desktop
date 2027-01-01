//! The list of threads: its header and rows, pulling it down to reload, the pane for several
//! picked threads, and what an empty or cleared mailbox shows.

use super::finder::{found_preview, lit};
use super::group_row::GroupLook;
use super::*;
use crate::list_look::{Density, Landing, MailboxNames, Separation, ZeroLook};
use crate::when::Age;
use nimbra_core::settings::RowButton;
use std::rc::Rc;

/// Pull-to-refresh distances, in points: where a release triggers a refresh, where the
/// indicator rests while refreshing, and the distance the resistance is scaled to.
pub(super) const PULL_TRIGGER: f32 = 64.;

pub(super) const PULL_REST: f32 = 46.;

pub(super) const PULL_LIMIT: f32 = 420.;

/// The gap under the pull-to-refresh strip, `height` tall: it shrinks away as the strip
/// closes.
pub(super) fn pull_gap(height: f32) -> f32 {
    SLOT_GAP.min(height.max(0.))
}

/// Rubber-band resistance: the further the pull, the less the list follows.
pub(super) fn rubber_band(pull: f32) -> f32 {
    (1. - 1. / (pull * 0.55 / PULL_LIMIT + 1.)) * PULL_LIMIT
}

/// Where the indicator is, `start.elapsed()` after being let go.
///
/// Settling at the "checking" height uses a critically damped spring (no overshoot).
/// Going back up (to 0) is a short, plain ease-out: quick, with no spring tail.
pub(super) fn settle(from: f32, to: f32, start: std::time::Instant) -> f32 {
    let t = start.elapsed().as_secs_f32();
    if to == 0. {
        let p = (t / CLOSE_SECONDS).min(1.);
        return from * (1. - p).powi(3);
    }
    if t >= SETTLE_SECONDS {
        return to;
    }
    let k = 13. * t;
    to + (from - to) * (-k).exp() * (1. + k)
}

/// How long the pull-to-refresh strip takes to close.
pub(super) const CLOSE_SECONDS: f32 = 0.22;

/// How long the momentum after a pull is let go is swallowed for, at most.
pub(super) const PULL_COAST: Duration = Duration::from_millis(1500);

pub(super) const SETTLE_SECONDS: f32 = 0.7;

/// How narrow and how wide the list can be dragged.
pub(super) const LIST_MIN: f32 = 300.;
pub(super) const LIST_MAX: f32 = 720.;
/// The least the reading pane keeps beside the list in a narrow window: room for its
/// toolbar's icons once they drop their words.
pub(super) const READER_MIN: f32 = 420.;

/// The least the list keeps over the reading pane, and the pane under it: the bar of each,
/// and some of what is in it.
const LIST_MIN_H: f32 = 160.;
const READER_MIN_H: f32 = 260.;
/// The list's part of the window over the reading pane, until it is dragged.
const LIST_PART: f32 = 0.4;

/// What a window too narrow for every pane goes without (design points). Tiling window
/// managers on Linux size a window below `ui::MIN_WINDOW`, which macOS and Windows never do,
/// so the steps sit below it: first the docked sidebar (it still floats in at the left
/// edge), then the list beside the reading pane, which shows as with No split. A sidebar
/// docked there all the same (← to it, or shown by hand) takes its room from the panes:
/// the reading pane gives way to it, as with No split, rather than being squeezed to a
/// column of single words, and comes back once the sidebar goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Narrow {
    pub no_sidebar: bool,
    pub no_split: bool,
}

impl Narrow {
    /// For a window `width` wide with a sidebar `docked` that wide (0 for none). Half a
    /// point of slack, for a window at exactly its smallest.
    pub(super) fn at(width: f32, docked: f32) -> Self {
        let no_sidebar = width < crate::ui::MIN_WINDOW.0 - 0.5;
        let room = if no_sidebar { width - docked } else { width };
        Narrow {
            no_sidebar,
            no_split: room < LIST_MIN + READER_MIN - 0.5,
        }
    }
}

/// The most Select all picks: more than that is loaded and acted on one by one, which
/// takes too long to be what was meant.
pub(super) const SELECT_ALL_MOST: usize = 2000;

/// How many rows are listed at most to find the first unread one (`seeking_unread`).
const SEEK_ROWS: usize = 2000;

impl Nimbra {
    /// Whether nothing on screen means Inbox Zero, rather than nothing in this mailbox.
    pub(super) fn is_zero(&self) -> bool {
        shows_zero(
            self.mailbox,
            self.is_demo(),
            self.all_cleared(),
            self.next_pages.contains_key(&self.mailbox),
            self.all_inboxes_whole,
        )
    }

    /// Every thread that is listed was cleared, rather than some being filtered away.
    pub(super) fn all_cleared(&self) -> bool {
        let mut rows = self.mails.iter().zip(&self.done);
        rows.all(|(mail, done)| *done || mail.beyond)
    }

    /// Relabels the rows' times ("9:41" becomes "Wed") and moves them from Today to Earlier
    /// once the day is over. Checked against the wall clock at each frame, a cheap read
    /// that also catches waking from sleep, and woken at midnight by one timer when
    /// nothing else is drawn.
    pub(super) fn roll_day(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        let now = std::time::SystemTime::now();
        match self.day_ends {
            Some(end) if now < end => {
                if self.day_timer.is_none() {
                    self.wake_at_day_end(end.duration_since(now).unwrap_or_default(), cx);
                }
                return;
            }
            Some(_) => {
                self.unfold_dates();
                self.relabel_times();
            }
            None => {}
        }
        let end = std::time::SystemTime::from(next_day_start(&chrono::Local::now()));
        self.day_ends = Some(end);
        self.wake_at_day_end(end.duration_since(now).unwrap_or_default(), cx);
    }

    /// The rows' times again, for another day or another language. Snoozed and Reminders say
    /// when a conversation comes back, and Scheduled when a message goes out.
    pub(super) fn relabel_times(&mut self) {
        let shown = self.account_id.as_str();
        let snoozed = self.snoozed.iter().chain(&self.snoozed_elsewhere);
        let back: std::collections::HashMap<_, _> = snoozed
            .map(|s| {
                let whose = super::threads::owner_of(s, shown);
                ((s.no_reply, whose, s.thread_id.as_str()), s.until_ms)
            })
            .collect();
        let relabel = |view: View, mail: &mut Mail| {
            let id = mail.id.as_deref().unwrap_or_default();
            if super::scheduled_view::scheduled_row(id) {
                mail.time = crate::scheduled_box::sends(mail.timestamp_ms).into();
                return;
            }
            let until = match view.base() {
                view @ (View::Snoozed | View::Reminders) => {
                    let whose = mail.account.as_deref().unwrap_or(shown);
                    back.get(&(view == View::Reminders, whose, id)).copied()
                }
                _ => None,
            };
            mail.refresh_time();
            if let Some(until) = until {
                mail.time = super::threads::snooze_time(until);
            }
        };
        for mail in &mut self.mails {
            relabel(self.mailbox, mail);
        }
        for (view, mails) in &mut self.cache {
            for mail in mails {
                relabel(*view, mail);
            }
        }
        for hit in &mut self.finder_hits {
            hit.mail.refresh_time();
            hit.time = hit.mail.time.clone();
        }
    }

    fn wake_at_day_end(&mut self, wait: Duration, cx: &mut Context<Self>) {
        self.day_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(wait + Duration::from_millis(500))
                .await;
            this.update(cx, |this, cx| {
                this.day_timer = None;
                cx.notify();
            })
            .ok();
        }));
    }

    /// What `save_if_zero_changed` goes by, taken without walking the rows' accounts: it
    /// runs on every redraw request, animation frames included.
    pub(super) fn zero_inputs(&self) -> ZeroInputs {
        ZeroInputs {
            mailbox: self.mailbox,
            ready: self.status == Status::Ready,
            whole: self.all_inboxes_whole,
            account_gen: self.account_gen,
            rows: (self.mails.as_ptr() as usize, self.mails.len()),
            left: self.done.iter().filter(|done| !**done).count(),
            saved_empty: self.inbox_saved_empty,
            saved_empty_elsewhere: self.inboxes_saved_empty.values().filter(|e| **e).count(),
            accounts: self.settings.space_accounts().count(),
            stores: usize::from(self.store.is_some()) + self.other_stores.len(),
        }
    }

    /// Everything listed was cleared and more is on its way: that is loading, not empty.
    pub(super) fn next_page_coming(&self) -> bool {
        !self.is_demo() && self.open_group.is_none() && self.all_cleared() && self.more().is_some()
    }

    /// Still loading what was empty when it was last saved.
    pub(super) fn opening_to_zero(&self) -> bool {
        self.status == Status::Loading
            && match self.mailbox {
                View::Inbox => self.store.is_none() && self.inbox_saved_empty,
                View::ALL_INBOXES => self.all_inboxes_saved_empty,
                _ => false,
            }
    }

    /// Whether mail is known to be in some account's Inbox, whatever All inboxes last had.
    pub(super) fn inbox_has_mail(&self) -> bool {
        let here = self
            .cache
            .get(&View::Inbox)
            .is_some_and(|mails| !mails.is_empty());
        let elsewhere = self
            .account_unread
            .iter()
            .any(|(id, unread)| *id != self.account_id && *unread > 0);
        here || elsewhere
    }

    /// Threads picked with no split: the reading toolbar's actions, done to all of
    /// them, with how many are picked and ways to pick all or none. It takes the list
    /// header's place, where the reader's toolbar is when one is open, `width` wide.
    fn bulk_bar(&self, t: &Theme, width: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let targets = self.targets();
        let all = targets.len() >= self.own_rows().len();
        let starred = targets.iter().all(|i| self.mails[*i].starred);
        let count = if all {
            t!("list-all-selected", n = targets.len())
        } else {
            t!("list-selected", n = targets.len())
        };
        let word = |label: &str| 9. + text_width(label, 13.5, crate::theme::SANS, cx) * 1.05 + 9.;
        let extra = word(&count)
            + if all {
                0.
            } else {
                word(&t!("list-select-all"))
            };
        let drafts = self.mailbox.base() == View::Drafts;
        let quick = if self.quick_button() { 32. } else { 0. };
        let needs = super::reading::worded_bulk(extra, drafts, &self.done_word(), cx) + quick;
        let narrow = width < needs;
        let worded = self.look.worded_buttons
            && !drafts
            && width >= needs + super::reading::worded_last(self.label_word(), cx);
        let words = |label: String, color: Hsla| {
            div()
                .flex_none()
                .flex()
                .items_center()
                .h(dp(30.))
                .px(dp(9.))
                .rounded(dp(8.))
                .text_size(dp(13.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(label)
        };
        let hover = t.hover;
        toolbar(t)
            // Where the reader has its list button: none picked, as Esc does.
            .child(
                icon_button(t, "x")
                    .id("clear-picked")
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("list-clear-selection"), "esc")
                    .on_click(cx.listener(|this, _, _, cx| this.clear_picked(cx))),
            )
            .child(toolbar_rule(t, 7., if narrow { 7. } else { 9. }))
            .map(|d| self.first_actions(d, t, narrow, cx))
            .child(words(count.to_string(), t.text3))
            .when(!all, |d| {
                d.child(
                    words(t!("list-select-all").to_string(), t.violet)
                        .id("select-all")
                        .ml(dp(-9.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            t!("list-select-all"),
                            crate::shortcuts::label("select-all"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.select_all(cx))),
                )
            })
            .child(div().flex_1())
            .map(|d| self.last_actions(d, t, starred, worded, cx))
            // The picked conversations' toolbar, for a screen reader, named by how many.
            .id("list-bulk-bar")
            .role(gpui::Role::Toolbar)
            .aria_label(count)
    }

    /// ⌘A: every thread of the mailbox is picked, not only those listed so far: the rest
    /// of it loads page after page, each picked as it comes (`keep_selecting_all`), up to
    /// `SELECT_ALL_MOST`.
    pub(super) fn select_all(&mut self, cx: &mut Context<Self>) {
        // The list is under the Subscriptions page.
        if self.subscriptions.is_open() {
            return;
        }
        self.wake_older(cx);
        let visible = self.own_rows();
        if visible.len() >= 2 {
            self.picked = visible.into_iter().take(SELECT_ALL_MOST).collect();
        }
        self.selecting_all =
            (self.more_to_list() && !self.ends_folded() && self.picked.len() < SELECT_ALL_MOST)
                .then_some((self.mailbox, self.picked.len()));
        cx.notify();
    }

    /// Select all, as pages of the mailbox land: picks what is listed now, and says whether
    /// to load the next page. It ends when the whole mailbox is in (or as much as loads), at
    /// `SELECT_ALL_MOST`, or when the mailbox or what is picked changed meanwhile.
    pub(super) fn keep_selecting_all(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((view, picked)) = self.selecting_all else {
            return false;
        };
        if view != self.mailbox || self.picked.len() != picked {
            self.selecting_all = None;
            return false;
        }
        let visible = self.own_rows();
        if visible.len() >= 2 {
            self.picked = visible.into_iter().take(SELECT_ALL_MOST).collect();
        }
        let capped = self.picked.len() >= SELECT_ALL_MOST;
        let more = self.more_to_list() && !self.ends_folded() && !capped;
        self.selecting_all = more.then_some((view, self.picked.len()));
        if capped {
            self.notice = Some(t!(
                "list-selected-first",
                n = SELECT_ALL_MOST,
                count = crate::i18n::number(SELECT_ALL_MOST as u64)
            ));
        }
        cx.notify();
        more
    }

    /// Beside the list, before a thread is opened: the mailbox, what is unread in it, and
    /// the keys that open one. Nothing of any thread is shown, so none is read by accident.
    pub(super) fn idle_pane(&self, t: &Theme) -> impl IntoElement {
        let line = idle_line(self.mailbox, || self.unread_shown());
        // A key and what it does; a key set to nothing is left out.
        let hint = |ids: &[&str], what: SharedString| {
            let keys: Vec<SharedString> = ids
                .iter()
                .map(|id| crate::shortcuts::label(id))
                .filter(|k| !k.is_empty())
                .collect();
            (!keys.is_empty()).then(|| {
                div()
                    .flex()
                    .items_center()
                    .gap(dp(4.))
                    .children(keys.iter().map(|k| kbd(t, k)))
                    .child(div().w(dp(2.)))
                    .child(meta(what, t.text3))
            })
        };
        div()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px(dp(EMPTY_SIDE))
            .text_center()
            .bg(t.surface)
            .child(empty_tile(t, super::palette::view_icon(self.mailbox)))
            .child(div().h(dp(EMPTY_TILE_GAP)).flex_none())
            .child(empty_heading(
                title_text(&self.inbox_name(), 28., t.text)
                    .id("idle-title")
                    .role(gpui::Role::Heading)
                    // In the reader, standing for a conversation's subject (level 1).
                    .aria_level(1)
                    .aria_label(self.inbox_name()),
                empty_line(line.clone(), t.text2)
                    .id("idle-line")
                    .role(gpui::Role::Paragraph)
                    .aria_label(line),
            ))
            .child(div().h(dp(28.)).flex_none())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .items_center()
                    .gap_x(dp(20.))
                    .gap_y(dp(10.))
                    .children(hint(&["next", "prev"], t!("list-idle-move")))
                    .children(hint(&["full-view"], t!("list-idle-open")))
                    .children(hint(&["compose"], t!("list-compose"))),
            )
    }

    /// Several threads picked, beside the list: the first few stacked as cards, and what can
    /// be done to all of them.
    pub(super) fn bulk_pane(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.targets().len();
        // `shortcut`: the action's name in `shortcuts::TABLE`. Its key shows when pointed at;
        // with no key, the button's own words say it all.
        let action = |id: &'static str, name: &'static str, label: SharedString, shortcut: &str| {
            let key = crate::shortcuts::label(shortcut);
            button(t, ButtonKind::Secondary, &label, None)
                .id(id)
                .a11y_button(label.clone())
                .when(!key.is_empty(), |d| d.labelled_tip(t.dark, label, key))
                .press_soft()
                .child(icon(name, 14., t.text2))
        };
        let row_of_actions = || div().flex().flex_wrap().justify_center().gap(dp(8.));
        let drafts = self.in_drafts();
        let targets = self.targets();
        // The first on top; the next two peek out above it, narrower and fainter.
        const CARD_W: f32 = 300.;
        const CARD_H: f32 = 64.;
        const STEP: f32 = 10.;
        let behind = count.min(3) - 1;
        let card = |k: usize, i: usize| {
            let m = &self.mails[i];
            let inset = 14. * k as f32;
            div()
                .absolute()
                .top(dp(STEP * (behind - k) as f32))
                .left(dp(inset))
                .w(dp(CARD_W - 2. * inset))
                .h(dp(CARD_H))
                .rounded(dp(12.))
                .bg(t.raised)
                .border_1()
                .border_color(if k == 0 { t.border } else { t.border_strong })
                .shadow(vec![shadow(t.shadow, 6., 18., -4.)])
                .when(k > 0, |d| d.opacity(1. - 0.2 * k as f32))
                .when(k == 0, |d| {
                    d.flex()
                        .items_center()
                        .gap(dp(12.))
                        .px(dp(14.))
                        .child(self.sender_avatar(m, drafts, 32.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w(dp(0.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .truncate()
                                        .child(m.sender.clone()),
                                )
                                .child(
                                    div()
                                        .text_color(t.text2)
                                        .truncate()
                                        .child(m.subject.clone()),
                                ),
                        )
                })
        };

        let inbox_like = inbox_like(self.mailbox);
        div()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(dp(18.))
            .bg(t.surface)
            // The first few picked, stacked as cards.
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(dp(CARD_W))
                    .h(dp(CARD_H + STEP * behind as f32))
                    .children(
                        targets
                            .iter()
                            .take(3)
                            .enumerate()
                            .rev()
                            .map(|(k, i)| card(k, *i)),
                    ),
            )
            .child(
                title_text(&t!("list-bulk-selected", n = count), 28., t.text)
                    .id("bulk-title")
                    .role(gpui::Role::Heading)
                    .aria_level(1)
                    .aria_label(t!("list-bulk-selected", n = count))
                    .px(dp(EMPTY_SIDE))
                    .text_center(),
            )
            // Two rows, what it is and where it goes, so a wrap never strands one button.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(dp(8.))
                    .child(
                        row_of_actions()
                            .when(
                                inbox_like
                                    || matches!(
                                        self.mailbox.base(),
                                        View::Done
                                            | View::Spam
                                            | View::Trash
                                            | View::Snoozed
                                            | View::Reminders
                                    ),
                                |d| {
                                    d.child(
                                        action(
                                            "bulk-done",
                                            "done",
                                            if inbox_like {
                                                t!("list-mark-done")
                                            } else {
                                                t!("list-move-to-inbox")
                                            },
                                            "mark-done",
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| this.mark_done(cx))),
                                    )
                                },
                            )
                            .when(!drafts, |d| {
                                d.child(
                                    action(
                                        "bulk-read",
                                        "mail",
                                        t!("list-read-or-unread"),
                                        "mark-unread",
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| this.toggle_unread(cx))),
                                )
                            })
                            .child(
                                action(
                                    "bulk-star",
                                    crate::flags::icon("star"),
                                    t!("list-star"),
                                    "toggle-star",
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_star(cx))),
                            ),
                    )
                    .child(
                        row_of_actions()
                            .when(!self.targets_in_folders(), |d| {
                                let words = menus::label_menu_words(self.targets_keep_tags());
                                d.child(
                                    action("bulk-label", "tag", words, "label")
                                        .relative()
                                        .child(menus::anchor_for(&self.menu_anchors, Menu::Labels))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_menu(Menu::Labels, window, cx)
                                        })),
                                )
                            })
                            .child(
                                action("bulk-move", "folder-input", t!("list-move-to"), "move-to")
                                    .relative()
                                    .child(menus::anchor_for(&self.menu_anchors, Menu::MoveTo))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.toggle_menu(Menu::MoveTo, window, cx)
                                    })),
                            )
                            .when(self.quick_button(), |d| {
                                d.child(
                                    action("bulk-quick", "zap", t!("settings-quick-actions"), "")
                                        .relative()
                                        .child(menus::anchor_for(&self.menu_anchors, Menu::Quick))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_menu(Menu::Quick, window, cx)
                                        })),
                                )
                            })
                            .when(inbox_like && !self.is_demo(), |d| {
                                d.child(
                                    action("bulk-snooze", "clock", t!("list-snooze"), "snooze")
                                        .on_click(cx.listener(
                                            |this, event: &gpui::ClickEvent, window, cx| {
                                                this.open_snooze(Some(event.position()), window, cx)
                                            },
                                        )),
                                )
                            })
                            .when(self.reports_spam(), |d| {
                                d.child(
                                    action("bulk-spam", "ban", t!("list-spam"), "report-spam")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.remove_selected(mail::Change::Spam, cx)
                                        })),
                                )
                            })
                            .child(
                                action(
                                    "bulk-trash",
                                    "trash",
                                    if drafts {
                                        t!("compose-discard")
                                    } else {
                                        t!("list-trash")
                                    },
                                    "trash",
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.trash(cx))),
                            ),
                    ),
            )
            .child(
                button(
                    t,
                    ButtonKind::Ghost,
                    &t!("list-clear-selection"),
                    Some("esc"),
                )
                .id("bulk-clear")
                .a11y_button(t!("list-clear-selection"))
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.clear_picked(cx))),
            )
    }

    /// Pull to refresh, in the style of the system's: the list stretches with rubber-band
    /// resistance, letting go past the threshold starts the refresh, and the indicator
    /// springs back when it is done. Only a trackpad gesture that begins with the list
    /// already at the top counts, so the momentum of a normal scroll up never triggers it.
    pub(super) fn pull_list(&mut self, event: &gpui::ScrollEvent, cx: &mut Context<Self>) {
        let at_top = f32::from(self.list_scroll.offset().y) >= -0.5;
        match event.touch_phase {
            gpui::TouchPhase::Started => {
                self.pull_armed = at_top && !self.pull_hold;
                self.pull_coast = None;
                return;
            }
            gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => {
                self.pull_armed = false;
                if self.pull <= 0. {
                    return;
                }
                let shown = rubber_band(self.pull);
                self.pull = 0.;
                self.pull_coast = Some(std::time::Instant::now());
                self.pull_gen += 1;
                self.pull_done = false;
                // One the system took away is undone, whatever its length.
                let lifted = event.touch_phase == gpui::TouchPhase::Ended;
                if lifted && shown >= PULL_TRIGGER && !self.fetching() {
                    // Settle at the resting height and stay there while mail is fetched.
                    self.pull_anim = Some((shown, PULL_REST, std::time::Instant::now()));
                    self.pull_hold = true;
                    self.reload(cx);
                } else {
                    self.pull_anim = Some((shown, 0., std::time::Instant::now()));
                }
                cx.notify();
                return;
            }
            gpui::TouchPhase::Moved => {}
        }
        if f32::from(event.delta.pixel_delta(to_screen(18.)).y) < 0. && self.near_list_end() {
            self.wake_older(cx);
        }
        // The momentum macOS sends once the fingers have lifted off a pull (as `Moved`) is
        // the pull's: the list stays at the top while the strip closes or holds, as the
        // system's own lists do. The list has already scrolled by it, so it goes back.
        if let Some(since) = self.pull_coast {
            if since.elapsed() < PULL_COAST && event.delta.precise() {
                self.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
                cx.notify();
                return;
            }
            self.pull_coast = None;
        }
        // A mouse's wheel turns in lines and never lets go: a pull by it would stay open.
        if !self.pull_armed || !event.delta.precise() {
            return;
        }
        let dy = f32::from(event.delta.pixel_delta(to_screen(18.)).y);
        if (dy > 0. && at_top) || (dy < 0. && self.pull > 0.) {
            self.pull = (self.pull + dy).max(0.);
            self.pull_anim = None;
            // While the list is being pulled it must not scroll as well, or the two
            // movements fight each other.
            self.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
            cx.notify();
        }
    }

    /// While the fingers are down on a list they can pull: hears them lift anywhere in the
    /// window. The list may be gone from under them by then (another mailbox opened, something
    /// drawn over it), and the strip stayed open at "Release to refresh", or the next scroll
    /// by a mouse opened it. A new gesture closes a pull whose end never came.
    pub(super) fn pull_release(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, _, cx| {
                    if phase != gpui::DispatchPhase::Capture
                        || event.touch_phase == gpui::TouchPhase::Moved
                    {
                        return;
                    }
                    entity.update(cx, |this, cx| {
                        if !this.pull_armed && this.pull <= 0. {
                            return;
                        }
                        if this.pull <= 0. {
                            this.pull_armed = false;
                            return;
                        }
                        let mut end = event.clone();
                        if end.touch_phase == gpui::TouchPhase::Started {
                            end.touch_phase = gpui::TouchPhase::Cancelled;
                        }
                        this.pull_list(&end, cx);
                    });
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// The strip at the top of the list while pulling, refreshing or settling.
    fn pull_indicator(&self, t: &Theme) -> Option<AnyElement> {
        let strip = |height: f32, label: SharedString, spin: bool, turn: f32| {
            let arrow = icon("reload", 15., t.violet);
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(dp(8.))
                .h(dp(height.max(0.)))
                .overflow_hidden()
                .child(if spin {
                    crate::ui::spinning(arrow, Duration::from_millis(800)).into_any_element()
                } else {
                    arrow
                        .with_transformation(Transformation::rotate(percentage(turn)))
                        .into_any_element()
                })
                .child(meta(label, t.text3))
        };
        if self.pull > 0. {
            // Following the finger: no animation, just the stretched height.
            let shown = rubber_band(self.pull);
            let ready = shown >= PULL_TRIGGER;
            return Some(
                strip(
                    shown,
                    if ready {
                        t!("list-release-to-refresh")
                    } else {
                        t!("list-pull-to-refresh")
                    },
                    false,
                    (shown / PULL_TRIGGER).min(1.) * 0.75,
                )
                .opacity(0.45 + 0.55 * (shown / PULL_TRIGGER).min(1.))
                .into_any_element(),
            );
        }
        let (from, to, start) = self.pull_anim.filter(|_| self.pull_height().is_some())?;
        let label = if self.pull_hold {
            t!("list-checking-for-mail")
        } else if self.pull_done {
            t!("list-pull-done")
        } else {
            SharedString::default()
        };
        Some(
            strip(settle(from, to, start), label, self.pull_hold, 0.75)
                .with_animation(
                    ("pull-settle", self.pull_gen),
                    // The animation only keeps frames coming; the height follows the spring.
                    Animation::new(Duration::from_secs_f32(SETTLE_SECONDS + 0.1)),
                    move |strip, _| strip.h(dp(settle(from, to, start))),
                )
                .into_any_element(),
        )
    }

    /// The message list in a wrapper whose width slides open or shut after a toggle, the
    /// same way the sidebar does. Once it has finished closing it is not drawn at all.
    pub(super) fn list_slot(&self, pane: &Entity<super::panes::PaneView>) -> Option<AnyElement> {
        const SLIDE: Duration = Duration::from_millis((PANEL_SLIDE_SECONDS * 1000.) as u64);
        let moving = self.list_moving();
        if !self.list_open && !moving {
            return None;
        }
        let list = super::panes::embed(pane);
        if self.below() {
            return Some(
                div()
                    .flex_none()
                    .w_full()
                    .h(dp(self.list_h()))
                    .child(list)
                    .into_any_element(),
            );
        }
        if self.list_fills() {
            return Some(
                div()
                    .flex_none()
                    .w(dp(self.list_w()))
                    .h_full()
                    .child(list)
                    .into_any_element(),
            );
        }
        let width = self.list_shown();
        // The list keeps its width while the slot around it grows or shrinks, so its rows
        // slide instead of re-wrapping on every frame.
        let slot = div()
            .flex()
            .justify_end()
            .flex_none()
            .h_full()
            .overflow_hidden()
            .child(div().flex_none().w(dp(width)).h_full().child(list));
        if !moving {
            return Some(slot.w(dp(width)).into_any_element());
        }
        let (from, to) = if self.list_open { (0., 1.) } else { (1., 0.) };
        Some(
            slot.with_animation(
                ("list-width", self.list_gen),
                Animation::new(SLIDE).with_easing(panel_ease),
                move |slot, delta| slot.w(dp(width * (from + (to - from) * delta))),
            )
            .into_any_element(),
        )
    }

    /// Over the reading pane it does not slide: the emails, which are native views, would
    /// trail behind the pane's edge.
    pub(super) fn list_moving(&self) -> bool {
        !self.below()
            && self
                .list_toggled
                .is_some_and(|at| at.elapsed().as_secs_f32() < PANEL_SLIDE_SECONDS)
    }

    /// The width the list keeps while it slides away to make room for the Ask panel.
    fn list_leaving(&self) -> Option<f32> {
        let leaving = !self.list_open && self.list_moving();
        self.ask.list_from.filter(|_| leaving)
    }

    /// Rows as wide as the window's: no split, and not still sliding away from beside.
    fn list_wide(&self) -> bool {
        self.below() || (self.no_split() && self.list_leaving().is_none())
    }

    /// No split: picked in Settings › Appearance, or the window is too narrow for the list
    /// beside the reading pane (`Narrow`).
    pub(super) fn no_split(&self) -> bool {
        self.look.no_split || self.narrow.no_split
    }

    /// The reading pane under the list (Settings › Appearance), where the window is tall
    /// enough for both.
    pub(super) fn below(&self) -> bool {
        self.look.below && !self.no_split()
    }

    /// The list's height over the reading pane: as dragged, but both keep their least.
    pub(super) fn list_h(&self) -> f32 {
        let window = self
            .frame
            .map_or(crate::ui::MIN_WINDOW.1, |f| from_screen(f.size.height));
        self.look
            .list_height
            .unwrap_or(window * LIST_PART)
            .min(window - READER_MIN_H)
            .max(LIST_MIN_H)
    }

    /// Where the reading pane starts once any slide ends, from the window's left and top.
    pub(super) fn reader_at(&self) -> (f32, f32) {
        let top = if self.below() && self.list_open {
            self.list_h()
        } else {
            0.
        };
        (self.pane_layout().1, top)
    }

    /// The line between the list and the reading pane under it: drag it to size them,
    /// double-click it for the first height. Drawn after both panes, so it hears a press
    /// before the row or the toolbar under it and keeps it from them. It hides neither from
    /// the pointer, whose moves the window's own listeners follow.
    pub(super) fn list_height_handle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("list-resize")
            .absolute()
            .left_0()
            .right_0()
            .top(dp(self.list_h() - 4.))
            .h(dp(7.))
            .cursor(gpui::CursorStyle::ResizeUpDown)
            .hover(|s| s.bg(gpui::white().opacity(0.06)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    // With Swipe with the mouse on, the row under it heard the press first.
                    this.swiping.forget_press();
                    // Twice: back to its first height.
                    if event.click_count == 2 {
                        this.list_grab = None;
                        this.drag_list_height(None);
                        this.set_look(this.look, cx);
                    } else {
                        this.list_grab = Some((from_screen(event.position.y), this.list_h()));
                    }
                }),
            )
    }

    /// Dragged to `height` over the reading pane; None for its first height.
    pub(super) fn drag_list_height(&mut self, height: Option<f32>) {
        self.look.list_height = height;
        if height.is_some() {
            // No further than it shows, so dragging back moves it at once.
            self.look.list_height = Some(self.list_h());
        }
    }

    /// The list shown, at once, as when switching between beside and no split.
    pub(super) fn reset_list(&mut self) {
        self.list_open = true;
        self.list_toggled = None;
        self.focus_restore = None;
        self.ask.list_from = None;
    }

    /// Fits the panes to `window`'s width each time it crosses one of `Narrow`'s steps. The
    /// sidebar sent away comes back once there is room, unless it was hidden or shown by
    /// hand meanwhile; the choice kept for the next launch stays as it was.
    pub(super) fn fit_panes(&mut self, window: &Window, cx: &mut Context<Self>) {
        let width = from_screen(window.bounds().size.width);
        let mut narrow = Narrow::at(width, 0.);
        // With the panel beside the mail, the sidebar goes before the email is squeezed.
        let (side, ask) = (self.side_w(), self.ask_room());
        narrow.no_sidebar |= ask > 0. && width - side - ask < READER_MIN - 0.5;
        let was = self.narrow;
        // The list as last drawn, before the sidebar or the panel moves it.
        let list_from = self.list_beside(0.);
        self.narrow.no_sidebar = narrow.no_sidebar;
        if narrow.no_sidebar != was.no_sidebar {
            let away = narrow.no_sidebar && self.sidebar_open && !self.sidebar_for_keys;
            let back = !narrow.no_sidebar
                && self.sidebar_narrowed
                && !self.sidebar_open
                && self.focus_restore.is_none();
            if away || back {
                self.slide_sidebar(cx);
                // The first frame (no frame kept yet): opening narrow, nothing slides.
                if self.frame.is_none() {
                    self.sidebar_toggled = None;
                }
            }
            if away && self.pane == Pane::Sidebar {
                self.pane = Pane::List;
            }
            self.sidebar_narrowed = away;
        }
        // The split, with the sidebar as it now is: docked (or on its way in), it takes its
        // room from the panes.
        let docked = if self.sidebar_open { self.side_w() } else { 0. };
        narrow.no_split = if self.look.below {
            from_screen(window.bounds().size.height) < LIST_MIN_H + READER_MIN_H
        } else {
            Narrow::at(width, docked).no_split
        };
        // The panel takes its room from the split too.
        let for_ask = ask > 0.
            && !self.look.below
            && !narrow.no_split
            && width - docked - ask < LIST_MIN + READER_MIN;
        narrow.no_split |= for_ask;
        let reading = !self.reader_waits();
        self.narrow = narrow;
        if narrow.no_split != was.no_split && !self.look.no_split {
            let before = (self.list_open, self.focus_restore);
            self.reset_list();
            if for_ask {
                // The conversation stays in view: it is what the panel is asked about.
                self.list_open = !reading;
                self.ask.list_was = Some(before);
            } else if let Some((open, restore)) = self.ask.list_was.take_if(|_| !narrow.no_split) {
                // As it was before the panel, hidden or in full view.
                self.list_open = open;
                // Not full view any more with the sidebar shown since.
                self.focus_restore = restore.filter(|_| !self.sidebar_open);
            }
            // It slides with the panel that has just been opened or closed.
            if self.list_open != before.0
                && let Some(at) = self.ask.sliding()
            {
                self.ask.list_from = for_ask.then_some(list_from);
                self.list_toggled = Some(at);
                self.list_gen += 1;
            }
        }
    }

    /// Hides or shows the message list, leaving the reading pane the full width.
    pub(super) fn toggle_list(&mut self, cx: &mut Context<Self>) {
        if self.no_split() {
            return self.show_list(!self.list_open, cx);
        }
        self.list_open = !self.list_open;
        if self.list_open {
            self.focus_restore = None;
        }
        self.list_grab = None;
        self.list_toggled = (!crate::system::reduces_motion()).then(std::time::Instant::now);
        self.list_gen += 1;
        cx.notify();
    }

    /// No split: the list across the window, or the open conversation in its place (at
    /// once: nothing slides). Beside the reading pane it does nothing.
    pub(super) fn show_list(&mut self, open: bool, cx: &mut Context<Self>) {
        self.list_by_back = false;
        if self.no_split() && self.list_open != open {
            self.list_open = open;
            self.list_toggled = None;
            self.focus_restore = None;
            if open {
                // Wanted now, whatever it was before the Ask panel.
                self.ask.list_was = None;
            }
            cx.notify();
        }
    }

    /// No split, and the list is showing: it has the window, and no conversation is open.
    pub(super) fn list_fills(&self) -> bool {
        self.no_split() && self.list_open
    }

    /// The list's width beside the reading pane: as dragged, but a narrow window takes it
    /// back (down to `LIST_MIN`) so the pane keeps `READER_MIN`. The dragged width is kept,
    /// and comes back when the window is wider again.
    pub(super) fn list_shown(&self) -> f32 {
        self.list_leaving()
            .unwrap_or_else(|| self.list_beside(self.ask_room()))
    }

    /// `list_shown`, with the panel taking `ask` of the window.
    fn list_beside(&self, ask: f32) -> f32 {
        let window = self.frame.map_or(f32::MAX, |f| from_screen(f.size.width));
        let side = if self.sidebar_open { self.side_w() } else { 0. };
        self.list_width
            .min(window - side - ask - READER_MIN)
            .max(LIST_MIN)
    }

    /// The list's width: as dragged beside the reading pane, else what the sidebar leaves.
    pub(super) fn list_w(&self) -> f32 {
        if self.list_fills() || self.below() {
            self.frame
                .map_or(self.list_width, |f| from_screen(f.size.width))
                - self.sidebar_width(0.)
                - self.ask_room()
        } else {
            self.list_shown()
        }
    }

    /// A sidebar row with the keyboard's cursor on it: lit, ringed, and scrolled to.
    pub(super) fn cursor_on<E: Styled + ParentElement>(
        &self,
        el: E,
        t: &Theme,
        cursor: &Option<SidebarRow>,
        row: SidebarRow,
        open: bool,
        radius: f32,
    ) -> E {
        if cursor.as_ref() != Some(&row) {
            return el;
        }
        // Settings sits below the scrolled rows, always in view.
        let scrolled = !matches!(row, SidebarRow::Settings | SidebarRow::Spaces);
        let el = if open { el } else { el.bg(t.hover) };
        // Its edge, two points of the focus colour on the row's own shape: as Settings rings
        // what the keyboard is on, and as a search field shows a search on.
        let el = el.relative().child(cursor_ring(t, radius));
        if !scrolled {
            return el;
        }
        el.child(reveal(
            self.sidebar_scroll.clone(),
            self.reveal_cursor.clone(),
            self.sidebar_margins(&row),
        ))
    }

    /// A row's picture (its two people's, stacked: `row_faces`), which turns into its
    /// checkbox under the pointer, and on every row while any is picked, or always
    /// (Settings › Appearance). A click on it
    /// picks the row (or not) without opening it.
    fn pick_box(
        &self,
        t: &Theme,
        i: usize,
        picked: bool,
        size: f32,
        ring: Hsla,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let m = &self.mails[i];
        let picking = self.look.checkboxes || !self.picked.is_empty();
        let side = (size * 0.64).round();
        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .size(dp(side))
            .rounded(dp(side * 0.3))
            .map(|d| {
                if picked {
                    d.bg(t.violet)
                        .child(icon("done", side * 0.75, gpui::white()))
                } else {
                    d.border_2().border_color(t.text3)
                }
            });
        div()
            .id(("pick", row_id(m, self.account_of(m))))
            .relative()
            .flex_none()
            .size(dp(size))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(self.row_faces(t, m, size, ring))
                    .map(|d| {
                        if picking {
                            d.invisible()
                        } else {
                            d.group_hover("row", |s| s.invisible())
                        }
                    }),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(mark)
                    .when(!picking, |d| {
                        d.invisible().group_hover("row", |s| s.visible())
                    }),
            )
            .tooltip(tip(
                t.dark,
                if picked {
                    t!("list-deselect")
                } else {
                    t!("list-select")
                },
                // The key picks the open conversation: only its row shows it.
                if i == self.selected {
                    crate::shortcuts::label("pick-thread")
                } else {
                    SharedString::default()
                },
            ))
            // On press, kept from the row: it neither opens, nor stays lit as held.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.close_swipe(cx);
                    if event.modifiers.shift {
                        this.click_row(i, event.modifiers, 1, cx);
                    } else {
                        this.toggle_pick(i, cx);
                    }
                }),
            )
    }

    /// Whether row `i` is lit: as the open one (not while several are picked), or as
    /// `start`, the one Space would open (`space_start`, only while none is picked).
    fn row_selected(&self, i: usize, start: Option<usize>) -> bool {
        start == Some(i)
            || (i == self.selected
                && self.picked.len() < 2
                && self.group_cursor.is_none()
                && !self.aimless())
    }

    /// The colour at the left of a row in a list of several accounts: the one chosen for
    /// that account, or else one of the palette's that no account chose (`stripe_hex`).
    /// Only with account colours on (Settings › Appearance).
    fn account_stripe(&self, mail: &Mail) -> Option<Hsla> {
        if !self.look.account_colors
            || !self.mailbox.is_every()
            || self.settings.space_accounts().count() < 2
        {
            return None;
        }
        crate::theme::hex_color(self.account_color(self.account_of(mail))?)
    }

    fn of_one_account(&self, rows: &[usize]) -> bool {
        rows.windows(2)
            .all(|two| self.account_of(&self.mails[two[0]]) == self.account_of(&self.mails[two[1]]))
    }

    /// The ring around account `id`'s face in the sidebar, in the colour of its bar in the
    /// list (`account_stripe`), so the bars can be read. Only with account colours on.
    pub(super) fn account_ring(&self, id: &str) -> Option<Hsla> {
        if !self.look.account_colors {
            return None;
        }
        crate::theme::hex_color(self.account_color(id)?)
    }

    /// The ring around account `id`'s face in Settings › Accounts: the sidebar's
    /// (`account_ring`), and with account colours off, still the colour chosen for it.
    pub(super) fn account_settings_ring(&self, id: &str) -> Option<Hsla> {
        self.account_ring(id).or_else(|| {
            let account = self.settings.accounts.iter().find(|a| a.id == id)?;
            crate::theme::hex_color(account.color.as_deref()?)
        })
    }

    /// The colour an account is told apart by (`#rrggbb`): the one chosen for it, or else one
    /// of the palette's that no account chose (`stripe_hex`).
    pub(super) fn account_color(&self, id: &str) -> Option<&str> {
        let chosen: Vec<Option<&str>> = self
            .settings
            .accounts
            .iter()
            .map(|account| account.color.as_deref())
            .collect();
        let index = self
            .settings
            .accounts
            .iter()
            .position(|account| account.id == id)?;
        stripe_hex(&chosen, index, AUTOMATIC)
    }

    /// Row `i`, `striped` when it is every other one of a striped list; `spoken`, its place
    /// for a screen reader while one listens.
    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        t: &Theme,
        i: usize,
        striped: bool,
        start: Option<usize>,
        picked_threads: Option<&Rc<[ThreadKey]>>,
        spoken: Option<RowSpoken>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let m = &self.mails[i];
        // The colour rules' tint: the whole row in a theme made for it, in place of a stripe.
        let plain = t.surface;
        let tinted = self.tinted_row(t, m);
        let tint = tinted.as_ref().map(|(tint, _)| *tint);
        let t = tinted.as_ref().map_or(t, |(_, tinted)| tinted);
        let striped = striped && tint.is_none();
        // Its note under its lines, as its slot has it (`list_slots`).
        let noted = !self.look.hide_row_notes && self.note_of(m).is_some();
        // Snoozed here: a clock (a bell for a reminder) and the day it comes back.
        let snoozed = super::threads::snooze_of(
            self.snoozed.iter().chain(&self.snoozed_elsewhere),
            &self.account_id,
            self.account_of(m),
            m.id.as_deref(),
        );
        let picked = self.picked.contains(&i);
        let selected = self.row_selected(i, start);
        // Make unread mail stand out (Settings › Appearance): unread rows bold, read rows
        // quieter, the unread dot larger.
        let stand_out = self.look.unread_stand_out;
        // Every row has them under the pointer, each acting on its own row: the open one,
        // and the others too (they are not opened for it). Not while several are picked,
        // whose actions are the toolbar's, nor on a scheduled message, nor on a draft kept on
        // this computer only, whose cloud stays in sight.
        let kept_here = self.kept_locally(m);
        let quick = (selected || self.picked.len() < 2)
            && !self.in_scheduled()
            && !kept_here
            && (!self.settings.row_buttons.is_empty() || self.in_screener());
        let scheduled_at = self.scheduled_draft_at(m);
        // What lights a row takes its background's place: on a tint, with the tint under it.
        let wash = |wash: Hsla| match tint {
            Some(_) => crate::theme::over(wash, t.surface),
            None => wash,
        };
        let lit_ground = wash(t.selected);
        let tints_on = self.color_rules_on();
        let hover = if tint.is_some() {
            wash(t.hover)
        } else if self.look.separation == Separation::Stripes {
            t.hover_striped()
        } else {
            t.hover
        };
        // How many characters fit on a row at the list's current width (the text is cut
        // with an ellipsis by character count, so this follows the resize handle).
        let text = self.row_text();
        let width = self.list_w();
        let line = ((width - 120.) / text.char_w()).max(8.) as usize;
        // A sample mail's own tag. A thread's labels are fitted with the rest below.
        let tag = row_tag(t, m, None)
            // By the list's width, not the text's: the pill keeps its own size.
            .filter(|_| width - 120. >= 36. * 7.4);
        // In search results, the mailbox each one is in (Inbox, Sent…, or Done when it has
        // no label or folder to say where), before its labels: the list mixes them. On
        // every row, as many more labels as there is room for, so a row says all it is
        // filed under wherever it is listed; the rest are counted ("+N"), and named when it
        // is pointed at. Gives way on a narrow list, as the tag does.
        let search = self.mailbox.base() == View::Search;
        let roomy = width - 120. >= 36. * 7.4;
        let place = search
            .then(|| {
                mailbox_of(
                    &m.labels,
                    m.tag.is_some() || self.first_label(m).is_some(),
                    self.look.names,
                )
            })
            .flatten()
            .filter(|_| roomy);
        // One of its messages was never sent. Drafts among a search's mailboxes says it
        // already.
        let draft = (self.holds_draft(m)
            && place.as_ref().is_none_or(|(icon, _)| *icon != "draft"))
        .then(|| t!("list-row-draft"));
        let account = self.account_of(m);
        let others: Vec<(SharedString, Hsla)> = if roomy && m.tag.is_none() {
            self.first_label(m)
                .into_iter()
                .chain(self.more_labels(m))
                .map(|(index, label)| {
                    (
                        SharedString::from(self.label_shown(account, &label.name).to_string()),
                        self.label_tint(t, account, index),
                    )
                })
                .collect()
        } else {
            Vec::new()
        };
        // Their room: what the row has past its time, star, mailbox, first label, draft
        // word and paperclip, and past what the sender (and on one line, the subject)
        // keeps first. Counted at the default size, 7.4pt a character, as the extras are.
        let chip = |label: &SharedString| label.chars().count() + 6;
        let attached = Attached::of(m);
        let later = self.marks_later(m);
        let clip_w = if attached.any() && (text.one_line || self.list_wide()) {
            pill_chars(attached, text.char_w()) as f32 * text.char_w()
        } else {
            0.
        };
        let taken = 13
            + if m.thread.is_some() { 3 } else { 0 }
            + if m.starred { 3 } else { 0 }
            + if later { 3 } else { 0 }
            + tag.as_ref().map_or(0, |(label, _)| chip(label))
            + place
                .as_ref()
                .map_or(0, |(_, name)| name.chars().count() + 6)
            + if text.one_line {
                0
            } else {
                draft.as_ref().map_or(0, |word| word.chars().count() + 6)
            };
        // The names come first: on stacked lines the labels past the first have what the
        // sender's (or senders') names leave, up to 24 characters of them.
        let (sender, more) = self.row_names(m);
        let kept = if text.one_line {
            sender_column(width) + 30. * text.char_w()
        } else {
            let names = sender.chars().count() + more.as_ref().map_or(0, |m| m.len() + 1);
            names.clamp(8, 24) as f32 * text.char_w()
        };
        // On stacked lines the quick actions come over the end of the sender's line under
        // the pointer, past the time's room: the labels stop short of them, so "+N" is never
        // under them where it could not be pointed at.
        let under_actions = if quick && !text.one_line {
            let buttons = self.row_button_kinds().len() as f32;
            (buttons * 26. + QUICK_FADE - 13. * 7.4).max(0.)
        } else {
            0.
        };
        let room =
            ((width - 120. - kept - clip_w - under_actions) / 7.4 - taken as f32).max(0.) as usize;
        let cut: Vec<SharedString> = others.iter().map(|(name, _)| short(name, 18)).collect();
        let lengths: Vec<usize> = cut.iter().map(chip).collect();
        let whole = chips_that_fit(&lengths, room);
        // The next one, cut short, in what is left before the "+N", rather than a gap.
        let squeezed = squeezed_chip(&lengths, whole, room);
        let fits = whole + usize::from(squeezed.is_some());
        let shown_more: Vec<(SharedString, Hsla)> = cut
            .iter()
            .zip(&others)
            .take(fits)
            .enumerate()
            .map(|(n, (label, (_, tint)))| {
                let label = match squeezed {
                    Some(chars) if n == whole => short(label, chars),
                    _ => label.clone(),
                };
                (label, *tint)
            })
            .collect();
        // The rest are counted, and named whole in the count's tooltip.
        let past = (fits < others.len()).then(|| {
            let names: Vec<&str> = others[fits..].iter().map(|(name, _)| &**name).collect();
            (
                SharedString::from(format!("+{}", names.len())),
                SharedString::from(names.join(", ")),
            )
        });
        // For a screen reader, only while one listens: the row in words (`row_words`).
        let listening = spoken.is_some();
        let spoken = spoken.map(|set| {
            let shown = place
                .iter()
                .map(|(_, name)| name.clone())
                // Every label whole, those the row only counts too.
                .chain(tag.iter().chain(&others).map(|(l, _)| l.clone()))
                .collect::<Vec<_>>();
            (set, shown)
        });
        let tag_chars = tag
            .iter()
            .chain(shown_more.iter())
            .map(|(label, _)| label.chars().count() + 6)
            .sum::<usize>()
            + place
                .as_ref()
                .map_or(0, |(_, name)| name.chars().count() + 6)
            + past.as_ref().map_or(0, |(p, _)| p.len() + 4);
        // The time, the count, the star and the tag keep their own size whatever the mail
        // text's: their room is counted at the default size (7.4pt a character), then in
        // characters of the row's text.
        let extras =
            13 + tag_chars + if m.thread.is_some() { 3 } else { 0 } + if m.starred { 3 } else { 0 };
        let extras = extras + if later { 3 } else { 0 };
        // On one line it is in the sender's column, whose names give way to it.
        let draft_chars = draft.as_ref().map_or(0, |word| word.chars().count() + 6);
        let extras = extras + if text.one_line { 0 } else { draft_chars };
        let extras = (extras as f32 * 7.4 / text.char_w()).ceil() as usize;
        // On one line, and across the window (no split), the paperclip (and an invitation's
        // calendar) is before the time, where it is seen at a glance and always has its room.
        let by_time = text.one_line || self.list_wide();
        let attached = Attached::of(m);
        let clip = attached.any() && by_time;
        let extras = extras
            + if clip {
                pill_chars(attached, text.char_w())
            } else {
                0
            };
        // On one line the sender has a column of its own, so subjects line up; the
        // subject and the start of the email have what the column and the extras leave.
        let sender_w = sender_column(width);
        let (sender_max, line) = if text.one_line {
            let column = (sender_w / text.char_w()) as usize;
            (column, line.saturating_sub(column + extras).max(8))
        } else {
            (line.saturating_sub(extras).max(6), line)
        };
        // Stacked, nothing after the pills to keep clear of: the row itself says what they
        // leave the names (they are counted wide, so names were cut with room beside them).
        let sender_max = if text.one_line || past.is_some() {
            sender_max
        } else {
            line
        };
        let files = files_beside_subject(attached, line, text.char_w()).filter(|_| !clip);
        let subject_max = line - files.unwrap_or(0);
        let subject = m.shown_subject();
        let subject = short(&subject, subject_max);
        // A search's words, lit in its rows; the preview starts where they are found.
        let found: &[String] = if search { &self.search_words } else { &[] };
        // Nor is "+N" under the quick actions where the first label takes of the names' room.
        let sender_max = if past.is_some() {
            let under = (under_actions / text.char_w()) as usize;
            sender_max.saturating_sub(under).max(6)
        } else {
            sender_max
        };
        let sender_max = sender_max.saturating_sub(more.as_ref().map_or(0, |m| m.len() + 1));
        // On lines of its own the start of the email wraps to two lines; beside the
        // subject, what the subject leaves.
        // On one line, a dash between them takes two characters more.
        let snippet_max = if text.two_line_preview {
            line.saturating_mul(2)
        } else if text.own_lines {
            line
        } else {
            let dash = if text.one_line { 2 } else { 0 };
            line.saturating_sub(subject.chars().count() + 2 + dash + files.unwrap_or(0))
        };
        let snippet = if snippet_max >= 8 {
            short(&found_preview(m, found), snippet_max)
        } else {
            SharedString::default()
        };

        // Long subjects shrink with an ellipsis instead of spilling out of the row; the
        // snippet takes what is left, or a line of its own.
        let subject = div()
            .min_w(dp(0.))
            .truncate()
            // Unread: bold and as bright as the sender, so it stands out from read mail at a
            // glance; standing out, bolder still, and read mail quieter (the open row stays
            // bright).
            .font_weight(match (m.unread, stand_out) {
                (true, true) => FontWeight::BOLD,
                (true, false) => FontWeight::SEMIBOLD,
                (false, _) => FontWeight::NORMAL,
            })
            .text_color(if selected || m.unread {
                t.text
            } else if stand_out {
                t.text3
            } else {
                t.text2
            })
            .child(lit(t, subject, found));
        // The paperclip keeps its size; the line keeps its height.
        let files = files.map(|_| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(dp(text.second))
                .child(attachment_pill(t, attached))
        });
        let snippet_empty = snippet.is_empty();
        let snippet = div()
            .min_w(dp(0.))
            .overflow_hidden()
            .text_color(t.text3)
            .when(!text.two_line_preview, |d| d.flex_1().whitespace_nowrap())
            .when(text.two_line_preview, |d| {
                d.whitespace_normal()
                    .line_height(dp(text.preview_line()))
                    .line_clamp(2)
            })
            .child(lit(t, snippet, found));
        // On one line, between the sender's column and the time; else the lines under it.
        let line_of = |height: f32| div().flex().items_center().h(dp(height)).gap(dp(6.));
        let (beside, under) = if text.one_line {
            let words = line_of(text.first).flex_1().min_w(dp(0.));
            // A dash between the subject and the start of the email, which share a line.
            let dash = (!snippet_empty).then(|| div().flex_none().text_color(t.faint).child("–"));
            (
                Some(
                    words
                        .child(subject)
                        .children(files)
                        .children(dash)
                        .child(snippet),
                ),
                vec![],
            )
        } else if text.own_lines {
            let first = line_of(text.second).child(subject).children(files);
            let preview = if text.two_line_preview {
                // At most two lines: a note under one comes up close under it, and the
                // row's room for a second goes under the note.
                div()
                    .mt(dp(PREVIEW_GAP - LINE_GAP))
                    .max_h(dp(2. * text.preview_line()))
                    .min_w(dp(0.))
                    .child(snippet)
            } else {
                line_of(text.second).child(snippet)
            };
            (None, vec![first, preview])
        } else {
            let words = line_of(text.second).child(subject).children(files);
            (None, vec![words.child(snippet)])
        };

        // A scheduled message says when it goes out, shorter where who it goes to needs the
        // room: past the row's margins and padding, its avatar and the gaps.
        let time = self.scheduled_time(
            m,
            width
                - LIST_LEFT
                - LIST_RIGHT
                - 3. * ROW_PAD
                - text.avatar
                - 8.
                - text_width_in(
                    &sender,
                    text.size,
                    crate::theme::SANS,
                    FontWeight::SEMIBOLD,
                    cx,
                ),
            cx,
        );

        // Its draft being saved: dimmed, and it does not open until the save is answered.
        let saving = self.draft_saving(m);
        let spoken = spoken.map(|(set, shown)| {
            let words = self.row_words(
                m,
                RowState {
                    snoozed: snoozed.as_ref().map(|(name, when)| (*name, when.clone())),
                    scheduled_at,
                    saving,
                    draft: draft.is_some(),
                    attached,
                    tint,
                },
                &shown,
            );
            (set, words)
        });
        // The row's own colour, solid: what parts two stacked faces (`row_faces`).
        let ground = if self.in_screener() && tint.is_none() {
            t.surface.blend(senders_tint(t))
        } else {
            t.surface
        };
        let ring = if selected || picked {
            ground.blend(t.selected)
        } else if striped {
            ground.blend(t.stripe())
        } else {
            ground
        };
        div()
            .id(("row", row_id(m, self.account_of(m))))
            // An option of the list for a screen reader: the row in words, where it is in
            // the list, and whether it is lit; the one the keyboard is on is announced as
            // focused while the window keeps its focus.
            .when_some(spoken, |d, (set, words)| {
                d.role(gpui::Role::ListBoxOption)
                    .aria_label(words)
                    // Its draft being saved: it does not open until that is answered.
                    .aria_disabled(saving)
                    .aria_selected(selected || picked)
                    .aria_position_in_set(set.position)
                    .aria_size_of_set(set.size)
                    .when(set.active, |d| d.aria_active_descendant())
            })
            .group("row")
            .press(&Theme {
                selected: lit_ground,
                ..*t
            })
            .relative()
            .flex()
            .flex_none()
            // Its note under its lines, in the row (`note_card.rs`).
            .h(dp(text.height()
                + if noted {
                    super::note_card::noted_h(&text)
                } else {
                    0.
                }))
            .text_size(dp(text.size))
            .line_height(dp(text.line))
            .gap(dp(ROW_PAD))
            .px(dp(ROW_PAD))
            .py(dp(text.pad))
            .rounded(dp(ROW_RADIUS))
            .when(!saving, |d| d.cursor_pointer())
            .when(saving, |d| {
                d.cursor_default()
                    .opacity(crate::theme::DISABLED)
                    .tooltip(crate::ui::tip(t.dark, t!("list-saving-to-drafts"), ""))
            })
            .when(tint.is_some(), |d| d.bg(t.surface))
            .when(striped && !selected && !picked, |d| d.bg(t.stripe()))
            .when(selected || picked, |d| d.bg(lit_ground))
            // Drawn over the row rather than as its border, which would take up space and
            // make the row (and those below it) jump. The open row has it too where rows may be
            // tinted, so its wash alone does not pass for a tint.
            .when(picked || (selected && tints_on), |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(dp(ROW_RADIUS))
                        .border_1()
                        .border_color(if tints_on {
                            t.row_edge()
                        } else {
                            t.violet.opacity(0.5)
                        }),
                )
            })
            .when(!selected && !picked, |d| d.hover(move |s| s.bg(hover)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.open_row_menu(i, event.position, window, cx)
                }),
            )
            // The same menu from a screen reader, or Shift+F10 on the row the keys are on
            // (`keyboard_menus`), at the row.
            .map(|d| {
                super::keyboard_menus::on_show_menu(d, cx, move |this, window, cx| {
                    this.open_row_menu_by_keys(i, window, cx)
                })
            })
            .when(i == self.selected && self.group_cursor.is_none(), |d| {
                d.child(super::keyboard_menus::keyed_place(
                    super::keyboard_menus::Keyed::Row(i),
                ))
            })
            // A right-click does not light it as held: the menu's own window takes the
            // release that would end that.
            .capture_any_mouse_down(|event, window, _| {
                if event.button == MouseButton::Right {
                    window.prevent_default();
                }
            })
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                // The release of a press that swiped it (Swipe with the mouse).
                if this.swiping.swiped_by_mouse() {
                    return;
                }
                this.click_row(i, event.modifiers(), event.click_count(), cx)
            }))
            // Dragged onto the sidebar: the inbox, Done, Trash, Spam, Starred, Snoozed or a
            // label (`drag_threads.rs`). A click still opens it: a drag starts as it moves.
            // Not with Swipe with the mouse on: pressing and moving swipes it instead.
            .when_some(
                (!saving && !self.swipes.mouse)
                    .then(|| self.dragged_threads_with(i, t.dark, picked_threads))
                    .flatten(),
                |d, dragged| {
                    d.on_drag(dragged, |dragged, grab, window, cx| {
                        crate::glide::start(dragged, grab, window, cx)
                    })
                },
            )
            // Its size, for its card when it is dragged (`drag_threads.rs`).
            .child(crate::glide::measure(
                super::drag_threads::ROWS,
                row_id(m, self.account_of(m)) as u64,
            ))
            // The unread dot sits in the padding, so the avatar has the same space either side.
            .when(m.unread, |d| {
                let dot = if stand_out {
                    UNREAD_DOT_LARGE
                } else {
                    UNREAD_DOT
                };
                d.child(
                    div()
                        .absolute()
                        .left(dp((ROW_PAD - dot) / 2.))
                        // Level with the avatar's middle: the row's padding, then half of
                        // the lines it is beside.
                        .top(dp(text.pad + text.beside() / 2. - dot / 2.))
                        .size(dp(dot))
                        .rounded_full()
                        .bg(t.violet),
                )
            })
            // In the middle of the sender's line and the subject's beside it, also when the
            // start of the email has a line of its own under them.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(dp(text.beside()))
                    .child(self.pick_box(t, i, picked, text.avatar, ring, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    .gap(dp(LINE_GAP))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(8.))
                            .h(dp(text.first))
                            .map(|d| {
                                let name = div()
                                    .font_weight(match (m.unread, stand_out) {
                                        (true, true) => FontWeight::BOLD,
                                        (true, false) => FontWeight::SEMIBOLD,
                                        (false, true) => FontWeight::NORMAL,
                                        (false, false) => FontWeight::MEDIUM,
                                    })
                                    .when(stand_out && !m.unread && !selected, |d| {
                                        d.text_color(t.text3)
                                    })
                                    .min_w(dp(0.))
                                    .truncate()
                                    .child(lit(t, short(&sender, sender_max), found));
                                // How many more people it has: kept whole, the names give way.
                                let more = more
                                    .clone()
                                    .map(|more| div().flex_none().text_color(t.text3).child(more));
                                let name = div()
                                    .flex()
                                    .min_w(dp(0.))
                                    .gap(dp(4.))
                                    .child(name)
                                    .children(more);
                                // How many messages, in a pill so it is never read as
                                // more people ("+2").
                                let count = m.thread.clone().map(|n| {
                                    count_pill(t, n).debug_selector(|| "row-count".into())
                                });
                                // Kept on this computer only, its server not answering: a
                                // cloud struck through, said in its tooltip.
                                let draft = draft.map(|word| {
                                    if self.local_draft_in(m) {
                                        div()
                                            .id(("draft-local", i))
                                            .flex_none()
                                            .child(place_chip(t, "cloud-off", &word))
                                            .tooltip(tip(t.dark, t!("list-saved-locally"), ""))
                                            .into_any_element()
                                    } else {
                                        place_chip(t, "draft", &word).into_any_element()
                                    }
                                });
                                if text.one_line {
                                    d.child(
                                        div()
                                            .flex()
                                            .flex_none()
                                            .items_center()
                                            .gap(dp(8.))
                                            .w(dp(sender_w))
                                            .child(name)
                                            .children(count)
                                            .children(draft),
                                    )
                                } else {
                                    d.child(name).children(count).children(draft)
                                }
                            })
                            // Filled, like the reader's star. Centred as is: its middle sits
                            // level with the name's letters.
                            .when(m.starred, |d| {
                                let star = icon(crate::flags::icon("star-fill"), 13., t.amber);
                                let motion = self.icon_moves.on(Act::Star, &self.thread_key(m));
                                d.child(with_motion(star, motion))
                            })
                            // On the Reply later pile.
                            .when(later, |d| {
                                d.child(
                                    div()
                                        .id(("row-later", i))
                                        .flex_none()
                                        .tooltip(tip(t.dark, t!("reply-later-title"), ""))
                                        .child(icon("reply", 13., t.text2)),
                                )
                            })
                            // Half a point up: measured, its box and letters sat a third of a
                            // point below the name's middle, and its lowercase looked lower.
                            // Every account's results: whose each is.
                            .when(search && self.mailbox.is_every(), |d| {
                                d.children(self.account_mark(t, m, ("row-account", i)))
                            })
                            .children(place.map(|(icon_name, name)| {
                                place_chip(t, icon_name, &name).relative().top(dp(-0.5))
                            }))
                            .children(tag.into_iter().chain(shown_more).map(|(label, tint)| {
                                pill(t, &label, tint).relative().top(dp(-0.5))
                            }))
                            // The labels it has no room for, named when it is pointed at.
                            .children(past.map(|(past, names)| {
                                // The labels' own pill, without a dot: one height with
                                // them, the message count's and the paperclip's.
                                div()
                                    .id(("row-more-labels", i))
                                    .relative()
                                    .top(dp(-0.5))
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .px(dp(8.))
                                    .py(dp(2.))
                                    .rounded_full()
                                    .bg(t.hover)
                                    .border_1()
                                    .border_color(t.border)
                                    .tooltip(tip(t.dark, names, ""))
                                    .child(meta(past, t.text2))
                            }))
                            // The room left, before the paperclip and the time. It takes back its
                            // own gap, so with none left they are as far apart as the pills.
                            .child(beside.unwrap_or_else(|| div().flex_1().ml(dp(-8.))))
                            .when(clip, |d| {
                                d.child(
                                    attachment_pill(t, attached)
                                        .debug_selector(|| "row-clip".into())
                                        .when(quick, |d| d.group_hover("row", |s| s.invisible())),
                                )
                            })
                            // Snoozed: when it comes back, in place of when it came. On the
                            // open row the quick actions take this place while it is hovered.
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    // As wide as "Jul 29" at least, so the paperclips beside
                                    // it line up whatever the date.
                                    .when(by_time, |d| d.justify_end().min_w(dp(42.)))
                                    .children(snoozed.as_ref().map(|(name, when)| {
                                        super::threads::snooze_chip(t, name, when.clone())
                                    }))
                                    // A draft scheduled to send: when, in place of its date.
                                    .children(scheduled_at.filter(|_| snoozed.is_none()).map(
                                        |at| {
                                            super::threads::snooze_chip(
                                                t,
                                                "clock-arrow-up",
                                                crate::scheduled_box::when(at).into(),
                                            )
                                            .id(("draft-scheduled", i))
                                            .tooltip(tip(t.dark, t!("list-scheduled-to-send"), ""))
                                        },
                                    ))
                                    .when(snoozed.is_none() && scheduled_at.is_none(), |d| {
                                        d.when_some(self.also_in(m), |d, accounts| {
                                            let label =
                                                t!("list-duplicate-also-in", accounts = accounts);
                                            d.child(
                                                div()
                                                    .id(("dup-badge", i))
                                                    .flex_none()
                                                    .mr(dp(5.))
                                                    .px(dp(4.))
                                                    .py(dp(1.))
                                                    .rounded(dp(4.))
                                                    .bg(t.raised)
                                                    .border_1()
                                                    .border_color(t.border)
                                                    .text_size(dp(10.))
                                                    .font_family(crate::theme::MONO)
                                                    .text_color(t.text3)
                                                    .tooltip(tip(t.dark, label, ""))
                                                    .child(format!("+{}", m.duplicates.len())),
                                            )
                                        })
                                        // A draft kept on this computer only.
                                        .when(kept_here, |d| {
                                            d.child(
                                                div()
                                                    .id(("local-draft", i))
                                                    .debug_selector(|| "row-kept-cloud".into())
                                                    .flex_none()
                                                    .mr(dp(6.))
                                                    .child(icon("cloud-off", 12., t.text3))
                                                    .tooltip(tip(
                                                        t.dark,
                                                        t!("list-saved-locally"),
                                                        "",
                                                    )),
                                            )
                                        })
                                        .child(mono(
                                            time,
                                            if stand_out && m.unread {
                                                t.text2
                                            } else {
                                                t.text3
                                            },
                                        ))
                                    })
                                    .when(quick, |d| d.group_hover("row", |s| s.invisible())),
                            )
                            // Quick actions on the open row, under the pointer: done, snooze,
                            // remind me. (The keyboard has E and H.) None on a scheduled
                            // message: its actions are in the reading pane.
                            .when(quick, |d| {
                                let quick = |id: &'static str, name: &'static str| {
                                    let (hover, bright) = (t.hover, t.text);
                                    div()
                                        .id((id, i))
                                        .group("quick")
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(dp(24.))
                                        .rounded(dp(6.))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(hover))
                                        .press(t)
                                        // Kept from the row, which would stay lit as held.
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .child(
                                            icon(name, 15., t.text2)
                                                .group_hover("quick", move |s| {
                                                    s.text_color(bright)
                                                }),
                                        )
                                };
                                let buttons = self.row_buttons(i, m);
                                let this = cx.entity().downgrade();
                                // On the row's own colour as it is under the pointer, fading
                                // in to their left: a long name or a pill beside them goes
                                // under them rather than into them.
                                let strip = if selected || picked {
                                    ring
                                } else {
                                    ring.blend(hover)
                                };
                                // Shown under the pointer. While a screen reader listens,
                                // clear rather than hidden: GPUI paints no hidden element,
                                // and its press would fall through to the row (opening
                                // it). The same look and mouse.
                                let shown_on_hover = |d: Div| {
                                    if listening {
                                        d.opacity(0.).group_hover("row", |s| s.opacity(1.))
                                    } else {
                                        d.invisible().group_hover("row", |s| s.visible())
                                    }
                                };
                                d.relative().child(
                                    div()
                                        .absolute()
                                        .right_0()
                                        .top(dp(-1.))
                                        .flex()
                                        .child(
                                            div()
                                                .w(dp(QUICK_FADE))
                                                .h(dp(24.))
                                                .bg(crate::theme::gradient(
                                                    90.,
                                                    Hsla { a: 0., ..strip },
                                                    strip,
                                                ))
                                                .map(shown_on_hover),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .gap(dp(2.))
                                                .bg(strip)
                                                .map(shown_on_hover)
                                                .children(buttons.into_iter().map(
                                                    |(button, name, label, key)| {
                                                        let this = this.clone();
                                                        quick(row_button_id(button), name)
                                                    // Shown only under the pointer: a screen
                                                    // reader presses it without one, on the
                                                    // row it belongs to.
                                                    .when(listening, |d| {
                                                        d.role(gpui::Role::Button)
                                                            .aria_label(label.clone())
                                                            .when(!key.is_empty(), |d| {
                                                                d.aria_keyshortcuts(
                                                                    crate::shortcuts::shown(&key),
                                                                )
                                                            })
                                                            .on_a11y_action(
                                                                gpui::AccessibleAction::Click,
                                                                move |_, window, cx| {
                                                                    this.update(cx, |this, cx| {
                                                                        this.press_row_button(
                                                                            i, button, None,
                                                                            window, cx,
                                                                        )
                                                                    })
                                                                    .ok();
                                                                },
                                                            )
                                                    })
                                                    .tooltip(tip(t.dark, label, key))
                                                    .on_click(cx.listener(
                                                        move |this,
                                                              event: &gpui::ClickEvent,
                                                              window,
                                                              cx| {
                                                            cx.stop_propagation();
                                                            this.press_row_button(
                                                                i,
                                                                button,
                                                                Some(event.position()),
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    ))
                                                    },
                                                )),
                                        ),
                                )
                            }),
                    )
                    .children(under)
                    .when(noted, |d| {
                        // No longer than the preview's line (its icon takes three letters),
                        // and on one line under the subject, past the sender's column.
                        let indent = if text.one_line { sender_w + 8. } else { 0. };
                        d.child(
                            div()
                                .flex()
                                .min_w(dp(0.))
                                .pl(dp(indent))
                                .child(self.row_note(
                                    t,
                                    tint.map(|_| plain),
                                    i,
                                    line.saturating_sub(3),
                                    cx,
                                )),
                        )
                    }),
            )
    }

    /// Unread picked with none of the unread listed yet, as the mailbox's count says there
    /// are: they are further down, so its pages are loaded until one comes. It ends when
    /// there are no more pages, one fails, or `SEEK_ROWS` are listed (a count can be behind):
    /// then back to All (`rest_unread`). An open group looks for its own (`more_older`).
    pub(super) fn seeking_unread(&self) -> bool {
        self.unread_only
            && self.open_group.is_none()
            && !self.is_demo()
            && self.status == Status::Ready
            && self.more().is_some()
            && self.loaded_count() < SEEK_ROWS
            && !self.any_visible()
            && self.unread_shown() > 0
    }

    pub(super) fn list(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let unread = self.unread_here();
        // Words only a screen reader needs, looked up only while one listens.
        let listening = window.is_a11y_active();
        let files = self.in_files();
        let shown = self.shown_rows();
        let slots = if files {
            Vec::new()
        } else {
            self.list_slots(&shown)
        };

        // The filters are the toolbar's actions (an icon and a word, 30pt tall): each has a
        // fixed width, so the active look behind them can slide from one to the other (and
        // nothing shifts when it does).
        // Nothing unread: the filter has no number.
        let unread_text = (unread > 0).then(|| unread.to_string());
        let word = |label: &str| text_width(label, 13.5, crate::theme::SANS, cx);
        let (all_text, unread_word) = (t!("list-filter-all"), t!("list-filter-unread"));
        let worded = [
            9. + 16. + 6. + word(&all_text) + 9.,
            9. + 16.
                + 6.
                + word(&unread_word)
                + unread_text
                    .as_ref()
                    .map_or(0., |n| 6. + 7. * n.len() as f32)
                + 9.,
        ];
        // The filters and the 2pt between them, with their words and as icons alone.
        let mut switch_w = worded[0] + worded[1] + 2.;
        let mut switch_icons = 2. * FILTER_ICON_W + 2.;
        if self.is_demo() {
            switch_w += 2. + 140.;
            switch_icons += 2. + FILTER_ICON_W;
        }
        // The action queue's pill (offline, actions on their way, what could not move).
        let queue_pill = self.queue_pill();
        let pill_w = queue_pill
            .as_ref()
            .map(|pill| super::queue::pill_width(&pill.label(), cx));
        // Drafts has no filters (nothing in it is unread): its name is in their place.
        let drafts = self.in_drafts();
        let name = self.inbox_name();
        let name_w = 9. + 16. + 6. + word(&name) + 9.;
        if drafts {
            (switch_w, switch_icons) = (name_w, FILTER_ICON_W);
        }
        let fit = HeaderFit::new(
            self.list_w() - 1. - LIST_LEFT - LIST_RIGHT,
            (switch_w, switch_icons),
            pill_w,
        );
        let widths = if fit.labels {
            worded
        } else {
            [FILTER_ICON_W; 2]
        };
        let labels = fit.labels;
        let hover = t.hover;
        let segment =
            |name: &str, label: &str, count: Option<(&str, Hsla)>, active: bool, width: f32| {
                let color = if active { t.text } else { t.text2 };
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(6.))
                    .w(dp(width))
                    .h(dp(30.))
                    .px(dp(9.))
                    .rounded(dp(8.))
                    .text_size(dp(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color)
                    .own_press()
                    .when(!active, |d| d.hover(move |s| s.bg(hover)))
                    .when(!labels, |d| d.justify_center())
                    .child(icon(name, 16., color))
                    .when(labels, |d| {
                        d.child(label.to_string())
                            .children(count.map(|(n, color)| mono(n.to_string(), color)))
                    })
            };
        // As icons alone, each says what it is (and how many) when pointed at.
        let named = |label: &str, count: Option<&str>| match count {
            Some(n) => format!("{label} · {n}"),
            None => label.to_string(),
        };
        // The filter's key goes to the other tab: the one it would pick shows it.
        let filter_key = |picks: bool| match picks {
            true => crate::shortcuts::label("unread-only"),
            false => SharedString::default(),
        };
        let all_key = filter_key(self.unread_only);
        let unread_key = filter_key(!self.unread_only);
        // The highlight: where it is, and where it was before the last switch.
        let spot = |unread: bool| {
            if unread {
                (widths[0] + 2., widths[1])
            } else {
                (0., widths[0])
            }
        };
        // The active one has the look a toolbar action has while it is pressed.
        let pill = div()
            .absolute()
            .top_0()
            .h(dp(30.))
            .rounded(dp(8.))
            .bg(t.selected);
        // Only right after a switch (not again each time the list is drawn anew).
        let pill = crate::ui::sliding_pill(
            pill,
            ("filter-pill", self.filter_gen),
            0.,
            spot(!self.unread_only),
            spot(self.unread_only),
            self.filter_switched.filter(|_| self.filter_gen > 0),
        );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .relative()
            .w(dp(self.list_w()))
            .h_full()
            .bg(t.surface)
            .border_color(t.border)
            // Drag the right edge to resize the list; double-click it to hide the list.
            // The line is the reading pane's: across the window, the edge or the Ask panel
            // is beside it, which has its own.
            // Over it, the line between the two is `list_height_handle`.
            .when(self.below(), |d| d.border_b_1())
            .when(!self.list_fills() && !self.below(), |d| {
                d.border_r_1().child(
                    div()
                        .id("list-resize")
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(dp(-3.))
                        .w(dp(7.))
                        .cursor(gpui::CursorStyle::ResizeLeftRight)
                        .hover(|s| s.bg(gpui::white().opacity(0.06)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                // Twice: back to its first width.
                                if event.click_count == 2 {
                                    this.list_grab = None;
                                    this.list_width =
                                        crate::settings::Settings::default().list_width;
                                    this.keep_list_width(cx);
                                    cx.notify();
                                } else {
                                    this.list_grab =
                                        Some((from_screen(event.position.x), this.list_shown()));
                                }
                            }),
                        ),
                )
            })
            // With no split, any picked put their toolbar in the header's place, where
            // the reader's is when one is open.
            .child(if self.list_fills() && !self.picked.is_empty() {
                self.bulk_bar(t, self.list_w(), cx)
            } else {
                // One row on the top line (y = 25): the filters, then Offline and Compose.
                div()
                    .id("list-header")
                    .role(gpui::Role::Toolbar)
                    .when(listening, |d| d.aria_label(self.inbox_name()))
                    .accessibility_id("list-header")
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(HEADER_GAP))
                    // With a line along its bottom, level with the reading toolbar's.
                    .h(dp(crate::ui::top_bar()))
                    .border_b_1()
                    .border_color(t.border)
                    .pl(dp(LIST_LEFT))
                    // At the window's right edge with no reader beside it, clear of the close button
                    // where the app draws the window's frame (`csd`).
                    .pr(dp(LIST_RIGHT
                        + if self.list_fills() || self.below() {
                            crate::csd::reserve()
                        } else {
                            0.
                        }))
                    .on_mouse_down(MouseButton::Left, drag_or_zoom)
                    .on_mouse_down(MouseButton::Right, |event, window, _| {
                        crate::csd::title_menu(event, window)
                    })
                    .when(files, |d| d.child(self.files_header(t, cx)))
                    .when(drafts && !files, |d| {
                        let width = if labels { name_w } else { FILTER_ICON_W };
                        d.child(
                            segment("draft", &name, None, true, width)
                                .id("list-name")
                                .role(gpui::Role::Heading)
                                .aria_level(1)
                                .aria_label(name.clone())
                                .when(!labels, |d| d.tooltip(tip(t.dark, name.clone(), ""))),
                        )
                    })
                    .when(!drafts && !files, |d| {
                        d.child(
                            div()
                                .id("list-filters")
                                .role(gpui::Role::TabList)
                                .when(listening, |d| d.aria_label(t!("list-filters-a11y")))
                                .relative()
                                .flex()
                                .flex_none()
                                .gap(dp(2.))
                                .child(pill)
                                .child(
                                    segment("inbox", &all_text, None, !self.unread_only, widths[0])
                                        .id("filter-all")
                                        .role(gpui::Role::Tab)
                                        .aria_label(all_text.clone())
                                        .aria_selected(!self.unread_only)
                                        .when(!labels || !all_key.is_empty(), |d| {
                                            d.tooltip(tip(t.dark, named(&all_text, None), all_key))
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.set_unread_only(false, cx)
                                        })),
                                )
                                .child(
                                    segment(
                                        "mail-dot",
                                        &unread_word,
                                        unread_text.as_deref().map(|n| (n, t.faint)),
                                        self.unread_only,
                                        widths[1],
                                    )
                                    .id("filter-unread")
                                    .role(gpui::Role::Tab)
                                    .aria_label(unread_word.clone())
                                    .when_some(unread_text.clone(), |d, n| d.aria_value(n))
                                    .aria_selected(self.unread_only)
                                    .when(!labels || !unread_key.is_empty(), |d| {
                                        d.tooltip(tip(
                                            t.dark,
                                            named(&unread_word, unread_text.as_deref()),
                                            unread_key,
                                        ))
                                    })
                                    .cursor_pointer()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.set_unread_only(true, cx)
                                        }),
                                    ),
                                )
                                .when(self.is_demo(), |d| {
                                    d.child(
                                        segment(
                                            "reply",
                                            &t!("list-filter-needs-reply"),
                                            Some(("2", t.rose)),
                                            false,
                                            if labels { 140. } else { FILTER_ICON_W },
                                        )
                                        .id("filter-needs-reply")
                                        .role(gpui::Role::Tab)
                                        .aria_label(t!("list-filter-needs-reply"))
                                        .aria_value("2")
                                        .aria_selected(false),
                                    )
                                }),
                        )
                    })
                    // Beside All and Unread; a click opens Actions.
                    .when_some(queue_pill, |d, pill| {
                        // Without words, what it says; offline, what that means.
                        let label = match (&pill, fit.words) {
                            (super::queue::Pill::Offline(_), true) => {
                                t!("sidebar-offline-detail").to_string()
                            }
                            (super::queue::Pill::Waiting(_), true) => {
                                t!("sidebar-waiting-detail").to_string()
                            }
                            (_, true) => t!("queue-title").to_string(),
                            (_, false) => pill.label(),
                        };
                        d.child(
                            super::queue::pill_view(t, &pill, fit.words)
                                .id("queue-pill")
                                // What it shows, and (with words) what its tooltip adds.
                                .role(gpui::Role::Button)
                                .aria_label(pill.label())
                                .when(fit.words, |d| d.aria_description(label.clone()))
                                // How far the actions are, said as it changes; what could
                                // not move, at once.
                                .aria_live(match pill {
                                    super::queue::Pill::Failed { .. } => gpui::Live::Assertive,
                                    _ => gpui::Live::Polite,
                                })
                                .accessibility_id("queue-pill")
                                .relative()
                                .press(t)
                                .tooltip(tip(t.dark, label, ""))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    // Opens on the list, not on an action left open.
                                    this.jobs.open = None;
                                    // Offline: tries the connection now rather than at the
                                    // next retry, so Actions follows it coming back.
                                    if this.offline {
                                        crate::integration::end_pauses();
                                    }
                                    this.toggle_menu(Menu::Queue, window, cx)
                                }))
                                .child(anchor_for(&self.menu_anchors, Menu::Queue)),
                        )
                    })
                    .when(!files, |d| {
                        d.child(div().flex_1().min_w(dp(0.)).mx(dp(-HEADER_GAP / 2.)))
                    })
                    // Compose as the reading toolbar's actions are: its icon and word (just
                    // the icon where the list is narrow). The word ends as far from the line
                    // as the rest of the bar's edges.
                    .when(!files, |d| {
                        d.child(self.compose_button(t, fit.compose != ComposeLook::Icon, cx))
                    })
            })
            // While mail is checked, a thin line glides along the top of the list, on the
            // header's line (`LoadingLine`).
            .child(self.checking_line.view(t, "checking-mail"))
            .children(self.search_heading(t, cx))
            .children(self.later_heading(t, cx))
            .children(self.manage_subscriptions(t, cx))
            .children(self.open_entry().and_then(|entry| {
                let count = if self.folded_dates().ages.is_empty() {
                    shown.len()
                } else {
                    self.rows_of(entry, &self.all_listed()).len()
                };
                self.group_heading(t, count, cx)
            }))
            .children(
                self.column_titles(t)
                    .filter(|_| !files && !self.unread_empty()),
            )
            .map(|d| {
                if files {
                    d.children(self.files_find_row(t, cx))
                        .child(self.files_rows(t, window, cx))
                } else if self.unread_empty() {
                    d.child(self.nothing_unread(t))
                } else {
                    d.child(self.rows(t, &slots, window, cx))
                }
            })
    }

    /// Only the rows in and near view are built; spacers of the exact height stand in for
    /// the rest, so scrolling, the scroll position and `near_list_end` work as before.
    fn rows(
        &self,
        t: &Theme,
        slots: &[Slot],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pull = self.pull_indicator(t);
        let row_h = self.row_height();
        let lead = self.list_lead();
        let view_h = from_screen(self.list_scroll.bounds().size.height);
        // The row lit for Space (`space_start`), found once here, not for every row.
        let start = self.space_start_in(slots);
        // What a picked row drags, worked out once here, not for every row.
        let picked = (self.picked.len() >= 2).then(|| self.picked_threads());
        // It comes into view as it lights, once: not again each time it moves on.
        let lights = start.is_some() && !self.space_revealed.get();
        if start.is_none() {
            self.space_revealed.set(false);
        }
        let target = start.unwrap_or(self.pick_end.unwrap_or(self.selected));
        let groups = if slots.iter().any(|s| matches!(s, Slot::Group(_))) {
            self.sender_groups_in(&self.shown_rows())
        } else {
            Default::default()
        };
        let lit_group = groups
            .iter()
            .find(|g| self.group_cursor.as_ref() == Some(&g.entry))
            .map(|g| g.rows[0]);
        let target_slot = lit_group.map_or(Slot::Row(target), Slot::Group);
        if view_h > 0.
            && (self.reveal_row.replace(false) || lights)
            && let Some(k) = slots.iter().position(|s| *s == target_slot)
        {
            self.space_revealed.set(start.is_some());
            let top = lead + slot_top(slots, k, row_h);
            let scroll = -from_screen(self.list_scroll.offset().y);
            let clear = reveal_clear(slots, k);
            if let Some(to) =
                reveal_scroll(top, top + row_h, scroll, view_h, clear, self.look.landing)
            {
                self.list_scroll
                    .set_offset(gpui::point(px(0.), to_screen(-to)));
            }
        }
        // As GPUI will clamp it once laid out, so rows removed at the end of a scrolled
        // list never leave a frame with nothing drawn.
        let total = slot_top(slots, slots.len(), row_h);
        // Nor past the top: a fast scroll up at the top hands GPUI an offset above it, which
        // it clamps only once laid out. Read as is, rows were left out (or all of them, a
        // blank frame) for as long as the momentum lasted.
        let scroll = (-from_screen(self.list_scroll.offset().y))
            .min((lead + total + 10. - view_h).max(0.))
            .max(0.)
            - lead;
        // The window bounds the list's height, so this holds even before the first layout
        // or right after a resize, when the list's own bounds are a frame old.
        let tallest = from_screen(crate::csd::content_size(window).height);
        let (range, above, below) =
            window_of(slots, scroll - OVERDRAW, scroll + tallest + OVERDRAW, row_h);
        let lines = self.look.separation == Separation::Lines;
        // A date's heading, `spoken` (its slot) as a heading for a screen reader; the copy
        // pinned at the top is not. A click folds its group away, or back.
        let dates_moving = self.date_moving();
        let this = cx.entity().downgrade();
        let group = |age: Age, spoken: Option<usize>| {
            let open = !self.date_folded(age);
            let bright = t.text3;
            let this = this.clone();
            let slot = spoken.unwrap_or(usize::MAX);
            div()
                .id(("list-heading", slot))
                .when(spoken.is_some(), |d| {
                    // A day's section in the list, under the reader's level 1.
                    d.role(gpui::Role::Heading).aria_level(2)
                })
                .debug_selector(move || format!("list-heading-{age:?}"))
                .flex()
                .flex_none()
                .h(dp(HEADER_H))
                .child(
                    div()
                        .id(("list-heading-toggle", slot))
                        .when(spoken.is_some(), |d| {
                            d.role(gpui::Role::Button)
                                .aria_label(age.heading())
                                .aria_expanded(open)
                        })
                        .group("list-date")
                        .flex()
                        .flex_1()
                        .min_w(dp(0.))
                        .h_full()
                        .items_center()
                        .pl(dp(14.))
                        .pt(dp(14.))
                        .pb(dp(6.))
                        .cursor_pointer()
                        .child(
                            overline(age.heading(), t.faint)
                                .flex_none()
                                .group_hover("list-date", move |s| s.text_color(bright)),
                        )
                        // Its arrow shows under the pointer, and stays on a folded one.
                        .child(
                            div()
                                .flex_none()
                                .ml(dp(4.))
                                .when(open, |d| {
                                    d.opacity(0.).group_hover("list-date", |s| s.opacity(1.))
                                })
                                .child(super::sidebar::fold_chevron(
                                    icon("down", 11., t.text3),
                                    open,
                                    dates_moving.filter(|(moving, _)| *moving == age).map(
                                        |(_, n)| {
                                            ("list-date-arrow", 2 * n + spoken.is_some() as usize)
                                        },
                                    ),
                                )),
                        )
                        .when(lines, |d| d.child(line_beside_heading(t)))
                        .on_click(move |_, _, cx| {
                            this.update(cx, |this, cx| this.toggle_date(age, cx)).ok();
                        }),
                )
        };
        // The group scrolled past stays pinned at the top until the next heading pushes it
        // out of view.
        let pinned = pinned_header(slots, scroll, row_h).map(|(age, top, past)| {
            // The fade comes in over the first rows scrolled past the heading, not all at once,
            // and only over a row the heading cuts: one that starts right under it, as the
            // first row does at the top (`reveal_clear`), is shown whole, with no fade.
            let cut = cut_under(slots, scroll + top + HEADER_H, row_h);
            let fade = Hsla {
                a: t.surface.a * (past.min(cut) / (PINNED_FADE / 2.)).clamp(0., 1.),
                ..t.surface
            };
            div()
                .debug_selector(|| "list-pinned-heading".into())
                .absolute()
                .top(dp(top))
                .left(dp(LIST_LEFT))
                .right(dp(LIST_RIGHT))
                .child(
                    div()
                        .bg(t.surface)
                        // Its click is not one on the row under it.
                        .block_mouse_except_scroll()
                        .child(group(age, None)),
                )
                // Rows fade out under it rather than end at a hard edge.
                .child(div().h(dp(PINNED_FADE)).bg(crate::theme::gradient(
                    180.,
                    fade,
                    Hsla { a: 0., ..t.surface },
                )))
        });
        let first = range.start;
        let separation = self.look.separation;
        let text = self.row_text();
        let striped = striped_rows(slots, range.clone());
        let lit = |slot: Slot| match slot {
            Slot::Row(i) => self.row_selected(i, start) || self.picked.contains(&i),
            slot => lit_group.map(Slot::Group) == Some(slot),
        };
        // For a screen reader: each row's place among the rows (headings not counted), and
        // the one the keyboard is on, announced as it moves. Counted only while one listens.
        let listening = window.is_a11y_active();
        let is_row = |s: &Slot| s.mail().is_some();
        let set_size = if listening {
            slots.iter().filter(|s| is_row(s)).count()
        } else {
            0
        };
        let mut position = if listening {
            slots[..first].iter().filter(|s| is_row(s)).count()
        } else {
            0
        };
        let keyed =
            (start.is_some() || lit_group.is_some() || !self.aimless()) && self.list_has_keys();
        // Where the keys are, once a key moved them (`ui::keyboard_focus`), and only while
        // the list has them (not the sidebar, nor the reader's stops): the sidebar's own
        // 2 pt edge (`cursor_on`) on the row.
        let edged = keyed && crate::ui::keyboard_focus() && !self.reader_stops.has_focus(window);
        // The section the first entry built is in, for a folding section's rows.
        let mut section = slots[..first].iter().rev().find_map(|s| match *s {
            Slot::Section(section) => Some(section),
            _ => None,
        });
        // As is the date it is under, for a folding date's.
        let mut date = slots[..first]
            .iter()
            .rev()
            .find_map(|s| match *s {
                Slot::Header(age) => Some(Some(age)),
                Slot::Section(_) => Some(None),
                _ => None,
            })
            .flatten();
        // Whether the row at the `n`th slot built is striped, and what a screen reader is told
        // of its place.
        let mut standing = |n: usize, slot: Slot| {
            position += 1;
            let spoken = listening.then_some(RowSpoken {
                position,
                size: set_size,
                active: keyed && slot == target_slot,
            });
            (separation == Separation::Stripes && striped[n], spoken)
        };
        let rows = div()
            .id("rows")
            // The conversations, for a screen reader: a list named after the mailbox.
            .role(gpui::Role::ListBox)
            .when(listening, |d| {
                d.aria_label(self.open_group_name().unwrap_or_else(|| self.inbox_name()))
            })
            .accessibility_id("thread-rows")
            .flex()
            .flex_col()
            .flex_1()
            // The rows (a picked one's highlight) start and end where the header's switch
            // and Compose do.
            .pl(dp(LIST_LEFT))
            .pr(dp(LIST_RIGHT))
            .pb(dp(10.))
            .overflow_y_scroll()
            // Across is a row's swipe (`swiping.rs`), never a scroll of the list.
            .map(|mut d| {
                d.style().restrict_scroll_to_axis = Some(true);
                d
            })
            .track_scroll(&self.list_scroll)
            .on_scroll(cx.listener(|this, event, _, cx| this.pull_list(event, cx)))
            .children(pull.map(|strip| {
                let gap = pull_gap(self.pull_height().unwrap_or(0.));
                div().flex_none().mb(dp(gap)).child(strip)
            }))
            .child(
                // The rows, in a box that does not move and hears the trackpad before the
                // list scrolls: a row's swipe takes its gestures (`swiping.rs`).
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .on_scroll(cx.listener(|this, event, window, cx| {
                        if this.swipe_wheel(event, window, cx) {
                            cx.stop_propagation();
                        }
                    }))
                    .child(div().flex_none().h(dp(self.ground_room() + above)))
                    .children(slots[range].iter().enumerate().map(|(n, slot)| {
                        match *slot {
                            Slot::Section(next) => (section, date) = (Some(next), None),
                            Slot::Header(age) => date = Some(age),
                            _ => {}
                        }
                        let el = match *slot {
                            Slot::Senders(_) => self.new_senders_section(t, cx),
                            Slot::Section(section) => {
                                // A date heading right under it has the line for both.
                                let dated =
                                    matches!(slots.get(first + n + 1), Some(Slot::Header(_)));
                                self.section_heading(t, section, lines && !dated, cx)
                            }
                            Slot::Header(age) => group(age, Some(first + n)).into_any_element(),
                            Slot::Row(i) => {
                                let (striped, spoken) = standing(n, *slot);
                                let row = self
                                    .row(t, i, striped, start, picked.as_ref(), spoken, cx)
                                    .when(edged && *slot == target_slot, |row| {
                                        let tinted = self.tinted_row(t, &self.mails[i]);
                                        let t = tinted.as_ref().map_or(t, |(_, tinted)| tinted);
                                        row.child(crate::ui::focus_edge(t, ROW_RADIUS))
                                    });
                                self.swipe_row(t, i, row, window, cx)
                            }
                            Slot::Group(i) => {
                                let (striped, spoken) = standing(n, *slot);
                                let look = GroupLook {
                                    striped,
                                    lit: lit_group == Some(i),
                                };
                                let group = groups.iter().find(|g| g.rows[0] == i);
                                div()
                                    .children(group.map(|group| {
                                        self.group_row(t, group, look, spoken, cx)
                                            .when(edged && *slot == target_slot, |row| {
                                                row.child(crate::ui::focus_edge(t, ROW_RADIUS))
                                            })
                                    }))
                                    .into_any_element()
                            }
                            // More is on its way: placeholder rows that breathe while the next
                            // page loads (it starts on its own as the end of the list comes near).
                            // Drawn in its row, which is taller by its gap and height.
                            Slot::Note(..) => div().into_any_element(),
                            Slot::Waiting(n) => waiting_row(t, n),
                            Slot::Offline => offline_row(t),
                        };
                        let gap = match slot {
                            Slot::Note(..) => 0.,
                            _ if first + n > 0 => SLOT_GAP,
                            _ => 0.,
                        };
                        let drawn_h = match *slot {
                            Slot::Note(..) => 0.,
                            Slot::Row(_) => match slots.get(first + n + 1) {
                                Some(Slot::Note(_, note_h)) => row_h + note_h + SLOT_GAP,
                                _ => row_h,
                            },
                            _ => slot.height(row_h),
                        };
                        // The new senders stand on a ground of their own, and so does all
                        // of Gatekeeper.
                        let ground = if self.in_screener() {
                            Some((first + n == 0, first + n + 1 == slots.len()))
                        } else {
                            senders_ground(slots, first + n)
                        }
                        .map(|(starts, ends)| {
                            let round = dp(ROW_RADIUS);
                            div()
                                .debug_selector(|| "senders-ground".into())
                                .absolute()
                                .inset_0()
                                .bg(senders_tint(t))
                                .when(starts, |d| d.rounded_t(round))
                                .when(ends, |d| d.rounded_b(round))
                        })
                        // The heading's comes and goes with the lines under it.
                        .map(|ground| match *slot {
                            Slot::Section(section) => super::sidebar::folding_ground(
                                ground,
                                self.fold_moving(section.fold_key())
                                    .map(|fold| ("list-fold-ground", fold)),
                                !self.folded(section),
                            ),
                            _ => ground.into_any_element(),
                        });
                        // A lit row has an edge of its own: no line over or under it.
                        let line = match (*slot, (first + n).checked_sub(1).map(|k| slots[k])) {
                            _ if separation != Separation::Lines => None,
                            (slot, Some(over)) if slot.mail().is_some() => {
                                // A note is part of the row it is under.
                                let over = match over {
                                    Slot::Note(i, _) => Slot::Row(i),
                                    over => over,
                                };
                                (over.mail().is_some() && !lit(slot) && !lit(over))
                                    .then(|| line_between(t, text))
                            }
                            _ => None,
                        };
                        // A row's account colour, flush with the list's left edge and up
                        // through the gap, so one account's rows read as a single bar. It
                        // stays put while the row is swiped, and closes with a leaving row.
                        // A group has one while all its mail is one account's.
                        let color = match *slot {
                            Slot::Row(i) => self.account_stripe(&self.mails[i]),
                            Slot::Group(i) => groups
                                .iter()
                                .find(|g| g.rows[0] == i)
                                .filter(|g| self.of_one_account(&g.rows))
                                .and_then(|_| self.account_stripe(&self.mails[i])),
                            _ => None,
                        };
                        let stripe = color.map(|color| {
                            div()
                                .absolute()
                                .left(dp(-LIST_LEFT))
                                .top_0()
                                .bottom_0()
                                .w(dp(ACCOUNT_STRIPE))
                                .bg(color)
                        });
                        let el = div()
                            .relative()
                            .flex_none()
                            .pt(dp(gap))
                            .children(ground)
                            .child(el)
                            .children(line)
                            .children(stripe)
                            .into_any_element();
                        // A section folding or unfolding: its rows shrink or grow as they fade.
                        let folding = section
                            .filter(|_| !matches!(slot, Slot::Section(_)))
                            .and_then(|s| Some((self.fold_moving(s.fold_key())?, !self.folded(s))))
                            // So do a date's.
                            .or_else(|| {
                                let (age, fold) = dates_moving?;
                                (date == Some(age) && slot.in_group())
                                    .then(|| (fold, !self.date_folded(age)))
                            });
                        match folding {
                            Some((fold, open)) => super::sidebar::folding_row(
                                el,
                                ("list-fold-row", fold * 100_000 + first + n),
                                open,
                                drawn_h + gap,
                            ),
                            None => el,
                        }
                    }))
                    .child(div().flex_none().h(dp(below))),
            );
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            // A pinned heading pushed up goes under the header, not over it.
            .overflow_hidden()
            .child(rows)
            .children(pinned)
            .child(crate::scrollbars::bar(t, &self.list_scroll))
    }

    /// Whether the list is in sections: an inbox (All inboxes and Split Inbox's tabs too)
    /// with new senders over it (`new_senders.rs`), or with starred threads listed and
    /// Starred first (Settings › Appearance). Without any, it is the plain list;
    /// so is an open group.
    pub(super) fn in_sections(&self) -> bool {
        self.shows_new_senders() || self.has_starred_section()
    }

    /// The section row `i` is listed in.
    pub(super) fn section_at(&self, i: usize) -> Section {
        if self.look.starred_first && self.mails[i].starred && inbox_like(self.mailbox) {
            Section::Starred
        } else {
            Section::Rest
        }
    }

    fn has_starred_section(&self) -> bool {
        if !self.look.starred_first || !inbox_like(self.mailbox) || self.open_entry().is_some() {
            return false;
        }
        let query = self.demo_query();
        (0..self.mails.len()).any(|i| self.mails[i].starred && self.shows(i, &query))
    }

    pub(super) fn folded(&self, section: Section) -> bool {
        self.settings
            .collapsed
            .iter()
            .any(|k| k == section.fold_key())
    }

    /// Folded and done folding: its rows are out of the list.
    pub(super) fn folded_away(&self, section: Section) -> bool {
        self.folded(section) && self.fold_moving(section.fold_key()).is_none()
    }

    /// Folds a section away, or back, as a sidebar section folds. An open thread folded
    /// away stays open, as the sidebar's open mailbox stays.
    fn toggle_section(&mut self, section: Section, cx: &mut Context<Self>) {
        if !self.folded(section) {
            let mut picked = std::mem::take(&mut self.picked);
            picked.retain(|i| self.section_at(*i) != section);
            self.picked = picked;
        }
        self.toggle_fold(section.fold_key(), cx);
    }

    /// A section's heading: its title, as the groups' headings are, and the arrow that
    /// folds it, as a sidebar section's.
    fn section_heading(
        &self,
        t: &Theme,
        section: Section,
        line: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let bright = t.text2;
        div()
            .id(("list-section", section as usize))
            // Folds its rows away, as a sidebar section does.
            .role(gpui::Role::Button)
            .aria_label(section.title())
            .aria_expanded(!self.folded(section))
            .group("list-section")
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .h(dp(HEADER_H))
            .pl(dp(14.))
            .pt(dp(14.))
            .pb(dp(6.))
            .cursor_pointer()
            .child(
                overline(section.title(), t.text3)
                    .group_hover("list-section", move |s| s.text_color(bright)),
            )
            .child(super::sidebar::fold_chevron(
                icon("down", 11., t.text3)
                    .group_hover("list-section", move |s| s.text_color(bright)),
                !self.folded(section),
                self.fold_moving(section.fold_key())
                    .map(|n| ("list-section-arrow", 2 * n + section as usize)),
            ))
            .when(line, |d| d.child(line_beside_heading(t).ml(dp(6.))))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_section(section, cx)))
            .into_any_element()
    }

    /// The list's entries for the `visible` rows, a group's conversations as one.
    pub(super) fn list_slots(&self, visible: &[usize]) -> Vec<Slot> {
        let slots = self.grouped_slots(visible);
        if self.look.hide_row_notes {
            return slots;
        }
        // Each note under its row (`note_card.rs`).
        let note_h = super::note_card::noted_h(&self.row_text()) - SLOT_GAP;
        crate::notes::read(|notes| {
            if notes.is_empty() {
                return None;
            }
            let mut with = Vec::with_capacity(slots.len());
            for &slot in &slots {
                with.push(slot);
                if let Slot::Row(i) = slot {
                    let m = &self.mails[i];
                    let key = m.id.as_deref().unwrap_or(m.subject.as_str());
                    if notes.get(self.account_of(m), key).is_some() {
                        with.push(Slot::Note(i, note_h));
                    }
                }
            }
            Some(with)
        })
        .flatten()
        .unwrap_or(slots)
    }

    /// As `list_slots`, without the notes.
    fn grouped_slots(&self, visible: &[usize]) -> Vec<Slot> {
        let groups = self.sender_groups_in(visible);
        if groups.is_empty() {
            return self.row_slots(visible);
        }
        let newest: Vec<usize> = super::grouped_list::stops_of(visible, &groups)
            .into_iter()
            .filter_map(Slot::mail)
            .collect();
        let firsts: HashSet<usize> = groups.iter().map(|g| g.rows[0]).collect();
        let mut slots = self.row_slots(&newest);
        for slot in &mut slots {
            if let Slot::Row(i) = *slot
                && firsts.contains(&i)
            {
                *slot = Slot::Group(i);
            }
        }
        slots
    }

    /// The list's entries with each of `rows` a row of its own.
    fn row_slots(&self, visible: &[usize]) -> Vec<Slot> {
        let dates = self.folded_dates();
        let visible = visible.iter().filter(|i| dates.open != Some(**i));
        let more = self.more_to_list() && !self.ends_folded();
        if self.in_sections() {
            let senders = self
                .shows_new_senders()
                .then(|| super::new_senders::height(self.new_sender_count()));
            return sectioned(
                visible.map(|&i| (i, self.section_at(i), self.mails[i].age)),
                senders,
                self.has_starred_section(),
                |section| self.folded_away(section),
                &dates.ages,
                more,
            );
        }
        let mut slots = slots_folded(visible.map(|&i| (i, self.mails[i].age)), &dates.ages, more);
        // Scheduled is ahead in time, soonest first: no groups over it. Nor over
        // Gatekeeper's, which are as the inbox's section has them.
        if self.in_scheduled() || self.in_screener() {
            slots.retain(|slot| !matches!(slot, Slot::Header(_)));
        }
        if self
            .open_group
            .as_ref()
            .is_some_and(|open| open.older.offline)
        {
            slots.push(Slot::Offline);
        }
        slots
    }

    /// A thread row's text: the mail text size is the emails' alone, the list keeps its
    /// size (the interface zoom makes it bigger).
    pub(super) fn row_text(&self) -> RowText {
        self.row_text_at(self.list_wide())
    }

    /// As `row_text`, across the window (`wide`, no split) or beside the reading pane.
    pub(super) fn row_text_at(&self, wide: bool) -> RowText {
        RowText::of(crate::settings::TextSize::Default)
            .with_own_lines(self.settings.subject_own_line)
            .with_two_line_preview(self.look.two_line_preview)
            .with_density(self.look.density, wide)
    }

    /// A thread row's height, in points.
    pub(super) fn row_height(&self) -> f32 {
        self.row_text().height()
    }

    /// The thread to hold in place while rows come in above it (`hold_anchor`), and where it
    /// starts in the list: the open one if it is in view, or the first in view. None at the
    /// top of the list (rows that come in show there) and before it is laid out.
    pub(super) fn list_anchor(&self) -> Option<(ThreadKey, f32)> {
        let height = from_screen(self.list_scroll.bounds().size.height);
        if height <= 0. {
            return None;
        }
        let slots = self.list_slots(&self.shown_rows());
        let row_h = self.row_height();
        let lead = self.list_lead();
        let scroll = -from_screen(self.list_scroll.offset().y) - lead;
        let k = anchor_slot(&slots, self.selected, scroll, height, row_h)?;
        let row = slots[k].mail()?;
        Some((
            self.thread_key(&self.mails[row]),
            self.ground_room() + slot_top(&slots, k, row_h),
        ))
    }

    /// Scrolls the list by as much as the anchor's thread (`list_anchor`) moved, so it stays
    /// where it was on screen.
    pub(super) fn hold_anchor(&self, (key, top): (ThreadKey, f32)) {
        let slots = self.list_slots(&self.shown_rows());
        let Some(k) = slots.iter().position(|s| {
            s.mail()
                .is_some_and(|i| self.thread_key(&self.mails[i]) == key)
        }) else {
            return;
        };
        let moved = self.ground_room() + slot_top(&slots, k, self.row_height()) - top;
        if moved.abs() < 0.5 {
            return;
        }
        let scroll = (-from_screen(self.list_scroll.offset().y) + moved).max(0.);
        self.list_scroll
            .set_offset(gpui::point(px(0.), to_screen(-scroll)));
    }

    /// The pull-to-refresh strip's height now, when it is drawn: never once it has closed.
    pub(super) fn pull_height(&self) -> Option<f32> {
        if self.pull > 0. {
            return Some(rubber_band(self.pull));
        }
        self.pull_anim
            .filter(|&(_, to, start)| to > 0. || start.elapsed().as_secs_f32() < CLOSE_SECONDS)
            .map(|(from, to, start)| settle(from, to, start).max(0.))
    }

    /// What the list scrolls over its first entry.
    pub(super) fn list_lead(&self) -> f32 {
        self.pull_lead() + self.ground_room()
    }

    /// How far the strip (and the gap under it) pushes the rows down. The gap closes with
    /// the strip, so the rows end exactly where they were before the pull.
    fn pull_lead(&self) -> f32 {
        self.pull_height().map_or(0., |h| h + pull_gap(h))
    }

    /// The room over the list's first entry, so the new senders' ground (or Gatekeeper's), or
    /// Scheduled's first row, with no heading over it, does not touch the header. Kept while the section is folded: its heading stays put.
    fn ground_room(&self) -> f32 {
        if self.in_screener() || self.in_scheduled() || self.shows_new_senders() {
            GROUND_ROOM
        } else {
            0.
        }
    }

    /// The list's Compose, at the end of its bar: its icon and word, or (not `worded`) the icon
    /// alone. It reaches as far past the bar's edge as its own padding.
    fn compose_button(&self, t: &Theme, worded: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        super::reading::action_button(t, "draft", &t!("list-compose"), worded)
            .id("compose")
            .accessibility_id("compose")
            .mr(dp(if worded { -9. } else { -7. }))
            .press(t)
            .role(gpui::Role::Button)
            .labelled_tip(
                t.dark,
                t!("list-new-message"),
                crate::shortcuts::label("compose"),
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_compose(ComposeKind::New, cx)))
    }

    /// Over rows of one line, what each column is (Settings › Appearance), in line with
    /// them: who, the subject, and when.
    fn column_titles(&self, t: &Theme) -> Option<Stateful<Div>> {
        let text = self.row_text();
        if !self.look.column_titles || !text.one_line {
            return None;
        }
        let who = match self.mailbox.base() {
            View::Sent | View::Drafts | View::Scheduled => t!("compose-to"),
            _ => t!("smart-field-from"),
        };
        let title = |words: SharedString| div().flex_none().child(words);
        Some(
            div()
                .id("column-titles")
                .debug_selector(|| "column-titles".into())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(8.))
                .h(dp(28.))
                .pl(dp(LIST_LEFT + 2. * ROW_PAD + text.avatar))
                .pr(dp(LIST_RIGHT + ROW_PAD))
                .border_b_1()
                .border_color(t.border)
                .text_size(dp(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text3)
                .child(title(who).w(dp(sender_column(self.list_w()))))
                .child(title(t!("smart-field-subject")).flex_1())
                .child(title(t!("list-column-received"))),
        )
    }

    /// A search's own line above its results: what was searched for (the search field in
    /// the sidebar cuts a long one), and how many results there are in all.
    fn search_heading(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        if self.mailbox.base() != View::Search || self.named_list() {
            return None;
        }
        // A filter for new mail like what was found (Settings › Filters), in the account
        // shown: the filter's page can pick another.
        let query = self.typed_query();
        let account = self.account_id.clone();
        let hover = t.hover;
        let creates = !self.is_demo() && !account.is_empty();
        let count = self.search_total().map(|(n, exact)| {
            let count = crate::i18n::number(n as u64);
            if exact {
                t!("list-search-count", n = n, count = count)
            } else {
                t!("list-search-about", n = n, count = count)
            }
        });
        // The words searched for are what it is there to say: with no room for all of it, Create
        // filter keeps its icon alone, then the count goes, then the words around the search.
        let room = self.list_w() - LIST_LEFT - LIST_RIGHT;
        let title = t!("list-search-for", query = query.as_str());
        let title_w = text_width_in(&title, 13., crate::theme::SANS, FontWeight::MEDIUM, cx) + 2.;
        let count_w = count.as_ref().map_or(0., |words| {
            10. + text_width(words, 12., crate::theme::SANS, cx) + 2.
        });
        let create_w = |worded: bool| match (creates, worded) {
            (false, _) => 0.,
            (true, false) => 10. + 8. + 13. + 8.,
            (true, true) => {
                let word = text_width(&t!("list-create-filter"), 12., crate::theme::SANS, cx);
                10. + 8. + 13. + 5. + word + 2. + 8.
            }
        };
        let worded = title_w + count_w + create_w(true) <= room;
        let counted = title_w + count_w + create_w(worded) <= room;
        let title = if title_w + create_w(worded) <= room {
            title
        } else {
            query.clone().into()
        };
        let count = count.filter(|_| counted);
        let create = creates.then(|| {
            div()
                .id("create-filter")
                .map(|d| {
                    if worded {
                        d.a11y_button(t!("list-create-filter"))
                    } else {
                        d.role(gpui::Role::Button).labelled_tip(
                            t.dark,
                            t!("list-create-filter"),
                            "",
                        )
                    }
                })
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(5.))
                .px(dp(8.))
                .h(dp(24.))
                .rounded(dp(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .text_size(dp(12.))
                .text_color(t.text2)
                .child(icon("funnel", 13., t.text3))
                .when(worded, |d| d.child(t!("list-create-filter")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_new_filter(account.clone(), query.clone(), cx)
                }))
        });
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .h(dp(34.))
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
                        .child(title),
                )
                .children(count.map(|words| meta(words, t.text3).flex_none().whitespace_nowrap()))
                .children(create),
        )
    }

    /// Unread's list with nothing in it, under its filters, as Files' says what it has none of.
    fn nothing_unread(&self, t: &Theme) -> impl IntoElement {
        let title = t!("list-empty-unread-title", mailbox = self.inbox_name());
        let line = t!("list-empty-unread-line");
        div()
            // Said to a screen reader as it comes.
            .id("list-nothing-unread")
            .role(gpui::Role::Status)
            .aria_live(gpui::Live::Polite)
            .aria_label(title.clone())
            .aria_description(line.clone())
            .flex()
            .flex_col()
            .items_center()
            .gap(dp(6.))
            .pt(dp(80.))
            .px(dp(20.))
            .text_center()
            .child(icon("mail-dot", 28., t.faint))
            .child(
                div()
                    .text_size(dp(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child(title),
            )
            .child(div().text_size(dp(13.)).text_color(t.text2).child(line))
    }

    /// An empty mailbox other than an inbox (which gets the Inbox Zero screen, see `shows_zero`).
    pub(super) fn empty_mailbox(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let search = self.mailbox.base() == View::Search;
        // Not empty at all: the rest could not be had.
        let unlisted = match self.mailbox {
            View::ALL_INBOXES => !self.all_inboxes_whole,
            view => self.next_pages.contains_key(&view),
        };
        let (tile, title, line) = if self.later_shown() {
            (
                "reply",
                t!("reply-later-empty-title"),
                t!("reply-later-empty-line"),
            )
        } else if search {
            (
                "search",
                t!("list-empty-search-title"),
                t!(
                    "list-empty-search-line",
                    query = short(&self.typed_query(), 60)
                ),
            )
        } else if unlisted {
            (
                super::palette::view_icon(self.mailbox),
                t!("list-empty-unlisted-title"),
                t!("list-empty-unlisted-line"),
            )
        } else {
            (
                super::palette::view_icon(self.mailbox),
                if self.in_screener() {
                    t!("list-empty-screener-title")
                } else {
                    t!("list-empty-title", mailbox = self.inbox_name())
                },
                match self.mailbox.base() {
                    View::Snoozed => t!("list-empty-snoozed-line"),
                    View::Scheduled => t!("list-empty-scheduled-line"),
                    View::Screener => t!("list-empty-screener-line"),
                    View::Reminders => t!("list-empty-reminders-line"),
                    _ => t!("list-empty-line"),
                },
            )
        };
        div()
            // Said to a screen reader as it comes: the mailbox is empty, and why.
            .id("list-empty")
            .role(gpui::Role::Status)
            .aria_live(gpui::Live::Polite)
            .aria_label(title.clone())
            .aria_description(line.clone())
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            // A title too long for one line wraps centred, clear of the pane's edges.
            .px(dp(EMPTY_SIDE))
            .text_center()
            .bg(t.surface)
            // The list's bar is gone with the list: its Compose stays, where it was at the
            // window's end.
            .relative()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right(dp(LIST_RIGHT + crate::csd::reserve()))
                    .h(dp(crate::ui::top_bar()))
                    .flex()
                    .items_center()
                    .child(self.compose_button(t, true, cx)),
            )
            .child(empty_tile(t, tile))
            .child(div().h(dp(EMPTY_TILE_GAP)).flex_none())
            .child(empty_heading(
                title_text(&title, 28., t.text),
                empty_line(line, t.text2),
            ))
            .children(self.manage_subscriptions(t, cx))
            .into_any_element()
    }

    /// A star falls now and then while Inbox Zero is in front of you, drawn every frame
    /// while it falls; between falls one timer waits for the next and nothing is drawn.
    /// None with Reduce Motion, while the window is in the background, and while it comes up.
    pub(super) fn move_sky(
        &mut self,
        zero_shown: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !zero_shown {
            self.sky = None;
            self.sky_timer = None;
            return;
        }
        if self.arrival.is_some() {
            return;
        }
        let sky = self.sky.get_or_insert_with(crate::sky::Sky::new);
        let now = sky.now();
        if !window.is_window_active() || (!sky.falling() && crate::system::reduces_motion()) {
            sky.rest(now);
            self.sky_timer = None;
            return;
        }
        if sky.due(now) {
            sky.start(now);
        }
        if sky.falling() {
            self.sky_timer = None;
            window.request_animation_frame();
            return;
        }
        if self.sky_timer.is_some() {
            return;
        }
        let wait = Duration::from_secs_f32(sky.wait(now).unwrap_or(0.));
        self.sky_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                this.sky_timer = None;
                cx.notify();
            })
            .ok();
        }));
    }

    /// The sun or the moon over Inbox Zero: it rises each time Inbox Zero comes up (after
    /// the horizon, on a launch that opens on it), drawn every frame while it rises; the
    /// clock under the pointer fades in and out and ticks once a second.
    pub(super) fn move_daylight(
        &mut self,
        zero_shown: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::daylight::Rise;
        if !zero_shown {
            self.rise = None;
            self.clock_hover = None;
            self.clock_tick = None;
            self.body_shown = None;
            self.turn = None;
            self.turn_timer = None;
            return;
        }
        // The one that set turns into the one taking over, where it is.
        let (body, _) = crate::daylight::place(composer::now_local().time());
        if self.body_shown.is_some_and(|shown| shown != body) && !crate::system::reduces_motion() {
            self.turn = Some(crate::daylight::Turn::into(body));
        }
        self.body_shown = Some(body);
        if self.turn.is_some_and(|turn| !turn.turning()) {
            self.turn = None;
        }
        if self.turn.is_some() {
            window.request_animation_frame();
        }
        if self.turn_timer.is_none() {
            let wait = crate::daylight::to_next_turn(composer::now_local().time());
            self.turn_timer = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    this.turn_timer = None;
                    cx.notify();
                })
                .ok();
            }));
        }
        let rise = *self.rise.get_or_insert_with(|| {
            if crate::system::reduces_motion() {
                Rise::settled()
            } else if self.arrival.is_some() {
                Rise::after(Duration::from_millis(500))
            } else {
                Rise::after(Duration::from_millis(80))
            }
        });
        if self.clock_hover.is_some_and(|hover| hover.gone()) {
            self.clock_hover = None;
        }
        if rise.rising() || self.clock_hover.is_some_and(|hover| hover.fading()) {
            window.request_animation_frame();
        }
        if self.clock_hover.is_none_or(|hover| !hover.over) {
            self.clock_tick = None;
        } else if self.clock_tick.is_none() {
            let wait = crate::daylight::to_next_second();
            self.clock_tick = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    this.clock_tick = None;
                    cx.notify();
                })
                .ok();
            }));
        }
    }

    /// The sun or the moon, where the clock puts it, under the date: `rise` is how far it
    /// has come up from under the horizon, and `glow` how bright its light is.
    fn daylight(
        &self,
        body: crate::daylight::Body,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let rise = self.rise.unwrap_or_else(crate::daylight::Rise::settled);
        let (up, glow) = (rise.up(), rise.glow());
        // Its centre, between where the headline was (the middle of the sky, BODY_DROP
        // lower) and the horizon (the bottom of the sky), by how high it is; it starts
        // under the horizon, out of sight.
        let share = 0.5 + 0.5 * (1. - height);
        let drop = BODY_DROP * height;
        let (share, drop) = (
            1. + (share - 1.) * up,
            (BODY / 2. + 48.) + (drop - (BODY / 2. + 48.)) * up,
        );
        let ink = c(MOON_INK, 1.);
        let disc = match self.turn {
            Some(turn) => turning_body(turn.moon(), glow).into_any_element(),
            None => body_at_rest(body, glow, ink).into_any_element(),
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(relative(HORIZON))
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(relative(0.5))
                    .top(relative(share))
                    .child(
                        div()
                            .id("zero-daylight")
                            .absolute()
                            .left(dp(-BODY / 2.))
                            .top(dp(drop - BODY / 2.))
                            .size(dp(BODY))
                            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                                this.clock_hover = Some(crate::daylight::ClockHover::now(*over));
                                cx.notify();
                            }))
                            .child(disc),
                    ),
            )
    }

    /// Classic's "Inbox zero." on one line: 120 pt, or smaller where the words are longer
    /// than the pane is wide (as in some languages), within its sides.
    fn classic_headline(&self, cx: &mut Context<Self>) -> Div {
        const MOST: f32 = 120.;
        let headline = t!("list-inbox-zero");
        let size = {
            let room = self.frame.map_or(0., |f| from_screen(f.size.width))
                - self.sidebar_width(0.)
                - self.ask_room()
                - 2. * EMPTY_SIDE;
            let wide = text_width(&headline, MOST, crate::theme::serif(), cx);
            if room > 0. && wide > room {
                // A little under, for the italic word, which runs wider than it measures.
                (MOST * room / wide * 0.94).floor().max(40.)
            } else {
                MOST
            }
        };
        classic_text(size)
    }

    /// The Inbox zero sky. `waiting`: an inbox known to be empty, shown at once while it is
    /// checked again: a light runs along the horizon until the check is through.
    pub(super) fn zero(
        &self,
        t: &Theme,
        waiting: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let arrival = self.arrival.unwrap_or(Arrival::SETTLED);
        // Classic (Settings › Appearance): the "Inbox zero." headline in the serif under a
        // night sky, where the sun or the moon would be.
        let classic = self.look.zero == ZeroLook::Classic;
        let (body, height) = crate::daylight::place(composer::now_local().time());
        let night = starlight(self.look.zero, body, height);
        let settle = |d: Div, shown: f32| d.relative().top(dp(drop_for(shown))).opacity(shown);
        // Deterministic star field.
        let mut seed = 7u32;
        let mut rnd = move || {
            seed = (seed.wrapping_mul(9301).wrapping_add(49297)) % 233280;
            seed as f32 / 233280.
        };
        let stars: Vec<Div> = (0..48)
            .map(|i| {
                let (x, y, a) = (rnd(), rnd() * 0.42, 0.2 + rnd() * 0.6);
                let size = if a > 0.7 { 2.5 } else { 1.5 };
                div()
                    .absolute()
                    .left(relative(x))
                    .top(relative(y))
                    .size(dp(size))
                    .rounded_full()
                    .bg(c(0xffffff, a * night * arrival.star(i)))
            })
            .collect();
        let falling = self
            .sky
            .as_ref()
            .and_then(|sky| sky.fall(sky.now()))
            .map(|(fall, dots)| {
                div()
                    .absolute()
                    .left(relative(fall.x))
                    .top(relative(fall.y))
                    .children(dots.into_iter().map(|dot| {
                        div()
                            .absolute()
                            .left(dp(dot.x - dot.size / 2.))
                            .top(dp(dot.y - dot.size / 2.))
                            .size(dp(dot.size))
                            .rounded_full()
                            .bg(c(0xfffaf0, dot.alpha))
                    }))
            });
        // The sample inbox keeps the day its mail is from.
        let today = if self.is_demo() {
            chrono::NaiveDate::from_ymd_opt(2025, 11, 20)
                .map(|day| crate::i18n::upper(&crate::when::day(day, crate::when::FULL_DAY)))
                .unwrap_or_default()
        } else {
            crate::i18n::upper(&crate::when::local(
                composer::now_local(),
                crate::when::FULL_DAY,
            ))
        };
        let layer = |index: usize, angle: f32, color: u32, alpha: f32, end: f32| {
            let shown = arrival.glow(index);
            // Each reaches further from its edge as it brightens, so the light rises.
            let reach = end * (0.6 + 0.4 * shown);
            div()
                .absolute()
                .inset_0()
                .bg(fade(angle, color, alpha * shown, reach))
        };

        let below = if self.can_undo() {
            div()
                .flex()
                .items_center()
                .gap(dp(6.))
                .child(meta(t!("list-undo-press"), c(0xffffff, 0.5)))
                .child({
                    // ⌘Z undoes too, whatever Undo's own key is.
                    let key = crate::shortcuts::label("undo");
                    let fallback = t!("list-undo-key");
                    kbd(
                        &Theme::dark(),
                        if key.is_empty() { &fallback } else { &key },
                    )
                })
                .child(meta(t!("list-undo-after"), c(0xffffff, 0.5)))
        } else {
            day_line(classic)
        };
        // Classic's headline, or the room the sun or the moon has at its highest.
        let middle = if classic {
            settle(
                self.classic_headline(cx).px(dp(EMPTY_SIDE)).text_center(),
                arrival.headline(),
            )
        } else {
            div().h(dp(BODY)).flex_none()
        };

        div()
            // Said to a screen reader as it comes: Inbox zero.
            .id("inbox-zero")
            .role(gpui::Role::Status)
            .aria_label(t!("list-inbox-zero"))
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .bg(t.surface)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .size_full()
                    .overflow_hidden()
                    .bg(c(SKY, 1.))
                    .children(AURORA.map(|(index, angle, color, alpha, end)| {
                        layer(index, angle, color, alpha, end)
                    }))
                    .children(stars)
                    .children(falling)
                    .when(!classic, |d| d.child(self.daylight(body, height, cx)))
                    // Two halves with the horizon between: each holds its content in its middle.
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w_full()
                            .h(relative(HORIZON))
                            .child(settle(
                                div()
                                    .relative()
                                    .child(overline(today, c(0xffffff, 0.55)))
                                    .children(self.clock_hover.map(|hover| {
                                        // Above the date, clear of it, and laid out apart from
                                        // it so the date never moves.
                                        let time = crate::i18n::upper(&crate::when::local(
                                            composer::now_local(),
                                            crate::when::TIME_SECONDS,
                                        ));
                                        div()
                                            .absolute()
                                            .left(dp(-200.))
                                            .right(dp(-200.))
                                            .bottom(relative(1.))
                                            .pb(dp(10.))
                                            .flex()
                                            .justify_center()
                                            .opacity(hover.shown())
                                            .child(
                                                overline(time, c(0xffffff, 0.55))
                                                    .whitespace_nowrap(),
                                            )
                                    })),
                                arrival.date(),
                            ))
                            .child(div().h(dp(18.)).flex_none())
                            .child(middle)
                            .child(div().h(dp(14.)).flex_none())
                            // As a real account shows it: the date and the headline; the day's
                            // thought is below the horizon.
                            .child(settle(div(), arrival.line())),
                    )
                    // Drawn out from the middle, and fading towards both ends. While it is
                    // checked again, a light runs back and forth over it.
                    .child(
                        horizon_line()
                            .relative()
                            .flex_none()
                            .w(relative(arrival.horizon()))
                            // Over it, the loading bar, fading in and out.
                            .when(waiting, |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .top(dp(-0.5))
                                        .child(self.zero_line.bar_only(t, "zero-waiting")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .w_full()
                            .gap(dp(18.))
                            .child(settle(below, arrival.below())),
                    )
                    .child(self.zero_compose(arrival, cx)),
            )
    }

    /// Compose on Inbox zero: the list and its bar are gone, so a glass button in the top
    /// right corner, on the top line (y = 25) where the bar's own Compose sat. It comes in
    /// with the date.
    fn zero_compose(&self, arrival: Arrival, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = arrival.date();
        let key = crate::shortcuts::label("compose");
        div()
            .id("zero-compose")
            .role(gpui::Role::Button)
            .aria_label(t!("list-new-message"))
            .when(!key.is_empty(), |d| {
                d.aria_keyshortcuts(crate::shortcuts::shown(&key))
            })
            .absolute()
            .top(dp(10. + drop_for(shown)))
            .right(dp(16.))
            .opacity(shown)
            .flex()
            .items_center()
            .gap(dp(8.))
            .h(dp(30.))
            .pl(dp(10.))
            .pr(dp(if key.is_empty() { 12. } else { 6. }))
            .rounded_full()
            .bg(c(0xffffff, 0.08))
            .border_1()
            .border_color(c(0xffffff, 0.16))
            .cursor_pointer()
            .hover(|s| s.bg(c(0xffffff, 0.14)).border_color(c(0xffffff, 0.24)))
            .active(|s| s.bg(c(0xffffff, 0.2)))
            .child(icon("draft", 15., c(0xffffff, 0.85)))
            .child(
                div()
                    .text_size(dp(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c(0xffffff, 0.9))
                    .child(t!("list-compose")),
            )
            .when(!key.is_empty(), |d| d.child(kbd(&Theme::dark(), &key)))
            .on_click(cx.listener(|this, _, _, cx| this.open_compose(ComposeKind::New, cx)))
    }
}

/// The day's line under Inbox zero's horizon, centred; a quote has its author set apart
/// below it. Classic sets the line in the serif's italic, the sun and the moon in the
/// date's small capitals.
fn day_line(classic: bool) -> Div {
    let today = crate::inspiration::line_for(composer::now_local().date_naive());
    let (line, author) = crate::inspiration::split(&today);
    let (line, author_alpha) = if classic {
        let line = div()
            .max_w(dp(620.))
            .text_center()
            .font_family(crate::theme::serif())
            .when(crate::theme::serif_italic(), |d| d.italic())
            .text_size(dp(28.))
            .line_height(dp(34.))
            .text_color(c(0xffffff, 0.7))
            .child(line.to_string());
        (line, 0.55)
    } else {
        let line = overline(crate::i18n::upper(line), c(0xffffff, 0.55))
            .max_w(dp(560.))
            .text_center();
        (line, 0.35)
    };
    div()
        .w_full()
        .px(dp(32.))
        .flex()
        .flex_col()
        .items_center()
        .gap(dp(12.))
        .child(line)
        .children(
            // The author's name keeps its own letters in every language.
            author.map(|author| {
                let name = crate::i18n::upper_in(crate::i18n::Language::English, author);
                overline(name, c(0xffffff, author_alpha))
            }),
        )
}

/// When the day after `now` starts: its midnight, or the first moment of it where a
/// clock change skips midnight.
pub(super) fn next_day_start<Tz: chrono::TimeZone>(
    now: &chrono::DateTime<Tz>,
) -> chrono::DateTime<Tz> {
    let zone = now.timezone();
    now.date_naive()
        .succ_opt()
        .and_then(|day| {
            (0..24).find_map(|hour| {
                zone.from_local_datetime(&day.and_hms_opt(hour, 0, 0)?)
                    .earliest()
            })
        })
        .unwrap_or_else(|| now.clone() + chrono::Duration::days(1))
}

/// Whether an empty `view` is Inbox Zero rather than "Nothing in …": an account's Inbox or
/// one of its Split Inbox tabs, or All inboxes. Never while mail is filtered away (Unread:
/// not everything listed was `cleared`), while a page of it is still unchecked
/// (`unchecked_page`), or, for All inboxes, until every account's was listed whole. The
/// sample's rows are all there is, in its Inbox and in its All inboxes (`NIMBRA_SPACES`).
pub(super) fn shows_zero(
    view: View,
    demo: bool,
    cleared: bool,
    unchecked_page: bool,
    all_inboxes_whole: bool,
) -> bool {
    match view {
        View::ALL_INBOXES => demo || (all_inboxes_whole && cleared),
        view if view.is_every() || !inbox_like(view) => false,
        _ if demo => true,
        _ => cleared && !unchecked_page,
    }
}

/// See `Nimbra::zero_inputs`. The rows are told apart by where they are kept, which changes
/// whenever a listing replaces them; marking done in place changes `left`.
#[derive(Clone, PartialEq)]
pub(super) struct ZeroInputs {
    mailbox: View,
    ready: bool,
    whole: bool,
    account_gen: u64,
    rows: (usize, usize),
    left: usize,
    saved_empty: bool,
    saved_empty_elsewhere: usize,
    accounts: usize,
    stores: usize,
}

/// The space either side of a row's avatar, and at the row's right.
pub(super) const ROW_PAD: f32 = 14.;
/// The unread mark left of the avatar.
pub(super) const UNREAD_DOT: f32 = 6.;
/// The same when unread mail stands out (Settings › Appearance).
pub(super) const UNREAD_DOT_LARGE: f32 = 8.;

/// The list header's margins: All / Unread and Compose sit this far from the lines either
/// side, as far as the reading toolbar's first icon does from its edge.
pub(super) const LIST_LEFT: f32 = 18.;
/// The account colour at the left edge of a list of several accounts.
const ACCOUNT_STRIPE: f32 = 4.;

pub(super) const LIST_RIGHT: f32 = 18.;

pub(super) const HEADER_GAP: f32 = 8.;

/// How Compose is drawn, as the room for it shrinks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ComposeLook {
    Keyed,
    Plain,
    Icon,
}

impl ComposeLook {
    pub(super) fn width(self) -> f32 {
        match self {
            // The button, less the 9 or 7 it reaches into the margin.
            ComposeLook::Keyed | ComposeLook::Plain => 92.,
            ComposeLook::Icon => 24.,
        }
    }
}

/// A filter drawn as its icon alone: the icon and its padding.
pub(super) const FILTER_ICON_W: f32 = 9. + 16. + 9.;

/// What fits in the list's one-row header. The list can be 300pt narrow. While the queue's
/// pill shows, Compose is only its icon (the design); without it, Compose loses its key,
/// then its label. Where that is not enough, the filters lose their words (All, Unread:
/// their icons alone, named in a tooltip), and then the pill its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HeaderFit {
    /// The filters' words.
    pub(super) labels: bool,
    /// The queue pill's words.
    pub(super) words: bool,
    pub(super) compose: ComposeLook,
}

impl HeaderFit {
    /// `switch`: the filters' width with their words, and as icons alone.
    pub(super) fn new(room: f32, switch: (f32, f32), pill: Option<f32>) -> Self {
        use ComposeLook::{Icon, Keyed, Plain};
        let tries: &[(bool, bool, ComposeLook)] = if pill.is_some() {
            &[(true, true, Icon), (false, true, Icon), (true, false, Icon)]
        } else {
            &[(true, true, Keyed), (true, true, Plain), (true, true, Icon)]
        };
        for &(labels, words, compose) in tries {
            let switch = if labels { switch.0 } else { switch.1 };
            if switch + Self::pill(pill, words) + HEADER_GAP + compose.width() <= room {
                return HeaderFit {
                    labels,
                    words,
                    compose,
                };
            }
        }
        HeaderFit {
            labels: false,
            words: false,
            compose: Icon,
        }
    }

    /// The room the pill takes with its gap, `words` or only its icon.
    pub(super) fn pill(pill: Option<f32>, words: bool) -> f32 {
        pill.map_or(0., |wide| {
            HEADER_GAP
                + if words {
                    wide
                } else {
                    super::queue::PILL_ICON_W
                }
        })
    }
}

/// A row's tag: the sample mail's own, else the label given, in its colour.
pub(super) fn row_tag(
    t: &Theme,
    m: &Mail,
    label: Option<(std::borrow::Cow<'_, str>, Hsla)>,
) -> Option<(SharedString, Hsla)> {
    match &m.tag {
        Some((name, accent)) => Some((name.clone(), t.accent(*accent))),
        None => label.map(|(name, tint)| (short(&name, 18), tint)),
    }
}

/// The mailbox a search result is in, as the sidebar names it and with its icon, from the
/// labels every account gives a thread (an IMAP account's folders are given Gmail's): where
/// it really is first (Scheduled to send from here, Trash, Spam), then Inbox, Drafts, Sent,
/// and otherwise Done, unless it is `filed` under a label or folder of its own, which
/// says where it is better. A thread with no labels at all is not guessed at. `names`: the
/// app they are called as in (Settings › Appearance).
pub(super) fn mailbox_of(
    labels: &[String],
    filed: bool,
    names: MailboxNames,
) -> Option<(&'static str, SharedString)> {
    if labels.is_empty() {
        return None;
    }
    let has = |label: &str| labels.iter().any(|l| l == label);
    let called = |view: View, own: SharedString| names.called(view).unwrap_or(own);
    Some(if has(SCHEDULED_LABEL) {
        ("clock-arrow-up", t!("list-mailbox-scheduled"))
    } else if has("TRASH") {
        ("trash", called(View::Trash, t!("list-mailbox-trash")))
    } else if has("SPAM") {
        ("ban", called(View::Spam, t!("list-mailbox-spam")))
    } else if has("INBOX") {
        ("inbox", t!("list-mailbox-inbox"))
    } else if has("DRAFT") {
        ("draft", t!("list-mailbox-drafts"))
    } else if has("SENT") {
        ("send", called(View::Sent, t!("list-mailbox-sent")))
    } else if filed {
        return None;
    } else {
        ("done", called(View::Done, t!("list-mailbox-done")))
    })
}

/// A search result's mailbox: shaped as a label's pill, with the mailbox's icon for its dot.
pub(super) fn place_chip(t: &Theme, icon_name: &str, name: &str) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(5.))
        .pl(dp(6.))
        .pr(dp(9.))
        .py(dp(2.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        .child(icon(icon_name, 11., t.text3))
        .child(meta(name.to_string(), t.text2))
}

/// The line under the mailbox's name while the reader waits (`idle_pane`): how many are
/// unread, but in Scheduled and Drafts (your own mail, never unread) what waits there.
fn idle_line(mailbox: View, unread: impl FnOnce() -> usize) -> SharedString {
    match mailbox.base() {
        View::Scheduled => t!("list-empty-scheduled-line"),
        View::Drafts => t!("list-idle-drafts-line"),
        View::Files => t!("files-empty-line"),
        _ => {
            let unread = unread();
            t!(
                "list-idle-unread",
                n = unread,
                count = crate::i18n::number(unread as u64)
            )
        }
    }
}

/// The list's fixed heights, so the rows out of view can be left out and stood in for
/// exactly: a thread's row (its padding, its two lines and the gap between them), a day's
/// heading, a placeholder row while the next page loads, and the space between any two.
#[cfg(test)]
const ROW_H: f32 = 12. + 22. + LINE_GAP + 18. + 12.;

/// Between a row's two lines: with the room above the subject's letters, as much as a
/// label on the first line has beside it (8).
pub(super) const LINE_GAP: f32 = 5.;
/// Between the subject and a two-line preview under it (`RowText::two_line_preview`).
pub(super) const PREVIEW_GAP: f32 = 3.;
/// The least room above and below a row's lines, however large its text.
const TIGHT_PAD: f32 = 5.;
/// The colours accounts that chose none take, in turn: `label_colors::PALETTE`'s, ordered so
/// that the first few are easy to tell apart (its own order puts green beside mint).
const AUTOMATIC: &[&str] = &[
    "#fb4c2f", // Red
    "#4a86e8", // Blue
    "#fad165", // Yellow
    "#16a766", // Green
    "#a479e2", // Purple
    "#ffad47", // Orange
    "#2da2bb", // Teal
    "#f691b3", // Pink
    "#43d692", // Mint
    "#999999", // Gray
];

/// The account colour (as hex) of the account at `index`, given every account's chosen
/// colour in sidebar order: its own, or else the `palette`'s colours no account chose, in
/// turn for the accounts that chose none, so no two bars look alike while colours last.
fn stripe_hex<'a>(
    chosen: &[Option<&'a str>],
    index: usize,
    palette: &[&'a str],
) -> Option<&'a str> {
    let valid = |hex: &str| crate::theme::hex_color(hex).is_some();
    if let Some(own) = chosen.get(index)?.filter(|hex| valid(hex)) {
        return Some(own);
    }
    let taken = |hex: &str| {
        chosen
            .iter()
            .flatten()
            .any(|own| own.eq_ignore_ascii_case(hex))
    };
    let free = palette.iter().filter(|hex| !taken(hex)).count();
    let nth = chosen[..index]
        .iter()
        .filter(|own| !own.is_some_and(valid))
        .count();
    if free == 0 {
        return palette.get(nth % palette.len().max(1)).copied();
    }
    palette
        .iter()
        .filter(|hex| !taken(hex))
        .nth(nth % free)
        .copied()
}

/// How many of a row's labels, `lengths` long (in characters, padding counted), fit in
/// `room` characters, in order: with room left for the "+N" that counts the rest.
pub(super) fn chips_that_fit(lengths: &[usize], room: usize) -> usize {
    let mut used = 0;
    for (shown, length) in lengths.iter().enumerate() {
        let rest = lengths.len() - shown - 1;
        // "+N" in its own pill: its digits, the sign, and the pill's padding.
        let count = if rest > 0 {
            rest.to_string().len() + 5
        } else {
            0
        };
        if used + length + count > room {
            return shown;
        }
        used += length;
    }
    lengths.len()
}

/// The least a row's first label is cut to: it is always shown, so a row says one of its
/// labels before it counts them, and the names give way to it.
const FIRST_LABEL: usize = 8;

/// Past the `fits` labels that fit whole (`chips_that_fit`), how many characters of the
/// next one's name fit in what is left of `room`, with the "+N" for any after it: at least
/// 4 and an ellipsis, else `None`. The first label has `FIRST_LABEL` whatever the room.
pub(super) fn squeezed_chip(lengths: &[usize], fits: usize, room: usize) -> Option<usize> {
    if fits >= lengths.len() {
        return None;
    }
    let used: usize = lengths[..fits].iter().sum();
    let rest = lengths.len() - fits - 1;
    let count = if rest > 0 {
        rest.to_string().len() + 5
    } else {
        0
    };
    // The pill's own room (6) and the ellipsis.
    let chars = room.saturating_sub(used + count + 6 + 1);
    if fits == 0 {
        return Some(chars.max(FIRST_LABEL));
    }
    (chars >= 4).then_some(chars)
}

/// The sender's column on one-line rows, in a list `width` wide, so subjects line up.
pub(super) fn sender_column(width: f32) -> f32 {
    ((width - 120.) * 0.3).clamp(90., 220.)
}

/// The fewest characters of a subject kept beside the paperclip: a narrower list drops the
/// paperclip instead.
const MIN_SUBJECT: usize = 10;

/// A row's paperclip (and calendar), right after its subject: the characters of the line
/// (`line` of them, `char_w` wide) it takes with the gap before it, which the subject gives
/// up. `None` with nothing attached (or not known), or when the subject would keep under
/// `MIN_SUBJECT`.
fn files_beside_subject(attached: Attached, line: usize, char_w: f32) -> Option<usize> {
    let chars = pill_chars(attached, char_w);
    (attached.any() && line >= chars + MIN_SUBJECT).then_some(chars)
}

/// A conversation's message count beside its names, in a pill like the paperclip's
/// (`attachment_pill`).
pub(super) fn count_pill(t: &Theme, count: String) -> Div {
    div()
        .relative()
        .top(dp(-0.5))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        // As tall as the labels' pills and the paperclip's beside it (`pill`).
        .h(dp(20.))
        .min_w(dp(20.))
        .px(dp(6.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        .child(mono(count, t.text2))
}

/// The characters of a line (`char_w` wide) `attachment_pill` takes, with the gap before it.
fn pill_chars(attached: Attached, char_w: f32) -> usize {
    ((attached.width() + 6.) / char_w).ceil() as usize
}

/// A thread row's text at the mail text size: its size and line height, and the heights
/// of its two lines (the sender's, and the subject's). Default is the one `ROW_H` is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RowText {
    pub(super) size: f32,
    pub(super) line: f32,
    pub(super) first: f32,
    pub(super) second: f32,
    /// The subject and the start of the email on lines of their own (Settings ›
    /// Appearance).
    pub(super) own_lines: bool,
    /// With own lines at the default density: the start of the email on two lines, in the
    /// height one took (`with_two_line_preview`).
    pub(super) two_line_preview: bool,
    /// Comfortable and Compact density: the subject beside the sender, on one line.
    pub(super) one_line: bool,
    /// The room above and below its lines.
    pub(super) pad: f32,
    pub(super) avatar: f32,
}

impl RowText {
    pub(super) fn of(size: crate::settings::TextSize) -> Self {
        use crate::settings::TextSize::{Default, ExtraLarge, Huge, Large, Largest, Medium, Small};
        let (size, line, first, second) = match size {
            Small => (12., 17., 20., 17.),
            Default | Medium => (13., 18., 22., 18.),
            Large => (14.5, 20., 24., 20.),
            ExtraLarge | Huge | Largest => (16., 22., 26., 22.),
        };
        RowText {
            size,
            line,
            first,
            second,
            own_lines: false,
            two_line_preview: false,
            one_line: false,
            pad: 12.,
            avatar: 28.,
        }
    }

    /// The same with the subject and the start of the email on lines of their own.
    pub(super) fn with_own_lines(self, own_lines: bool) -> Self {
        RowText { own_lines, ..self }
    }

    /// The same with the start of the email on two lines under the subject (Settings ›
    /// Appearance), in the room one line had: the padding gives up what the second line
    /// needs, so the row stays as tall and as many rows fit. Beside the subject there is no
    /// line of its own to take two.
    pub(super) fn with_two_line_preview(self, on: bool) -> Self {
        if !on || !self.own_lines {
            return self;
        }
        let text = RowText {
            two_line_preview: true,
            ..self
        };
        let one = LINE_GAP + self.second;
        let two = PREVIEW_GAP + 2. * text.preview_line();
        RowText {
            pad: (self.pad - (two - one) / 2.).max(TIGHT_PAD),
            ..text
        }
    }

    /// Each line of a two-line preview: closer than the lines above, as one paragraph.
    pub(super) fn preview_line(self) -> f32 {
        self.line - 2.
    }

    /// The same at a density (Settings › Appearance). Across the window (`wide`, no
    /// split) Comfortable and Compact are one line, which ignores own lines; beside the
    /// reading pane their lines stay stacked, closer together, as Gmail's do.
    pub(super) fn with_density(self, density: Density, wide: bool) -> Self {
        let (one_line, pad, avatar) = match density {
            Density::Default => return self,
            Density::Comfortable if wide => (true, 11., self.first - 2.),
            Density::Compact if wide => (true, 5., self.first - 2.),
            Density::Comfortable => (false, 8., self.avatar),
            Density::Compact => (false, 4., 24.),
        };
        RowText {
            one_line,
            own_lines: self.own_lines && !one_line,
            two_line_preview: false,
            pad,
            avatar,
            ..self
        }
    }

    /// The height the avatar is centred in: the sender's line and the subject's.
    pub(super) fn beside(self) -> f32 {
        if self.one_line {
            self.first
        } else {
            self.first + LINE_GAP + self.second
        }
    }

    /// The row's height: its padding, its lines and the gaps between them.
    pub(super) fn height(self) -> f32 {
        let third = if self.two_line_preview {
            PREVIEW_GAP + 2. * self.preview_line()
        } else if self.own_lines {
            LINE_GAP + self.second
        } else {
            0.
        };
        2. * self.pad + self.beside() + third
    }

    /// An average character's width, for cutting text to fit by count.
    pub(super) fn char_w(self) -> f32 {
        7.4 * self.size / 13.
    }
}
pub(super) const HEADER_H: f32 = 14. + 12. + 6.;
const WAITING_H: f32 = 14. + 3. + 9. + 8. + 9. + 14.;
/// The row that says an open group's older mail waits for a connection.
const OFFLINE_H: f32 = 44.;
pub(super) const SLOT_GAP: f32 = 2.;
/// The room between the header and the new senders' ground (`ground_room`).
pub(super) const GROUND_ROOM: f32 = 8.;
/// How far below a pinned heading the rows fade out.
pub(super) const PINNED_FADE: f32 = 24.;
/// How far past the visible rows they are built, so a fast scroll never shows a gap.
const OVERDRAW: f32 = 400.;

/// One entry of the list: a section's or a group's heading, a thread by its row, or one
/// of the placeholder rows for the next page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Slot {
    /// The new senders under their section's heading (`new_senders.rs`), and their height.
    Senders(f32),
    Section(Section),
    Header(Age),
    Row(usize),
    /// A grouped sender's conversations, by the newest one's row (`grouped_list.rs`).
    Group(usize),
    /// The row's note, under it (`note_card.rs`), and its height.
    Note(usize, f32),
    Waiting(usize),
    /// Under an open group: its older mail could not be asked for offline.
    Offline,
}

impl Slot {
    /// Its height, with thread rows `row_h` tall (`RowText::height`).
    fn height(self, row_h: f32) -> f32 {
        match self {
            Slot::Section(_) | Slot::Header(_) => HEADER_H,
            Slot::Row(_) | Slot::Group(_) => row_h,
            Slot::Senders(height) | Slot::Note(_, height) => height,
            Slot::Waiting(_) => WAITING_H,
            Slot::Offline => OFFLINE_H,
        }
    }

    /// A conversation's, or its note's: what folds with its date.
    fn in_group(self) -> bool {
        matches!(self, Slot::Row(_) | Slot::Group(_) | Slot::Note(..))
    }

    /// The conversation it shows: a row's own, or a group's newest.
    fn mail(self) -> Option<usize> {
        match self {
            Slot::Row(i) | Slot::Group(i) => Some(i),
            _ => None,
        }
    }
}

/// The list's entries for these rows (each with how old it is): each group, newest first,
/// under its heading, and two placeholders when more is coming.
pub(super) fn slots(rows: impl Iterator<Item = (usize, Age)>, more: bool) -> Vec<Slot> {
    slots_folded(rows, &[], more)
}

/// As `slots`, with the heading of each group `folded` away, which has no row.
fn slots_folded(rows: impl Iterator<Item = (usize, Age)>, folded: &[Age], more: bool) -> Vec<Slot> {
    let headings = folded.iter().map(|&age| (None, age));
    let mut rows: Vec<_> = rows
        .map(|(i, age)| (Some(i), age))
        .chain(headings)
        .collect();
    rows.sort_by_key(|(_, age)| age.rank());
    let mut slots = Vec::new();
    for (k, &(row, age)) in rows.iter().enumerate() {
        if k == 0 || rows[k - 1].1 != age {
            slots.push(Slot::Header(age));
        }
        slots.extend(row.map(Slot::Row));
    }
    if more {
        slots.extend([Slot::Waiting(0), Slot::Waiting(1)]);
    }
    slots
}

/// An inbox's sections, each under its heading: the new senders (`senders`, their height)
/// while someone waits, the starred rows, newest first, with Starred first (`starred`),
/// then the rest in their groups (`slots_folded`). Nothing under a folded one's heading.
pub(super) fn sectioned(
    rows: impl Iterator<Item = (usize, Section, Age)>,
    senders: Option<f32>,
    starred: bool,
    folded: impl Fn(Section) -> bool,
    dates: &[Age],
    more: bool,
) -> Vec<Slot> {
    let (first, rest): (Vec<_>, Vec<_>) =
        rows.partition(|&(_, section, _)| section == Section::Starred);
    let mut out = Vec::new();
    if let Some(height) = senders {
        out.push(Slot::Section(Section::Senders));
        if !folded(Section::Senders) {
            out.push(Slot::Senders(height));
        }
    }
    if starred {
        out.push(Slot::Section(Section::Starred));
        if !folded(Section::Starred) {
            out.extend(first.iter().map(|&(i, _, _)| Slot::Row(i)));
        }
    }
    out.push(Slot::Section(Section::Rest));
    if !folded(Section::Rest) {
        let rest = rest.into_iter().map(|(i, _, age)| (i, age));
        out.extend(slots_folded(rest, dates, more));
    }
    out
}

/// The new senders' ground, over the list's own.
fn senders_tint(t: &Theme) -> Hsla {
    t.violet.opacity(if t.dark { 0.09 } else { 0.06 })
}

/// Whether entry `k` is on the new senders' tinted ground, and whether the ground starts
/// and ends with it: their heading and the lines under it. Folded away, the heading is as
/// the other sections' are, with no ground.
fn senders_ground(slots: &[Slot], k: usize) -> Option<(bool, bool)> {
    match slots[k] {
        Slot::Section(Section::Senders) => {
            matches!(slots.get(k + 1), Some(Slot::Senders(_))).then_some((true, false))
        }
        Slot::Senders(_) => Some((false, true)),
        _ => None,
    }
}

/// The inbox's sections, in their order: the new senders, its starred threads with Starred
/// first, and everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Senders,
    Starred,
    Rest,
}

impl Section {
    /// Its key among the folded (`Settings::collapsed`), as the sidebar's sections have.
    pub(super) fn fold_key(self) -> &'static str {
        match self {
            Section::Senders => "list:senders",
            Section::Starred => "list:starred",
            Section::Rest => "list:rest",
        }
    }

    fn title(self) -> SharedString {
        match self {
            Section::Senders => t!("list-section-senders"),
            Section::Starred => t!("list-section-starred"),
            Section::Rest => t!("list-section-rest"),
        }
    }
}

/// The heading to pin at the top of the list scrolled `scroll` down, where it goes (above 0
/// once the next heading pushes it up), and how far the list has scrolled past its own
/// heading. None while its own heading is in place.
pub(super) fn pinned_header(slots: &[Slot], scroll: f32, row_h: f32) -> Option<(Age, f32, f32)> {
    let mut top = 0.;
    let mut pinned = None;
    for slot in slots {
        // A section's heading pushes it up as the next group's does, and starts anew.
        let heading = match *slot {
            Slot::Header(age) => Some(Some(age)),
            Slot::Section(_) => Some(None),
            _ => None,
        };
        if let Some(age) = heading {
            if top > scroll {
                return pinned
                    .map(|(age, at)| (age, (top - scroll - HEADER_H).min(0.), scroll - at));
            }
            pinned = age.filter(|_| top < scroll).map(|age| (age, top));
        }
        top += slot.height(row_h) + SLOT_GAP;
    }
    pinned.map(|(age, at)| (age, 0., scroll - at))
}

/// Where entry `k` starts, from the top of the first.
pub(super) fn slot_top(slots: &[Slot], k: usize, row_h: f32) -> f32 {
    slots[..k].iter().map(|s| s.height(row_h) + SLOT_GAP).sum()
}

/// The entries that reach into `from..to` (from the top of the first), and the space above
/// and below them that stands in for the rest.
pub(super) fn window_of(
    slots: &[Slot],
    from: f32,
    to: f32,
    row_h: f32,
) -> (std::ops::Range<usize>, f32, f32) {
    let mut top = 0.;
    let mut start = slots.len();
    let mut end = slots.len();
    let mut above = 0.;
    for (k, slot) in slots.iter().enumerate() {
        let gap = if k == 0 { 0. } else { SLOT_GAP };
        let bottom = top + gap + slot.height(row_h);
        if start == slots.len() && bottom > from {
            start = k;
            above = top;
        }
        if top + gap >= to {
            end = k;
            break;
        }
        top = bottom;
    }
    let total = slot_top(slots, slots.len(), row_h) - if slots.is_empty() { 0. } else { SLOT_GAP };
    if start == slots.len() {
        return (start..start, total, 0.);
    }
    // A note is drawn in its row (`note_card.rs`): never one without the other.
    let (mut start, mut end) = (start, end.max(start));
    if start > 0 && matches!(slots[start], Slot::Note(..)) {
        start -= 1;
        above = slot_top(slots, start, row_h) - if start == 0 { 0. } else { SLOT_GAP };
    }
    if end > start && matches!(slots.get(end), Some(Slot::Note(..))) {
        end += 1;
    }
    let rendered_end = if end == 0 {
        0.
    } else {
        slot_top(slots, end, row_h) - SLOT_GAP
    };
    (start..end, above, (total - rendered_end).max(0.))
}

/// Whether a list scrolled `scroll` points down from its top is away from it (more than
/// within a pixel). At the top, rows that come in above simply show there.
pub(super) fn scrolled_down(scroll: f32) -> bool {
    scroll > 0.5
}

/// The entry to hold in place on screen while rows are put in above it: thread row
/// `selected`'s when it is in a view `height` tall scrolled to `scroll` (from the top of the
/// first entry), otherwise the first thread row in view. None at the top of the list: rows
/// that come in above show there.
pub(super) fn anchor_slot(
    slots: &[Slot],
    selected: usize,
    scroll: f32,
    height: f32,
    row_h: f32,
) -> Option<usize> {
    if !scrolled_down(scroll) {
        return None;
    }
    let mut first = None;
    let mut top = 0.;
    for (k, slot) in slots.iter().enumerate() {
        if top >= scroll + height {
            break;
        }
        let bottom = top + slot.height(row_h);
        if let Slot::Row(row) = *slot
            && bottom > scroll
        {
            if row == selected {
                return Some(k);
            }
            first.get_or_insert(k);
        }
        top = bottom + SLOT_GAP;
    }
    first
}

/// The space a row brought into view at the bottom keeps from the list's edge, as much as
/// the rows have under the last one: the search panel and the settings search leave a gap
/// the same way.
const REVEAL_GAP: f32 = 10.;

/// The space to keep above entry `k`'s row when it is brought into view at the top, so it
/// sits where the first row does with the list at the top: under the heading pinned over
/// the rows (`pinned_header`), or under its own heading, which comes with it, or flush where
/// no heading is.
fn reveal_clear(slots: &[Slot], k: usize) -> f32 {
    let heading = slots[..k]
        .iter()
        .rposition(|s| matches!(s, Slot::Header(_) | Slot::Section(_)));
    match heading {
        Some(j) if j + 1 == k || matches!(slots[j], Slot::Header(_)) => HEADER_H + SLOT_GAP,
        _ => 0.,
    }
}

/// How far the line `line` (from the top of the first entry) is into the entry it crosses,
/// counting the gap above that entry as its own, or how far it is from that entry's end
/// when that is nearer: 0 on the line between two entries. The pinned heading fades the
/// rows under it by this much.
pub(super) fn cut_under(slots: &[Slot], line: f32, row_h: f32) -> f32 {
    let mut top = 0.;
    for slot in slots {
        let bottom = top + slot.height(row_h);
        if line < bottom {
            return (line - (top - SLOT_GAP)).min(bottom - line).max(0.);
        }
        top = bottom + SLOT_GAP;
    }
    0.
}

/// The scroll position that brings `top..bottom` into a view `height` tall, scrolled to
/// `scroll`, with `clear` kept above it (`reveal_clear`) and `REVEAL_GAP` below: none when
/// it is in view already. Past the top, the least move, never above the list's top. Past the
/// bottom, to where `landing` says.
pub(super) fn reveal_scroll(
    top: f32,
    bottom: f32,
    scroll: f32,
    height: f32,
    clear: f32,
    landing: Landing,
) -> Option<f32> {
    if top - clear < scroll {
        Some((top - clear).max(0.))
    } else if bottom + REVEAL_GAP > scroll + height {
        let (least, most) = (bottom + REVEAL_GAP - height, top - clear);
        let to = match landing {
            Landing::Top => most,
            // In a view too short for the middle, its top stays in view.
            Landing::Middle => ((top + bottom - height) / 2.).max(least).min(most),
            Landing::Bottom => least,
        };
        Some(to)
    } else {
        None
    }
}

/// An id for a thread's row that stays with the thread when rows move, made without
/// building a string each frame.
pub(super) fn row_id(mail: &Mail, account: &str) -> usize {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    match &mail.id {
        Some(id) => id.hash(&mut hash),
        None => mail.subject.hash(&mut hash),
    }
    account.hash(&mut hash);
    hash.finish() as usize
}

/// Inbox zero's night sky, behind its aurora.
pub(super) const SKY: u32 = 0x0a0912;

/// The aurora over Inbox zero: GPUI has no blur filter, so its glow is layered two-stop
/// gradients, each (the order it comes up in, angle, colour, alpha, how far it reaches).
pub(super) const AURORA: [(usize, f32, u32, f32, f32); 4] = [
    (0, 45., 0x6b4dff, 0.9, 0.62),
    (2, 315., 0xffa94d, 0.6, 0.5),
    (1, 0., 0xff4fa0, 0.55, 0.42),
    (3, 300., 0x3fa9ff, 0.22, 0.4),
];

/// The sun's face, warm towards its lower edge.
pub(super) fn sun_face() -> gpui::Background {
    gradient(160., c(SUN_TOP, 1.), c(SUN_BOTTOM, 1.))
}

/// The moon's face, and the sun's: warm towards its lower edge.
const MOON_INK: u32 = 0xf5f3ef;
const SUN_TOP: u32 = 0xfffaf0;
const SUN_BOTTOM: u32 = 0xffc27a;
/// The sun's and the moon's light: soft layers, each twice as wide and fainter, so it
/// falls off evenly with no ring at any one width (blur in points, opacity).
const SUN_GLOW: (u32, [(f32, f32); 5]) = (
    0xffc98a,
    [
        (12., 0.30),
        (24., 0.22),
        (48., 0.15),
        (96., 0.10),
        (192., 0.06),
    ],
);
const MOON_GLOW: (u32, [(f32, f32); 5]) = (
    0xf3eeff,
    [
        (12., 0.14),
        (24., 0.11),
        (48., 0.085),
        (96., 0.06),
        (192., 0.04),
    ],
);
/// How much the moon's whole disc shows behind its crescent.
const MOON_DISC: f32 = 0.035;

/// The sun or the moon in its place, its light at `glow`.
fn body_at_rest(body: crate::daylight::Body, glow: f32, ink: Hsla) -> Div {
    use crate::daylight::Body;
    match body {
        Body::Sun => div()
            .size_full()
            .rounded_full()
            .bg(sun_face())
            .shadow(light(SUN_GLOW, glow)),
        Body::Moon => div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .bg(c(MOON_INK, MOON_DISC))
                    .shadow(light(MOON_GLOW, glow)),
            )
            .child(icon("crescent", BODY, ink).absolute().top_0().left_0()),
    }
}

/// The layers of light round the sun or the moon, at `glow`.
fn light((color, layers): (u32, [(f32, f32); 5]), glow: f32) -> Vec<gpui::BoxShadow> {
    layers
        .into_iter()
        .map(|(blur, alpha)| shadow(c(color, alpha * glow), 0., blur, 0.))
        .collect()
}

/// `a` to `b` by `t`, channel by channel.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, shift| {
        let (x, y) = (((a >> shift) & 0xff) as f32, ((b >> shift) & 0xff) as f32);
        out | (((x + (y - x) * t).round() as u32) << shift)
    })
}

/// The sun turning into the moon (`moon` 0 to 1) or back: a shadow slides across its face
/// from the upper right and leaves the crescent, while the warm face and its light cool
/// to the moon's. At either end it looks just as `body_at_rest` draws it.
fn turning_body(moon: f32, glow: f32) -> Div {
    let (sun_light, moon_light) = (SUN_GLOW.1, MOON_GLOW.1);
    let color = mix(SUN_GLOW.0, MOON_GLOW.0, moon);
    let layers: [(f32, f32); 5] = std::array::from_fn(|i| {
        let (blur, sun) = sun_light[i];
        (blur, sun + (moon_light[i].1 - sun) * moon)
    });
    let face = gradient(
        160.,
        c(mix(SUN_TOP, MOON_INK, moon), 1.),
        c(mix(SUN_BOTTOM, MOON_INK, moon), 1.),
    );
    let reach = crate::daylight::shadow_reach(moon);
    div()
        .relative()
        .size_full()
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .bg(c(MOON_INK, MOON_DISC * moon))
                .shadow(light((color, layers), glow)),
        )
        .child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let radius = bounds.size.width.min(bounds.size.height) / 2.;
                    let centre = bounds.center();
                    let mut path = gpui::PathBuilder::fill();
                    let points: Vec<_> = crate::daylight::lit_outline(reach, 240)
                        .into_iter()
                        .map(|(x, y)| gpui::point(centre.x + radius * x, centre.y + radius * y))
                        .collect();
                    path.add_polygon(&points, true);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, face);
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
}

/// How bright Inbox zero's stars are: all out under Classic's night, and under the sun and
/// the moon fewer as the sun climbs.
pub(super) fn starlight(zero: ZeroLook, body: crate::daylight::Body, height: f32) -> f32 {
    match zero {
        ZeroLook::Classic => 1.,
        ZeroLook::Daylight => crate::daylight::stars(body, height),
    }
}

/// Inbox zero's horizon: a line drawn out from the middle, fading towards both ends.
pub(super) fn horizon_line() -> Div {
    let half = |from: f32, to: f32| {
        div()
            .flex_1()
            .h_full()
            .bg(gradient(90., c(0xffffff, from), c(0xffffff, to)))
    };
    div()
        .flex()
        .h(dp(1.))
        .child(half(0., 0.28))
        .child(half(0.28, 0.))
}

/// Classic's "Inbox zero." at `size`, in the language's serif, its tail (after the last
/// comma, or the last word) in italic where that serif has one.
pub(super) fn classic_text(size: f32) -> Div {
    let headline = t!("list-inbox-zero");
    let start = headline
        .rfind(", ")
        .map(|i| i + 2)
        .or(headline.rfind(' ').map(|i| i + 1))
        .filter(|_| crate::theme::serif_italic())
        .unwrap_or(headline.len());
    let italic = HighlightStyle {
        font_style: Some(FontStyle::Italic),
        ..Default::default()
    };
    let end = headline.len();
    div()
        .font_family(crate::theme::serif())
        .text_size(dp(size))
        .line_height(dp((size * 1.14).round()))
        .text_color(c(0xf5f3ef, 1.))
        .child(StyledText::new(headline.to_string()).with_highlights([(start..end, italic)]))
}

/// For each entry of `range`, whether a striped list shades it: every other message,
/// counted from the top of the list and on past the headings. So a row keeps its stripe as
/// the list scrolls, and the pattern is the same on both sides of a heading.
fn striped_rows(slots: &[Slot], range: std::ops::Range<usize>) -> Vec<bool> {
    let is_row = |slot: &Slot| slot.mail().is_some();
    let mut above = slots[..range.start].iter().filter(|s| is_row(s)).count();
    slots[range]
        .iter()
        .map(|slot| {
            let row = is_row(slot);
            above += usize::from(row);
            row && above.is_multiple_of(2)
        })
        .collect()
}

/// The line beside a heading, from its text to where the rows' content ends: a little
/// thicker than the ones between messages.
pub(super) fn line_beside_heading(t: &Theme) -> Div {
    div()
        .flex_1()
        .min_w(dp(0.))
        .h(dp(1.5))
        .ml(dp(10.))
        .mr(dp(ROW_PAD))
        .bg(t.border_strong)
}

/// The line between two messages, in the middle of the gap at the top of the second one's
/// box: from where their text starts, as the avatars set themselves apart.
pub(super) fn line_between(t: &Theme, text: RowText) -> Div {
    div()
        .absolute()
        .top(dp((SLOT_GAP - 1.) / 2.))
        .left(dp(ROW_PAD + text.avatar + ROW_PAD))
        .right(dp(ROW_PAD))
        .h(dp(1.))
        .bg(t.border)
}

/// At the end of an open group with no connection to look for its older mail with.
fn offline_row(t: &Theme) -> AnyElement {
    let words = t!("app-kept-paused-offline");
    div()
        .id("list-offline")
        .debug_selector(|| "list-offline".into())
        .role(gpui::Role::Status)
        .aria_label(words.clone())
        .aria_live(gpui::Live::Polite)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(dp(OFFLINE_H))
        .child(meta(words, t.text3))
        .into_any_element()
}

/// A placeholder row while the next page loads.
fn waiting_row(t: &Theme, n: usize) -> AnyElement {
    let bar = |w: f32| div().h(dp(9.)).w(dp(w)).rounded_full().bg(t.hover);
    div()
        .id(("list-waiting", n))
        // Said once for a screen reader, on the first: the rest are its look.
        .when(n == 0, |d| {
            d.role(gpui::Role::Status)
                .aria_label(t!("list-loading-more-a11y"))
                .aria_live(gpui::Live::Polite)
        })
        .flex()
        .flex_none()
        .h(dp(WAITING_H))
        .gap(dp(ROW_PAD))
        .px(dp(ROW_PAD))
        .py(dp(14.))
        .child(div().size(dp(28.)).flex_none().rounded_full().bg(t.hover))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .pt(dp(3.))
                .child(bar(if n == 0 { 120. } else { 96. }))
                .child(bar(if n == 0 { 220. } else { 180. })),
        )
        .with_animation(
            ("more-loading", n),
            // A slow wave: 30 frames a second are enough (each draws the whole window).
            Animation::new(Duration::from_millis(1400))
                .repeat()
                .with_max_fps(30.),
            move |row, delta| {
                let wave = (std::f32::consts::TAU * (delta - n as f32 * 0.15)).cos();
                row.opacity(0.55 + 0.35 * wave)
            },
        )
        .into_any_element()
}

/// How far down Inbox Zero's horizon is.
pub(super) const HORIZON: f32 = 0.72;
/// The sun's and the moon's size, in points.
const BODY: f32 = 104.;
/// How far below the middle of the sky the sun or the moon is at its highest: the middle
/// of its place under the date (date, gaps and place centred together).
const BODY_DROP: f32 = 8.;

/// A row's place in the list for a screen reader (1-based, headings not counted), and
/// whether it is the one the keyboard is on.
#[derive(Clone, Copy)]
pub(super) struct RowSpoken {
    pub(super) position: usize,
    pub(super) size: usize,
    pub(super) active: bool,
}

/// What a row shows beside its words, for `row_words`.
struct RowState {
    /// Snoozed: the chip's icon (a bell for a reminder) and when it comes back.
    snoozed: Option<(&'static str, SharedString)>,
    /// A draft scheduled to send, when.
    scheduled_at: Option<i64>,
    /// Its draft being saved.
    saving: bool,
    /// One of its messages was never sent (`holds_draft`).
    draft: bool,
    attached: Attached,
    /// The tint it is drawn in.
    tint: Option<crate::color_rules::Tint>,
}

/// The id of a row button's element (each row's own with its index).
fn row_button_id(button: RowButton) -> &'static str {
    match button {
        RowButton::Done => "quick-done",
        RowButton::Snooze => "quick-snooze",
        RowButton::Remind => "quick-remind",
        RowButton::Read => "quick-read",
        RowButton::Star => "quick-star",
        RowButton::Trash => "quick-trash",
        RowButton::Spam => "quick-spam",
    }
}

/// A row's corners.
pub(super) const ROW_RADIUS: f32 = 12.;
/// How far the row's colour fades in to the left of its quick actions.
const QUICK_FADE: f32 = 24.;

impl Nimbra {
    /// Whether the list has the keyboard for a screen reader: its pane is the one the keys
    /// move in, and nothing over the window (a menu, search, the palette, a sheet) claims
    /// the focus a screen reader announces instead (`panes_claim_a11y_focus`). Its row then
    /// claims it (`aria_active_descendant`): only one may, in a frame.
    pub(super) fn list_has_keys(&self) -> bool {
        self.pane == Pane::List && self.panes_claim_a11y_focus()
    }

    /// Whether row `m` says its conversation has a draft (`tally::drafts_in`), whoever saved
    /// it: here, an assistant or another mail app. Not in Drafts and Scheduled, where each
    /// row is one, nor for a reply on its way or sent, whose draft the server or a row kept
    /// from before still lists.
    pub(super) fn holds_draft(&self, m: &Mail) -> bool {
        !matches!(self.mailbox.base(), View::Drafts | View::Scheduled)
            && (crate::tally::drafts_in(&m.message_labels, m.listed_in)
                > self.drafts_on_their_way(m).max(self.draft_went(m).into())
                || self.local_draft_in(m))
    }

    /// Row `m` in words, as a screen reader says it: how it stands (unread, starred,
    /// snoozed…), who, what, when, how many messages, what is attached, the labels it
    /// `shows`, how it starts, and its tint. Mail content goes in as placeables, never as a key.
    fn row_words(&self, m: &Mail, state: RowState, shows: &[SharedString]) -> SharedString {
        let mut parts: Vec<String> = Vec::new();
        if state.saving {
            parts.push(t!("list-saving-to-drafts").to_string());
        }
        if state.draft {
            parts.push(t!("list-row-draft").to_string());
        }
        // What its struck-through cloud says in its tooltip.
        if self.kept_locally(m) || (state.draft && self.local_draft_in(m)) {
            parts.push(t!("list-saved-locally").to_string());
        }
        if m.unread {
            parts.push(t!("list-row-unread-a11y").to_string());
        }
        if m.starred {
            parts.push(t!("list-row-starred-a11y").to_string());
        }
        if self.marks_later(m) {
            parts.push(t!("reply-later-title").to_string());
        }
        let (sender, more) = self.row_names(m);
        let sender = match more
            .as_deref()
            .and_then(|more| more.trim_start_matches('+').parse::<usize>().ok())
        {
            Some(n) => t!(
                "list-row-more-people-a11y",
                sender = sender.to_string(),
                n = n
            )
            .to_string(),
            None => sender.to_string(),
        };
        parts.push(
            t!(
                "list-row-a11y",
                sender = sender,
                subject = m.shown_subject().to_string(),
                time = m.time.to_string()
            )
            .to_string(),
        );
        if let Some((name, when)) = &state.snoozed {
            let when = when.to_string();
            parts.push(if *name == "bell" {
                t!("list-row-reminder-a11y", when = when).to_string()
            } else {
                t!("list-row-snoozed-a11y", when = when).to_string()
            });
        } else if let Some(at) = state.scheduled_at {
            parts.push(
                t!(
                    "scheduling-sends",
                    when = crate::scheduled_box::when(at).to_string()
                )
                .to_string(),
            );
        }
        if let Some(n) = m
            .thread
            .as_deref()
            .and_then(|n| n.trim().parse::<usize>().ok())
        {
            parts.push(t!("list-row-messages-a11y", n = n).to_string());
        }
        if state.attached.invite {
            parts.push(t!("list-row-invite-a11y").to_string());
        }
        if state.attached.files {
            parts.push(t!("list-row-attachments-a11y").to_string());
        }
        // Its note, shown under it.
        if !self.look.hide_row_notes
            && let Some(note) = self.note_of(m)
        {
            let note = crate::notes::one_line(&note.text);
            parts.push(t!("list-row-note-a11y", note = note).to_string());
        }
        // What the row's "+1" says in its tooltip.
        if state.snoozed.is_none()
            && state.scheduled_at.is_none()
            && let Some(accounts) = self.also_in(m)
        {
            parts.push(t!("list-duplicate-also-in", accounts = accounts).to_string());
        }
        parts.extend(shows.iter().map(|label| label.to_string()));
        let preview = found_preview(m, &[]);
        let preview = preview.trim();
        if !preview.is_empty() {
            parts.push(preview.to_string());
        }
        if let Some(tint) = state.tint {
            let color = super::row_tints::tint_name(tint).to_string();
            parts.push(t!("color-rules-row-a11y", color = color).to_string());
        }
        crate::a11y::spoken_join(&parts).into()
    }

    /// The buttons rows have where they are, of those Settings › Appearance chose. In Drafts
    /// a row is a message being written: it is discarded, and starred if that was chosen.
    /// Done, Snooze, Remind, Read and Spam are for mail received.
    fn row_button_kinds(&self) -> Vec<RowButton> {
        let mut kinds = self.settings.row_buttons.clone();
        if self.in_drafts() && !kinds.is_empty() {
            kinds.retain(|b| *b == RowButton::Star);
            kinds.push(RowButton::Trash);
        }
        kinds
    }

    /// The buttons the row of `mail` (at `i`) shows under the pointer, as Settings ›
    /// Appearance chose them, each with its icon, tooltip and key: only those that apply
    /// to it where it is.
    pub(super) fn row_buttons(
        &self,
        i: usize,
        mail: &Mail,
    ) -> Vec<(RowButton, &'static str, SharedString, SharedString)> {
        // The Screener's rows wait for an answer, and nothing else.
        if self.in_screener() {
            return vec![
                (
                    RowButton::Done,
                    "thumbs-up",
                    t!("screener-yes-tip"),
                    SharedString::default(),
                ),
                (
                    RowButton::Spam,
                    "thumbs-down",
                    t!("screener-no-tip"),
                    SharedString::default(),
                ),
            ];
        }
        let base = self.mailbox.base();
        let key = crate::shortcuts::label;
        self.row_button_kinds()
            .into_iter()
            .filter_map(|button| {
                let (icon, label, key) = match button {
                    RowButton::Done => {
                        if !self.can_mark_done(i) {
                            return None;
                        }
                        let label = match base {
                            View::Spam => t!("reading-not-spam"),
                            View::Trash => t!("reading-restore"),
                            View::Done | View::Snoozed | View::Reminders => {
                                t!("list-move-to-inbox")
                            }
                            _ => t!("list-mark-done"),
                        };
                        // As the reading toolbar's Done shows it (`done_instead`).
                        let icon = self.done_instead(&[i]).map_or("done", |(icon, _)| icon);
                        (icon, label, key("mark-done"))
                    }
                    RowButton::Snooze => ("clock", t!("list-snooze"), key("snooze")),
                    RowButton::Remind => (
                        "bell",
                        t!("list-remind-if-no-reply"),
                        SharedString::default(),
                    ),
                    RowButton::Read if mail.unread => (
                        "mail-open",
                        t!("actions-menu-mark-read"),
                        key("mark-unread"),
                    ),
                    RowButton::Read => (
                        "mail-dot",
                        t!("actions-menu-mark-unread"),
                        key("mark-unread"),
                    ),
                    RowButton::Star if mail.starred => (
                        crate::flags::icon("star-minus"),
                        t!("actions-menu-unstar"),
                        key("toggle-star"),
                    ),
                    RowButton::Star => (
                        crate::flags::icon("star"),
                        t!("actions-menu-star"),
                        key("toggle-star"),
                    ),
                    RowButton::Trash if base == View::Trash => {
                        ("trash", t!("actions-menu-delete-forever"), key("trash"))
                    }
                    RowButton::Trash if self.in_drafts() => {
                        ("trash", t!("reading-discard-draft"), key("trash"))
                    }
                    RowButton::Trash => ("trash", t!("actions-menu-move-to-trash"), key("trash")),
                    RowButton::Spam => {
                        if self.is_demo() || matches!(base, View::Spam | View::Trash) {
                            return None;
                        }
                        ("ban", t!("actions-menu-report-spam"), key("report-spam"))
                    }
                };
                Some((button, icon, label, key))
            })
            .collect()
    }

    /// A row button pressed: acts on that row alone, as its right-click menu does, without
    /// opening it. Snooze opens it, for its menu to say when.
    fn press_row_button(
        &mut self,
        i: usize,
        button: RowButton,
        at: Option<gpui::Point<gpui::Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.in_screener() {
            self.answer_sender(i, button == RowButton::Done, cx);
            return;
        }
        let Some(mail) = self.mails.get(i) else {
            return;
        };
        let (unread, starred) = (mail.unread, mail.starred);
        let action = match button {
            RowButton::Done => RowAction::Done,
            RowButton::Read if unread => RowAction::MarkRead,
            RowButton::Read => RowAction::MarkUnread,
            RowButton::Star if starred => RowAction::Unstar,
            RowButton::Star => RowAction::Star,
            RowButton::Trash if self.mailbox.base() == View::Trash => RowAction::DeleteForever,
            RowButton::Trash if self.mailbox.base() == View::Drafts => RowAction::DiscardDraft,
            RowButton::Trash => RowAction::Trash,
            RowButton::Spam => RowAction::ReportSpam,
            RowButton::Snooze => {
                self.group_cursor = None;
                self.selected = i;
                self.picked.clear();
                self.open_selected(cx);
                self.open_snooze(at, window, cx);
                return;
            }
            RowButton::Remind => {
                self.group_cursor = None;
                self.selected = i;
                self.picked.clear();
                if let Some(choice) = Self::snooze_choices().into_iter().find(|c| c.no_reply) {
                    self.snooze(choice, cx);
                }
                return;
            }
        };
        self.row_action(i, action, cx);
    }
}

/// The keyboard's cursor in the sidebar, laid over what it is on (with `relative`): two
/// points of the focus colour on its own shape (`ui::focus_edge`), `radius` round. Its rows
/// (`Nimbra::cursor_on`) and the Space switcher's items wear the same.
pub(super) fn cursor_ring(t: &Theme, radius: f32) -> Div {
    crate::ui::focus_edge(t, radius).debug_selector(|| "sidebar-cursor".into())
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_narrow_window_drops_the_sidebar_then_the_split() {
        use super::Narrow;
        let all = Narrow::default();
        // As small as macOS and Windows let the window be: every pane stays.
        assert_eq!(Narrow::at(crate::ui::MIN_WINDOW.0, 0.), all);
        assert_eq!(Narrow::at(1480., 0.), all);
        let no_sidebar = Narrow {
            no_sidebar: true,
            no_split: false,
        };
        assert_eq!(Narrow::at(crate::ui::MIN_WINDOW.0 - 1., 0.), no_sidebar);
        // Just room for the list and a readable email.
        assert_eq!(
            Narrow::at(super::LIST_MIN + super::READER_MIN, 0.),
            no_sidebar
        );
        let neither = Narrow {
            no_sidebar: true,
            no_split: true,
        };
        assert_eq!(
            Narrow::at(super::LIST_MIN + super::READER_MIN - 1., 0.),
            neither
        );
        // The window in the report: a tile 560 points wide.
        assert_eq!(Narrow::at(560., 0.), neither);
    }

    #[test]
    fn a_sidebar_docked_in_a_narrow_window_takes_the_reading_panes_room() {
        use super::Narrow;
        // The window in the report: 766 points, the sidebar brought in with ←. The email
        // was left 230 points, a word to a line.
        let docked = Narrow::at(766., 240.);
        assert!(docked.no_sidebar && docked.no_split);
        // It goes again: the list and the email side by side.
        assert!(!Narrow::at(766., 0.).no_split);
        // At the smallest window macOS and Windows allow, the panes stay as they were.
        assert!(!Narrow::at(crate::ui::MIN_WINDOW.0, 240.).no_split);
    }

    #[test]
    fn the_paperclip_fits_the_narrowest_list_and_gives_way_below_it() {
        use crate::settings::TextSize::{Default, ExtraLarge, Large, Small};
        let of = |invite, files| Attached { invite, files };
        let (none, files, invite, both) = (
            of(false, false),
            of(false, true),
            of(true, false),
            of(true, true),
        );
        for size in [Small, Default, Large, ExtraLarge] {
            let char_w = super::RowText::of(size).char_w();
            // As `row` counts the line at the list's narrowest width.
            let line = ((super::LIST_MIN - 120.) / char_w).max(8.) as usize;
            let chars = super::files_beside_subject(both, line, char_w).unwrap_or_else(|| {
                panic!("the calendar and paperclip at {size:?} on the narrowest list")
            });
            assert!(line - chars >= super::MIN_SUBJECT);
        }
        // Nothing attached, or not known: nothing.
        assert_eq!(super::files_beside_subject(none, 40, 7.4), None);
        // Too little line for the subject beside it: the pill goes.
        assert_eq!(super::files_beside_subject(files, 12, 7.4), None);
        assert!(super::files_beside_subject(files, 16, 7.4).is_some());
        // Both take more of the line than one, and the calendar alone as much as the clip.
        let chars = |a| super::pill_chars(a, 7.4);
        assert!(chars(both) > chars(files));
        assert_eq!(chars(invite), chars(files));
    }

    #[test]
    fn a_search_result_says_which_mailbox_it_is_in() {
        let of_filed = |labels: &[&str], filed| {
            mailbox_of(
                &labels.iter().map(|l| l.to_string()).collect::<Vec<_>>(),
                filed,
                MailboxNames::Nimbra,
            )
            .map(|(_, name)| name.to_string())
        };
        let of = |labels: &[&str]| of_filed(labels, false);
        assert_eq!(
            of(&["INBOX", "SENT", "CATEGORY_PERSONAL"]).as_deref(),
            Some("Inbox")
        );
        assert_eq!(of(&["SENT"]).as_deref(), Some("Sent"));
        assert_eq!(of(&["DRAFT"]).as_deref(), Some("Drafts"));
        assert_eq!(of(&["TRASH", "INBOX"]).as_deref(), Some("Trash"));
        assert_eq!(of(&["SPAM"]).as_deref(), Some("Spam"));
        // Waiting in this app to be sent (the quick search finds those too).
        assert_eq!(of(&[SCHEDULED_LABEL]).as_deref(), Some("Scheduled"));
        // Archived: none of the mailboxes, only a label or a category.
        assert_eq!(
            of(&["Label_7", "CATEGORY_UPDATES"]).as_deref(),
            Some("Done")
        );
        assert_eq!(of(&[]).as_deref(), None);
        // Filed under a label or folder: that says where, not Done. Inbox still shows.
        assert_eq!(of_filed(&["Label_7"], true), None);
        assert_eq!(
            of_filed(&["INBOX", "Label_7"], true).as_deref(),
            Some("Inbox")
        );
    }
    use super::*;
    use chrono::{FixedOffset, TimeZone, Utc};

    fn sample() -> Vec<Slot> {
        // Rows 0..3 today, 3..50 last week, more to come.
        slots(
            (0..50).map(|i| (i, if i < 3 { Age::Today } else { Age::LastWeek })),
            true,
        )
    }

    #[test]
    fn stripes_alternate_past_headings_wherever_the_list_is_scrolled() {
        let s = sample();
        let all = striped_rows(&s, 0..s.len());
        // Today's heading and its three rows, then last week's carry on from them.
        assert_eq!(all[..7], [false, false, true, false, false, true, false]);
        // The placeholders are no messages.
        assert_eq!(all[s.len() - 2..], [false, false]);
        for start in 0..s.len() {
            assert_eq!(striped_rows(&s, start..s.len()), all[start..]);
        }
        assert!(striped_rows(&[], 0..0).is_empty());
    }

    #[test]
    fn slots_put_each_group_newest_first_under_its_heading_and_placeholders_last() {
        let s = sample();
        assert_eq!(s[0], Slot::Header(Age::Today));
        assert_eq!(s[1..4], [Slot::Row(0), Slot::Row(1), Slot::Row(2)]);
        assert_eq!(s[4], Slot::Header(Age::LastWeek));
        assert_eq!(s[s.len() - 2..], [Slot::Waiting(0), Slot::Waiting(1)]);
        // Only groups with rows get a heading, in order whatever order the rows came in.
        let ages = [Age::Year(2025), Age::Month(10), Age::Year(2025), Age::Today];
        assert_eq!(
            slots(ages.into_iter().enumerate(), false),
            [
                Slot::Header(Age::Today),
                Slot::Row(3),
                Slot::Header(Age::Month(10)),
                Slot::Row(1),
                Slot::Header(Age::Year(2025)),
                Slot::Row(0),
                Slot::Row(2),
            ]
        );
        assert!(slots(std::iter::empty(), false).is_empty());
    }

    #[test]
    fn the_group_scrolled_past_is_pinned_until_the_next_heading_pushes_it_up() {
        let s = sample();
        let step = |slot: Slot| slot.height(ROW_H) + SLOT_GAP;
        // At the top, the first heading is in its own place.
        assert_eq!(pinned_header(&s, 0., ROW_H), None);
        assert_eq!(pinned_header(&s, 10., ROW_H), Some((Age::Today, 0., 10.)));
        // The next heading comes up under it and pushes it out.
        let next = slot_top(&s, 4, ROW_H);
        assert_eq!(
            pinned_header(&s, next - HEADER_H / 2., ROW_H),
            Some((Age::Today, -HEADER_H / 2., next - HEADER_H / 2.))
        );
        assert_eq!(pinned_header(&s, next, ROW_H), None);
        assert_eq!(
            pinned_header(&s, next + step(s[4]), ROW_H),
            Some((Age::LastWeek, 0., step(s[4])))
        );
    }

    #[test]
    fn starred_first_puts_the_starred_above_the_rest_and_folds_either_away() {
        let rows = [
            (0, Section::Rest, Age::Today),
            (1, Section::Starred, Age::Today),
            (2, Section::Rest, Age::LastWeek),
            (3, Section::Starred, Age::Year(2025)),
        ];
        // Starred rows without groups, newest first; the rest in theirs, then what is coming.
        assert_eq!(
            sectioned(rows.into_iter(), None, true, |_| false, &[], true),
            vec![
                Slot::Section(Section::Starred),
                Slot::Row(1),
                Slot::Row(3),
                Slot::Section(Section::Rest),
                Slot::Header(Age::Today),
                Slot::Row(0),
                Slot::Header(Age::LastWeek),
                Slot::Row(2),
                Slot::Waiting(0),
                Slot::Waiting(1),
            ]
        );
        // Folded, a section keeps its heading only.
        assert_eq!(
            sectioned(
                rows.into_iter(),
                None,
                true,
                |s| s == Section::Rest,
                &[],
                true
            ),
            vec![
                Slot::Section(Section::Starred),
                Slot::Row(1),
                Slot::Row(3),
                Slot::Section(Section::Rest),
            ]
        );
        assert_eq!(
            sectioned(
                rows.into_iter(),
                None,
                true,
                |s| s == Section::Starred,
                &[],
                false
            )[..2],
            [
                Slot::Section(Section::Starred),
                Slot::Section(Section::Rest)
            ]
        );
    }

    #[test]
    fn new_senders_are_a_section_of_their_own_on_one_ground() {
        let rows = [
            (0, Section::Rest, Age::Today),
            (1, Section::Starred, Age::Today),
        ];
        let open = sectioned(rows.into_iter(), Some(52.), true, |_| false, &[], false);
        assert_eq!(
            open[..4],
            [
                Slot::Section(Section::Senders),
                Slot::Senders(52.),
                Slot::Section(Section::Starred),
                Slot::Row(1),
            ]
        );
        let grounds: Vec<_> = (0..3).map(|k| senders_ground(&open, k)).collect();
        assert_eq!(grounds, [Some((true, false)), Some((false, true)), None]);
        // Without Starred first, and folded: its heading, on no ground, then the rest.
        let folded = sectioned(
            rows[..1].iter().copied(),
            Some(52.),
            false,
            |s| s == Section::Senders,
            &[],
            false,
        );
        assert_eq!(
            folded[..2],
            [
                Slot::Section(Section::Senders),
                Slot::Section(Section::Rest)
            ]
        );
        assert_eq!(senders_ground(&folded, 0), None);
    }

    #[test]
    fn a_sections_heading_pushes_the_pinned_group_up_and_none_is_pinned_over_starred() {
        let s = sectioned(
            (0..20).map(|i| {
                let section = if i < 10 {
                    Section::Starred
                } else {
                    Section::Rest
                };
                (i, section, if i < 15 { Age::Today } else { Age::LastWeek })
            }),
            None,
            true,
            |_| false,
            &[],
            false,
        );
        let step = |slot: Slot| slot.height(ROW_H) + SLOT_GAP;
        // Over the starred rows nothing is pinned.
        assert_eq!(pinned_header(&s, 5. * ROW_H, ROW_H), None);
        // Past Everything else's first group heading, it is pinned.
        let today = slot_top(&s, 12, ROW_H);
        let past = today + step(s[12]) + 10.;
        assert_eq!(
            pinned_header(&s, past, ROW_H).map(|(age, top, _)| (age, top)),
            Some((Age::Today, 0.))
        );
    }

    #[test]
    fn the_anchor_is_the_open_thread_in_view_or_else_the_first_thread_in_view() {
        let s = sample();
        let view = 3. * ROW_H;
        // Scrolled a little: Today's heading, then rows 0, 1, 2 in view.
        assert_eq!(anchor_slot(&s, 1, 2., view, ROW_H), Some(2));
        // The open thread scrolled out of view: the first thread in view.
        let below = slot_top(&s, 10, ROW_H) + 1.;
        assert_eq!(anchor_slot(&s, 1, below, view, ROW_H), Some(10));
        // Half a row of the first in view still counts as in view.
        assert_eq!(
            anchor_slot(&s, 0, slot_top(&s, 1, ROW_H) + ROW_H / 2., view, ROW_H),
            Some(1)
        );
        assert_eq!(anchor_slot(&[], 0, 0., view, ROW_H), None);
    }

    #[test]
    fn at_the_top_nothing_is_held_so_rows_that_come_in_above_show_there() {
        let s = sample();
        let view = 3. * ROW_H;
        for top in [0., 0.4, -20.] {
            assert!(!scrolled_down(top));
            assert_eq!(anchor_slot(&s, 1, top, view, ROW_H), None);
        }
        assert!(scrolled_down(1.));
        assert_eq!(anchor_slot(&s, 1, 1., view, ROW_H), Some(2));
    }

    #[test]
    fn holding_the_anchor_keeps_it_where_it_was_on_screen_when_rows_come_in_above() {
        // Rows 0..5, all earlier; row 3 is open and in view.
        let before = slots((0..5).map(|i| (i, Age::LastWeek)), false);
        let at = before.iter().position(|s| *s == Slot::Row(3)).unwrap();
        let scroll = slot_top(&before, at, ROW_H) - 50.;
        let k = anchor_slot(&before, 3, scroll, 400., ROW_H).unwrap();
        assert_eq!(before[k], Slot::Row(3));
        // Two late rows come in above it, one today: it is row 5 now, under a new heading.
        let after = slots(
            (0..7).map(|i| (i, if i == 0 { Age::Today } else { Age::LastWeek })),
            false,
        );
        let now = after.iter().position(|s| *s == Slot::Row(5)).unwrap();
        let held = scroll + slot_top(&after, now, ROW_H) - slot_top(&before, k, ROW_H);
        assert!((slot_top(&after, now, ROW_H) - held - 50.).abs() < 0.01);
    }

    #[test]
    fn the_window_and_its_spacers_add_up_to_the_whole_list_wherever_it_is_scrolled() {
        let s = sample();
        let total = slot_top(&s, s.len(), ROW_H) - SLOT_GAP;
        for from in [-500., 0., 33., 700., 2000., total - 100., total + 300.] {
            let to = from + 900.;
            let (range, above, below) = window_of(&s, from, to, ROW_H);
            let drawn: f32 = s[range.clone()]
                .iter()
                .map(|x| x.height(ROW_H))
                .sum::<f32>()
                + SLOT_GAP * range.len().saturating_sub(1) as f32
                + if range.start > 0 && !range.is_empty() {
                    SLOT_GAP
                } else {
                    0.
                };
            assert!(
                (above + drawn + below - total).abs() < 0.01,
                "{from}: {range:?}"
            );
            // Every entry that reaches into the band is drawn.
            for k in 0..s.len() {
                let top = slot_top(&s, k, ROW_H);
                let bottom = top + s[k].height(ROW_H);
                if bottom > from && top < to {
                    assert!(range.contains(&k), "{from}: {k} missing from {range:?}");
                }
            }
        }
    }

    #[test]
    fn rows_grow_with_the_mail_text_size_and_default_is_row_h() {
        use crate::settings::TextSize;
        assert_eq!(RowText::of(TextSize::Default).height(), ROW_H);
        // The subject and the start of the email on lines of their own: one line more.
        let own = RowText::of(TextSize::Default).with_own_lines(true);
        assert_eq!(own.height(), ROW_H + LINE_GAP + own.second);
        assert!(!own.two_line_preview);
        // The start of the email on two lines under the subject (Settings › Appearance): as
        // tall as with one, so as many rows fit.
        for size in [TextSize::Small, TextSize::Default, TextSize::Large] {
            let one = RowText::of(size).with_own_lines(true);
            let two = one.with_two_line_preview(true);
            assert!(two.two_line_preview && two.pad >= TIGHT_PAD);
            assert_eq!(two.height(), one.height());
            assert_eq!(one.with_two_line_preview(false), one);
        }
        // Beside the subject there is no line of its own to take two.
        let beside = RowText::of(TextSize::Default);
        assert_eq!(beside.with_two_line_preview(true), beside);
        let sizes = [
            TextSize::Small,
            TextSize::Default,
            TextSize::Large,
            TextSize::ExtraLarge,
        ]
        .map(RowText::of);
        for pair in sizes.windows(2) {
            assert!(pair[0].height() < pair[1].height());
            assert!(pair[0].char_w() < pair[1].char_w());
            // Each line is tall enough for its text.
            assert!(pair[1].first >= pair[1].line && pair[1].second >= pair[1].line);
        }
    }

    #[test]
    fn rows_stay_stacked_beside_the_reading_pane_and_take_one_line_across_the_window() {
        let text = RowText::of(crate::settings::TextSize::Default).with_own_lines(true);
        for density in [Density::Comfortable, Density::Compact] {
            let beside = text.with_density(density, false);
            assert!(!beside.one_line && beside.own_lines);
            // Closer together, the start of the email keeps to one line.
            let two = text
                .with_two_line_preview(true)
                .with_density(density, false);
            assert!(!two.two_line_preview);
            assert!(beside.height() < text.height());
            let wide = text.with_density(density, true);
            assert!(wide.one_line && !wide.own_lines);
            assert!(wide.height() < beside.height());
        }
        assert_eq!(text.with_density(Density::Default, true), text);
    }

    #[test]
    fn the_window_holds_with_taller_rows() {
        let s = sample();
        let row_h = RowText::of(crate::settings::TextSize::ExtraLarge).height();
        let total = slot_top(&s, s.len(), row_h) - SLOT_GAP;
        let (range, above, below) = window_of(&s, 500., 1400., row_h);
        let drawn: f32 = s[range.clone()]
            .iter()
            .map(|x| x.height(row_h))
            .sum::<f32>()
            + SLOT_GAP * range.len().saturating_sub(1) as f32
            + if range.start > 0 { SLOT_GAP } else { 0. };
        assert!((above + drawn + below - total).abs() < 0.01);
    }

    #[test]
    fn revealing_moves_only_what_is_out_of_view() {
        use Landing::{Bottom, Middle, Top};
        for landing in Landing::ALL {
            let to = |top, scroll| reveal_scroll(top, top + 67., scroll, 800., 10., landing);
            assert_eq!(to(100., 0.), None);
            // Up, the least move, and never above the top.
            assert_eq!(to(50., 400.), Some(40.));
            assert_eq!(to(4., 100.), Some(0.));
        }
        // Cut by the bottom, or past it.
        let down = |top, landing| reveal_scroll(top, top + 67., 0., 800., 10., landing);
        assert_eq!(down(760., Bottom), Some(37.));
        assert_eq!(down(760., Middle), Some(393.5));
        assert_eq!(down(760., Top), Some(750.));
        assert_eq!(down(900., Bottom), Some(177.));
        // In a view hardly taller than the row, the middle keeps its top in view.
        let short = reveal_scroll(900., 967., 0., 70., 10., Middle);
        assert_eq!(short, Some(890.));
    }

    #[test]
    fn a_revealed_row_sits_where_the_first_row_does() {
        let row_h = 67.;
        let slots = [
            Slot::Header(Age::Today),
            Slot::Row(0),
            Slot::Row(1),
            Slot::Header(Age::Yesterday),
            Slot::Row(2),
        ];
        // The first row under a heading brings the heading into view with it.
        assert_eq!(reveal_clear(&slots, 1), HEADER_H + SLOT_GAP);
        assert_eq!(reveal_clear(&slots, 4), HEADER_H + SLOT_GAP);
        // A later one sits under the pinned heading as the first sits under its own.
        assert_eq!(reveal_clear(&slots, 2), HEADER_H + SLOT_GAP);
        // Without headings, flush, as the first row starts.
        assert_eq!(reveal_clear(&[Slot::Row(0), Slot::Row(1)], 1), 0.);
        // Going up to row 1 from below: it ends under the pinned Today, not behind it, and
        // the heading cuts nothing there, so nothing fades over it.
        let top = slot_top(&slots, 2, row_h);
        let to = reveal_scroll(
            top,
            top + row_h,
            top + 5.,
            800.,
            reveal_clear(&slots, 2),
            Landing::Bottom,
        );
        assert_eq!(to, Some(top - HEADER_H - SLOT_GAP));
        assert_eq!(cut_under(&slots, to.unwrap() + HEADER_H, row_h), 0.);
    }

    #[test]
    fn the_pinned_heading_fades_only_a_row_it_cuts() {
        let row_h = 67.;
        let slots = [Slot::Header(Age::Today), Slot::Row(0), Slot::Row(1)];
        let first = slot_top(&slots, 1, row_h);
        // On the line between two entries: nothing cut.
        assert_eq!(cut_under(&slots, first - SLOT_GAP, row_h), 0.);
        // Into the row, then out of it towards its end.
        assert_eq!(cut_under(&slots, first + 10., row_h), 10. + SLOT_GAP);
        assert_eq!(cut_under(&slots, first + row_h - 3., row_h), 3.);
    }

    #[test]
    fn the_day_ends_at_the_next_midnight_in_its_own_zone() {
        let late = Utc.with_ymd_and_hms(2026, 11, 26, 23, 59, 30).unwrap();
        assert_eq!((next_day_start(&late) - late).num_seconds(), 30);
        let midnight = Utc.with_ymd_and_hms(2026, 11, 27, 0, 0, 0).unwrap();
        assert_eq!((next_day_start(&midnight) - midnight).num_hours(), 24);
        let zone = FixedOffset::east_opt(9 * 3600).unwrap();
        let tokyo = zone.with_ymd_and_hms(2026, 12, 31, 18, 0, 0).unwrap();
        assert_eq!(
            next_day_start(&tokyo),
            zone.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap()
        );
    }

    #[test]
    fn inbox_and_split_tabs_empty_to_inbox_zero() {
        let tabs = [
            View::Inbox,
            View::Primary,
            View::Updates,
            View::Promotions,
            View::Social,
        ];
        for view in tabs {
            assert!(shows_zero(view, false, true, false, false), "{view:?}");
            // Read mail filtered away by Unread is still there.
            assert!(!shows_zero(view, false, false, false, false), "{view:?}");
            // A page of it not checked yet.
            assert!(!shows_zero(view, false, true, true, false), "{view:?}");
        }
    }

    #[test]
    fn other_mailboxes_say_nothing_in() {
        let others = [
            View::Drafts,
            View::Sent,
            View::Snoozed,
            View::Reminders,
            View::Starred,
            View::Done,
            View::Label(0),
            View::Search,
            View::Trash,
            View::every(View::Drafts),
            View::every(View::Primary),
        ];
        for view in others {
            assert!(!shows_zero(view, false, true, false, true), "{view:?}");
            assert!(!shows_zero(view, true, true, false, true), "{view:?}");
        }
    }

    #[test]
    fn all_inboxes_is_zero_only_when_listed_whole() {
        assert!(shows_zero(View::ALL_INBOXES, false, true, false, true));
        assert!(!shows_zero(View::ALL_INBOXES, false, true, false, false));
        assert!(!shows_zero(View::ALL_INBOXES, false, false, false, true));
        // The sample's rows are all of it: zero, never "Not all here yet", as its Inbox.
        assert!(shows_zero(View::ALL_INBOXES, true, false, false, false));
        assert!(!shows_zero(
            View::every(View::Sent),
            true,
            true,
            false,
            true
        ));
    }

    #[test]
    fn account_bars_use_the_chosen_colour_else_a_free_one() {
        let palette = ["#aa0000", "#00aa00", "#0000aa"];
        // Its own colour first.
        assert_eq!(
            stripe_hex(&[Some("#123456"), None], 0, &palette),
            Some("#123456")
        );
        // Accounts without one take the palette's in turn, skipping colours others chose.
        let chosen = [None, Some("#AA0000"), None];
        assert_eq!(stripe_hex(&chosen, 0, &palette), Some("#00aa00"));
        assert_eq!(stripe_hex(&chosen, 2, &palette), Some("#0000aa"));
        // A colour that can't be read counts as none.
        assert_eq!(
            stripe_hex(&[Some("pink"), None], 0, &palette),
            Some("#aa0000")
        );
        assert_eq!(
            stripe_hex(&[Some("pink"), None], 1, &palette),
            Some("#00aa00")
        );
        // Every palette colour taken: they repeat rather than leave a row bare.
        let all = [Some("#aa0000"), Some("#00aa00"), Some("#0000aa"), None];
        assert_eq!(stripe_hex(&all, 3, &palette), Some("#aa0000"));
        // No such account: no bar.
        assert_eq!(stripe_hex(&[None], 4, &palette), None);
    }

    #[test]
    fn automatic_account_colours_are_the_palettes_each_once() {
        let sorted = |mut hexes: Vec<&'static str>| {
            hexes.sort_unstable();
            hexes
        };
        let palette = nimbra_core::label_colors::PALETTE.iter();
        assert_eq!(
            sorted(AUTOMATIC.to_vec()),
            sorted(palette.map(|(_, hex)| *hex).collect())
        );
    }

    #[test]
    fn the_waiting_reader_says_what_fits_the_mailbox() {
        use super::{View, idle_line};
        let never = || -> usize { panic!("Scheduled and Drafts never count unread") };
        // Scheduled and Drafts hold your own mail: what waits there, never "Nothing unread."
        for view in [View::Scheduled, View::every(View::Scheduled)] {
            assert_eq!(idle_line(view, never), t!("list-empty-scheduled-line"));
        }
        for view in [View::Drafts, View::every(View::Drafts)] {
            assert_eq!(idle_line(view, never), t!("list-idle-drafts-line"));
        }
        // Elsewhere: how many are unread.
        for view in [
            View::Inbox,
            View::Sent,
            View::Snoozed,
            View::every(View::Inbox),
        ] {
            let line = |n: usize| idle_line(view, move || n);
            assert_eq!(
                line(0),
                t!("list-idle-unread", n = 0, count = crate::i18n::number(0))
            );
            assert_eq!(
                line(3),
                t!("list-idle-unread", n = 3, count = crate::i18n::number(3))
            );
        }
    }

    #[test]
    fn as_many_labels_as_fit_are_shown_with_room_for_the_count() {
        // All fit: no count needed.
        assert_eq!(chips_that_fit(&[10, 10, 10], 30), 3);
        // The third does not fit: two, and "+1" beside them.
        assert_eq!(chips_that_fit(&[10, 10, 10], 29), 2);
        // The second would fit, but not with the "+1" pill after it.
        assert_eq!(chips_that_fit(&[10, 10, 10], 25), 1);
        // No room: none whole (the first is then cut short, `squeezed_chip`).
        assert_eq!(chips_that_fit(&[10, 10], 5), 0);
        assert_eq!(chips_that_fit(&[], 0), 0);
    }

    #[test]
    fn the_next_label_is_cut_short_into_the_room_left_before_the_count() {
        // A 24-character pill in 14: 7 letters and "…", then "+4".
        assert_eq!(squeezed_chip(&[24, 10, 10, 10, 10], 0, 21), Some(8));
        // The first is always shown, whatever the room; a later one is not.
        assert_eq!(squeezed_chip(&[24, 10, 10, 10, 10], 0, 14), Some(8));
        assert_eq!(squeezed_chip(&[24], 0, 0), Some(8));
        assert_eq!(squeezed_chip(&[10, 24, 10], 1, 20), None);
        assert_eq!(squeezed_chip(&[], 0, 25), None);
        // The last one needs no count after it.
        assert_eq!(squeezed_chip(&[10, 24], 1, 25), Some(8));
        // All fit whole: nothing to cut.
        assert_eq!(squeezed_chip(&[10], 1, 25), None);
    }
}

#[cfg(test)]
#[path = "list_a11y_tests.rs"]
mod list_a11y_tests;

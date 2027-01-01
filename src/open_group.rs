//! A grouped sender's conversations as a list of their own, in the inbox's place: opened
//! from their row (`group_row.rs`), with the way back above them. The mailbox stays the one
//! open: only what its list shows changes (`shown_rows`).

use super::list::{LIST_LEFT, LIST_RIGHT};
use super::*;

pub(super) struct OpenGroup {
    /// The address its conversations are with (`SenderGroup::entry`).
    pub(super) entry: String,
    /// Its mail further down than the mailbox is loaded.
    pub(super) older: super::group_older::Older,
    /// Opened with the keys: they go back to its row.
    by_keys: bool,
    /// Where the inbox was: how far it was scrolled, and the row that held it there.
    scroll: gpui::Point<gpui::Pixels>,
    anchor: Option<(ThreadKey, f32)>,
}

impl Nimbra {
    /// The entry of the group open, if one is.
    pub(super) fn open_entry(&self) -> Option<&str> {
        self.open_group.as_ref().map(|open| open.entry.as_str())
    }

    /// The conversations the list shows: `visible`, or with a group open only its own.
    pub(super) fn shown_rows(&self) -> Vec<usize> {
        let mut rows = self.visible();
        match self.open_entry() {
            Some(entry) => self.rows_of(entry, &rows),
            None => {
                // The open one may be there for the reader alone.
                if self.mails.get(self.selected).is_some_and(|m| m.beyond) {
                    self.drop_unshown_beyond(&mut rows, false);
                }
                rows
            }
        }
    }

    /// Every conversation left in the open group, read ones too under Unread.
    fn left_in_group(&self) -> Vec<usize> {
        let left: Vec<usize> = (0..self.mails.len()).filter(|&i| !self.done[i]).collect();
        self.open_entry()
            .map(|entry| self.rows_of(entry, &left))
            .unwrap_or_default()
    }

    /// The number by the list's Unread: the open group's own, else the mailbox's.
    pub(super) fn unread_here(&self) -> usize {
        if self.open_group.is_none() {
            return self.unread_shown();
        }
        let left = self.left_in_group().into_iter();
        left.filter(|&i| self.mails[i].unread).count()
    }

    /// More of what is listed is still to load.
    pub(super) fn more_to_list(&self) -> bool {
        match self.open_group {
            Some(_) => self.more_older(),
            None => self.more().is_some(),
        }
    }

    /// Opens a group's conversations as the list. None is opened or read: the reader keeps
    /// what it shows.
    pub(super) fn open_group(&mut self, entry: &str, by_keys: bool, cx: &mut Context<Self>) {
        self.close_swipe(cx);
        let open = OpenGroup {
            entry: entry.to_string(),
            older: self.older_of(entry),
            by_keys,
            scroll: self.list_scroll.offset(),
            anchor: self.list_anchor(),
        };
        self.clear_list_marks();
        self.open_when_listed = None;
        self.open_group = Some(open);
        self.list_swapped = !by_keys;
        self.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
        // Under the keys, or for the first key, its first.
        if (self.list_fills() || self.reader_idle)
            && let Some(&first) = self.shown_rows().first()
        {
            self.selected = first;
            self.load_selected(cx);
        }
        if self.list_fills() {
            self.list_cursor = by_keys;
        }
        cx.notify();
    }

    /// Back to the inbox, where it was, with the keys on the group's row if they opened it.
    pub(super) fn close_group(&mut self, cx: &mut Context<Self>) {
        self.group_cursor = self.leave_group();
        cx.notify();
    }

    /// The list is the mailbox's again. The entry of the group left, if the keys opened it.
    pub(super) fn leave_group(&mut self) -> Option<String> {
        let open = self.open_group.take()?;
        self.clear_list_marks();
        self.list_scroll.set_offset(open.scroll);
        if let Some(anchor) = open.anchor {
            self.hold_anchor(anchor);
        }
        open.by_keys.then_some(open.entry)
    }

    /// Leaves the open group once mail is no longer grouped, or nothing is left in it and
    /// none of its older mail is on the way. With one conversation left it stays.
    pub(super) fn leave_gone_group(&mut self) {
        if self.open_group.is_none() {
            return;
        }
        if self.status == Status::Ready
            && (!self.look.group_by_sender
                || (!self.more_older() && self.left_in_group().is_empty()))
        {
            self.group_cursor = self.leave_group();
        }
    }

    fn clear_list_marks(&mut self) {
        self.picked.clear();
        self.pick_end = None;
        self.selecting_all = None;
        self.group_cursor = None;
    }

    /// What the open group is called, as its row in the inbox is.
    pub(super) fn open_group_name(&self) -> Option<SharedString> {
        let entry = self.open_entry()?;
        let newest = entry
            .contains('@')
            .then(|| self.left_in_group().first().copied())
            .flatten();
        Some(newest.map_or_else(
            || entry.to_string().into(),
            |i| self.row_person(&self.mails[i]).label().to_string().into(),
        ))
    }

    /// How many conversations the open group has, `shown` of them listed.
    pub(super) fn open_group_count(&self, shown: usize) -> SharedString {
        if self.open_group_grows() {
            t!("list-group-count-more-a11y", n = shown)
        } else {
            t!("count-conversations", n = shown)
        }
    }

    /// The open group's own line above its conversations: the way back, whose they are, and
    /// how many.
    pub(super) fn group_heading(
        &self,
        t: &Theme,
        shown: usize,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let name = self.open_group_name()?;
        let count = self.open_group_count(shown);
        let hover = t.hover;
        Some(
            div()
                .debug_selector(|| "group-heading".into())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(6.))
                .h(dp(34.))
                .pl(dp(LIST_LEFT))
                .pr(dp(LIST_RIGHT))
                .child(
                    div()
                        .id("group-back")
                        .debug_selector(|| "group-back".into())
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(dp(26.))
                        .rounded(dp(8.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .press(t)
                        .role(gpui::Role::Button)
                        .labelled_tip(t.dark, t!("list-group-back"), "Esc")
                        .child(icon("back", 16., t.text2))
                        .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                            // Not the second click of the two that opened the group.
                            if event.click_count() < 2 || !this.list_swapped {
                                this.close_group(cx);
                                this.list_swapped = true;
                            }
                        })),
                )
                .child(
                    div()
                        .id("group-title")
                        .role(gpui::Role::Heading)
                        .aria_label(name.clone())
                        .aria_description(count.clone())
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .text_size(dp(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(name),
                )
                .child(meta(count, t.text3).flex_none().whitespace_nowrap()),
        )
    }
}

/// What the screenshot states open beside the grouped list (`NIMBRA_SCREEN`).
#[derive(Clone, Copy)]
pub(super) enum OnStart {
    /// The first group, as its own list.
    Group,
}

impl OnStart {
    pub(super) fn of(screen: &str) -> Option<Self> {
        Some(match screen {
            "grouped-open" => Self::Group,
            _ => return None,
        })
    }
}

impl Nimbra {
    pub(super) fn open_on_start(&mut self, opens: OnStart, cx: &mut Context<Self>) {
        let groups = self.sender_groups_in(&self.shown_rows());
        let Some(first) = groups.first() else {
            return;
        };
        match opens {
            OnStart::Group => self.open_group(&first.entry, false, cx),
        }
    }
}

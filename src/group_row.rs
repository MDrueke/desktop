//! The row that stands for a grouped sender's conversations in the inbox: an ordinary
//! row's look, with how many conversations it holds and the second one's subject where the
//! start of the email goes. It opens as a list (`open_group.rs`), so it has no pick box,
//! quick actions, swipe or drag; its menu acts on all of them (`group_actions.rs`).

use super::grouped_list::SenderGroup;
use super::*;
use crate::list_look::Separation;
use nimbra_core::mail::Person;

/// What a group's row says.
pub(super) struct GroupRow {
    /// Who its conversations are with, as the newest names them.
    pub name: SharedString,
    /// Whose face it shows.
    pub person: Person,
    pub count: usize,
    /// There may be older ones (`SenderGroup::more`).
    pub more: bool,
    pub subject: SharedString,
    pub newest_unread: bool,
    /// The second conversation's subject.
    pub second: SharedString,
    /// Any of its conversations is.
    pub unread: bool,
}

impl GroupRow {
    /// The number on the row: "12", or "12+" while there may be more.
    pub(super) fn counted(&self) -> String {
        format!("{}{}", self.count, if self.more { "+" } else { "" })
    }

    /// The same in words, for a screen reader.
    pub(super) fn count_spoken(&self) -> SharedString {
        if self.more {
            t!("list-group-count-more-a11y", n = self.count)
        } else {
            t!("count-conversations", n = self.count)
        }
    }
}

/// How a group's row stands in the list.
#[derive(Clone, Copy)]
pub(super) struct GroupLook {
    pub striped: bool,
    /// The keys are on it.
    pub lit: bool,
}

impl Nimbra {
    pub(super) fn group_said(&self, group: &SenderGroup) -> GroupRow {
        let newest = &self.mails[group.rows[0]];
        let person = self.row_person(newest);
        GroupRow {
            name: person.label().to_string().into(),
            person,
            count: group.rows.len(),
            more: group.more,
            subject: newest.shown_subject(),
            newest_unread: newest.unread,
            second: self.mails[group.rows[1]].shown_subject(),
            unread: group.rows.iter().any(|&i| self.mails[i].unread),
        }
    }

    /// `group`'s row in the list. `spoken` only while a screen reader listens.
    pub(super) fn group_row(
        &self,
        t: &Theme,
        group: &SenderGroup,
        look: GroupLook,
        spoken: Option<RowSpoken>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let GroupLook { striped, lit } = look;
        let said = self.group_said(group);
        let time = self.mails[group.rows[0]].time.clone();
        let stand_out = self.look.unread_stand_out;
        let hover = if self.look.separation == Separation::Stripes {
            t.hover_striped()
        } else {
            t.hover
        };
        let text = self.row_text();
        let width = self.list_w();
        let sender_w = sender_column(width);
        // Cut by character count, as `row` does.
        let line = ((width - 120.) / text.char_w()).max(8.) as usize;
        let line = if text.one_line {
            line.saturating_sub((sender_w / text.char_w()) as usize + 13)
                .max(8)
        } else {
            line
        };
        let subject = short(&said.subject, line);
        let left = if text.own_lines {
            line
        } else {
            line.saturating_sub(subject.chars().count() + 2)
        };
        let second = if left >= 8 {
            short(&said.second, left)
        } else {
            SharedString::default()
        };

        let subject = div()
            .debug_selector(|| "group-subject".into())
            .min_w(dp(0.))
            .truncate()
            .font_weight(match (said.newest_unread, stand_out) {
                (true, true) => FontWeight::BOLD,
                (true, false) => FontWeight::SEMIBOLD,
                (false, _) => FontWeight::NORMAL,
            })
            .text_color(if lit || said.newest_unread {
                t.text
            } else if stand_out {
                t.text3
            } else {
                t.text2
            })
            .child(subject);
        let dash = (text.one_line && !second.is_empty())
            .then(|| div().flex_none().text_color(t.faint).child("–"));
        let second = div()
            .debug_selector(|| "group-second".into())
            .flex_1()
            .min_w(dp(0.))
            .truncate()
            .text_color(t.text3)
            .child(second);
        let line_of = |height: f32| div().flex().items_center().h(dp(height)).gap(dp(6.));
        let (beside, under) = if text.one_line {
            let words = line_of(text.first).flex_1().min_w(dp(0.));
            (
                Some(words.child(subject).children(dash).child(second)),
                vec![],
            )
        } else if text.own_lines {
            // Of a preview's two lines it has the first.
            let preview = if text.two_line_preview {
                line_of(text.preview_line()).mt(dp(PREVIEW_GAP - LINE_GAP))
            } else {
                line_of(text.second)
            };
            (
                None,
                vec![line_of(text.second).child(subject), preview.child(second)],
            )
        } else {
            (
                None,
                vec![line_of(text.second).child(subject).child(second)],
            )
        };

        let name = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .min_w(dp(0.))
            .child(
                div()
                    .debug_selector(|| "group-name".into())
                    .min_w(dp(0.))
                    .truncate()
                    .font_weight(match (said.unread, stand_out) {
                        (true, true) => FontWeight::BOLD,
                        (true, false) => FontWeight::SEMIBOLD,
                        (false, true) => FontWeight::NORMAL,
                        (false, false) => FontWeight::MEDIUM,
                    })
                    .when(stand_out && !said.unread && !lit, |d| d.text_color(t.text3))
                    .child(said.name.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(4.))
                    .child(count_pill(t, said.counted()))
                    .child(icon("next", 12., t.text3)),
            )
            .when(text.one_line, |d| d.flex_none().w(dp(sender_w)));
        let entry = group.entry.clone();
        let first = group.rows[0];
        div()
            .id(SharedString::from(format!("group-{}", group.entry)))
            .debug_selector(|| "group-row".into())
            .when_some(spoken, |d, set| {
                d.role(gpui::Role::ListBoxOption)
                    .aria_label(group_words(&said, &time))
                    .aria_selected(lit)
                    .aria_position_in_set(set.position)
                    .aria_size_of_set(set.size)
                    .when(set.active, |d| d.aria_active_descendant())
            })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.open_row_menu(first, event.position, window, cx)
                }),
            )
            .map(|d| {
                super::keyboard_menus::on_show_menu(d, cx, move |this, window, cx| {
                    this.open_row_menu_by_keys(first, window, cx)
                })
            })
            .when(lit, |d| {
                d.child(super::keyboard_menus::keyed_place(
                    super::keyboard_menus::Keyed::Row(first),
                ))
            })
            .press(t)
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                // Not the second click of the two that went back to the inbox.
                if event.click_count() < 2 || !this.list_swapped {
                    this.open_group(&entry, false, cx);
                }
            }))
            .relative()
            .flex()
            .flex_none()
            .h(dp(text.height()))
            .text_size(dp(text.size))
            .line_height(dp(text.line))
            .gap(dp(ROW_PAD))
            .px(dp(ROW_PAD))
            .py(dp(text.pad))
            .rounded(dp(ROW_RADIUS))
            .cursor_pointer()
            .when(striped && !lit, |d| d.bg(t.stripe()))
            .when(lit, |d| d.bg(t.selected))
            .when(!lit, |d| d.hover(move |s| s.bg(hover)))
            .when(said.unread, |d| {
                let dot = if stand_out {
                    UNREAD_DOT_LARGE
                } else {
                    UNREAD_DOT
                };
                d.child(
                    div()
                        .absolute()
                        .left(dp((ROW_PAD - dot) / 2.))
                        .top(dp(text.pad + text.beside() / 2. - dot / 2.))
                        .size(dp(dot))
                        .rounded_full()
                        .bg(t.violet),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(dp(text.beside()))
                    .child(self.person_face(&self.mails[first], &said.person, text.avatar)),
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
                            .child(name)
                            .child(beside.unwrap_or_else(|| div().flex_1()))
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .when(text.one_line || self.no_split() || self.below(), |d| {
                                        d.justify_end().min_w(dp(42.))
                                    })
                                    .child(mono(
                                        time,
                                        if stand_out && said.newest_unread {
                                            t.text2
                                        } else {
                                            t.text3
                                        },
                                    )),
                            ),
                    )
                    .children(under),
            )
    }
}

/// A group's row in words, as a screen reader says it.
fn group_words(said: &GroupRow, time: &str) -> SharedString {
    let mut parts: Vec<String> = Vec::new();
    if said.unread {
        parts.push(t!("list-row-unread-a11y").to_string());
    }
    parts.push(
        t!(
            "list-row-a11y",
            sender = said.name.to_string(),
            subject = said.subject.to_string(),
            time = time.to_string()
        )
        .to_string(),
    );
    parts.push(t!("list-row-group-a11y").to_string());
    parts.push(said.count_spoken().to_string());
    crate::a11y::spoken_join(&parts).into()
}

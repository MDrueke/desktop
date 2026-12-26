//! New senders: a section at the top of an inbox (`list::Section::Senders`), a line for each
//! of the latest people who wait in Gatekeeper (`screener.rs`), to accept or block without
//! opening their mail. A line, or "Show all (9)", opens the sidebar's own view of everyone.
//! It folds as the list's other sections do, and is there only while someone waits.

use std::collections::HashMap;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _,
};
use nimbra_core::mail::{self, View};

use super::list::{ROW_PAD, ROW_RADIUS};
use super::{Nimbra, inbox_like, short};
use crate::a11y::Accessible as _;
use crate::data::{Mail, Row};
use crate::theme::Theme;
use crate::ui::{ButtonKind, OwnPress as _, Press as _, button, dp, icon, tip};

const LINE_H: f32 = 52.;
const SHOW_ALL_H: f32 = 36.;
/// The most people with a line: "Show all" has everyone.
const LINES: usize = 4;

/// The height of what is under the section's heading, with `count` people waiting.
pub(super) fn height(count: usize) -> f32 {
    let show_all = if count > LINES { SHOW_ALL_H } else { 0. };
    count.min(LINES) as f32 * LINE_H + show_all
}

/// Someone who waits for an answer.
pub(super) struct NewSender {
    pub account: String,
    /// Bare, lowercase.
    pub address: String,
    /// Their latest conversation, and how many more wait.
    pub latest: Mail,
    pub more: usize,
}

impl Nimbra {
    /// Whether the lines are over the list: an inbox (All inboxes and Split Inbox's tabs
    /// too), all of it shown, while someone waits.
    pub(super) fn shows_new_senders(&self) -> bool {
        inbox_like(self.mailbox)
            && !self.unread_only
            && self.query.is_empty()
            && self.screened_count() > 0
    }

    /// Everyone who waits where the sidebar's Screener lists them, the latest to write
    /// first, by account and address.
    fn waiting_senders(&self) -> Vec<(&str, String, &Row, usize)> {
        let every = self.every_mode();
        let mut rows: Vec<(&str, &Row)> = self
            .settings
            .space_accounts()
            .filter(|a| every || a.id == self.account_id)
            .flat_map(|a| self.waiting_from(&a.id).iter().map(|r| (a.id.as_str(), r)))
            .collect();
        rows.sort_by_key(|(_, row)| std::cmp::Reverse(row.timestamp_ms));
        let mut places: HashMap<(&str, String), usize> = HashMap::new();
        let mut senders: Vec<(&str, String, &Row, usize)> = Vec::new();
        for (account, row) in rows {
            let address = mail::address_of(&row.sender_address).trim().to_lowercase();
            match places.get(&(account, address.clone())) {
                Some(&at) => senders[at].3 += 1,
                None => {
                    places.insert((account, address.clone()), senders.len());
                    senders.push((account, address, row, 0));
                }
            }
        }
        senders
    }

    /// How many people wait, for the sidebar and "Show all".
    pub(super) fn new_sender_count(&self) -> usize {
        self.waiting_senders().len()
    }

    /// The people who have a line.
    pub(super) fn new_senders(&self) -> Vec<NewSender> {
        self.waiting_senders()
            .into_iter()
            .take(LINES)
            .map(|(account, address, row, more)| {
                let mut latest = Mail::from(row.clone());
                latest.account = Some(account.to_string());
                NewSender {
                    account: account.to_string(),
                    address,
                    latest,
                    more,
                }
            })
            .collect()
    }

    /// Opens the Screener, on conversation `id` of `account` when given.
    fn open_screener_at(&mut self, on: Option<(String, String)>, cx: &mut Context<Self>) {
        let view = if self.every_mode() {
            View::every(View::Screener)
        } else {
            View::Screener
        };
        self.select_mailbox(view, cx);
        let Some((account, id)) = on else {
            return;
        };
        self.open_listed(&account, &id, cx);
    }

    pub(super) fn new_senders_section(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let count = self.new_sender_count();
        let mut people = div().flex().flex_col().h(dp(height(count)));
        for (n, sender) in self.new_senders().into_iter().enumerate() {
            people = people.child(self.sender_line(t, n, sender, cx));
        }
        people
            .when(count > LINES, |d| {
                let label = t!("new-senders-show-all", n = count);
                d.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .h(dp(SHOW_ALL_H))
                        .child(
                            button(t, ButtonKind::Ghost, &label, None)
                                .id("new-senders-show-all")
                                .a11y_button(label.clone())
                                .own_press()
                                .press_soft()
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.open_screener_at(None, cx)),
                                ),
                        ),
                )
            })
            .into_any_element()
    }

    /// One person's line, its face and words where the conversations have theirs.
    fn sender_line(
        &self,
        t: &Theme,
        n: usize,
        sender: NewSender,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let NewSender {
            account,
            address,
            latest,
            more,
        } = sender;
        let name = short(&latest.sender, 40);
        let subject = latest.shown_subject().to_string();
        let answer = |let_in: bool| {
            let (id, icon_name, label, tip_text) = if let_in {
                (
                    ("sender-accept", n),
                    "thumbs-up",
                    t!("screener-yes"),
                    t!("screener-yes-tip"),
                )
            } else {
                (
                    ("sender-block", n),
                    "thumbs-down",
                    t!("screener-no"),
                    t!("screener-no-tip"),
                )
            };
            let spoken: SharedString = format!("{label}: {name}").into();
            let (account, address, name) = (account.clone(), address.clone(), name.clone());
            let (fill, over) = if let_in {
                (t.violet.opacity(0.18), t.violet.opacity(0.28))
            } else {
                (t.hover, t.selected)
            };
            let ink = if let_in { t.violet } else { t.text2 };
            div()
                .id(id)
                .a11y_button(spoken)
                .aria_description(tip_text.clone())
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(dp(6.))
                .h(dp(28.))
                .rounded(dp(8.))
                .bg(fill)
                .hover(move |s| s.bg(over))
                .cursor_pointer()
                .own_press()
                .press_soft()
                .text_size(dp(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text)
                .child(icon(icon_name, 14., ink))
                // Blocking is the thumb alone: the name and subject need the room.
                .map(|d| {
                    if let_in {
                        d.px(dp(10.)).child(label)
                    } else {
                        d.w(dp(30.))
                    }
                })
                .tooltip(tip(t.dark, tip_text, ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.answer(&account, &address, &name, let_in, cx)
                }))
        };
        let open = latest.id.clone().map(|id| (account.clone(), id));
        let over = t.hover;
        div()
            .id(("new-sender", n))
            .a11y_button(name.clone())
            .aria_description(format!("{address}, {subject}"))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .h(dp(LINE_H))
            .px(dp(ROW_PAD))
            .rounded(dp(ROW_RADIUS))
            .hover(move |s| s.bg(over))
            .cursor_pointer()
            .own_press()
            .child(self.sender_avatar(&latest, false, 28.))
            .child(
                div()
                    .id(("new-sender-who", n))
                    .flex_1()
                    .min_w(dp(0.))
                    .ml(dp(ROW_PAD - 8.))
                    // Who it is really from.
                    .tooltip(tip(t.dark, address.clone(), ""))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .text_size(dp(13.))
                            .line_height(dp(18.))
                            .child(
                                div()
                                    .min_w(dp(0.))
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text)
                                    .child(name.clone()),
                            )
                            .when(more > 0, |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .text_size(dp(11.5))
                                        .text_color(t.text3)
                                        .child(format!("+{more}")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(dp(12.))
                            .line_height(dp(16.))
                            .text_color(t.text2)
                            .child(subject),
                    ),
            )
            .child(answer(true))
            .child(answer(false))
            .on_click(cx.listener(move |this, _, _, cx| this.open_screener_at(open.clone(), cx)))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_have_a_line_each_and_many_have_four_and_the_rest_a_click_away() {
        assert_eq!(height(1), LINE_H);
        assert_eq!(height(4), 4. * LINE_H);
        // However many wait, the inbox keeps its place.
        assert_eq!(height(5), 4. * LINE_H + SHOW_ALL_H);
        assert_eq!(height(5), height(500));
    }
}

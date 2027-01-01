//! New senders: a section at the top of an inbox (`list::Section::Senders`), a line for each
//! of the latest people who wait in Gatekeeper (`screener.rs`), to accept or block without
//! opening their mail. A line, or "Show all (9)", opens the sidebar's own view of everyone.
//! It folds as the list's other sections do, and is there only while someone waits.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, AppContext as _, Context, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _,
};
use nimbra_core::mail::{self, View};
use nimbra_core::scam::{Level, Verdict};

use super::list::{ROW_PAD, ROW_RADIUS};
use super::scam_card::{self, shield_face};
use super::{Nimbra, inbox_like, short};
use crate::a11y::Accessible as _;
use crate::data::{Mail, Row};
use crate::mcp::choices::ChoiceWarning;
use crate::theme::Theme;
use crate::ui::{ButtonKind, OwnPress as _, Press as _, button, dp, icon, tip};

const LINE_H: f32 = 52.;
const SHOW_ALL_H: f32 = 36.;
/// The most people with a line: "Show all" has everyone.
const LINES: usize = 4;
/// The most conversations whose kept messages are held for the checks (`sender_verdict`).
const MOST_HELD: usize = 32;
/// How long after finding none kept a conversation's messages are looked for again: a new
/// sender's mail is often downloaded a moment after its line shows. One lookup in the
/// store, off the main thread.
const LOOK_AGAIN: Duration = Duration::from_secs(5);
/// How many times they are looked for that often (two minutes), and then once a minute while
/// the line is there: a first download, a slow server or no connection can take longer.
const QUICK_LOOKS: u8 = 24;
const LOOK_LATER: Duration = Duration::from_secs(60);

/// The kept messages of the conversations with a line, by conversation, with when and how
/// many times they were asked for.
pub(super) type Held = HashMap<String, (Instant, u8, Option<Mail>)>;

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

/// Whether a conversation's kept messages are read for the checks: never asked for (`asked`
/// None), or found missing a while ago (`wait`). Not at every drawing.
fn wants_reading(asked: Option<(Instant, u8)>, now: Instant) -> bool {
    asked.is_none_or(|(last, looks)| now.duration_since(last) >= wait(looks))
}

/// How long after the `looks`th time kept messages were found missing they are looked for
/// again.
fn wait(looks: u8) -> Duration {
    if looks < QUICK_LOOKS {
        LOOK_AGAIN
    } else {
        LOOK_LATER
    }
}

/// What a line says of a warning: the reader's heading when strong, "Be careful" when quiet,
/// and the reasons.
fn warning(verdict: &Verdict) -> (SharedString, String) {
    let title = if verdict.level == Level::Strong {
        scam_card::title(verdict)
    } else {
        t!("scam-careful")
    };
    let reasons: Vec<_> = verdict.signs.iter().map(scam_card::reason).collect();
    (title, reasons.join(" "))
}

/// The same, for a question about letting them in (`mcp::choices`).
fn choice_warning(verdict: &Verdict) -> ChoiceWarning {
    let (title, reasons) = warning(verdict);
    ChoiceWarning {
        strong: verdict.level == Level::Strong,
        why: format!("{title}\n{reasons}"),
    }
}

impl Nimbra {
    /// Whether the lines are over the list: an inbox (All inboxes and Split Inbox's tabs
    /// too), all of it shown and no group open, while someone waits.
    pub(super) fn shows_new_senders(&self) -> bool {
        inbox_like(self.mailbox)
            && self.open_entry().is_none()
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

    /// What the scam checks find in a sender's latest conversation, as the reader would once
    /// it opens: from its messages kept on this computer, read once in the background, and
    /// from its row until then, or when none are kept.
    fn sender_verdict(
        &self,
        account: &str,
        latest: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<Verdict> {
        let key = format!(
            "{account}/{}/{}",
            latest.id.as_deref()?,
            latest.timestamp_ms
        );
        let asked = match self.sender_mail.borrow().get(&key) {
            Some((.., Some(kept))) => return self.scam_verdict(kept),
            held => held.map(|(last, looks, _)| (*last, *looks)),
        };
        if wants_reading(asked, Instant::now()) {
            let looks = asked.map_or(1, |(_, looks)| looks.saturating_add(1));
            self.read_sender_mail(key, looks, account, latest, cx);
        }
        self.scam_verdict(latest)
    }

    /// Reads a conversation's kept messages for `sender_verdict`, and draws again once they
    /// are read, or once it is time to look again for ones not kept yet.
    fn read_sender_mail(
        &self,
        key: String,
        looks: u8,
        account: &str,
        latest: &Mail,
        cx: &mut Context<Self>,
    ) {
        {
            let mut held = self.sender_mail.borrow_mut();
            if held.len() >= MOST_HELD {
                held.clear();
            }
            held.insert(key.clone(), (Instant::now(), looks, None));
        }
        let Some(db) = self.db_of(account) else {
            return;
        };
        let (row, account) = (latest.row.clone(), account.to_string());
        cx.spawn(async move |this, cx| {
            let kept = cx
                .background_spawn(async move { super::mailbox::read_kept(Some(&db), &row) })
                .await;
            let Some(kept) = kept else {
                // Drawing again looks again, while the line is there.
                cx.background_executor().timer(wait(looks)).await;
                this.update(cx, |_, cx| cx.notify()).ok();
                return;
            };
            this.update(cx, |this, cx| {
                let mut kept = Mail::from(*kept);
                kept.account = Some(account);
                let now = Instant::now();
                this.sender_mail
                    .borrow_mut()
                    .insert(key, (now, looks, Some(kept)));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The people waiting in `account` whose mail is warned about, by address: for the
    /// assistants' cards. From what is read of it already, as this answers every question
    /// they ask (`with_sender_warning` reads the rest).
    pub(super) fn sender_warnings(&self, account: &str) -> Vec<(String, ChoiceWarning)> {
        let mut found: Vec<(String, ChoiceWarning)> = Vec::new();
        for row in self.waiting_from(account) {
            let address = mail::address_of(&row.sender_address).trim().to_lowercase();
            let mut mail = Mail::from(row.clone());
            mail.account = Some(account.to_string());
            let Some(warning) = self.scam_verdict(&mail).as_ref().map(choice_warning) else {
                continue;
            };
            match found.iter_mut().find(|(a, _)| *a == address) {
                Some((_, kept)) if warning.strong && !kept.strong => *kept = warning,
                Some(_) => {}
                None => found.push((address, warning)),
            }
        }
        found
    }

    /// Calls `then` with what the scam checks find in the mail waiting in `account` from
    /// `address`: from its messages kept on this computer, read first, as the reader would.
    pub(super) fn with_sender_warning(
        &self,
        account: &str,
        address: &str,
        then: impl FnOnce(&mut Self, Option<ChoiceWarning>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let address = mail::address_of(address).trim().to_lowercase();
        let from = |row: &&Row| {
            let theirs = mail::address_of(&row.sender_address);
            theirs.trim().eq_ignore_ascii_case(&address)
        };
        let rows: Vec<Row> = self
            .waiting_from(account)
            .iter()
            .filter(from)
            .cloned()
            .collect();
        let (db, account) = (self.db_of(account), account.to_string());
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_spawn(async move {
                    let kept = |row: Row| {
                        let kept = super::mailbox::read_kept(db.as_deref(), &row);
                        kept.map_or(row, |kept| *kept)
                    };
                    rows.into_iter().map(kept).collect::<Vec<Row>>()
                })
                .await;
            this.update(cx, |this, cx| {
                let warnings = read.into_iter().filter_map(|row| {
                    let mut mail = Mail::from(row);
                    mail.account = Some(account.clone());
                    this.scam_verdict(&mail).as_ref().map(choice_warning)
                });
                let worst = warnings.max_by_key(|w| w.strong);
                then(this, worst, cx);
            })
            .ok();
        })
        .detach();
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
        // A warning shows before Accept is pressed: the reader's shield in place of the face
        // and its heading in place of the subject when strong, a small shield when quiet.
        let verdict = self.sender_verdict(&account, &latest, cx);
        let strong = verdict.as_ref().is_some_and(|v| v.level == Level::Strong);
        let warning = verdict.as_ref().map(warning);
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
            // Accepting a sender warned about is not what the line invites.
            let invites = let_in && !strong;
            let (fill, over) = if invites {
                (t.violet.opacity(0.18), t.violet.opacity(0.28))
            } else {
                (t.hover, t.selected)
            };
            let ink = if invites { t.violet } else { t.text2 };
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
            .aria_description(match &warning {
                Some((title, reasons)) => format!("{address}, {title} {reasons}, {subject}"),
                None => format!("{address}, {subject}"),
            })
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
            .child(if strong {
                shield_face(t, 28.)
            } else {
                self.sender_avatar(&latest, false, 28.)
            })
            .child(
                div()
                    .id(("new-sender-who", n))
                    .flex_1()
                    .min_w(dp(0.))
                    .ml(dp(ROW_PAD - 8.))
                    // Who it is really from, and why it is warned about.
                    .map(|d| match warning.clone() {
                        Some((title, detail)) => d.tooltip(crate::tooltip::card(
                            t.dark,
                            crate::tooltip::Card {
                                title,
                                detail: detail.into(),
                                about: vec![name.clone(), address.clone().into()],
                            },
                        )),
                        None => d.tooltip(tip(t.dark, address.clone(), "")),
                    })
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
                            .when(verdict.is_some() && !strong, |d| {
                                d.child(icon("shield-alert", 12., t.amber))
                            })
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
                            .map(|d| match warning.filter(|_| strong) {
                                Some((title, _)) => d.text_color(t.rose).child(title),
                                None => d.text_color(t.text2).child(subject),
                            }),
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

    #[test]
    fn mail_not_kept_yet_is_looked_for_again_after_a_while_not_at_every_drawing() {
        let asked = Instant::now();
        assert!(wants_reading(None, asked));
        assert!(!wants_reading(
            Some((asked, 1)),
            asked + Duration::from_secs(1)
        ));
        assert!(wants_reading(Some((asked, 1)), asked + LOOK_AGAIN));
        // Mail that takes long is looked for less often, but still looked for.
        assert!(!wants_reading(
            Some((asked, QUICK_LOOKS)),
            asked + LOOK_AGAIN
        ));
        assert!(wants_reading(Some((asked, u8::MAX)), asked + LOOK_LATER));
    }

    #[test]
    fn a_strong_warning_names_the_company_and_a_quiet_one_says_be_careful() {
        use nimbra_core::scam::Sign;
        let look_alike = Sign::LookAlike {
            domain: "paypa1-secure.example".into(),
            like: "paypal.example".into(),
        };
        let strong = Verdict {
            level: Level::Strong,
            signs: vec![look_alike.clone()],
        };
        let (title, reasons) = warning(&strong);
        assert!(title.contains("paypal.example"), "{title}");
        assert!(reasons.contains("paypa1-secure.example"), "{reasons}");
        let quiet = Verdict {
            level: Level::Quiet,
            signs: vec![look_alike],
        };
        assert_eq!(warning(&quiet).0, t!("scam-careful"));
    }
}

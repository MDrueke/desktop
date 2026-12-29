//! The line under a sender's name in the reader: how many other conversations there are with
//! them, and Unsubscribe for a mailing list. A click on the count opens their card
//! (`person_card.rs`), as one on their name or their picture does.
//!
//! The count is of the mail kept on this device, read in the background as the message is
//! drawn. Its place is kept meanwhile, so nothing under it moves when it comes.

use super::menus::{self, Menu};
use super::person_card::{Source, read_talks};
use super::reader_keys::AsStop as _;
use super::*;
use std::time::Instant;

/// How long a count holds before it is read again, as mail comes and goes.
const HOLDS: Duration = Duration::from_secs(10);
/// The most counts kept: more than the people of one conversation, or it would count them
/// again at every drawing.
const MOST: usize = 1024;
/// The line's height.
const LINE: f32 = 20.;
/// What can be pressed in it is a little taller, over what is around it.
const TARGET: f32 = 24.;
/// Room at the sides of what can be pressed in it.
const PAD: f32 = 7.;

/// How many other conversations there are with someone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Count {
    Exactly(usize),
    /// More than were looked through.
    Over(usize),
}

impl Count {
    /// What the line shows: with no other conversation, what its card has all the same.
    fn shown(self) -> SharedString {
        match self {
            Count::Exactly(0) => t!("reading-person-about"),
            count => count.said(),
        }
    }

    pub(super) fn said(self) -> SharedString {
        match self {
            Count::Exactly(0) => t!("reading-person-none"),
            Count::Exactly(n) => t!("reading-person-count", n = n),
            Count::Over(n) => t!("reading-person-count-over", n = n),
        }
    }
}

/// The counts read, by the open conversation and the sender's address.
#[derive(Default)]
pub(super) struct Counts(HashMap<(ThreadKey, String), Known>);

struct Known {
    count: Option<Count>,
    read: Instant,
}

impl Counts {
    #[cfg(test)]
    pub(super) fn known(&self, address: &str) -> Option<Count> {
        let of = self.0.iter().find(|((_, of), _)| of == address);
        of.and_then(|(_, known)| known.count)
    }

    /// What is known of `key`, and whether it is to be read now.
    fn look(&mut self, key: &(ThreadKey, String)) -> (Option<Count>, bool) {
        let now = Instant::now();
        if let Some(known) = self.0.get_mut(key) {
            let old = now.duration_since(known.read) > HOLDS;
            if old {
                known.read = now;
            }
            return (known.count, old);
        }
        if self.0.len() >= MOST {
            self.0.clear();
        }
        self.0.insert(
            key.clone(),
            Known {
                count: None,
                read: now,
            },
        );
        (None, true)
    }
}

impl Nimbra {
    /// How many other conversations there are with the sender of `header`, a message of
    /// `mail`: none until it is read, which this asks for.
    pub(super) fn person_count(
        &self,
        mail: &Mail,
        header: &crate::data::Header,
        cx: &mut Context<Self>,
    ) -> Option<Count> {
        let address = header.from.address.trim().to_lowercase();
        let key = (self.thread_key(mail), address.clone());
        if self.is_demo() {
            return Some(Count::Exactly(self.sample_talks(&key.0, &address)));
        }
        let (count, read) = self.person_counts.borrow_mut().look(&key);
        if !read {
            return count;
        }
        let scope = self.person_scope(mail);
        let once = self.lists_once(&scope);
        let sources = self.person_sources(&scope);
        cx.spawn(async move |this, cx| {
            let (sources, (found, over)) = cx
                .background_spawn(async move {
                    let talks = read_talks(&sources, &address, "");
                    (sources, talks)
                })
                .await;
            this.update(cx, |this, cx| {
                this.count_talks(&key.0, &key.1, (&found, over), &sources, once, cx)
            })
            .ok();
        })
        .detach();
        count
    }

    /// Whether who wrote message `index` of `mail` has to be checked, so the address is shown
    /// beside the name, which anyone can choose: warned about, failing its checks, named as
    /// another address, in Spam, held by Gatekeeper, or with no other conversation (`count`).
    pub(super) fn address_to_check(
        &self,
        mail: &Mail,
        index: usize,
        header: &crate::data::Header,
        count: Option<Count>,
    ) -> bool {
        let address = header.from.address.trim();
        let name = header.from.name.trim();
        let account = self.account_of(mail);
        // With no name of its own, the address is what shows as the name.
        if address.is_empty() || name.is_empty() || name.eq_ignore_ascii_case(address) {
            return false;
        }
        if self.scam_own(account, header) {
            return false;
        }
        header.authenticity == mail::Authenticity::Fail
            || name.contains(['@', '＠'])
            || count == Some(Count::Exactly(0))
            || super::reading::in_bin(mail)
            || self.mailbox.base() == View::Spam
            || self.in_screener()
            || mail.id.as_deref().is_some_and(|id| self.waits(account, id))
            || (self.scam_place(mail) == Some(index) && self.scam_verdict(mail).is_some())
    }

    /// Keeps how many of `found`, the conversations with `address` in `sources`, are not
    /// `open`: as the count is read, and as their card is, so the two say the same. `over`:
    /// not every one was looked through.
    pub(super) fn count_talks(
        &self,
        open: &ThreadKey,
        address: &str,
        (found, over): (&[(usize, Mail)], bool),
        sources: &[Source],
        once: bool,
        cx: &mut Context<Self>,
    ) {
        let found = found
            .iter()
            .map(|(at, mail)| (mail.clone(), sources[*at].own.clone()))
            .collect();
        let n = self.other_talks(open, found, once).count();
        // Few of many rows can be left: the open one's, or the same conversation's.
        let count = if over && n >= 10 {
            Count::Over(n / 10 * 10)
        } else {
            Count::Exactly(n)
        };
        let key = (open.clone(), address.to_lowercase());
        if let Some(known) = self.person_counts.borrow_mut().0.get_mut(&key)
            && known.count != Some(count)
        {
            known.count = Some(count);
            cx.notify();
        }
    }

    /// The line under the name of who wrote message `index` of `mail`: nothing for the
    /// user's own, or for one with neither a card nor a list to leave.
    pub(super) fn person_line(
        &self,
        t: &Theme,
        mail: &Mail,
        index: usize,
        header: &crate::data::Header,
        count: Option<Count>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let opens = self.opens_person(mail, header);
        let leave = (index == 0)
            .then(|| self.unsubscribe_link(t, mail, cx))
            .flatten();
        if !opens && leave.is_none() {
            return None;
        }
        let hover = t.hover;
        // The pointer's way to the card, over the whole line: the keys and a screen reader
        // have the name, which says the count too.
        let about = opens.then(|| {
            div()
                .id(("person-about", index))
                .debug_selector(move || format!("person-about-{index}"))
                .flex()
                .items_center()
                .min_w(dp(0.))
                .h(dp(TARGET))
                .ml(dp(-PAD))
                .px(dp(PAD))
                .rounded(dp(7.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press(t)
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .min_w(dp(0.))
                        .gap(dp(5.))
                        .child(menus::anchor_for(&self.menu_anchors, Menu::Person(index)))
                        .children(
                            count
                                .map(|count| meta(count.shown(), t.text2).min_w(dp(0.)).truncate()),
                        )
                        .when(count.is_some(), |d| {
                            let open = self
                                .person_card
                                .as_ref()
                                .is_some_and(|card| card.open == self.thread_key(mail))
                                && self.is_open(Menu::Person(index), cx);
                            d.child(
                                div()
                                    .flex_none()
                                    .when(open, |d| d.debug_selector(|| "person-card-open".into()))
                                    .child(icon(if open { "up" } else { "down" }, 12., t.text3)),
                            )
                        }),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    // Not a click on the header row, which folds the message.
                    cx.stop_propagation();
                    this.person_from_reader(index, window, cx)
                }))
        });
        Some(
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .min_w(dp(0.))
                .h(dp(LINE))
                .children(about)
                .children(leave),
        )
    }

    /// Leaves the mailing list `mail` is from. Never on mail warned about: unsubscribing
    /// would tell a scammer the address reads its mail.
    fn unsubscribe_link(
        &self,
        t: &Theme,
        mail: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        use super::reading::{Leaving, message_window_of, site_of};
        let link = mail.header.unsubscribe.clone()?;
        if self
            .scam_verdict(mail)
            .is_some_and(|v| v.level == nimbra_core::scam::Level::Strong)
        {
            return None;
        }
        let leaving = self.unsubscribing.get(&link).copied();
        let one_click = mail.header.one_click && leaving != Some(Leaving::Refused);
        let left = leaving == Some(Leaving::Left);
        let asked = leaving == Some(Leaving::Asked);
        // Where it goes is the sender's choice, so the tooltip says.
        let hint = match url::Url::parse(&link).ok() {
            Some(_) if left => t!("reading-unsubscribe-sent", host = site_of(&link)),
            Some(_) if one_click => t!("reading-unsubscribe-asks", host = site_of(&link)),
            Some(url) if url.scheme() == "https" => match url.host_str() {
                Some(host) => t!("reading-unsubscribe-opens", host = short(host, 48)),
                None => t!("reading-unsubscribe-opens-page"),
            },
            _ => t!("reading-unsubscribe-prepares"),
        };
        let words = if left {
            t!("reading-unsubscribed")
        } else {
            t!("reading-unsubscribe")
        };
        let account = mail.account.clone();
        let from = (
            self.account_of(mail).to_string(),
            mail.header.from.address.clone(),
        );
        let hover = t.hover;
        Some(
            div()
                .id("unsubscribe")
                .reader_stop(self.key_stop("unsubscribe", cx), 7., t.violet)
                .a11y_button(words.clone())
                .aria_description(hint.clone())
                .flex()
                .flex_none()
                .items_center()
                .h(dp(TARGET))
                .px(dp(PAD))
                .rounded(dp(7.))
                .whitespace_nowrap()
                .text_size(dp(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.violet)
                .map(|d| {
                    if asked || left {
                        d.aria_disabled(true).cursor_default().opacity(0.6)
                    } else {
                        d.cursor_pointer().hover(move |s| s.bg(hover)).press(t)
                    }
                })
                .tooltip(tip(t.dark, hint, ""))
                .child(words)
                .on_click(cx.listener(move |this, _, window, cx| {
                    // Not a click on the header row, which folds the message.
                    cx.stop_propagation();
                    let host = message_window_of(window);
                    if one_click {
                        this.leave_from_mail(&link, (&from.0, &from.1), host, cx)
                    } else {
                        this.unsubscribe(&link, account.clone(), host, cx)
                    }
                })),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_is_read_once_until_it_is_old() {
        let mut counts = Counts::default();
        let key = (
            ("thread".to_string(), "me@example.com".to_string()),
            "ana@example.com".to_string(),
        );
        assert_eq!(counts.look(&key), (None, true));
        assert_eq!(counts.look(&key), (None, false), "asked for already");
        let known = counts.0.get_mut(&key).expect("noted");
        known.count = Some(Count::Exactly(3));
        known.read = Instant::now()
            .checked_sub(HOLDS * 2)
            .expect("a clock past its start");
        // Shown as it was while it is read again.
        assert_eq!(counts.look(&key), (Some(Count::Exactly(3)), true));
        assert_eq!(counts.look(&key), (Some(Count::Exactly(3)), false));
    }
}

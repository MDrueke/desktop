//! Finding words in the open conversation: a bar under its toolbar, in the reading pane and
//! in a message's own window alike. What is found is marked in the messages that show, in
//! the reader's text (`Finding`) and in emails in their own formatting (`Slot::find`), and
//! Return goes from one to the next. Text left folded that has the words too is said, and
//! opens on asking.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use super::reading::{Conversation, hidden, stack_order};
use super::selection::BLOCK_IDS;
use super::*;
use crate::input::InputEvent;
use crate::webview::MOST_FINDS;

/// The bar, while it is open.
pub(super) struct FindBar {
    input: Entity<TextInput>,
    /// What is looked for (`looked_for`): empty until something is typed.
    words: String,
    /// The one the reader is taken to, among all found.
    at: usize,
    /// That one is still to be brought into view, once it is known where it is.
    bring: Rc<Cell<bool>>,
    /// What the conversation's last drawing found.
    seen: Cell<Seen>,
    _typed: gpui::Subscription,
}

pub(super) enum FindEvent {
    /// The conversation is to be drawn again.
    Moved,
    /// The folded text that has the words is to open.
    Unfold,
    Closed,
}

impl gpui::EventEmitter<FindEvent> for FindBar {}

#[derive(Clone, Copy, Default, PartialEq)]
struct Seen {
    total: usize,
    /// A message has more than are marked in it (`MOST_FINDS`).
    more: bool,
    /// Folded text has the words too.
    folded: bool,
}

/// Where one of the words found is.
#[derive(Clone, Debug, PartialEq)]
enum At {
    /// In a block of the reader's text, by its id.
    Text(usize, Range<usize>),
    /// In an email's view, by its key: which one, down its page.
    Page(String, usize),
}

/// What is looked for in the conversation being drawn (`Nimbra::finding`).
pub(super) struct Finding {
    pub(super) words: String,
    at: Option<At>,
    /// The last one marked in the text of each message that has more (`MOST_FINDS`): its
    /// block's id, and where it starts.
    ends: Vec<(usize, usize)>,
    bring: Rc<Cell<bool>>,
    scroll: gpui::ScrollHandle,
}

/// Where a find is in the element its mark is put in (`Finding::mark`).
pub(super) enum Spot {
    /// This far down it.
    Down(f32),
    /// Where the text laid out so has this offset; the mark comes after that text.
    Text(gpui::TextLayout, usize),
}

impl Finding {
    /// Which of an email's finds the reader is taken to, when it is one of its.
    pub(super) fn in_page(&self, key: &str) -> Option<usize> {
        match &self.at {
            Some(At::Page(of, nth)) if of == key => Some(*nth),
            _ => None,
        }
    }

    /// The one the reader is taken to, when it is in block `id`.
    pub(super) fn in_block(&self, id: usize) -> Option<Range<usize>> {
        match &self.at {
            Some(At::Text(of, range)) if *of == id => Some(range.clone()),
            _ => None,
        }
    }

    /// Those marked in block `id`, whose text is `text`.
    pub(super) fn marked_in(&self, id: usize, text: &str) -> Vec<Range<usize>> {
        let mut found = finds(text, &self.words);
        let end = (self.ends.iter()).find(|(last, _)| last / BLOCK_IDS == id / BLOCK_IDS);
        if let Some(end) = end {
            found.retain(|range| (id, range.start) <= *end);
        }
        found
    }

    /// Brings the find at `spot` a third down the pane, if it is out of view.
    pub(super) fn mark(&self, spot: Spot) -> Option<Div> {
        if !self.bring.get() {
            return None;
        }
        let (bring, handle) = (self.bring.clone(), self.scroll.clone());
        let down = match &spot {
            Spot::Down(y) => *y,
            Spot::Text(..) => 0.,
        };
        let mark = gpui::canvas(
            move |bounds, window, _| {
                let view = handle.bounds();
                if !bring.get() || view.size.height <= px(0.) {
                    return;
                }
                let at = match &spot {
                    Spot::Down(_) => bounds.origin.y,
                    Spot::Text(layout, offset) => match layout.position_for_index(*offset) {
                        Some(at) => at.y,
                        None => return,
                    },
                };
                bring.set(false);
                // Its whole line in view, off the pane's edges.
                if at >= view.top() + px(12.) && at <= view.bottom() - px(44.) {
                    return;
                }
                let offset = handle.offset();
                let want = view.top() + view.size.height / 3.;
                let y = (offset.y - (at - want)).clamp(-handle.max_offset().y, px(0.));
                handle.set_offset(gpui::point(offset.x, y));
                window.refresh();
            },
            |_, _, _, _| {},
        );
        Some(div().absolute().top(px(down)).left_0().size_0().child(mark))
    }
}

/// What is typed as it is looked for: any case, any space between its words.
fn looked_for(typed: &str) -> String {
    typed
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Where `text` has `words` (`looked_for`), in order.
pub(super) fn finds(text: &str, words: &str) -> Vec<Range<usize>> {
    if words.is_empty() {
        return Vec::new();
    }
    // The same bytes in lower case, so its positions are the text's.
    let lower = match text.to_lowercase() {
        lower if lower.len() == text.len() => lower,
        _ => text.to_ascii_lowercase(),
    }
    .replace(['\n', '\t'], " ");
    lower
        .match_indices(words)
        .map(|(at, _)| at..at + words.len())
        .filter(|r| text.is_char_boundary(r.start) && text.is_char_boundary(r.end))
        .collect()
}

impl FindBar {
    pub(super) fn new(t: &Theme, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let input = cx.new(|cx| {
                let mut input = TextInput::new(cx, "", t.faint, t.violet);
                input.set_hint(|| t!("reading-find-placeholder"));
                input
            });
            let typed = cx.subscribe(&input, |this: &mut Self, input, event, cx| match event {
                InputEvent::Changed => {
                    let words = looked_for(&input.read(cx).text());
                    if words != this.words {
                        this.words = words;
                        this.at = 0;
                        this.bring.set(true);
                        cx.emit(FindEvent::Moved);
                    }
                }
                InputEvent::Enter => this.step(true, cx),
                _ => {}
            });
            FindBar {
                input,
                words: String::new(),
                at: 0,
                bring: Rc::default(),
                seen: Cell::default(),
                _typed: typed,
            }
        })
    }

    /// Asked for again while it is open: what was typed is ready to be typed over.
    pub(super) fn take_keys(&self, cx: &mut Context<Self>) -> FocusHandle {
        self.input.update(cx, |input, cx| input.select_all_text(cx));
        self.input.read(cx).focus_handle(cx)
    }

    pub(super) fn words(&self) -> &str {
        &self.words
    }

    /// To the next one found, or the one before: past the last comes the first.
    pub(super) fn step(&mut self, next: bool, cx: &mut Context<Self>) {
        let total = self.seen.get().total;
        if total == 0 {
            return;
        }
        let at = self.at.min(total - 1);
        self.at = if next { at + 1 } else { at + total - 1 } % total;
        self.bring.set(true);
        cx.emit(FindEvent::Moved);
    }

    /// The bar, over the conversation it looks in.
    pub(super) fn view(bar: &Entity<Self>, t: &Theme, cx: &App) -> gpui::Stateful<Div> {
        let this = bar.read(cx);
        let seen = this.seen.get();
        let focus = this.input.focus_handle(cx);
        let said = if this.words.is_empty() {
            SharedString::default()
        } else if seen.total == 0 {
            t!("reading-find-none")
        } else {
            let at = this.at.min(seen.total - 1) + 1;
            if seen.more {
                t!("reading-find-count-more", at = at, total = seen.total)
            } else {
                t!("reading-find-count", at = at, total = seen.total)
            }
        };
        let step = |id: &'static str, glyph, label: SharedString, keys: &str, next| {
            let bar = bar.clone();
            let off = seen.total == 0;
            crate::ui::icon_button_small(t, glyph)
                .id(id)
                .press(t)
                .role(gpui::Role::Button)
                .labelled_tip(t.dark, label, crate::shortcuts::label(keys))
                .when(off, |d| d.opacity(0.4))
                .aria_disabled(off)
                .on_click(move |_, _, cx| bar.update(cx, |bar, cx| bar.step(next, cx)))
        };
        let emit = |event: fn() -> FindEvent| {
            let bar = bar.clone();
            move |cx: &mut App| bar.update(cx, |_, cx| cx.emit(event()))
        };
        let (unfold, close, dismiss) = (
            emit(|| FindEvent::Unfold),
            emit(|| FindEvent::Closed),
            emit(|| FindEvent::Closed),
        );
        div()
            .id("find-bar")
            .role(gpui::Role::Search)
            .aria_label(t!("reading-find-placeholder"))
            .key_context("FindBar")
            .on_action(move |_: &Dismiss, _, cx| dismiss(cx))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .h(dp(44.))
            .px(dp(12.))
            .border_b_1()
            .border_color(t.border)
            .text_size(dp(13.))
            .child(
                div()
                    .id("find-field")
                    // A press beside the text puts the caret in it.
                    .on_click(move |_, window, cx| window.focus(&focus, cx))
                    .cursor_text()
                    .flex()
                    .flex_1()
                    .min_w(dp(80.))
                    .max_w(dp(320.))
                    .items_center()
                    .gap(dp(6.))
                    .h(dp(30.))
                    .px(dp(8.))
                    .rounded(dp(8.))
                    .border_1()
                    .border_color(t.border)
                    .child(icon("search", 14., t.text3))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .overflow_hidden()
                            .child(this.input.clone()),
                    ),
            )
            .child(
                // As wide whatever it says, so the buttons after it stay put.
                div()
                    .id("find-count")
                    .role(gpui::Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(said.clone())
                    .flex_none()
                    .min_w(dp(76.))
                    .px(dp(6.))
                    .text_color(t.text3)
                    .whitespace_nowrap()
                    .child(said),
            )
            .child(step(
                "find-prev",
                "up",
                t!("reading-find-previous"),
                "find-prev",
                false,
            ))
            .child(step(
                "find-next",
                "down",
                t!("reading-find-next"),
                "find-next",
                true,
            ))
            .when(seen.folded, |d| {
                d.child(
                    button(t, ButtonKind::Ghost, &t!("reading-find-unfold"), None)
                        .id("find-unfold")
                        .a11y_button(t!("reading-find-unfold"))
                        .press_soft()
                        .on_click(move |_, _, cx| unfold(cx)),
                )
            })
            .child(div().flex_1())
            .child(
                crate::ui::icon_button_small(t, "x")
                    .id("find-close")
                    .press(t)
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("reading-find-close"), "esc")
                    .on_click(move |_, _, cx| close(cx)),
            )
    }
}

impl Nimbra {
    /// Opens the bar over the open conversation, or takes the keys back to it.
    pub(super) fn find_in_mail(&mut self, cx: &mut Context<Self>) {
        if self.reader_idle || self.list_fills() || self.modal_open() || self.open_mail().is_none()
        {
            return;
        }
        if self.find.is_none() {
            let bar = FindBar::new(&self.theme(), cx);
            let events = cx.subscribe(&bar, |this, bar, event, cx| match event {
                FindEvent::Moved => this.notify_reader(cx),
                FindEvent::Unfold => {
                    let words = bar.read(cx).words().to_string();
                    if let Some(mail) = this.open_mail().map(|m| m.into_owned()) {
                        this.unfold_found(&mail, &words);
                    }
                    cx.notify();
                }
                FindEvent::Closed => {
                    this.close_find(cx);
                }
            });
            self.find = Some((bar, events));
        }
        if let Some((bar, _)) = &self.find {
            self.pending_focus = Some(bar.update(cx, |bar, cx| bar.take_keys(cx)));
        }
        cx.notify();
    }

    /// Closes the bar, the keys back to the mail. False when it was not open.
    pub(super) fn close_find(&mut self, cx: &mut Context<Self>) -> bool {
        if self.find.take().is_none() {
            return false;
        }
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
        true
    }

    pub(super) fn find_step(&mut self, next: bool, cx: &mut Context<Self>) {
        match &self.find {
            Some((bar, _)) => bar.clone().update(cx, |bar, cx| bar.step(next, cx)),
            None => self.find_in_mail(cx),
        }
    }

    /// What `bar` looks for in the conversation as it is about to be drawn, and what is
    /// found in it, in the order it shows.
    pub(super) fn find_in(
        &self,
        bar: &Entity<FindBar>,
        conv: &Conversation,
        cx: &App,
    ) -> Option<Rc<Finding>> {
        let bar = bar.read(cx);
        let words = bar.words.clone();
        if words.is_empty() {
            bar.seen.take();
            return None;
        }
        let m = conv.mail;
        let thread = conv
            .emails
            .map_or_else(|| self.original_thread(m), |(_, thread)| thread.to_string());
        let hidden = hidden(m, self.revealed.contains(&self.thread_key(m)));
        let mut found = Vec::new();
        let mut seen = Seen::default();
        let mut ends = Vec::new();
        // An email has yet to answer: what was found stays said, rather than a wrong count.
        let mut asked = false;
        for index in stack_order(m.earlier.len(), self.settings.newest_first) {
            if conv.written == Some(index) {
                continue;
            }
            let blocks = self.message_blocks(m, index);
            let key = crate::mail_views::message_key(&thread, m, index);
            let texts = self.text_cuts.finds(&key, blocks, &words);
            let folded = (index.checked_sub(1))
                .is_some_and(|k| !m.earlier[k].expanded || hidden.contains(&k));
            if folded {
                seen.folded |= !texts.is_empty();
                continue;
            }
            let quoted = self.history_shown.contains(&key);
            let Some((views, slot)) = conv
                .emails
                .and_then(|(views, _)| Some((views, views.slot(&key)?)))
            else {
                let cut = (!quoted)
                    .then(|| self.text_cuts.history(&key, blocks))
                    .flatten();
                let start = (!self.whole_shown.contains(&key))
                    .then(|| self.text_cuts.start(&key, blocks))
                    .flatten();
                let (mut marked, mut last, mut more) = (0, (0, 0), false);
                for (i, range) in texts.iter() {
                    let shows = match &start {
                        Some(start) => start.get(*i).is_some_and(|b| range.end <= b.text.len()),
                        None => cut.is_none_or(|cut| *i < cut),
                    };
                    if !shows {
                        seen.folded = true;
                    } else if marked < MOST_FINDS {
                        let id = index * BLOCK_IDS + i;
                        found.push(At::Text(id, range.clone()));
                        marked += 1;
                        last = (id, range.start);
                    } else {
                        more = true;
                    }
                }
                if more {
                    seen.more = true;
                    ends.push(last);
                }
                continue;
            };
            let mut page = |key: String, slot: &crate::mail_views::Slot| match slot.finds(&words) {
                // It shows no page, and may never answer.
                _ if slot.failed() => {}
                Some(count) => {
                    seen.more |= count >= MOST_FINDS;
                    found.extend((0..count).map(|nth| At::Page(key.clone(), nth)));
                }
                None => asked = true,
            };
            page(key.clone(), &slot);
            if slot.has_history() {
                let history = crate::mail_views::history_key(&key);
                if quoted {
                    if let Some(slot) = views.slot(&history) {
                        page(history, &slot);
                    }
                } else if let Some(cut) = self.text_cuts.history(&key, blocks) {
                    seen.folded |= texts.iter().any(|(i, _)| *i >= cut);
                }
            }
        }
        seen.total = found.len();
        if !asked {
            bar.seen.set(seen);
        }
        let at = bar.at.min(found.len().saturating_sub(1));
        Some(Rc::new(Finding {
            words,
            at: (!asked).then(|| found.into_iter().nth(at)).flatten(),
            ends,
            bring: bar.bring.clone(),
            scroll: conv.to_latest.0.clone(),
        }))
    }

    /// The text of message `index` of a conversation: 0 the latest, `k + 1` `earlier[k]`.
    fn message_blocks<'a>(&self, m: &'a Mail, index: usize) -> &'a [Block] {
        match index {
            0 => self.latest_blocks(m),
            k => &m.earlier[k - 1].blocks,
        }
    }

    /// Opens what is folded in a conversation and has `words`: its messages, their quoted
    /// history, the rest of a long one.
    pub(super) fn unfold_found(&mut self, m: &Mail, words: &str) {
        let target = self.thread_key(m);
        let thread = self.original_thread(m);
        let hidden = hidden(m, self.revealed.contains(&target));
        for index in 0..=m.earlier.len() {
            let blocks = self.message_blocks(m, index);
            let key = crate::mail_views::message_key(&thread, m, index);
            let texts = self.text_cuts.finds(&key, blocks, words);
            let Some((last, _)) = texts.last() else {
                continue;
            };
            let quoted = (self.text_cuts.history(&key, blocks)).is_some_and(|cut| *last >= cut);
            let long = self.text_cuts.start(&key, blocks).is_some();
            if quoted {
                self.history_shown.insert(key.clone());
            }
            if long {
                self.whole_shown.insert(key);
            }
            if let Some(k) = index.checked_sub(1) {
                if hidden.contains(&k) {
                    self.revealed.insert(target.clone());
                }
                // At once, not growing from its line: the reader is taken to what is in it.
                self.set_open(&target, k, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_past_the_last_marked_are_not_lit() {
        let finding = Finding {
            words: "zebra".into(),
            at: None,
            // The second of the latest message's second block.
            ends: vec![(1, 6)],
            bring: Rc::default(),
            scroll: gpui::ScrollHandle::new(),
        };
        let text = "zebra zebra zebra";
        assert_eq!(finding.marked_in(0, text).len(), 3);
        assert_eq!(finding.marked_in(1, text), vec![0..5, 6..11]);
        assert!(finding.marked_in(2, text).is_empty());
        // An earlier message has its own.
        assert_eq!(finding.marked_in(BLOCK_IDS + 2, text).len(), 3);
    }
}

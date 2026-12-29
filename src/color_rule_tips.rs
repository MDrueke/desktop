//! What the colour rule sheet's search text offers under its field while it is typed: the
//! search tips that work in a rule (`finder::SEARCH_TIPS`), and after `in:` the labels.

use super::super::finder::{COMBINE_TIP, SEARCH_TIPS, in_word, tip_words};
use super::super::menus::{MENU_MARGIN, account_list};
use super::super::settings_window::{OptionState, list_left, list_place, list_size, option_row};
use super::*;

/// The list under the field, open.
#[derive(Clone, Copy, Default)]
pub(super) struct Tips {
    /// The place ↑ and ↓ are on; none until one of them is pressed, so Return still saves.
    at: Option<usize>,
    /// Asked for, with ↓ or a click: past a finished word, what can come next.
    asked: bool,
}

impl Tips {
    pub(super) fn asked() -> Self {
        Self {
            asked: true,
            ..Self::default()
        }
    }
}

/// Something to put in the field.
#[derive(Clone, Debug, PartialEq)]
struct Tip {
    word: SharedString,
    /// What it finds; blank for a label.
    what: SharedString,
    /// Only an example, of several words.
    example: bool,
    /// It goes after the word at the cursor, not in its place.
    next: bool,
}

/// Where the search word at the end of `typed` starts, past any `-`. `None` within quotes.
fn word_start(typed: &str) -> Option<usize> {
    if typed.matches('"').count() % 2 == 1 {
        return None;
    }
    let ends = |c: char| c.is_whitespace() || c == '(';
    let word = typed.rsplit(ends).next().unwrap_or_default();
    Some(typed.len() - word.trim_start_matches('-').len())
}

/// What there is to offer after `typed`, the text up to the cursor: what goes on with the
/// word there, all of them between words, and where `asked` for, also past a finished one.
fn tips_for(typed: &str, asked: bool, labels: &[String]) -> Vec<Tip> {
    let Some(start) = word_start(typed) else {
        return Vec::new();
    };
    let going_on = tips_on(typed, start, labels);
    if !asked || !going_on.is_empty() {
        return going_on;
    }
    let next = |tip| Tip { next: true, ..tip };
    tips_on("", 0, labels).into_iter().map(next).collect()
}

/// The tips that go on with the word from `start` in `typed`.
fn tips_on(typed: &str, start: usize, labels: &[String]) -> Vec<Tip> {
    let word = typed[start..].to_lowercase();
    if let Some(name) = word.strip_prefix("in:") {
        return labels
            .iter()
            .filter(|label| label.to_lowercase().contains(name))
            .map(|label| in_word(label))
            .filter(|offered| offered.to_lowercase() != word)
            .map(|offered| Tip {
                word: offered.into(),
                what: SharedString::default(),
                example: false,
                next: false,
            })
            .collect();
    }
    SEARCH_TIPS
        .iter()
        // Notes are the app's own, not part of the mail a rule is matched on.
        .filter(|(tip, _)| *tip != crate::notes::HAS_NOTE)
        .filter(|(tip, what)| match *what {
            COMBINE_TIP => word.is_empty(),
            _ => tip.starts_with(&word) && *tip != word,
        })
        .map(|(tip, what)| Tip {
            word: tip_words(tip, what),
            what: crate::i18n::lookup(what, None),
            example: *what == COMBINE_TIP,
            next: false,
        })
        .collect()
}

/// `text` with the word before `cursor` made `word`, or `word` after it (`next`), and where
/// the cursor goes: right after a key (`from:`), whose value comes next, or past a space.
fn put_in(text: &str, cursor: usize, word: &str, next: bool) -> Option<(String, usize)> {
    let (typed, rest) = text.split_at_checked(cursor)?;
    let spaced = format!("{typed} ");
    let typed = if next { &spaced } else { typed };
    let start = word_start(typed)?;
    let gap = if word.ends_with(':') { "" } else { " " };
    let done = format!("{}{word}{gap}", &typed[..start]);
    let at = done.len();
    let rest = if gap.is_empty() {
        rest
    } else {
        rest.trim_start()
    };
    Some((done + rest, at))
}

impl Full {
    /// What the list under the search text offers now; nothing while it is closed.
    fn tips(&self, cx: &App) -> Vec<Tip> {
        let Some(tips) = self.tips.filter(|_| self.by_search) else {
            return Vec::new();
        };
        let input = self.search.read(cx);
        let text = input.text();
        let typed = text.get(..input.cursor()).unwrap_or(&text);
        tips_for(typed, tips.asked, &self.labels)
    }
}

/// The search text's keys: ↑, ↓ and Return in the list while it is open.
pub(super) fn rule_search_events(
    input: &Entity<TextInput>,
    cx: &mut Context<Nimbra>,
) -> gpui::Subscription {
    cx.subscribe(input, |this, _, event: &InputEvent, cx| match event {
        InputEvent::Enter => {
            if !this.rule_tip_take(cx) {
                this.submit_rule_sheet(cx)
            }
        }
        InputEvent::Changed => {
            this.rule_match_changed(cx);
            this.rule_tips_set(Some(Tips::default()), cx);
        }
        InputEvent::Down => this.rule_tips_step(1, cx),
        InputEvent::Up => this.rule_tips_step(-1, cx),
        InputEvent::Blur => this.rule_tips_set(None, cx),
        _ => {}
    })
}

impl Nimbra {
    /// Opens the list, as far as there is something to offer, or closes it.
    pub(super) fn rule_tips_set(&mut self, tips: Option<Tips>, cx: &mut Context<Self>) {
        let Some(full) = self.full_mut() else {
            return;
        };
        full.tips = tips;
        let open = !full.tips(cx).is_empty();
        if !open {
            full.tips = None;
        }
        // A screen reader hears a field with suggestions only while there are some.
        full.search
            .update(cx, |input, cx| input.set_expanded(open.then_some(true), cx));
        cx.notify();
    }

    /// Escape: closes the list; whether it was open.
    pub(super) fn rule_tips_close(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.full_mut().is_some_and(|full| full.tips.is_some());
        if open {
            self.rule_tips_set(None, cx);
        }
        open
    }

    /// ↓ (`by` 1) or ↑: through the list and, past its top, back to the text. ↓ opens it.
    fn rule_tips_step(&mut self, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        let Some(full) = self.full_mut() else {
            return;
        };
        let Some(tips) = full.tips else {
            if by > 0 {
                self.rule_tips_set(Some(Tips::asked()), cx);
            }
            return;
        };
        let last = full.tips(cx).len().saturating_sub(1);
        let at = match (tips.at, by > 0) {
            (None, true) => Some(0),
            (Some(at), true) => Some((at + 1).min(last)),
            (at, false) => at.and_then(|at| at.checked_sub(1)),
        };
        full.tips = Some(Tips { at, ..tips });
        full.tips_scroll.scroll_to_item(at.unwrap_or(0));
        cx.notify();
    }

    /// Return: the one the arrows are on goes in the field. Whether they are on one.
    fn rule_tip_take(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(full) = self.full_mut() else {
            return false;
        };
        let at = full.tips.and_then(|tips| tips.at);
        let Some(tip) = at.and_then(|at| full.tips(cx).into_iter().nth(at)) else {
            return false;
        };
        self.rule_tip_use(tip, cx);
        true
    }

    fn rule_tip_use(&mut self, tip: Tip, cx: &mut Context<Self>) {
        let Some(full) = self.full_mut().filter(|_| !tip.example) else {
            return;
        };
        full.search.update(cx, |input, cx| {
            if let Some((text, at)) = put_in(&input.text(), input.cursor(), &tip.word, tip.next) {
                input.set(text, at, cx);
            }
        });
        self.rule_match_changed(cx);
        self.rule_tips_set(Some(Tips::default()), cx);
    }

    /// The list, over the window: under the field, or over it where there is more room. The
    /// field keeps the keys.
    pub(super) fn rule_tips_view(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let full = sheet.full.as_ref()?;
        let tips = full.tips(cx);
        let ((left, bottom, width, height), window) = full.search_place.get()?;
        if tips.is_empty() {
            return None;
        }
        let at = full.tips.and_then(|tips| tips.at);
        let field = full.search.read(cx).focus_handle(cx);
        let (_, tall) = list_size([], tips.len(), width, cx);
        let (top, tall) = list_place((bottom - height, bottom), tall, (0., window.1));
        let left = list_left(left, width, (0., window.0));
        let count = tips.len();
        let rows: Vec<_> = tips
            .into_iter()
            .enumerate()
            .map(|(n, tip)| {
                let on = at == Some(n);
                let state = OptionState {
                    picked: false,
                    at: false,
                    marked: on,
                };
                let contents = [
                    icon("zap", 14., t.text3).into_any_element(),
                    div()
                        .min_w(dp(0.))
                        .truncate()
                        .font_family(crate::theme::MONO)
                        .text_size(dp(12.5))
                        .child(tip.word.clone())
                        .into_any_element(),
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .text_color(t.text3)
                        .child(tip.what.clone())
                        .into_any_element(),
                ];
                option_row(t, ("rule-tip", n), tip.word.clone(), state, contents)
                    .aria_selected(on)
                    .when(on, |d| d.aria_active_descendant_of(&field))
                    .aria_description(tip.what.clone())
                    .aria_position_in_set(n + 1)
                    .aria_size_of_set(count)
                    .own_press()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.rule_tip_use(tip.clone(), cx);
                        this.rule_sheet_focus(Stop::Search, window, cx);
                    }))
            })
            .collect();
        let card = account_list(t, &full.tips_scroll, rows)
            .id("rule-tips")
            .role(gpui::Role::ListBox)
            .aria_label(t!("color-rules-same-syntax"));
        let corner = gpui::point(to_screen(left - MENU_MARGIN), to_screen(top - MENU_MARGIN));
        let list = div()
            .w(dp(width + 2. * MENU_MARGIN))
            .h(dp(tall + 2. * MENU_MARGIN))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(card);
        Some(
            gpui::anchored()
                .position(corner)
                .child(list)
                .into_any_element(),
        )
    }
}

/// Notes where the search field is drawn, and in how large a window, in design points, for
/// its list; drawn again when that changed.
pub(super) fn note_place(place: SearchPlace) -> impl IntoElement {
    gpui::canvas(
        move |bounds, window, _| {
            let size = window.viewport_size();
            let now = (
                (
                    from_screen(bounds.origin.x),
                    from_screen(bounds.origin.y + bounds.size.height),
                    from_screen(bounds.size.width),
                    from_screen(bounds.size.height),
                ),
                (from_screen(size.width), from_screen(size.height)),
            );
            if place.replace(Some(now)) != Some(now) {
                window.on_next_frame(|window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered(typed: &str) -> Vec<String> {
        let labels = ["Work".to_string(), "Net worth".to_string()];
        let tips = tips_for(typed, false, &labels).into_iter();
        tips.map(|tip| tip.word.to_string()).collect()
    }

    #[test]
    fn what_is_typed_picks_the_tips() {
        let all = offered("");
        assert!(all.contains(&"is:unread".to_string()) && all.len() > 5);
        assert!(!all.contains(&crate::notes::HAS_NOTE.to_string()));
        assert_eq!(offered("is"), ["is:unread"]);
        assert_eq!(offered("from:dana -IS:u"), ["is:unread"]);
        assert_eq!(offered("(sub"), ["subject:"]);
        // Past a space, all of them for the next one.
        assert_eq!(offered("is:unread "), all);
        // Finished, or within quotes: nothing in the way, until it is asked for.
        for done in ["is:unread", "from:dana", "subject:\"is"] {
            assert!(offered(done).is_empty(), "{done}");
        }
        let next = tips_for("is:unread", true, &[]);
        assert!(next.len() == all.len() && next.iter().all(|tip| tip.next));
        assert!(tips_for("subject:\"is", true, &[]).is_empty());
        assert!(!tips_for("is", true, &[])[0].next);
        assert_eq!(offered("in:").len(), 2);
        assert_eq!(offered("in:wor").len(), 2);
        assert_eq!(offered("in:net").len(), 1);
    }

    #[test]
    fn a_tip_takes_the_place_of_the_word_at_the_cursor() {
        let put =
            |text: &str, cursor: usize, word: &str| put_in(text, cursor, word, false).unwrap();
        assert_eq!(put("", 0, "from:"), ("from:".into(), 5));
        assert_eq!(put("a -is:u", 7, "is:unread"), ("a -is:unread ".into(), 13));
        assert_eq!(put("is b", 2, "is:unread"), ("is:unread b".into(), 10));
        assert_eq!(put("é is", 5, "is:unread"), ("é is:unread ".into(), 13));
        let next = put_in("is:unread", 9, "from:", true).unwrap();
        assert_eq!(next, ("is:unread from:".into(), 15));
    }
}

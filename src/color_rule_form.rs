//! The full form of the colour rule sheet, drawn: the conditions or the search text, their
//! lists, and the preview. What it holds and does is in `color_rule_sheet.rs`.

use super::super::menus::{MENU_MARGIN, account_list};
use super::super::settings_window::{
    OptionState, label_width, list_field, list_field_width, list_left, list_place, list_size,
    option_row,
};
use super::*;

/// The least width of a condition's two lists and of its value: they go on to a second line
/// where the sheet has no room for all three. The lists are wider where a language's words
/// are (`columns`).
const LIST_W: f32 = 146.;
const VALUE_W: f32 = 180.;
/// A condition's controls: as tall as Settings' fields with a list.
pub(super) const FIELD_H: f32 = 30.;
/// The choice between the form and the search text, as Settings' segmented choices: an
/// option's height and text size, the gap between them, and the room around them.
const MODE_H: f32 = 22.;
const MODE_TEXT: f32 = 12.5;
const MODE_GAP: f32 = 2.;
const MODE_PAD: f32 = 2.;

impl Field {
    /// In the order they are offered.
    pub(super) const ALL: [Field; 6] = [
        Field::Domain,
        Field::Sender,
        Field::Subject,
        Field::Label,
        Field::Attachment,
        Field::Status,
    ];

    pub(super) fn name(self) -> SharedString {
        match self {
            Field::Domain => t!("color-rules-field-domain"),
            Field::Sender => t!("color-rules-field-sender"),
            Field::Subject => t!("color-rules-field-subject"),
            Field::Label => t!("color-rules-field-label"),
            Field::Attachment => t!("color-rules-field-attachment"),
            Field::Status => t!("color-rules-field-status"),
        }
    }

    /// How a condition on it matches (`Line::is`), in words.
    pub(super) fn how(self, is: bool) -> SharedString {
        match (self, is) {
            (Field::Subject, true) => t!("color-rules-contains"),
            (Field::Subject, false) => t!("color-rules-contains-not"),
            (Field::Attachment, true) => t!("color-rules-has"),
            (Field::Attachment, false) => t!("color-rules-has-none"),
            (Field::Status, true) => t!("color-rules-unread"),
            (Field::Status, false) => t!("color-rules-read"),
            (_, true) => t!("color-rules-is"),
            (_, false) => t!("color-rules-is-not"),
        }
    }
}

/// The widths of a condition's two lists, the same on every condition whatever each says, so
/// that they line up: for the longest words either can say.
fn columns(cx: &App) -> (f32, f32) {
    let how = Field::ALL.map(|field| [true, false].map(|is| field.how(is)));
    let wide = |words: &[SharedString]| list_field_width(words, cx).max(LIST_W);
    (wide(&Field::ALL.map(Field::name)), wide(how.as_flattened()))
}

impl Nimbra {
    /// The form or the search text.
    pub(super) fn rule_form_view(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        full: &Full,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if full.by_search {
            self.rule_search_view(t, sheet, full, cx)
        } else {
            self.rule_conditions_view(t, sheet, full, cx)
        }
    }

    /// The choice between the two, a segmented control as Settings' (`choice_named`): the
    /// highlight slides to the one picked.
    pub(super) fn rule_modes(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        full: &Full,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let modes = [t!("color-rules-form"), t!("color-rules-search")];
        let widths = [0, 1].map(|n| (label_width(cx, &modes[n], MODE_TEXT) + 22.).ceil());
        let spots = [(0., widths[0]), (widths[0] + MODE_GAP, widths[1])];
        let now = usize::from(full.by_search);
        let pill = div()
            .absolute()
            .top(dp(MODE_PAD))
            .h(dp(MODE_H))
            .rounded(dp(6.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.25 } else { 0.08 }),
                1.,
                3.,
                0.,
            )]);
        let pill = crate::ui::sliding_pill(
            pill,
            ("rule-sheet-mode-pill", now),
            MODE_PAD,
            spots[1 - now],
            spots[now],
            full.switched,
        );
        let hover = t.hover;
        let options = modes.into_iter().enumerate().map(|(n, words)| {
            let picked = n == now;
            div()
                .id(("rule-sheet-mode", n))
                .role(gpui::Role::RadioButton)
                .aria_label(words.clone())
                .aria_toggled(toggled(picked))
                .aria_position_in_set(n + 1)
                .aria_size_of_set(2)
                .when(picked, |d| {
                    d.stop(sheet.stops.get(Stop::Mode.id(), cx).round(6.), t)
                })
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(dp(widths[n]))
                .h(dp(MODE_H))
                .rounded(dp(6.))
                .cursor_pointer()
                .text_size(dp(MODE_TEXT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if picked { t.text } else { t.text2 })
                .when(!picked, |d| d.hover(move |s| s.bg(hover)))
                .child(words)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.rule_sheet_mode(n == 1, cx);
                    // On to typing.
                    let to = if n == 1 { Stop::Search } else { Stop::Mode };
                    this.rule_sheet_focus(to, window, cx);
                }))
        });
        let options: Vec<_> = options.collect();
        div()
            .id("rule-sheet-modes")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("color-rules-how-a11y"))
            .map(|d| self.rule_sheet_keys(d, Stop::Mode, cx))
            .relative()
            .flex()
            .flex_none()
            .gap(dp(MODE_GAP))
            .p(dp(MODE_PAD))
            .rounded(dp(8.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .child(pill)
            .children(options)
            .into_any_element()
    }

    /// The search text, and under it what it cannot do as a rule.
    fn rule_search_view(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        full: &Full,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = full.search.read(cx).text();
        let blank = text.trim().is_empty();
        let mut notes = Vec::new();
        let mut wrong = None;
        match &full.caveats {
            _ if blank => {}
            None => wrong = Some(t!("color-rules-search-unread")),
            // It colours nothing: there is no more to say of what it does colour.
            Some(caveats) if caveats.never => notes.push(t!("color-rules-search-never")),
            Some(caveats) => {
                if text == full.written {
                    notes.push(t!("color-rules-search-looser"));
                }
                if caveats.later {
                    notes.push(t!("color-rules-search-later"));
                }
                if caveats.partial {
                    notes.push(t!("color-rules-search-partial"));
                }
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .child(meta(t!("color-rules-same-syntax"), t.text3))
            .child(
                div()
                    .relative()
                    .font_family(crate::theme::MONO)
                    // A press in it offers what to type again.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.rule_tips_set(Some(Tips::asked()), cx);
                            // Anywhere else in the sheet closes them.
                            cx.stop_propagation();
                        }),
                    )
                    .child(self.rule_sheet_input(t, sheet, Stop::Search, &full.search, 36., cx))
                    .child(note_place(full.search_place.clone())),
            )
            .children(wrong.map(|words| rule_error("rule-search-wrong", words, t)))
            .children(
                notes
                    .into_iter()
                    .enumerate()
                    .map(|(n, words)| rule_note(("rule-search-note", n), words, t)),
            )
            .into_any_element()
    }

    /// The conditions, and the button for one more.
    fn rule_conditions_view(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        full: &Full,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let columns = columns(cx);
        let lines: Vec<_> = full
            .lines
            .iter()
            .enumerate()
            .map(|(n, line)| self.rule_line_view(t, sheet, full, (n + 1, line), columns, cx))
            .collect();
        let words = t!("color-rules-add-condition");
        let add = button(t, ButtonKind::Secondary, &words, None)
            // Its glyph, the last child, goes first.
            .flex_row_reverse()
            .flex_1()
            .justify_center()
            .child(icon("plus", 14., t.text))
            .id("rule-sheet-add-condition")
            .a11y_button(words)
            .map(|d| self.rule_sheet_keys(d, Stop::AddCondition, cx))
            .stop(sheet.stops.get(Stop::AddCondition.id(), cx).round(9.), t)
            .press_soft()
            .on_click(cx.listener(|this, _, window, cx| {
                this.rule_sheet_add_condition(window, cx);
            }));
        // As wide as the conditions above it, whatever its words are in each language.
        let add = div().w_full().flex().child(add);
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(dp(8.))
            .child(
                meta(t!("color-rules-all"), t.text3)
                    .id("rule-sheet-all")
                    .role(gpui::Role::Label)
                    .aria_label(t!("color-rules-all")),
            )
            .children(lines)
            .child(add)
            .into_any_element()
    }

    /// The condition `line`, the `n`th: its two lists, its value and the button that removes
    /// it, and why it cannot be kept, if it cannot.
    fn rule_line_view(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        full: &Full,
        (n, line): (usize, &Line),
        (field_w, how_w): (f32, f32),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = line.id;
        let field = self.rule_combo(
            t,
            sheet,
            full,
            Stop::Field(id),
            t!("color-rules-field-a11y"),
            Some(line.field.name()),
            cx,
        );
        let how = self.rule_combo(
            t,
            sheet,
            full,
            Stop::Match(id),
            t!("color-rules-match-a11y"),
            Some(line.field.how(line.is)),
            cx,
        );
        let stop = Stop::Value(id);
        let value = match line.field {
            field if !field.has_value() => None,
            Field::Label => {
                let chosen = (!line.label.is_empty()).then(|| line.label.clone().into());
                let name = line.field.name();
                Some(self.rule_combo(t, sheet, full, stop, name, chosen, cx))
            }
            _ => Some(self.rule_sheet_input(t, sheet, stop, &line.text, FIELD_H, cx)),
        };
        // Framed as the fields beside it: the row ends where the button under it does.
        let remove = crate::ui::icon_button(t, "trash")
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .id(Stop::Remove(id).id())
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, t!("color-rules-remove", n = n), "")
            .map(|d| self.rule_sheet_keys(d, Stop::Remove(id), cx))
            .stop(sheet.stops.get(Stop::Remove(id).id(), cx), t)
            .press(t)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.rule_sheet_remove(id, window, cx);
            }));
        let wrong = match line.field {
            Field::Sender => Some(t!("color-rules-not-an-address")),
            Field::Domain => Some(t!("color-rules-not-a-domain")),
            _ => None,
        }
        .filter(|_| {
            let blank = line.text.read(cx).text().trim().is_empty();
            !blank && !line.condition(cx).is_some_and(|c| c.can_match())
        });
        div()
            .id(("rule-sheet-condition", id))
            .role(gpui::Role::Group)
            .aria_label(t!("color-rules-condition-a11y", n = n))
            .w_full()
            .flex()
            .flex_col()
            .gap(dp(4.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(6.))
                    .child(div().w(dp(field_w)).max_w_full().child(field))
                    .child(div().w(dp(how_w)).max_w_full().child(how))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w(dp(VALUE_W))
                            .items_center()
                            .gap(dp(6.))
                            .child(div().flex_1().min_w(dp(0.)).children(value))
                            .child(remove),
                    ),
            )
            .children(wrong.map(|words| rule_error(("rule-sheet-wrong", id), words, t)))
            .into_any_element()
    }

    /// A field with a list, as Settings has them: what is picked (`None` for no label yet)
    /// and a chevron.
    #[allow(clippy::too_many_arguments)]
    fn rule_combo(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        full: &Full,
        stop: Stop,
        name: SharedString,
        picked: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let empty = picked.is_none() && full.labels.is_empty();
        let words = picked.clone().unwrap_or_else(|| match empty {
            true => t!("color-rules-no-labels"),
            false => t!("color-rules-choose-label"),
        });
        let place = full.places.borrow_mut().entry(stop).or_default().clone();
        let shown = div().flex_1().min_w(dp(0.)).truncate().child(words.clone());
        let keys = sheet.stops.get(stop.id(), cx);
        list_field(t, stop.id(), keys, shown, place)
            .aria_label(name)
            .aria_value(words)
            .aria_expanded(full.list.as_ref().is_some_and(|list| list.of == stop))
            .aria_disabled(empty)
            .map(|d| self.rule_sheet_keys(d, stop, cx))
            .text_color(if picked.is_some() { t.text } else { t.text3 })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.rule_list_open(stop, window, cx);
            }))
            .into_any_element()
    }

    /// The open list, over the window: under its field, or over it where there is more room.
    /// A click beside it closes only the list.
    pub(super) fn rule_list_view(
        &self,
        t: &Theme,
        sheet: &RuleSheet,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let list = sheet.full.as_ref()?.list.as_ref()?;
        let name = match list.of {
            Stop::Field(_) => t!("color-rules-field-a11y"),
            Stop::Match(_) => t!("color-rules-match-a11y"),
            _ => t!("color-rules-field-label"),
        };
        let (left, bottom, width, height) = list.field;
        let names = list.options.iter().map(|words| words.as_ref());
        let (width, tall) = list_size(names, list.options.len(), width, cx);
        let width = width.min(list.window.0 - 2. * SHEET_MARGIN);
        let (top, tall) = list_place((bottom - height, bottom), tall, (0., list.window.1));
        let left = list_left(left, width, (0., list.window.0));
        let marked = crate::ui::keyboard_focus().then_some(list.at);
        let count = list.options.len();
        let options: Vec<_> = list
            .options
            .iter()
            .enumerate()
            .map(|(i, words)| {
                let state = OptionState {
                    picked: list.picked == Some(i),
                    at: i == list.at,
                    marked: marked == Some(i),
                };
                let shown = div().flex_1().min_w(dp(0.)).truncate().child(words.clone());
                let shown = [shown.into_any_element()];
                option_row(t, ("rule-list-option", i), words.clone(), state, shown)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    .own_press()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.rule_list_choose(i, window, cx);
                    }))
            })
            .collect();
        let card = account_list(t, &list.scroll, options)
            .id("rule-list")
            .role(gpui::Role::ListBox)
            .aria_label(name)
            // Settings' keys for a list, and Tab, which goes on from its field.
            .key_context("SettingsList RuleSheetStop")
            .track_focus(&list.focus)
            .on_action(cx.listener(|this, _: &ListUp, _, cx| this.rule_list_step(-1, cx)))
            .on_action(cx.listener(|this, _: &ListDown, _, cx| this.rule_list_step(1, cx)))
            .on_action(cx.listener({
                let at = list.at;
                move |this, _: &ListChoose, window, cx| this.rule_list_choose(at, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                this.rule_list_close(window, cx);
            }))
            .on_action(cx.listener(|this, _: &RuleSheetNext, window, cx| {
                if let Some(of) = this.rule_list_close(window, cx) {
                    this.rule_sheet_step(of, 1, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &RuleSheetPrev, window, cx| {
                if let Some(of) = this.rule_list_close(window, cx) {
                    this.rule_sheet_step(of, -1, window, cx);
                }
            }));
        Some(
            div()
                .id("rule-list-outside")
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        this.rule_list_close(window, cx);
                    }),
                )
                .child(
                    gpui::anchored()
                        .position(gpui::point(
                            to_screen(left - MENU_MARGIN),
                            to_screen(top - MENU_MARGIN),
                        ))
                        .child(
                            div()
                                .w(dp(width + 2. * MENU_MARGIN))
                                .h(dp(tall + 2. * MENU_MARGIN))
                                .child(card),
                        ),
                )
                .into_any_element(),
        )
    }
}

/// The rows of the list the rule would colour, in `tint`, or that there are none.
pub(super) fn rule_preview(t: &Theme, full: &Full, tint: Tint) -> AnyElement {
    // Untinted in a Windows contrast theme, as the list is.
    let tinted = t.tinted(tint).unwrap_or(*t);
    let rows = full.preview.iter().enumerate().map(|(n, row)| {
        let words = [&*row.who, &*row.subject];
        div()
            .id(("rule-sheet-preview", n))
            .role(gpui::Role::ListItem)
            .aria_label(crate::a11y::spoken_join(words))
            .flex()
            .flex_col()
            .px(dp(10.))
            .py(dp(7.))
            .rounded(dp(8.))
            .bg(tinted.surface)
            .text_color(tinted.text)
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(row.who.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap(dp(6.))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .max_w_full()
                            .truncate()
                            .child(row.subject.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate()
                            .text_color(tinted.text3)
                            .child(row.snippet.clone()),
                    ),
            )
    });
    let rows = if full.preview.is_empty() {
        rule_note("rule-sheet-preview-none", t!("color-rules-preview-none"), t).into_any_element()
    } else {
        div()
            .id("rule-sheet-previews")
            .role(gpui::Role::List)
            .aria_label(t!("color-rules-preview"))
            .flex()
            .flex_col()
            .gap(dp(4.))
            .children(rows)
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(dp(6.))
        .child(meta(t!("color-rules-preview"), t.text3))
        .child(rows)
        .into_any_element()
}

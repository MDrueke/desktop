//! A reply's address fields folded into one row that names who it goes to, so the message
//! has the room. A press on the row or its arrow opens the fields, and so does the keyboard
//! on its way to one of them.

use super::composer::{Composer, Field, PillNext, PillOpen, PillPrev, Stop};
use super::*;

impl Nimbra {
    /// Folds a reply's address fields into one row, with the keyboard in the message. What
    /// was typed in them becomes pills first, so the row names everyone.
    pub(super) fn fold_recipients(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let fields = [Field::To, Field::Cc, Field::Bcc];
        for field in fields {
            composer.chipify(field, true, cx);
        }
        composer.suggest = None;
        // Invalid text left un-chipified in To, Cc or Bcc stays visible so it can be fixed
        // instead of disappearing behind the folded row.
        if let Some(leftover) = fields.into_iter().find(|field| {
            composer
                .input(*field)
                .is_some_and(|input| !input.read(cx).text().trim().is_empty())
        }) {
            return self.focus_field(leftover, None, cx);
        }
        // To nobody, the row would have no one to name.
        if composer.chips[0].is_empty() {
            return self.focus_field(Field::To, None, cx);
        }
        composer.folded = true;
        self.focus_field(Field::Line(0), None, cx)
    }
}

/// The row that stands in for the fields: who is in To, Cc and Bcc, and how many in all, as
/// a narrow pane cuts the addresses short.
pub(super) fn folded_recipients(
    t: &Theme,
    composer: &Composer,
    label_width: f32,
    cx: &Context<Nimbra>,
) -> AnyElement {
    let fields: Vec<(SharedString, String)> = [
        (Field::To, t!("compose-to")),
        (Field::Cc, t!("compose-cc")),
        (Field::Bcc, t!("compose-bcc")),
    ]
    .into_iter()
    .map(|(field, label)| (label, composer.recipients(field, cx)))
    .filter(|(_, people)| !people.is_empty())
    .collect();
    let count: usize = composer.chips.iter().map(Vec::len).sum();
    let spoken = composer.listening.then(|| {
        crate::a11y::spoken_sentences(
            fields
                .iter()
                .map(|(label, people)| crate::a11y::spoken_join([label.as_ref(), people.as_str()])),
        )
    });
    let hover = t.hover;
    let focus = composer.recipients_pill.clone();
    let this = cx.weak_entity();
    div()
        .id("compose-recipients")
        .debug_selector(|| "compose-recipients".into())
        .accessibility_id("compose-recipients")
        .role(gpui::Role::Button)
        .when_some(spoken, |d, spoken| d.aria_label(spoken))
        .aria_expanded(false)
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, _, cx| {
            this.update(cx, |this, cx| this.focus_field(Field::To, None, cx))
                .ok();
        })
        .relative()
        .track_focus(&focus)
        .key_context("ComposePill")
        .child(super::keyboard_menus::focus_ring(focus, 7., t.focus))
        .on_action(cx.listener(|this, _: &PillOpen, _, cx| this.focus_field(Field::To, None, cx)))
        .on_action(
            cx.listener(|this, _: &PillNext, _, cx| this.step_stop(Stop::Recipients, 1, true, cx)),
        )
        .on_action(
            cx.listener(|this, _: &PillPrev, _, cx| this.step_stop(Stop::Recipients, -1, true, cx)),
        )
        .flex()
        .min_w(dp(0.))
        .overflow_hidden()
        .items_center()
        .gap(dp(12.))
        .py(dp(3.))
        .rounded(dp(7.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .children(fields.into_iter().enumerate().map(|(i, (label, people))| {
            div()
                .flex()
                .min_w(dp(0.))
                .gap(dp(if i == 0 { 12. } else { 6. }))
                .child(
                    div()
                        .flex_none()
                        .when(i == 0, |d| d.w(dp(label_width)))
                        .text_color(t.text3)
                        .child(label),
                )
                .child(
                    div()
                        .min_w(dp(0.))
                        .truncate()
                        .text_size(dp(14.))
                        .text_color(t.text2)
                        .child(people),
                )
        }))
        .when(count > 1, |d| {
            d.child(
                div()
                    .flex_none()
                    .px(dp(6.))
                    .rounded_full()
                    .border_1()
                    .border_color(t.border)
                    .text_size(dp(12.))
                    .text_color(t.text3)
                    .child(count.to_string()),
            )
        })
        // On press, as the header's buttons: it is also where the card is dragged from.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.focus_field(Field::To, None, cx)
            }),
        )
        .into_any_element()
}

/// The arrow that opens a reply's address fields, or folds them again.
pub(super) fn fold_toggle(t: &Theme, composer: &Composer, cx: &Context<Nimbra>) -> AnyElement {
    let folded = composer.folded;
    let toggle = move |this: &mut Nimbra, cx: &mut Context<Nimbra>| {
        if folded {
            this.focus_field(Field::To, None, cx)
        } else {
            this.fold_recipients(cx)
        }
    };
    let label = if folded {
        t!("compose-show-addresses")
    } else {
        t!("compose-hide-addresses")
    };
    let focus = composer.fold_pill.clone();
    let this = cx.weak_entity();
    icon_button(t, if folded { "down" } else { "up" })
        .id("compose-fold")
        .debug_selector(|| "compose-fold".into())
        .accessibility_id("compose-fold")
        .relative()
        .flex_none()
        .track_focus(&focus)
        .key_context("ComposePill")
        .child(super::keyboard_menus::focus_ring(focus, 7., t.focus))
        .on_action(cx.listener(move |this, _: &PillOpen, _, cx| toggle(this, cx)))
        .on_action(cx.listener(|this, _: &PillNext, _, cx| this.step_stop(Stop::Fold, 1, true, cx)))
        .on_action(
            cx.listener(|this, _: &PillPrev, _, cx| this.step_stop(Stop::Fold, -1, true, cx)),
        )
        .press(t)
        .role(gpui::Role::Button)
        .labelled_tip(t.dark, label, "")
        .aria_expanded(!folded)
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, _, cx| {
            this.update(cx, |this, cx| toggle(this, cx)).ok();
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                toggle(this, cx)
            }),
        )
        .into_any_element()
}

//! A question asked with `Window::prompt`, drawn as the app's own dialogs on Windows and
//! Linux: Linux has none of its own, and GPUI's stand-in there looks like nothing else in
//! Nimbra. A Mac keeps its own alert. The first answer is the safe one: what
//! Return, Escape and a click beside the dialog give. Tab and the arrows move to the others,
//! which Return and Space then give. The buttons are a confirmation's
//! (`Nimbra::confirm_view`).

use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, MouseButton, PromptButton,
    PromptHandle, PromptLevel, PromptResponse, Render, RenderablePromptHandle, SharedString,
    Window, div, prelude::*,
};

use crate::a11y::Accessible as _;
use crate::app::title_text;
use crate::theme::{Theme, c};
use crate::ui::{ButtonKind, OwnPress as _, Press as _, button, dialog_buttons, dp, meta, shadow};

struct Question {
    title: SharedString,
    detail: Option<SharedString>,
    answers: Vec<SharedString>,
    /// The buttons', in the answers' order: the first has the keyboard as it opens.
    focus: Vec<FocusHandle>,
    _keys: gpui::Subscription,
}

/// Has the app draw its questions itself, off a Mac.
pub fn init(cx: &mut App) {
    if !cfg!(target_os = "macos") {
        cx.set_prompt_builder(ask);
    }
}

pub fn ask(
    _: PromptLevel,
    title: &str,
    detail: Option<&str>,
    answers: &[PromptButton],
    handle: PromptHandle,
    window: &mut Window,
    cx: &mut App,
) -> RenderablePromptHandle {
    let here = window.window_handle();
    let view = cx.new(|cx: &mut Context<Question>| Question {
        title: title.to_string().into(),
        detail: detail.map(|detail| detail.to_string().into()),
        answers: answers.iter().map(|a| a.label().clone()).collect(),
        focus: answers.iter().map(|_| cx.focus_handle()).collect(),
        // Every key is the question's, heard before the window's shortcuts: GPUI draws it
        // inside the window's own key contexts, so `E` would archive the mail behind it.
        _keys: {
            let this = cx.weak_entity();
            cx.intercept_keystrokes(move |event, window, cx| {
                if window.window_handle() != here {
                    return;
                }
                cx.stop_propagation();
                let keys = &event.keystroke;
                let (shift, held) = (keys.modifiers.shift, keys.modifiers);
                if held.control || held.alt || held.platform || held.function {
                    return;
                }
                this.update(cx, |this, cx| match (keys.key.as_str(), shift) {
                    ("escape", false) => cx.emit(PromptResponse(0)),
                    ("enter" | "space", false) => cx.emit(PromptResponse(this.on(window))),
                    ("tab", false) | ("right" | "down", false) => this.step(1, window, cx),
                    ("tab", true) | ("left" | "up", false) => {
                        this.step(this.focus.len().saturating_sub(1), window, cx)
                    }
                    _ => {}
                })
                .ok();
            })
        },
    });
    handle.with_view(view, window, cx)
}

impl Question {
    /// The answer the keyboard is on: the safe one until it moves.
    fn on(&self, window: &Window) -> usize {
        let on = self.focus.iter().position(|f| f.is_focused(window));
        on.unwrap_or(0)
    }

    /// Moves the keyboard `by` answers on, round to the first after the last.
    fn step(&mut self, by: usize, window: &mut Window, cx: &mut Context<Self>) {
        let next = (self.on(window) + by) % self.focus.len().max(1);
        if let Some(focus) = self.focus.get(next) {
            crate::ui::set_keyboard_focus(true);
            window.focus(focus, cx);
            cx.notify();
        }
    }
}

impl EventEmitter<PromptResponse> for Question {}

impl Focusable for Question {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus[0].clone()
    }
}

impl Render for Question {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        let t = Theme::of(crate::theme::shown_dark());
        let buttons = self.answers.iter().enumerate().map(|(ix, label)| {
            let safe = ix == 0;
            let kind = if safe {
                ButtonKind::Ghost
            } else {
                ButtonKind::Secondary
            };
            button(&t, kind, label, safe.then_some("esc"))
                .relative()
                .id(("question", ix))
                .track_focus(&self.focus[ix])
                .child(crate::app::focus_ring(self.focus[ix].clone(), 9., t.violet))
                .a11y_button(label.clone())
                .press_soft()
                .when(!safe, |d| d.text_color(t.rose))
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PromptResponse(ix))))
                .into_any_element()
        });
        div()
            .id("question-scrim")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, _, cx| cx.emit(PromptResponse(0))),
            )
            .child(
                div()
                    .id("question")
                    .role(gpui::Role::AlertDialog)
                    .aria_label(self.title.clone())
                    .when_some(self.detail.clone(), |d, detail| d.aria_description(detail))
                    .w(dp(400.))
                    // A narrow window: narrower, its buttons wrapping (`dialog_buttons`).
                    .max_w(gpui::relative(0.9))
                    .flex()
                    .flex_col()
                    .gap(dp(12.))
                    .p(dp(22.))
                    .rounded(dp(18.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(vec![shadow(
                        c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                        30.,
                        80.,
                        -10.,
                    )])
                    .own_press()
                    .child(title_text(&self.title, 18., t.text))
                    .children(self.detail.clone().map(|detail| meta(detail, t.text2)))
                    .child(dialog_buttons(None, buttons).pt(dp(6.))),
            )
    }
}

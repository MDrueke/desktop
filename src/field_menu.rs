//! A text field's right-click menu: Cut, Copy, Paste and Select All, as any field on the
//! system has. One for every `TextInput`, in whichever window it is (Settings, the composer,
//! the search). A pop-up window of its own, as the app's other menus are on macOS and
//! Windows, so a native view below the field (the composer's editor) never cuts it off. It
//! never takes the keyboard: the field keeps it, and what is picked is done there.

use super::*;
use crate::input::{Copy, Cut, Paste, SelectAll};

/// What the menu does, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldAct {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl FieldAct {
    pub(crate) const ALL: [FieldAct; 4] = [
        FieldAct::Cut,
        FieldAct::Copy,
        FieldAct::Paste,
        FieldAct::SelectAll,
    ];

    fn label(self) -> SharedString {
        match self {
            FieldAct::Cut => t!("menu-edit-cut"),
            FieldAct::Copy => t!("actions-menu-copy"),
            FieldAct::Paste => t!("menu-edit-paste"),
            FieldAct::SelectAll => t!("shortcuts-action-select-all"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            FieldAct::Cut => "scissors",
            FieldAct::Copy => "copy",
            FieldAct::Paste => "clipboard-paste",
            FieldAct::SelectAll => "file-text",
        }
    }

    fn action(self) -> Box<dyn gpui::Action> {
        match self {
            FieldAct::Cut => Box::new(Cut),
            FieldAct::Copy => Box::new(Copy),
            FieldAct::Paste => Box::new(Paste),
            FieldAct::SelectAll => Box::new(SelectAll),
        }
    }
}

/// The menu's window.
pub(crate) struct FieldMenu {
    /// The window the field is in, where a pick is done.
    field_window: gpui::AnyWindowHandle,
    /// Each item, and whether it can be picked now.
    items: [(FieldAct, bool); 4],
    /// Any key closes it, as a click elsewhere does.
    _keys: gpui::Subscription,
}

thread_local! {
    /// The menu open now: a new one closes it.
    static OPEN: std::cell::Cell<Option<gpui::WindowHandle<FieldMenu>>> =
        const { std::cell::Cell::new(None) };
}

/// Closes the menu, if one is open.
fn close(cx: &mut App) {
    if let Some(handle) = OPEN.take() {
        remove_popup(handle, cx);
    }
}

/// Opens the menu at `at` (where the pointer is, in `window`), for the field with the
/// keyboard there; `enabled` says which of `FieldAct::ALL` can be picked.
pub(crate) fn open(
    window: &mut Window,
    at: gpui::Point<gpui::Pixels>,
    enabled: [bool; 4],
    cx: &mut App,
) {
    close(cx);
    let items = std::array::from_fn(|i| (FieldAct::ALL[i], enabled[i]));
    let longest = FieldAct::ALL
        .iter()
        .map(|act| text_width(&act.label(), 13., crate::theme::SANS, cx))
        .fold(0., f32::max);
    let width = (longest + MENU_ROW_CHROME).ceil().max(160.);
    let height = FieldAct::ALL.len() as f32 * 32. + 14.;
    // At the pointer, inside the window.
    let viewport = window.viewport_size();
    let left = from_screen(at.x)
        .min(from_screen(viewport.width) - width - 8.)
        .max(8.);
    let top = from_screen(at.y)
        .min(from_screen(viewport.height) - height - 8.)
        .max(8.);
    let origin = window.bounds().origin;
    let bounds = gpui::Bounds::new(
        gpui::point(
            origin.x + to_screen(left - MENU_MARGIN),
            origin.y + to_screen(top - MENU_MARGIN),
        ),
        gpui::size(
            to_screen(width + 2. * MENU_MARGIN),
            to_screen(height + 2. * MENU_MARGIN),
        ),
    );
    let field_window = window.window_handle();
    let display_id = crate::popup::display_of(window, cx);
    let opened = crate::popup::open(cx, bounds, display_id, false, true, |window, cx| {
        cx.new(|cx| {
            crate::popup::close_on_outside_click(window, cx, MENU_MARGIN, |_, _, cx| close(cx));
            FieldMenu {
                field_window,
                items,
                _keys: cx.intercept_keystrokes(|event, _, cx| {
                    close(cx);
                    // Esc is the menu's; every other key still goes to the field.
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                    }
                }),
            }
        })
    });
    OPEN.set(opened.ok());
}

impl FieldMenu {
    fn pick(&mut self, act: FieldAct, cx: &mut Context<Self>) {
        close(cx);
        // The field has the keyboard in its window, so the action is its own.
        self.field_window
            .update(cx, |_, window, cx| {
                window.activate_window();
                window.dispatch_action(act.action(), cx);
            })
            .ok();
    }
}

impl Render for FieldMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        let t = Theme::of(crate::theme::shown_dark());
        let hover = t.hover;
        let count = self.items.len();
        let rows = self.items.iter().enumerate().map(|(i, &(act, on))| {
            let tint = if on { t.text2 } else { t.faint };
            div()
                .id(("field-menu-item", i))
                .role(gpui::Role::MenuItem)
                .aria_label(act.label())
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .when(!on, |d| d.aria_disabled(true))
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .px(dp(10.))
                .py(dp(7.))
                .rounded(dp(8.))
                .when(!on, |d| d.text_color(t.faint))
                .when(on, |d| {
                    d.press(&t)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(move |this, _, _, cx| this.pick(act, cx)))
                })
                .child(icon(act.icon(), 16., tint))
                .child(div().flex_1().child(act.label()))
        });
        div()
            .id("field-menu")
            .role(gpui::Role::Menu)
            .aria_label(t!("menu-edit"))
            .size_full()
            .p(dp(MENU_MARGIN))
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .p(dp(6.))
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(popup_shadows(&t))
                    .children(rows),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::TextInput;
    use gpui::{Modifiers, MouseButton, point, px};

    /// A right-click opens the menu with what can be done now, keeps the selection it was
    /// in, and what is picked is done in the field.
    #[gpui::test]
    fn right_click_offers_cut_copy_paste_and_select_all(cx: &mut gpui::TestAppContext) {
        cx.update(crate::input::bind_keys);
        let (input, cx) = cx.add_window_view(|window, cx| {
            let input = TextInput::new(cx, "", gpui::black(), gpui::black());
            input.focus_handle(cx).focus(window, cx);
            input
        });
        let text = |cx: &mut gpui::VisualTestContext| input.read_with(cx, |i, _| i.text());
        let menu = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            let handle = OPEN.get().expect("the menu is open");
            let items = handle.read_with(cx, |menu, _| menu.items.map(|(_, on)| on));
            (handle, items.unwrap())
        };
        cx.simulate_input("lunch");
        cx.simulate_keystrokes("secondary-a");
        cx.simulate_mouse_down(
            point(px(10.), px(12.)),
            MouseButton::Right,
            Modifiers::none(),
        );
        let (handle, items) = menu(cx);
        // Something is picked, so it cuts and copies; nothing is on the clipboard yet.
        assert_eq!(items, [true, true, false, true]);
        assert_eq!(input.read_with(cx, |i, _| i.cursor()), 5);
        handle
            .update(cx, |menu, _, cx| menu.pick(FieldAct::Copy, cx))
            .unwrap();
        cx.run_until_parked();
        let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|i| i.text()));
        assert_eq!(copied.as_deref(), Some("lunch"));
        // At the end, with nothing picked: only Paste and Select all.
        cx.simulate_keystrokes("end");
        cx.simulate_mouse_down(
            point(px(200.), px(12.)),
            MouseButton::Right,
            Modifiers::none(),
        );
        let (handle, items) = menu(cx);
        assert_eq!(items, [false, false, true, true]);
        handle
            .update(cx, |menu, _, cx| menu.pick(FieldAct::Paste, cx))
            .unwrap();
        cx.run_until_parked();
        assert_eq!(text(cx), "lunchlunch");
        // A key closes it.
        for key in ["escape", "end"] {
            cx.simulate_mouse_down(
                point(px(200.), px(12.)),
                MouseButton::Right,
                Modifiers::none(),
            );
            menu(cx);
            cx.simulate_keystrokes(key);
            assert!(OPEN.get().is_none(), "{key}");
        }
    }
}

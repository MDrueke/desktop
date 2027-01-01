//! The window's own frame on Wayland, where the desktop may draw none. Nimbra asks for the
//! desktop's title bar (server-side decorations, GPUI's default); KDE, Hyprland and sway
//! give it, but GNOME has none to give, and GPUI then leaves the frame to the app
//! (`Decorations::Client`). There, each window:
//!
//! - moves when its top bar is dragged (`title_press`, from the bars' `drag_or_zoom`), once
//!   the pointer has gone a few points: Wayland's move starts at once and takes the
//!   pointer, so a click on a button in the bar would have been lost to it. A double click
//!   maximizes or restores it, and a right click opens the desktop's window menu;
//! - resizes from a thin band along its edges, unless maximized or tiled to that edge;
//! - has the window's buttons at the right end of its top bar (`frame`): the ones GNOME's
//!   `button-layout` names, in its order (`set_layout`), or Close alone;
//! - stands apart from what is under it (`window`): a hairline around it and a soft shadow
//!   in a margin of its surface the desktop is told is not the window (GPUI's client
//!   inset), where it also resizes from. GPUI clips only to rectangles, so its corners are
//!   square.
//!
//! On X11 and macOS, and on Wayland with the desktop's title bar, none of this is drawn.
//! `frame` also counts the presses in the app's windows (`presses`): on Wayland a pop-up can
//! see no pointer but its own, so it learns of a click in the window under it this way.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use gpui::{
    AnyElement, AnyWindowHandle, CursorStyle, Decorations, Div, Hitbox, HitboxBehavior,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, ResizeEdge, SharedString, Stateful, StatefulInteractiveElement,
    Styled, Window, canvas, div, point, px,
};

use gpui::prelude::FluentBuilder;

use crate::a11y::Accessible as _;
use crate::theme::Theme;
use crate::ui::{OwnPress, dp, icon, to_screen};

/// How far in from the window's edge a press resizes it (points); twice that at a corner.
const EDGE: f32 = 6.;

/// How far the pointer goes, held down on the top bar, before the window moves (points).
const DRAG: f32 = 4.;

/// How far a window's shadow reaches past its edge, where the frame is the app's: the
/// margin of its surface around the window (points), which resizes it too.
const SHADOW: f32 = 12.;

/// The window's buttons: their size, the space between them, their distance from the
/// window's right edge, and the room kept clear before them, so the app's own controls
/// (the reader's previous and next thread) are never taken for them (design points).
const BUTTON: f32 = 28.;
const BUTTON_GAP: f32 = 4.;
const BUTTON_RIGHT: f32 = 10.;
const BUTTON_CLEAR: f32 = 14.;

/// A button the frame can draw, as GNOME names it in `button-layout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Minimize,
    Maximize,
    Close,
}

/// The buttons the desktop asks for (`set_layout`), or none read yet.
static LAYOUT: Mutex<Option<Vec<Button>>> = Mutex::new(None);

thread_local! {
    /// Presses in the app's windows, counted (`presses`).
    static PRESSES: Cell<u64> = const { Cell::new(0) };
    /// The top bar held down: in which window and where, until it moves far enough.
    static HELD: Cell<Option<(AnyWindowHandle, Point<Pixels>)>> = const { Cell::new(None) };
    /// The app draws its windows' frames (the desktop gives none): the same for all of them.
    static DRAWN: Cell<bool> = const { Cell::new(false) };
    /// Each window's margin (`window`) at its left, top, right and bottom: where its
    /// surface reaches past the window.
    static MARGINS: RefCell<HashMap<AnyWindowHandle, [Pixels; 4]>> = RefCell::new(HashMap::new());
}

#[cfg(test)]
thread_local! {
    /// Tests of GNOME's way: windows in a frame of the app's, with its margin (`window`).
    pub static FRAMED: Cell<bool> = const { Cell::new(false) };
}

/// The frame to ask the desktop for: its own (GPUI's default), or in a debug build with
/// `NIMBRA_CSD=1` the app's, to try GNOME's frame on a desktop that would draw one.
pub fn requested() -> Option<gpui::WindowDecorations> {
    (cfg!(debug_assertions) && std::env::var_os("NIMBRA_CSD").is_some_and(|v| v == "1"))
        .then_some(gpui::WindowDecorations::Client)
}

/// Whether `window`'s frame is the app's to draw.
fn drawn_here(window: &Window) -> bool {
    crate::session::wayland() && matches!(window.window_decorations(), Decorations::Client { .. })
}

/// The width the top bar keeps clear at its right end for the window's buttons (design
/// points): none where the desktop draws the frame.
pub fn reserve() -> f32 {
    if DRAWN.get() {
        width(buttons().len())
    } else {
        0.
    }
}

/// The room `count` buttons take at the top bar's right end, with the clear space before
/// them.
fn width(count: usize) -> f32 {
    if count == 0 {
        return 0.;
    }
    let count = count as f32;
    count * BUTTON + (count - 1.) * BUTTON_GAP + BUTTON_RIGHT + BUTTON_CLEAR
}

/// The buttons to draw: Close alone until the desktop says otherwise.
fn buttons() -> Vec<Button> {
    LAYOUT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .unwrap_or_else(|| vec![Button::Close])
}

/// Takes in GNOME's `button-layout` (from the Settings portal). Whether the buttons
/// changed.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn set_layout(layout: &str) -> bool {
    let buttons = Some(parse_layout(layout));
    let mut held = LAYOUT.lock().unwrap_or_else(PoisonError::into_inner);
    let changed = *held != buttons;
    *held = buttons;
    changed
}

/// The buttons in a `button-layout` such as `appmenu:close` or `:minimize,maximize,close`
/// (left of the colon, then right), in the order they go from left to right at the top
/// bar's right end. Names the frame has no button for (appmenu, icon, spacer) are skipped.
/// The left end of each window's top bar holds its own controls (the sidebar's, a title),
/// so buttons placed on the left come to the right too, mirrored: the one at the window's
/// edge stays at its edge.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn parse_layout(layout: &str) -> Vec<Button> {
    let (left, right) = layout.split_once(':').unwrap_or(("", layout));
    let named = |side: &str| -> Vec<Button> {
        side.split(',')
            .filter_map(|name| match name.trim() {
                "minimize" => Some(Button::Minimize),
                "maximize" => Some(Button::Maximize),
                "close" => Some(Button::Close),
                _ => None,
            })
            .collect()
    };
    let mut buttons = Vec::new();
    for button in named(right)
        .into_iter()
        .chain(named(left).into_iter().rev())
    {
        if !buttons.contains(&button) {
            buttons.push(button);
        }
    }
    buttons
}

/// How many presses the app's windows have had (Wayland; 0 elsewhere).
pub fn presses() -> u64 {
    PRESSES.get()
}

/// A press on a window's top bar. True when the app's frame took it: a double click
/// maximizes or restores the window, one press waits to see if it becomes a drag.
pub fn title_press(event: &MouseDownEvent, window: &mut Window) -> bool {
    if !drawn_here(window) {
        return false;
    }
    if event.click_count == 2 {
        HELD.set(None);
        window.zoom_window();
    } else {
        HELD.set(Some((window.window_handle(), event.position)));
    }
    true
}

/// A right click on a window's top bar: the desktop's window menu, where the app draws the
/// frame.
pub fn title_menu(event: &MouseDownEvent, window: &mut Window) {
    if drawn_here(window) {
        window.show_window_menu(event.position);
    }
}

/// `window`'s margin at its left and top, where the frame is the app's: a pop-up placed by
/// a point in what it draws is placed from the window's edge, that much further in.
pub fn margin(window: AnyWindowHandle) -> Point<Pixels> {
    let [left, top, _, _] = margins(window);
    point(left, top)
}

fn margins(window: AnyWindowHandle) -> [Pixels; 4] {
    MARGINS.with_borrow(|margins| margins.get(&window).copied().unwrap_or_default())
}

/// The size of what `window` draws its content in: its surface (`viewport_size`) without
/// the frame's margin. What layout goes by.
pub fn content_size(window: &Window) -> gpui::Size<Pixels> {
    let [left, top, right, bottom] = margins(window.window_handle());
    let size = window.viewport_size();
    gpui::size(
        (size.width - left - right).max(px(0.)),
        (size.height - top - bottom).max(px(0.)),
    )
}

/// Where `window` draws its content in its surface: in from the frame's margin. The pointer
/// and a drawn button's bounds are in the surface's points; what is drawn is placed from
/// this origin.
pub fn content_area(window: &Window) -> gpui::Bounds<Pixels> {
    gpui::Bounds::new(margin(window.window_handle()), content_size(window))
}

/// `window`'s bounds (`Window::bounds`) as big as what it draws its content in
/// (`content_size`).
pub fn content_bounds(window: &Window) -> gpui::Bounds<Pixels> {
    let mut bounds = window.bounds();
    bounds.size = content_size(window);
    bounds
}

/// A window's whole content (`content`, its root), in its frame. Where the frame is the
/// app's (GNOME), the window is drawn that far in from its surface's edges (`SHADOW`, none
/// along an edge it is maximized or tiled to), with a shadow in that margin and a hairline
/// around it, so it stands apart from a window of the same colours under it. Anywhere else
/// the content as it is.
pub fn window(window: &mut Window, t: &Theme, content: impl IntoElement) -> AnyElement {
    // Every window with a frame comes here once a frame: a screen reader on for it is
    // noted, for the builders with no window at hand (`a11y::listening`).
    crate::a11y::note_listening(window);
    let handle = window.window_handle();
    let tiling = match window.window_decorations() {
        #[cfg(test)]
        _ if FRAMED.get() => gpui::Tiling::default(),
        Decorations::Client { tiling } if crate::session::wayland() => tiling,
        _ => {
            MARGINS.with_borrow_mut(|margins| margins.remove(&handle));
            return content.into_any_element();
        }
    };
    let open = !window.is_maximized() && !window.is_fullscreen();
    let side = |tiled: bool| if open && !tiled { SHADOW } else { 0. };
    let (left, right, top, bottom) = (
        side(tiling.left),
        side(tiling.right),
        side(tiling.top),
        side(tiling.bottom),
    );
    // GPUI keeps the window at the size it opened at, its surface that much bigger.
    window.set_client_inset(to_screen(if open { SHADOW } else { 0. }));
    MARGINS.with_borrow_mut(|margins| {
        margins.insert(handle, [left, top, right, bottom].map(to_screen))
    });
    div()
        .size_full()
        .pl(dp(left))
        .pr(dp(right))
        .pt(dp(top))
        .pb(dp(bottom))
        .child(
            div()
                .relative()
                .size_full()
                .when(open, |d| {
                    d.shadow(vec![
                        crate::ui::shadow(gpui::black().opacity(0.28), 2., 10., 0.),
                        crate::ui::shadow(gpui::black().opacity(0.12), 0., 2., 0.),
                    ])
                })
                .child(content)
                // Over the content, which paints to its edges.
                .when(open, |d| {
                    d.child(
                        div()
                            .absolute()
                            .inset_0()
                            .border_1()
                            .border_color(t.border_strong),
                    )
                }),
        )
        .into_any_element()
}

/// What a window draws over everything else on Wayland: the edges to resize it by and its
/// close button where the frame is the app's, and the count of its presses in any case.
/// Nothing elsewhere. Its last child, so the edges are above the rest. `close` is what its
/// close button does; with `band`, a press along the window's top (as tall as the main
/// window's top bar) is taken as one on a title bar, for a window with no bar of its own
/// that calls `title_press` (Settings, the shortcuts).
pub fn frame(
    window: &Window,
    t: &Theme,
    band: bool,
    close: impl Fn(&mut Window, &mut gpui::App) + 'static,
) -> Option<AnyElement> {
    if !crate::session::wayland() {
        return None;
    }
    let drawn = drawn_here(window);
    DRAWN.set(drawn);
    let edges = canvas(
        move |bounds, window, _| {
            if !drawn {
                return Vec::new();
            }
            let Decorations::Client { tiling } = window.window_decorations() else {
                return Vec::new();
            };
            if window.is_maximized() || window.is_fullscreen() {
                return Vec::new();
            }
            // A corner reaches as far along each edge, and out over the margin too.
            let (e, c) = (
                px(EDGE),
                px(2. * EDGE) + window.client_inset().unwrap_or_default(),
            );
            // Out over the shadow's margin too, where there is one (`window`).
            let out = window.client_inset().unwrap_or_default();
            let out = |tiled: bool| if tiled { px(0.) } else { out };
            let left = bounds.origin.x - out(tiling.left);
            let top = bounds.origin.y - out(tiling.top);
            let right = bounds.right() + out(tiling.right);
            let bottom = bounds.bottom() + out(tiling.bottom);
            let rect = |x0: Pixels, y0: Pixels, x1: Pixels, y1: Pixels| {
                gpui::Bounds::from_corners(point(x0, y0), point(x1, y1))
            };
            let mut parts = Vec::new();
            let mut add = |edge: ResizeEdge, open: bool, area: gpui::Bounds<Pixels>| {
                if open {
                    parts.push((edge, window.insert_hitbox(area, HitboxBehavior::Normal)));
                }
            };
            add(
                ResizeEdge::Top,
                !tiling.top,
                rect(left + c, top, right - c, top + e),
            );
            add(
                ResizeEdge::Bottom,
                !tiling.bottom,
                rect(left + c, bottom - e, right - c, bottom),
            );
            add(
                ResizeEdge::Left,
                !tiling.left,
                rect(left, top + c, left + e, bottom - c),
            );
            add(
                ResizeEdge::Right,
                !tiling.right,
                rect(right - e, top + c, right, bottom - c),
            );
            add(
                ResizeEdge::TopLeft,
                !tiling.top && !tiling.left,
                rect(left, top, left + c, top + c),
            );
            add(
                ResizeEdge::TopRight,
                !tiling.top && !tiling.right,
                rect(right - c, top, right, top + c),
            );
            add(
                ResizeEdge::BottomLeft,
                !tiling.bottom && !tiling.left,
                rect(left, bottom - c, left + c, bottom),
            );
            add(
                ResizeEdge::BottomRight,
                !tiling.bottom && !tiling.right,
                rect(right - c, bottom - c, right, bottom),
            );
            parts
        },
        move |_, parts: Vec<(ResizeEdge, Hitbox)>, window, _| {
            for (edge, hitbox) in &parts {
                window.set_cursor_style(cursor(*edge), hitbox);
            }
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                PRESSES.set(PRESSES.get() + 1);
                if event.button != MouseButton::Left {
                    return;
                }
                if let Some((edge, _)) = parts.iter().find(|(_, hitbox)| hitbox.is_hovered(window))
                {
                    HELD.set(None);
                    window.start_window_resize(*edge);
                    cx.stop_propagation();
                }
            });
            if drawn && band {
                window.on_mouse_event(|event: &MouseDownEvent, phase, window, _| {
                    let bar = crate::ui::to_screen(crate::ui::top_bar());
                    if phase.bubble() && event.button == MouseButton::Left && event.position.y < bar
                    {
                        title_press(event, window);
                    }
                });
            }
            window.on_mouse_event(|event: &MouseMoveEvent, phase, window, _| {
                if !phase.bubble() {
                    return;
                }
                let Some((held_in, from)) = HELD.get() else {
                    return;
                };
                if held_in != window.window_handle()
                    || event.pressed_button != Some(MouseButton::Left)
                {
                    HELD.set(None);
                    return;
                }
                let moved = event.position - from;
                if f32::from(moved.x).hypot(f32::from(moved.y)) >= DRAG {
                    HELD.set(None);
                    window.start_window_move();
                }
            });
            window.on_mouse_event(|_: &MouseUpEvent, _, _, _| HELD.set(None));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let buttons = drawn.then(|| {
        div()
            .absolute()
            .top(dp((crate::ui::top_bar() - BUTTON) / 2.))
            .right(dp(BUTTON_RIGHT))
            .flex()
            .gap(dp(BUTTON_GAP))
            .children(buttons().into_iter().map({
                let close = Rc::new(close);
                let maximized = window.is_maximized();
                move |button| match button {
                    Button::Minimize => window_button(
                        t,
                        "window-minimize",
                        "minus",
                        t!("menu-window-button-minimize"),
                        |window, _| window.minimize_window(),
                    ),
                    Button::Maximize => {
                        let (glyph, name) = if maximized {
                            ("copy", t!("menu-window-button-restore"))
                        } else {
                            ("square", t!("menu-window-button-maximize"))
                        };
                        window_button(t, "window-maximize", glyph, name, |window, _| {
                            window.zoom_window()
                        })
                    }
                    Button::Close => {
                        let close = close.clone();
                        window_button(
                            t,
                            "window-close",
                            "x",
                            t!("menu-window-close-window"),
                            move |window, cx| close(window, cx),
                        )
                    }
                }
            }))
    });
    Some(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(edges)
            .children(buttons)
            .into_any_element(),
    )
}

/// One of the window's buttons: round, its glyph in the secondary text color, and its
/// name as a tooltip and for a screen reader.
fn window_button(
    t: &Theme,
    id: &'static str,
    glyph: &str,
    name: SharedString,
    press: impl Fn(&mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let hover = t.hover;
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(dp(BUTTON))
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .role(gpui::Role::Button)
        .labelled_tip(t.dark, name, "")
        .own_press()
        .on_click(move |_, window, cx| press(window, cx))
        .child(icon(glyph, 15., t.text2))
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

#[cfg(test)]
mod tests {
    use super::Button::{Close, Maximize, Minimize};
    use super::*;

    #[test]
    fn layout_takes_the_right_side_in_order() {
        assert_eq!(
            parse_layout(":minimize,maximize,close"),
            [Minimize, Maximize, Close]
        );
        assert_eq!(parse_layout("appmenu:close"), [Close]);
        assert_eq!(parse_layout("close,maximize"), [Close, Maximize]);
    }

    #[test]
    fn layout_skips_what_has_no_button() {
        assert_eq!(
            parse_layout("icon,appmenu:spacer,minimize, close ,menu"),
            [Minimize, Close]
        );
        assert_eq!(parse_layout("appmenu:"), []);
        assert_eq!(parse_layout(""), []);
    }

    #[test]
    fn layout_mirrors_the_left_side_to_the_right() {
        assert_eq!(
            parse_layout("close,minimize,maximize:"),
            [Maximize, Minimize, Close]
        );
        assert_eq!(
            parse_layout("close:minimize,maximize"),
            [Minimize, Maximize, Close]
        );
        assert_eq!(parse_layout("close:close,maximize"), [Close, Maximize]);
    }

    #[test]
    fn width_keeps_room_for_each_button() {
        assert_eq!(width(0), 0.);
        assert_eq!(width(1), BUTTON + BUTTON_RIGHT + BUTTON_CLEAR);
        assert_eq!(
            width(3),
            3. * BUTTON + 2. * BUTTON_GAP + BUTTON_RIGHT + BUTTON_CLEAR
        );
    }
}

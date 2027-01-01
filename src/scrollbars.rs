//! Scroll bars (Settings › Appearance › Show scroll bars): off unless turned on, then a thin
//! bar at the right edge of every list and conversation that scrolls, as tall as the part
//! shown and dragged to scroll. Only the desktop app's: kept in `scrollbars.json` in the
//! data folder.
//!
//! GPUI draws no scroll bar of its own: `bar` is put right after a scrolling element (its
//! sibling, not its child, so it neither scrolls with it nor counts as one of its items)
//! and draws over that element's right edge from its `ScrollHandle`, read as it is drawn.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{
    Bounds, CursorStyle, DispatchPhase, Hitbox, HitboxBehavior, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, ScrollHandle, Styled, canvas, point, px,
};

use crate::theme::Theme;
use crate::ui::to_screen;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ScrollbarPrefs {
    pub shown: bool,
}

static SHOWN: AtomicBool = AtomicBool::new(false);

/// Whether scroll bars are drawn.
pub fn shown() -> bool {
    SHOWN.load(Ordering::Relaxed)
}

/// The room an email in its own formatting leaves at the pane's right edge: its web view sits
/// over all the app draws (`webview::OVER_THE_APP`), the bar too, so the bar goes beside it.
/// None where the app draws the email itself, or with scroll bars off.
pub fn beside_email() -> f32 {
    if shown() && crate::webview::OVER_THE_APP {
        STRIP
    } else {
        0.
    }
}

/// Reads the saved choice as the app starts (`NIMBRA_SCROLLBARS=1` turns them on, for the
/// sample data's screenshots, which keep no preferences).
pub fn init() {
    let asked = std::env::var_os("NIMBRA_SCROLLBARS").is_some_and(|v| v == "1");
    SHOWN.store(asked || load().shown, Ordering::Relaxed);
}

/// Turns them on or off from the next frame, and remembers it.
pub fn set_shown(on: bool) {
    SHOWN.store(on, Ordering::Relaxed);
    save(ScrollbarPrefs { shown: on });
}

fn prefs_path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("scrollbars.json")
}

fn load() -> ScrollbarPrefs {
    crate::window_frame::kept()
        .then(prefs_path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> ScrollbarPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Saves them off the main thread, written whole or not at all.
fn save(prefs: ScrollbarPrefs) {
    let Some(path) = prefs_path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    std::thread::spawn(move || {
        let written = serde_json::to_vec(&prefs)
            .map_err(std::io::Error::other)
            .and_then(|json| crate::folders::write_whole(&path, &json));
        if written.is_err() {
            eprintln!("nimbra: could not save the scroll bars' preference");
        }
    });
}

/// The strip at the right edge that hears the pointer, in design points.
const STRIP: f32 = 12.;
/// The thumb's width, and while hovered or dragged.
const THIN: f32 = 6.;
const WIDE: f32 = 8.;
/// From the right edge, and from the top and bottom. The strip ends this far in too: a
/// pane's resize handle takes its edge.
const INSET: f32 = 4.;
/// The shortest a thumb gets, however long what scrolls is.
const MIN_THUMB: f32 = 28.;

/// A thumb being dragged: which area's, how far below the thumb's top it was taken, and
/// whether it is held at the end: what scrolls is then followed as it grows (a list whose
/// next page lands), so that holding it there goes all the way down.
struct Drag {
    handle: ScrollHandle,
    grab: Pixels,
    at_end: bool,
}

thread_local! {
    static DRAG: RefCell<Option<Drag>> = const { RefCell::new(None) };
}

fn dragging(handle: &ScrollHandle) -> bool {
    DRAG.with(|d| {
        d.borrow()
            .as_ref()
            .is_some_and(|d| d.handle.bounds() == handle.bounds())
    })
}

/// Where the thumb sits in a scroll area of `view` (its bounds) scrolled `offset` of `max`.
/// None when nothing is hidden.
fn thumb(view: Bounds<Pixels>, offset: Pixels, max: Pixels) -> Option<(Pixels, Pixels)> {
    if max <= px(0.5) || view.size.height <= px(0.) {
        return None;
    }
    let track = view.size.height - to_screen(2. * INSET);
    let whole = view.size.height + max;
    let height = (track * (view.size.height / whole)).max(to_screen(MIN_THUMB).min(track));
    let done = (-offset / max).clamp(0., 1.);
    let top = view.top() + to_screen(INSET) + (track - height) * done;
    Some((top, height))
}

/// The offset that puts the thumb's top at `top`.
fn offset_for(view: Bounds<Pixels>, max: Pixels, height: Pixels, top: Pixels) -> Pixels {
    let track = view.size.height - to_screen(2. * INSET);
    let room = track - height;
    if room <= px(0.) {
        return px(0.);
    }
    let done = ((top - view.top() - to_screen(INSET)) / room).clamp(0., 1.);
    -(max * done)
}

/// Whether the thumb of the area `handle` tracks is held at the end while there is more
/// below than when it was put there.
fn held_short_of_end(handle: &ScrollHandle, max: Pixels) -> bool {
    dragging(handle)
        && DRAG.with(|d| d.borrow().as_ref().is_some_and(|d| d.at_end))
        && -handle.offset().y < max - px(0.5)
}

/// The scroll bar of the element `handle` tracks, drawn over its right edge: put it right
/// after that element, in the same parent. Nothing when scroll bars are off or nothing is
/// hidden.
pub fn bar(t: &Theme, handle: &ScrollHandle) -> impl gpui::IntoElement {
    let on = shown();
    let color = t.text3;
    let handle = handle.clone();
    let paint_handle = handle.clone();
    canvas(
        move |_, window, _| -> Option<(Hitbox, Bounds<Pixels>)> {
            if !on {
                return None;
            }
            let view = handle.bounds();
            let max = handle.max_offset().y;
            if held_short_of_end(&handle, max) {
                handle.set_offset(point(handle.offset().x, -max));
                window.on_next_frame(|window, _| window.refresh());
            }
            thumb(view, handle.offset().y, max)?;
            let strip = Bounds::from_corners(
                point(view.right() - to_screen(STRIP), view.top()),
                point(view.right() - to_screen(INSET), view.bottom()),
            );
            Some((
                window.insert_hitbox(strip, HitboxBehavior::BlockMouse),
                view,
            ))
        },
        move |_, state, window, _| {
            let Some((hitbox, view)) = state else {
                return;
            };
            let handle = paint_handle;
            let max = handle.max_offset().y;
            let Some((top, height)) = thumb(view, handle.offset().y, max) else {
                return;
            };
            let hovered = hitbox.is_hovered(window);
            let held = dragging(&handle);
            let wide = to_screen(if hovered || held { WIDE } else { THIN });
            let bounds = Bounds::new(
                point(view.right() - to_screen(INSET) - wide, top),
                gpui::size(wide, height),
            );
            let alpha = if held {
                0.8
            } else if hovered {
                0.65
            } else {
                0.45
            };
            window.paint_quad(gpui::fill(bounds, color.opacity(alpha)).corner_radii(wide / 2.));
            window.set_cursor_style(CursorStyle::Arrow, &hitbox);

            // Pressed on the thumb: dragged from where it was taken. On the track: the thumb
            // jumps there, centred under the pointer, and drags on from it.
            let down_handle = handle.clone();
            let down_hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || event.button != MouseButton::Left
                    || !down_hitbox.is_hovered(window)
                {
                    return;
                }
                let y = event.position.y;
                let mut at_end = false;
                let grab = if y >= top && y <= top + height {
                    y - top
                } else {
                    let grab = height / 2.;
                    let offset = offset_for(view, max, height, y - grab);
                    down_handle.set_offset(point(down_handle.offset().x, offset));
                    at_end = offset <= -max;
                    grab
                };
                DRAG.with(|d| {
                    *d.borrow_mut() = Some(Drag {
                        handle: down_handle.clone(),
                        grab,
                        at_end,
                    })
                });
                cx.stop_propagation();
                window.refresh();
            });
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let moved = DRAG.with(|d| {
                    let mut d = d.borrow_mut();
                    let Some(drag) = d.as_mut() else {
                        return false;
                    };
                    if drag.handle.bounds() != view {
                        return false;
                    }
                    let offset = offset_for(view, max, height, event.position.y - drag.grab);
                    drag.handle
                        .set_offset(point(drag.handle.offset().x, offset));
                    drag.at_end = offset <= -max;
                    true
                });
                if moved {
                    if event.pressed_button != Some(MouseButton::Left) {
                        DRAG.with(|d| d.borrow_mut().take());
                    }
                    cx.stop_propagation();
                    window.refresh();
                } else if hitbox.is_hovered(window) != hovered {
                    // Wider under the pointer.
                    window.refresh();
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let ended = DRAG.with(|d| {
                    let mut d = d.borrow_mut();
                    let ours = d.as_ref().is_some_and(|drag| drag.handle.bounds() == view);
                    if ours {
                        d.take();
                    }
                    ours
                });
                if ended {
                    cx.stop_propagation();
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_off_unless_turned_on() {
        assert!(!parse(b"{}").shown);
        assert!(!parse(b"not json").shown);
        assert!(parse(br#"{"shown":true}"#).shown);
    }

    fn view() -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(100.)), gpui::size(px(300.), px(408.)))
    }

    #[test]
    fn no_thumb_when_nothing_is_hidden() {
        assert!(thumb(view(), px(0.), px(0.)).is_none());
    }

    #[test]
    fn the_thumb_is_the_share_shown_and_moves_with_the_scroll() {
        // Half of it shown, on a 400 track (408 less the insets).
        let (top, height) = thumb(view(), px(0.), px(408.)).unwrap();
        assert_eq!(top, px(104.));
        assert_eq!(height, px(200.));
        let (bottom, _) = thumb(view(), px(-408.), px(408.)).unwrap();
        assert_eq!(bottom, px(304.));
        // Dragged back to where it was drawn, the offset is the same.
        assert_eq!(offset_for(view(), px(408.), height, bottom), px(-408.));
        assert_eq!(offset_for(view(), px(408.), height, px(204.)), px(-204.));
    }

    #[test]
    fn a_long_list_keeps_a_thumb_big_enough_to_take() {
        let (_, height) = thumb(view(), px(0.), px(1_000_000.)).unwrap();
        assert_eq!(height, px(MIN_THUMB));
    }
}

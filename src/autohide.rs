//! The hidden sidebar's auto-hide: at the window's left edge it floats in over the content,
//! and it leaves again with the pointer.
//!
//! The pointer is asked from AppKit on a short timer rather than taken from mouse events:
//! those never arrive over the email's native web view (which reaches the edge when the
//! list is hidden), nor once a fast move has carried the pointer out of the window.

use std::time::Instant;

/// The strip along the window's left edge that brings the panel in.
const EDGE: f32 = 6.;
/// How far past that edge a move that was too fast to stop on it still counts.
const OVERSHOOT: f32 = 48.;
/// How far right of the panel the pointer may go before it leaves.
const SLACK: f32 = 10.;
const IN_SECONDS: f32 = 0.18;
const OUT_SECONDS: f32 = 0.12;
/// A fast move of the pointer, in points a second, and the time between looks (ms): each
/// frame, and at most while the pointer is far from the edge.
const FAST: f32 = 3000.;
const FRAME_MS: f32 = 16.;
const LONGEST_MS: f32 = 100.;

/// The pointer, in window points from the left edge.
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub x: f32,
    /// Between the window's top and bottom.
    pub level: bool,
    /// A mouse button is down (a drag, a resize).
    pub pressed: bool,
}

pub struct Peek {
    shown: bool,
    from: f32,
    since: Option<Instant>,
    /// Where the pointer was at the last look.
    last: Option<f32>,
    /// The pointer was outside the window since it was last followed in it (`outside`).
    from_outside: bool,
}

impl Peek {
    pub fn new() -> Self {
        Peek {
            shown: false,
            from: 0.,
            since: None,
            last: None,
            from_outside: false,
        }
    }

    /// The pointer is not over the window: a look while it is inactive too. Where the
    /// pointer gives a window the focus (Linux desktops that follow the mouse), it comes in
    /// from the window beside it and lands on the edge as this one becomes active, so the
    /// first look it gets is already at the edge: that is an arrival (`look`).
    pub fn outside(&mut self) {
        self.from_outside = true;
    }

    /// Away at once, until the pointer comes to the edge again.
    pub fn reset(&mut self) {
        *self = Peek::new();
    }

    /// In at once, as if the pointer had come to the edge (tests of the floating sidebar).
    #[cfg(test)]
    pub fn show_now(&mut self) {
        self.shown = true;
        self.since = None;
    }

    /// In place or away at once, without the slide (Reduce Motion).
    pub fn settle(&mut self) {
        self.since = None;
    }

    /// How far in the panel is `ahead` seconds from now: 0 away, 1 in place, a little over
    /// as it springs in.
    pub fn progress(&self, ahead: f32) -> f32 {
        let to = if self.shown { 1. } else { 0. };
        let Some(since) = self.since else {
            return to;
        };
        let elapsed = since.elapsed().as_secs_f32() + ahead;
        let eased = if self.shown {
            spring(elapsed / IN_SECONDS)
        } else {
            let t = (elapsed / OUT_SECONDS).min(1.);
            t * t
        };
        self.from + (to - self.from) * eased
    }

    /// Away and still: nothing to follow until the pointer comes to the edge.
    pub fn away(&self) -> bool {
        !self.shown && !self.moving()
    }

    pub fn moving(&self) -> bool {
        let seconds = if self.shown { IN_SECONDS } else { OUT_SECONDS };
        self.since
            .is_some_and(|since| since.elapsed().as_secs_f32() < seconds)
    }

    /// Takes a look at the pointer. `None`: it is not this window's to follow (inactive,
    /// covered). `right` is the panel's right edge, `hold` keeps a panel that is in.
    /// Returns whether the panel started to move.
    pub fn look(&mut self, pointer: Option<Pointer>, right: f32, hold: bool) -> bool {
        let last = self.last;
        self.last = pointer.map(|p| p.x);
        let came_from_outside = std::mem::take(&mut self.from_outside);
        // Not followed in the window yet (inactive): keep where it came from.
        self.from_outside = came_from_outside && pointer.is_none();
        let from_outside = came_from_outside && pointer.is_some();
        let shown = if self.shown {
            hold || pointer.is_some_and(|p| {
                p.pressed || (p.level && (-OVERSHOOT..=right + SLACK).contains(&p.x))
            })
        } else {
            // Only arriving at the edge counts: resting there when it was hidden does not.
            match (pointer, last) {
                (Some(p), Some(last)) if p.level && !p.pressed => {
                    let arrived = (0. ..=EDGE).contains(&p.x) && !(0. ..=EDGE).contains(&last);
                    let flew_past = (-OVERSHOOT..0.).contains(&p.x) && last > EDGE;
                    arrived || flew_past
                }
                // The first look since the window became active, with the pointer just come
                // in from outside it (`outside`).
                (Some(p), None) if p.level && !p.pressed && from_outside => {
                    (0. ..=EDGE).contains(&p.x)
                }
                _ => false,
            }
        };
        if shown == self.shown {
            return false;
        }
        self.from = self.progress(0.);
        self.since = Some(Instant::now());
        self.shown = shown;
        true
    }

    /// When to take the next look, in milliseconds. A hidden panel only waits for the
    /// pointer to arrive at the edge (`look` sees that from two looks, however far apart):
    /// no later than a fast move could take it there, so seldom while it is far away. Each
    /// frame while the panel is in or moving, and while there is no pointer to go by.
    pub fn next_look(&self, pointer: Option<Pointer>) -> f32 {
        match pointer {
            Some(p) if !self.shown && !self.moving() => {
                ((p.x - EDGE) / FAST * 1000.).clamp(FRAME_MS, LONGEST_MS)
            }
            _ => FRAME_MS,
        }
    }
}

/// Eases out a touch past the end and settles back (about 5pt on the sidebar's width).
fn spring(t: f32) -> f32 {
    const BACK: f32 = 0.75;
    let t = t.clamp(0., 1.) - 1.;
    1. + (BACK + 1.) * t * t * t + BACK * t * t
}

#[cfg(target_os = "macos")]
mod platform {
    use crate::appkit::{NSPoint, NSRect, ns_window};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    use super::Pointer;

    /// An x that has all three traffic lights left of the window.
    const AWAY: f32 = -120.;
    /// Their distance from the top, as in the main window's `traffic_light_position`.
    const LIGHTS_TOP: f64 = 18.;

    thread_local! {
        static SPACING: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
    }

    /// Where the pointer is, if this window has it: active, and (inside the window, as far
    /// right as `near`) with no other window on top there.
    pub fn pointer(window: &gpui::Window, near: f32) -> Option<Pointer> {
        if !window.is_window_active() {
            return None;
        }
        let ns_window = ns_window(window)?;
        let height = f64::from(f32::from(window.viewport_size().height));
        // SAFETY: plain getters on a live NSWindow and on AppKit classes, main thread.
        unsafe {
            let at: NSPoint = msg_send![ns_window, mouseLocationOutsideOfEventStream];
            let buttons: usize = msg_send![class!(NSEvent), pressedMouseButtons];
            // Inclusive: against the top of the screen the pointer stops at the height itself.
            let level = (0. ..=height + 1.).contains(&at.y);
            let x = at.x as f32;
            if level && (0. ..=near).contains(&x) {
                let screen: NSPoint = msg_send![class!(NSEvent), mouseLocation];
                let top: isize = msg_send![class!(NSWindow),
                    windowNumberAtPoint: screen,
                    belowWindowWithWindowNumber: 0isize];
                let mine: isize = msg_send![ns_window, windowNumber];
                if top != mine {
                    return None;
                }
            }
            Some(Pointer {
                x,
                level,
                pressed: buttons != 0,
            })
        }
    }

    /// Puts the traffic lights at `x` (the close button's left edge), or takes them away:
    /// out of the window, where they cannot be clicked, and clear, for a frame in which
    /// GPUI has moved them back (it does on a resize).
    ///
    /// AppKit lays the title bar out again when they are hidden or moved, at its own height
    /// and spacing. So `setHidden:` is never used, and each frame sets every button's whole
    /// position, as GPUI does, rather than moving it from where it was found.
    pub fn place_traffic_lights(window: &gpui::Window, x: Option<f32>) {
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        let fullscreen = window.is_fullscreen();
        // In full screen macOS shows and places them itself.
        let alpha: f64 = if fullscreen || x.is_some() { 1. } else { 0. };
        let x = f64::from(x.unwrap_or(AWAY));
        // SAFETY: the window's own three standard buttons (NSWindowButton 0, 1 and 2) and
        // plain geometry getters, on the main thread.
        unsafe {
            let mut buttons = [std::ptr::null_mut::<AnyObject>(); 3];
            for (kind, button) in buttons.iter_mut().enumerate() {
                *button = msg_send![ns_window, standardWindowButton: kind];
                if button.is_null() {
                    return;
                }
                let now: f64 = msg_send![*button, alphaValue];
                if (now - alpha).abs() > 0.01 {
                    let _: () = msg_send![*button, setAlphaValue: alpha];
                }
            }
            if fullscreen {
                return;
            }
            let frames = buttons.map(|button| {
                let frame: NSRect = msg_send![button, frame];
                frame
            });
            // The stock spacing, as first seen, before anything here has moved them.
            let spacing = SPACING.with(|spacing| match spacing.get() {
                Some(spacing) => spacing,
                None => {
                    let found = frames[1].origin.x - frames[0].origin.x;
                    spacing.set(Some(found));
                    found
                }
            });
            // `LIGHTS_TOP` from the window's top, in the buttons' own view: measured where
            // that view is, never assumed to be the stock title bar, which GPUI (0.3 on)
            // makes taller when it places them (`move_traffic_light`).
            let outer: NSRect = msg_send![ns_window, frame];
            let parent: *mut AnyObject = msg_send![buttons[0], superview];
            if parent.is_null() {
                return;
            }
            let bounds: NSRect = msg_send![parent, bounds];
            let in_window: NSRect =
                msg_send![parent, convertRect: bounds, toView: std::ptr::null_mut::<AnyObject>()];
            let y = outer.size.height - LIGHTS_TOP - frames[0].size.height - in_window.origin.y
                + bounds.origin.y;
            let to = |kind: usize| NSPoint {
                x: x + spacing * kind as f64,
                y,
            };
            let off = (0..3).any(|kind| {
                let (at, to) = (frames[kind].origin, to(kind));
                (at.x - to.x).abs() > 0.1 || (at.y - to.y).abs() > 0.1
            });
            if off {
                for (kind, button) in buttons.into_iter().enumerate() {
                    let frame = NSRect {
                        origin: to(kind),
                        ..frames[kind]
                    };
                    let _: () = msg_send![button, setFrame: frame];
                }
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::Pointer;

    pub fn pointer(window: &gpui::Window, _near: f32) -> Option<Pointer> {
        if !window.is_window_active() {
            return None;
        }
        let height = f32::from(crate::csd::content_size(window).height);
        let level = |y: f32| (0. ..=height).contains(&y);
        #[cfg(target_os = "linux")]
        if let Some((x, y)) = crate::x11::pointer_in(window) {
            return Some(Pointer {
                x: left_by(x, y, height, window.is_window_hovered()),
                level: level(y),
                pressed: false,
            });
        }
        let at = window.mouse_position();
        // Wayland says when the pointer leaves the window and keeps its last place inside,
        // as XWayland does (no window can see it outside its own).
        #[cfg(target_os = "linux")]
        if crate::session::wayland() {
            let margin = crate::csd::margin(window.window_handle());
            return Some(in_frame(at, margin, height, window.is_window_hovered()));
        }
        Some(Pointer {
            x: f32::from(at.x),
            level: level(f32::from(at.y)),
            pressed: false,
        })
    }

    /// Turns `at`, a place in the Wayland surface, into one in the window, which is `height`
    /// tall. On GNOME the surface is bigger than the window by `margin` (`csd::margin`),
    /// where its shadow is: the edge is the window's own, and the shadow counts as outside.
    #[cfg(target_os = "linux")]
    pub fn in_frame(
        at: gpui::Point<gpui::Pixels>,
        margin: gpui::Point<gpui::Pixels>,
        height: f32,
        inside: bool,
    ) -> Pointer {
        let at = at - margin;
        let (x, y) = (f32::from(at.x), f32::from(at.y));
        Pointer {
            x: left_by(x, y, height, inside),
            level: (0. ..=height).contains(&y),
            pressed: false,
        }
    }

    /// The pointer's `x`, unless it has gone out of the window (`inside` false) from where
    /// it was last seen, inside: under XWayland a pointer that leaves every X window keeps
    /// its last place, as one that leaves the window does on Wayland, so a fast move off
    /// the left edge (into the desktop's gap there) was last seen a little way in, and
    /// never reached the edge strip. Gone
    /// from near the left edge, it is taken as just past it (`Peek::look`'s fly-past). Not
    /// near a corner (`y` in a window `height` tall): that was a move up or down, to the
    /// desktop's bar, say.
    #[cfg(target_os = "linux")]
    fn left_by(x: f32, y: f32, height: f32, inside: bool) -> f32 {
        let near = super::OVERSHOOT;
        if !inside && (0. ..=near).contains(&x) && (near..=height - near).contains(&y) {
            -1.
        } else {
            x
        }
    }

    pub fn place_traffic_lights(_window: &gpui::Window, _x: Option<f32>) {}
}

pub use platform::{place_traffic_lights, pointer};

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: f32 = 242.;

    fn at(x: f32) -> Option<Pointer> {
        Some(Pointer {
            x,
            level: true,
            pressed: false,
        })
    }

    fn shown() -> Peek {
        let mut peek = Peek::new();
        peek.look(at(300.), RIGHT, false);
        assert!(peek.look(at(2.), RIGHT, false));
        peek
    }

    #[test]
    fn arriving_at_the_edge_brings_it_in() {
        for (from, to) in [(300., 0.), (300., 6.), (300., -30.), (-90., 3.), (-20., 1.)] {
            let mut peek = Peek::new();
            peek.look(at(from), RIGHT, false);
            assert!(peek.look(at(to), RIGHT, false), "{from} to {to}");
        }
        for (from, to) in [(300., 7.), (300., -49.), (-90., -20.), (3., 1.)] {
            let mut peek = Peek::new();
            peek.look(at(from), RIGHT, false);
            assert!(!peek.look(at(to), RIGHT, false), "{from} to {to}");
        }
    }

    #[test]
    fn resting_dragging_and_other_windows_do_not() {
        // Already at the edge when it was hidden, or when the window became active.
        let mut peek = shown();
        peek.reset();
        assert!(!peek.look(at(2.), RIGHT, false));
        let mut peek = Peek::new();
        peek.look(None, RIGHT, false);
        assert!(!peek.look(at(2.), RIGHT, false));

        let mut peek = Peek::new();
        peek.look(at(300.), RIGHT, false);
        let drag = at(2.).map(|p| Pointer { pressed: true, ..p });
        assert!(!peek.look(drag, RIGHT, false));
        let above = at(1.).map(|p| Pointer { level: false, ..p });
        assert!(!peek.look(above, RIGHT, false));
    }

    #[test]
    fn coming_in_from_another_window_onto_the_edge_brings_it_in() {
        // The pointer leaves for the window beside this one, which takes the focus; back
        // onto this window's edge, this one is active again as the pointer lands there.
        let mut peek = Peek::new();
        peek.look(at(300.), RIGHT, false);
        peek.outside();
        peek.look(None, RIGHT, false);
        peek.outside();
        peek.look(None, RIGHT, false);
        assert!(peek.look(at(2.), RIGHT, false));
        // Back in further along: not at the edge.
        let mut peek = Peek::new();
        peek.outside();
        peek.look(None, RIGHT, false);
        assert!(!peek.look(at(40.), RIGHT, false));
        // Over the window all along while it was inactive (a click or Alt+Tab made it
        // active): resting at the edge, as before.
        let mut peek = Peek::new();
        peek.look(None, RIGHT, false);
        assert!(!peek.look(at(2.), RIGHT, false));
    }

    /// On GNOME the window starts 12 points into its surface, past its shadow.
    #[cfg(target_os = "linux")]
    #[test]
    fn in_a_frame_of_the_apps_own_the_edge_is_the_windows() {
        let margin = gpui::point(gpui::px(12.), gpui::px(12.));
        let seen = |x: f32, y: f32, inside| {
            let at = gpui::point(gpui::px(x), gpui::px(y));
            Some(platform::in_frame(at, margin, 700., inside))
        };
        let comes_in = |to| {
            let mut peek = Peek::new();
            peek.look(seen(300., 400., true), RIGHT, false);
            peek.look(to, RIGHT, false)
        };
        // Onto the window's edge, as far in as the strip goes.
        assert!(comes_in(seen(12., 400., true)));
        assert!(comes_in(seen(12. + EDGE, 400., true)));
        assert!(!comes_in(seen(13. + EDGE, 400., true)));
        // Past it into the shadow, or out of the surface from near the edge.
        assert!(comes_in(seen(4., 400., true)));
        assert!(comes_in(seen(56., 400., false)));
        // In the shadow over the window or under it.
        assert!(!comes_in(seen(12., 8., true)));
        assert!(!comes_in(seen(12., 716., true)));
        // It stays as far right of the panel as anywhere else.
        let stays = |x| !shown().look(seen(x, 400., true), RIGHT, false);
        assert!(stays(12. + RIGHT + SLACK));
        assert!(!stays(13. + RIGHT + SLACK));
    }

    #[test]
    fn it_leaves_with_the_pointer() {
        for stay in [0., 120., RIGHT + SLACK, -OVERSHOOT] {
            assert!(!shown().look(at(stay), RIGHT, false), "{stay}");
        }
        for leave in [RIGHT + SLACK + 1., 900., -OVERSHOOT - 1.] {
            assert!(shown().look(at(leave), RIGHT, false), "{leave}");
        }
        assert!(shown().look(None, RIGHT, false));
        // An open menu or a held button keeps it.
        assert!(!shown().look(None, RIGHT, true));
        let drag = at(900.).map(|p| Pointer { pressed: true, ..p });
        assert!(!shown().look(drag, RIGHT, false));
    }

    #[test]
    fn looks_seldom_only_while_hidden_and_far_from_the_edge() {
        let hidden = Peek::new();
        assert_eq!(hidden.next_look(at(900.)), LONGEST_MS);
        assert!((hidden.next_look(at(156.)) - 50.).abs() < 0.01);
        for near in [40., 2., -30.] {
            assert_eq!(hidden.next_look(at(near)), FRAME_MS, "{near}");
        }
        assert_eq!(hidden.next_look(None), FRAME_MS);
        // In, or on its way in: every frame, wherever the pointer is.
        assert_eq!(shown().next_look(at(900.)), FRAME_MS);
        // A fast move from far away reaches the edge no sooner than the next look.
        for x in [100., 300., 900.] {
            assert!(hidden.next_look(at(x)) <= (x - EDGE) / FAST * 1000. + FRAME_MS);
        }
    }

    #[test]
    fn the_spring_overshoots_a_little_and_lands() {
        assert!(spring(0.).abs() < 1e-5 && (spring(1.) - 1.).abs() < 1e-5);
        let peak = (0..=100)
            .map(|i| spring(i as f32 / 100.))
            .fold(0., f32::max);
        assert!(peak > 1.01 && peak < 1.03, "{peak}");
    }
}

//! Scrolls a list while something is dragged near its top or bottom edge, so a place out of
//! view can be reached without letting go: the closer to the edge, the faster. It goes on
//! while the pointer is held still there, a step a frame. Text being selected scrolls what
//! it is in the same way (`TextDrag`).

use gpui::{Bounds, Pixels, ScrollHandle, point, px};
use std::time::{Duration, Instant};

/// How near an edge the pointer scrolls, in design points (about a row and a half).
const ZONE: f32 = 44.;
/// How fast it scrolls at the edge and past it, in design points a second.
const FASTEST: f32 = 900.;
/// The longest step taken at once: a slow frame doesn't make the list jump.
const MAX_STEP: Duration = Duration::from_millis(50);

/// How fast a list shown in `view` scrolls with the pointer at `y`, in design points a
/// second at interface zoom `zoom`: down the list is positive, and 0 away from its edges.
fn speed(y: Pixels, view: Bounds<Pixels>, zoom: f32) -> f32 {
    // Never more than a third of the list at either end: the middle always holds still.
    let zone = (ZONE * zoom).min(f32::from(view.size.height) / 3.);
    if zone <= 0. {
        return 0.;
    }
    // How far into an edge's zone: 0 where it starts, 1 at the edge.
    let into = |from_edge: Pixels| (1. - f32::from(from_edge) / zone).clamp(0., 1.);
    let (up, down) = (into(y - view.top()), into(view.bottom() - y));
    // Slow at first, so a row near the edge can still be picked.
    FASTEST * (down * down - up * up)
}

/// Scrolls `handle`'s list, of which `view` shows, for `dt` with the pointer at `y`. How far
/// what is in it moved on the screen: 0 away from the edges, and at the list's end.
pub fn step(
    handle: &ScrollHandle,
    view: Bounds<Pixels>,
    y: Pixels,
    zoom: f32,
    dt: Duration,
) -> Pixels {
    let speed = speed(y, view, zoom);
    let now = handle.offset();
    let to = moved(now.y, handle.max_offset().y, speed * zoom, dt);
    if to != now.y {
        handle.set_offset(point(now.x, to));
    }
    to - now.y
}

/// Whether the pointer at `y` would scroll `handle`'s list, of which `view` shows: it is near
/// an edge, and there is more of the list past it.
pub fn scrolls(handle: &ScrollHandle, view: Bounds<Pixels>, y: Pixels, zoom: f32) -> bool {
    let speed = speed(y, view, zoom);
    let now = handle.offset().y;
    moved(now, handle.max_offset().y, speed * zoom, MAX_STEP) != now
}

/// How far (design points) a pointer selecting text goes towards an edge before it scrolls:
/// more than it wavers along a line, so a word on a line near the edge can be picked.
const TOWARDS: f32 = 12.;

/// Text being selected with the button held: past the top or bottom of what it is in, or on
/// its way there and near it, that scrolls.
#[derive(Clone, Copy, Default)]
pub struct TextDrag {
    /// Where down the window the button went down.
    from: Pixels,
    /// The last step, while it scrolls.
    at: Option<Instant>,
}

impl TextDrag {
    pub fn from(y: Pixels) -> Self {
        Self { from: y, at: None }
    }

    /// Whether the pointer at `y` scrolls `handle`'s content now.
    pub fn scrolls(&self, handle: &ScrollHandle, y: Pixels, zoom: f32) -> bool {
        let view = handle.bounds();
        towards_edge(self.from, y, view, zoom) && scrolls(handle, view, y, zoom)
    }

    /// As `step`, for the time since the last one: none for the first.
    pub fn step(&mut self, handle: &ScrollHandle, y: Pixels, zoom: f32) -> Pixels {
        if !self.scrolls(handle, y, zoom) {
            self.at = None;
            return px(0.);
        }
        let now = Instant::now();
        let last = self.at.replace(now);
        step(
            handle,
            handle.bounds(),
            y,
            zoom,
            last.map_or(Duration::ZERO, |last| now - last),
        )
    }
}

/// Whether a pointer pressed at `from` and now at `y` is at the edge of `view` or past it,
/// or has gone towards the one it is nearer to.
fn towards_edge(from: Pixels, y: Pixels, view: Bounds<Pixels>, zoom: f32) -> bool {
    if y <= view.top() + px(1.) || y >= view.bottom() - px(1.) {
        return true;
    }
    let gone = if y < view.center().y {
        from - y
    } else {
        y - from
    };
    f32::from(gone) > TOWARDS * zoom
}

/// The scroll offset after `dt` at `speed` pixels a second, from `now`: between 0 (the
/// list's top) and `-max` (its end).
fn moved(now: Pixels, max: Pixels, speed: f32, dt: Duration) -> Pixels {
    if speed == 0. {
        return now;
    }
    let dt = dt.min(MAX_STEP).as_secs_f32();
    (now - px(speed * dt)).clamp(-max.max(px(0.)), px(0.))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    /// A list shown from 100 to 500.
    fn view() -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(100.)), gpui::size(px(200.), px(400.)))
    }

    #[test]
    fn it_scrolls_only_near_an_edge_and_faster_closer_to_it() {
        assert_eq!(speed(px(300.), view(), 1.), 0.);
        assert_eq!(speed(px(450.), view(), 1.), 0.);
        let (near, nearer) = (speed(px(470.), view(), 1.), speed(px(490.), view(), 1.));
        assert!(0. < near && near < nearer, "{near} {nearer}");
        assert_eq!(speed(px(500.), view(), 1.), FASTEST);
        // Past the edge (over what is under the list) it is as fast as at it.
        assert_eq!(speed(px(530.), view(), 1.), FASTEST);
        assert_eq!(speed(px(100.), view(), 1.), -FASTEST);
        assert!(speed(px(130.), view(), 1.) < 0.);
    }

    #[test]
    fn the_zone_grows_with_the_interface_zoom() {
        assert_eq!(speed(px(440.), view(), 1.), 0.);
        assert!(speed(px(440.), view(), 1.5) > 0.);
    }

    #[test]
    fn selecting_along_a_line_near_an_edge_holds_still() {
        // Pressed on a line near the bottom (500), and along it.
        assert!(!towards_edge(px(480.), px(484.), view(), 1.));
        assert!(!towards_edge(px(480.), px(470.), view(), 1.));
        // On towards the edge, or past it.
        assert!(towards_edge(px(480.), px(495.), view(), 1.));
        assert!(towards_edge(px(495.), px(500.), view(), 1.));
        assert!(towards_edge(px(495.), px(640.), view(), 1.));
        // The same at the top (100).
        assert!(!towards_edge(px(120.), px(112.), view(), 1.));
        assert!(!towards_edge(px(120.), px(130.), view(), 1.));
        assert!(towards_edge(px(120.), px(104.), view(), 1.));
        assert!(towards_edge(px(105.), px(20.), view(), 1.));
        // Zoomed in, the same distance on the screen is less of the text.
        assert!(!towards_edge(px(480.), px(495.), view(), 2.));
    }

    #[test]
    fn the_middle_of_a_short_list_holds_still() {
        let short = Bounds::new(point(px(0.), px(0.)), gpui::size(px(200.), px(60.)));
        assert_eq!(speed(px(30.), short, 1.), 0.);
        let none = Bounds::new(point(px(0.), px(0.)), gpui::size(px(200.), px(0.)));
        assert_eq!(speed(px(0.), none, 1.), 0.);
    }

    #[test]
    fn it_stops_at_either_end_of_the_list() {
        let max = px(300.);
        assert!(moved(px(0.), max, FASTEST, FRAME) < px(0.));
        assert_eq!(moved(px(-299.), max, FASTEST, FRAME), -max);
        assert_eq!(moved(-max, max, FASTEST, FRAME), -max);
        assert_eq!(moved(px(-1.), max, -FASTEST, FRAME), px(0.));
        // A list that fits never moves.
        assert_eq!(moved(px(0.), px(0.), FASTEST, FRAME), px(0.));
    }

    #[test]
    fn a_slow_frame_does_not_make_it_jump() {
        let max = px(5000.);
        let slow = moved(px(0.), max, FASTEST, Duration::from_secs(2));
        assert_eq!(slow, moved(px(0.), max, FASTEST, MAX_STEP));
    }
}

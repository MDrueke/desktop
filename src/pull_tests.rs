//! Pull to refresh lets the list go back exactly where it was: a trackpad gesture as macOS
//! sends it (fingers down, moved, lifted, then the momentum as more moves), in GPUI's test
//! app with a server in memory, as `app_tests`.

use super::app_tests::launched_with;
use super::list::{CLOSE_SECONDS, PULL_TRIGGER, Slot, rubber_band};
use super::*;
use gpui::{Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, TouchPhase, point};
use nimbra_core::testing::Fake;

/// A server with `count` conversations in the inbox, a minute apart.
fn inbox_of(count: usize) -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..count {
        let at = now - (i as i64 + 1) * 60_000;
        fake.add(Fake::thread(&format!("t{i}"), &["INBOX"], at));
    }
    fake
}

/// One trackpad event over the list's rows, `dy` points down (the list's content follows).
fn wheel(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, dy: f32, phase: TouchPhase) {
    let over = nimbra.read_with(cx, |n, _| n.list_scroll.bounds().center());
    cx.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Pixels(point(px(0.), to_screen(dy))),
        modifiers: Modifiers::none(),
        touch_phase: phase,
        source: Default::default(),
    });
}

/// Fingers down, `moves` moves of `dy` each, fingers up; then the momentum macOS sends after
/// them, which comes as more moves.
fn gesture(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    dy: f32,
    moves: usize,
    momentum: &[f32],
) {
    wheel(nimbra, cx, 0., TouchPhase::Started);
    for _ in 0..moves {
        wheel(nimbra, cx, dy, TouchPhase::Moved);
    }
    wheel(nimbra, cx, 0., TouchPhase::Ended);
    for &dy in momentum {
        wheel(nimbra, cx, dy, TouchPhase::Moved);
    }
    cx.run_until_parked();
}

fn scroll(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> f32 {
    nimbra.read_with(cx, |n, _| from_screen(n.list_scroll.offset().y))
}

/// The list's first day heading, where it is drawn.
fn heading(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Bounds<Pixels> {
    let age = nimbra.read_with(cx, |n, _| {
        n.list_slots(&n.visible())
            .into_iter()
            .find_map(|s| match s {
                Slot::Header(age) => Some(age),
                _ => None,
            })
            .expect("a day heading")
    });
    // GPUI looks selectors up by a `'static` name.
    let selector: &'static str = format!("list-heading-{age:?}").leak();
    cx.debug_bounds(selector).expect("the day heading drawn")
}

/// Waits until the strip has had time to close, and draws the list again.
fn closed(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    std::thread::sleep(Duration::from_secs_f32(CLOSE_SECONDS + 0.1));
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// The list at its top, as it was before the pull: no strip and no gap left above the
/// rows, the heading where it was and none pinned.
fn back_in_place(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    before: Bounds<Pixels>,
) {
    assert_eq!(scroll(nimbra, cx), 0.);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.pull, 0.);
        assert_eq!(n.pull_height(), None, "the strip has closed");
    });
    assert_eq!(heading(nimbra, cx), before);
    assert!(cx.debug_bounds("list-pinned-heading").is_none());
}

/// A pull of `moves` moves of 8 points, as `pull_list` follows it (the swipe holds the
/// gesture's first points back before it knows it is no swipe).
fn pulled(moves: usize) -> f32 {
    rubber_band(8. * moves.saturating_sub(1) as f32)
}

#[test]
fn a_short_pull_let_go_settles_exactly_where_the_list_was() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    assert!(nimbra.read_with(cx, |n, _| n.list_laid_out()));
    let before = heading(&nimbra, cx);
    assert_eq!(scroll(&nimbra, cx), 0.);
    assert!(pulled(6) < PULL_TRIGGER);
    // A short pull, let go with the fingers flicking back up: the momentum after it is the
    // pull's and never scrolls the list while the strip closes.
    gesture(&nimbra, cx, 8., 6, &[-6., -9., -7., -5., -3., -2., -1.]);
    assert_eq!(scroll(&nimbra, cx), 0.);
    nimbra.read_with(cx, |n, _| assert!(!n.pull_hold));
    closed(&nimbra, cx);
    back_in_place(&nimbra, cx, before);
    // A scroll after it scrolls, its momentum too.
    gesture(&nimbra, cx, -8., 6, &[]);
    let at_lift = scroll(&nimbra, cx);
    assert!(at_lift < 0., "{at_lift}");
    for dy in [-8., -6., -4.] {
        wheel(&nimbra, cx, dy, TouchPhase::Moved);
    }
    cx.run_until_parked();
    assert!(
        scroll(&nimbra, cx) < at_lift - 10.,
        "{}",
        scroll(&nimbra, cx)
    );
}

#[test]
fn a_pull_that_refreshes_settles_exactly_where_the_list_was() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let before = heading(&nimbra, cx);
    assert!(pulled(25) > PULL_TRIGGER);
    // Past the trigger: the check runs (the server in memory answers at once) and the strip
    // closes after it, the momentum swallowed all along.
    gesture(&nimbra, cx, 8., 25, &[-6., -9., -7., -5., -3., -2., -1.]);
    assert_eq!(scroll(&nimbra, cx), 0.);
    nimbra.read_with(cx, |n, _| assert!(!n.fetching() && !n.pull_hold));
    closed(&nimbra, cx);
    back_in_place(&nimbra, cx, before);
}

#[test]
fn a_scrolls_momentum_still_scrolls_the_list() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    // Begun at the top, up the list: no pull, and the momentum carries it on.
    gesture(&nimbra, cx, -8., 6, &[]);
    let at_lift = scroll(&nimbra, cx);
    assert!(at_lift < 0., "{at_lift}");
    for dy in [-8., -6., -4.] {
        wheel(&nimbra, cx, dy, TouchPhase::Moved);
    }
    cx.run_until_parked();
    assert!(
        scroll(&nimbra, cx) < at_lift - 10.,
        "{}",
        scroll(&nimbra, cx)
    );
    // Back up past the top, with its momentum: back at the top, and no pull from it.
    gesture(&nimbra, cx, 8., 10, &[8., 6., 4.]);
    assert_eq!(scroll(&nimbra, cx), 0.);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.pull, 0.);
        assert_eq!(n.pull_height(), None);
    });
}

/// A pull past the trigger, the fingers still down.
fn held(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    wheel(nimbra, cx, 0., TouchPhase::Started);
    for _ in 0..25 {
        wheel(nimbra, cx, 8., TouchPhase::Moved);
    }
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(rubber_band(n.pull) > PULL_TRIGGER));
}

/// A trackpad event outside the list, in the window's top left corner.
fn elsewhere(cx: &mut gpui::VisualTestContext, phase: TouchPhase) {
    cx.simulate_event(ScrollEvent {
        position: point(px(2.), px(2.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(0.))),
        modifiers: Modifiers::none(),
        touch_phase: phase,
        source: Default::default(),
    });
    cx.run_until_parked();
}

#[test]
fn a_pull_let_go_off_the_list_closes() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let before = heading(&nimbra, cx);
    // Its end heard elsewhere, taken away by the system, or never heard before the next
    // gesture.
    for phase in [
        TouchPhase::Ended,
        TouchPhase::Cancelled,
        TouchPhase::Started,
    ] {
        held(&nimbra, cx);
        elsewhere(cx, phase);
        nimbra.read_with(cx, |n, _| assert_eq!(n.pull, 0., "{phase:?}"));
        closed(&nimbra, cx);
        back_in_place(&nimbra, cx, before);
    }
}

/// A mouse's wheel over the list's rows, `lines` up: it sends moves only, with no end.
fn mouse_wheel(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, lines: f32) {
    let over = nimbra.read_with(cx, |n, _| n.list_scroll.bounds().center());
    cx.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Lines(point(0., lines)),
        ..Default::default()
    });
    cx.run_until_parked();
}

#[test]
fn a_mouse_wheel_never_pulls_the_list() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    // Fingers put down on the list, whose lift was never heard.
    wheel(&nimbra, cx, 0., TouchPhase::Started);
    cx.run_until_parked();
    mouse_wheel(&nimbra, cx, -5.);
    assert!(scroll(&nimbra, cx) < 0.);
    for _ in 0..10 {
        mouse_wheel(&nimbra, cx, 5.);
    }
    assert_eq!(scroll(&nimbra, cx), 0.);
    nimbra.read_with(cx, |n, _| assert_eq!(n.pull, 0.));
}

#[test]
fn fingers_lifted_off_the_list_leave_no_pull_behind() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    for phase in [TouchPhase::Ended, TouchPhase::Cancelled] {
        wheel(&nimbra, cx, 0., TouchPhase::Started);
        cx.run_until_parked();
        elsewhere(cx, phase);
        // A mouse with a smooth wheel sends points, as the fingers do.
        for _ in 0..10 {
            wheel(&nimbra, cx, 8., TouchPhase::Moved);
        }
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| assert_eq!(n.pull, 0., "{phase:?}"));
    }
}

#[test]
fn fingers_lifted_with_the_sidebar_hidden_leave_no_pull_behind() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| {
        n.sidebar_open = false;
        cx.notify();
    });
    cx.run_until_parked();
    for phase in [TouchPhase::Ended, TouchPhase::Cancelled] {
        wheel(&nimbra, cx, 0., TouchPhase::Started);
        elsewhere(cx, phase);
        for _ in 0..10 {
            wheel(&nimbra, cx, 8., TouchPhase::Moved);
        }
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| assert_eq!(n.pull, 0., "{phase:?}"));
    }
}

#[test]
fn a_brisk_trackpad_pull_after_may_begin_still_pulls() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    // macOS emits MayBegin (Started, dy = 0) followed by Began (Started, dy >= LOCK_AFTER).
    wheel(&nimbra, cx, 0., TouchPhase::Started);
    cx.run_until_parked();
    wheel(&nimbra, cx, 8., TouchPhase::Started);
    for _ in 0..10 {
        wheel(&nimbra, cx, 8., TouchPhase::Moved);
    }
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(n.pull > 0.));
}

/// Swiped past where letting go marks it done: a gesture the system takes away puts the row
/// back, and only fingers that lift run it.
#[test]
fn a_swipe_the_system_takes_away_runs_nothing() {
    // Fewer than the list first loads, so all are in it.
    for (phase, left) in [(TouchPhase::Cancelled, 20), (TouchPhase::Ended, 19)] {
        let fake = inbox_of(20);
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
        // On the first row, under the day's heading.
        let day = heading(&nimbra, cx);
        let over = point(day.center().x, day.bottom() + to_screen(30.));
        let mut across = |dx: f32, phase| {
            cx.simulate_event(ScrollEvent {
                position: over,
                delta: ScrollDelta::Pixels(point(to_screen(dx), px(0.))),
                modifiers: Modifiers::none(),
                touch_phase: phase,
                source: Default::default(),
            });
        };
        across(0., TouchPhase::Started);
        for _ in 0..15 {
            across(40., TouchPhase::Moved);
        }
        across(0., phase);
        // The row slides out before it is done.
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| assert_eq!(n.visible().len(), left, "{phase:?}"));
    }
}

/// The composer floats over the list: what is scrolled in its card stays there, and the mail
/// around the card still scrolls.
#[test]
fn a_scroll_in_the_floating_composer_leaves_the_list_behind_it() {
    let fake = inbox_of(40);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    cx.simulate_keystrokes("c");
    let list = nimbra.read_with(cx, |n, _| n.list_scroll.bounds());
    let place = |cx: &mut gpui::VisualTestContext, left: f32| {
        nimbra.update(cx, |n, cx| {
            let composer = n.compose.as_mut().expect("a composer");
            composer.position = Some((left, 60.));
            composer.size = (620., 560.);
            cx.notify();
        });
        cx.run_until_parked();
    };
    // Over the middle of the list, from its fields to its footer.
    place(cx, from_screen(list.center().x) - 310.);
    for y in (70..=610).step_by(20) {
        cx.simulate_event(ScrollEvent {
            position: point(list.center().x, to_screen(y as f32)),
            delta: ScrollDelta::Pixels(point(px(0.), to_screen(-40.))),
            ..Default::default()
        });
        cx.run_until_parked();
        assert_eq!(scroll(&nimbra, cx), 0., "scrolled at {y}");
    }
    // Beside the card.
    place(cx, from_screen(list.right()) + 20.);
    wheel(&nimbra, cx, -40., TouchPhase::Moved);
    cx.run_until_parked();
    assert!(scroll(&nimbra, cx) < 0.);
}

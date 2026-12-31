//! The reading pane below the list (`Nimbra::below`): the list across the window over it,
//! sized by dragging the line between the two.

use super::a11y_tests::{A11yTree, redraw, screen_reader_on};
use super::app_tests::{OneApp, launched_with, open_the_top};
use super::*;
use crate::list_look::ListLook;

fn launched(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    launched_with_mail(app, 3)
}

/// The same with `count` conversations in the inbox.
fn launched_with_mail(
    app: &mut gpui::TestAppContext,
    count: i64,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    for n in 1..=count {
        let at = (count + 1 - n) * 1_000;
        fake.add(nimbra_core::testing::Fake::thread(
            &format!("t{n}"),
            &["INBOX"],
            at,
        ));
    }
    let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, cx| {
        let look = ListLook {
            below: true,
            ..n.look
        };
        n.set_look(look, cx);
    });
    redraw(cx);
    (one, nimbra, cx)
}

/// The list's height, and the widths of the list and of the reading pane.
fn sizes(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (f32, f32, f32) {
    nimbra.read_with(cx, |n, _| (n.list_h(), n.list_w(), n.reader_w()))
}

#[test]
fn the_list_spans_the_window_over_the_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    open_the_top(cx);
    redraw(cx);
    let (_, list, reader) = sizes(&nimbra, cx);
    assert_eq!(list, reader, "both as wide as the sidebar leaves");
    // Both show at once, and J opens the next, as beside the list.
    assert!(A11yTree::of(cx).by_element_id("reader").is_some());
    assert!(A11yTree::of(cx).by_element_id("thread-list").is_some());
    let open = nimbra.read_with(cx, |n, _| n.selected);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    redraw(cx);
    assert_ne!(nimbra.read_with(cx, |n, _| n.selected), open);
    assert!(nimbra.read_with(cx, |n, _| !n.list_fills() && !n.reader_waits()));
    // Hidden, the list leaves the conversation the whole height, at once.
    nimbra.update(cx, |n, cx| n.toggle_list(cx));
    redraw(cx);
    assert!(A11yTree::of(cx).by_element_id("thread-list").is_none());
    assert_eq!(nimbra.read_with(cx, |n, _| n.reader_at().1), 0.);
}

#[test]
fn the_line_between_them_is_dragged_and_both_keep_their_least() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    let (first, _, _) = sizes(&nimbra, cx);
    let x = nimbra.read_with(cx, |n, _| crate::ui::to_screen(n.reader_at().0 + 200.));
    let at = |y: f32| gpui::point(x, crate::ui::to_screen(y));
    let mut drag = |from: f32, to: f32| {
        cx.simulate_mouse_down(at(from), MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_move(at(to), MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_up(at(to), MouseButton::Left, gpui::Modifiers::none());
        redraw(cx);
        sizes(&nimbra, cx).0
    };
    let taller = drag(first - 1., first + 59.);
    assert!((taller - first - 60.).abs() < 1.5, "{first} to {taller}");
    let least = drag(taller - 1., 0.);
    assert!(least < first && least >= 100., "{least}");
    let most = drag(least - 1., 1_070.);
    let window = nimbra.read_with(cx, |n, _| {
        n.frame
            .map_or(0., |f| crate::ui::from_screen(f.size.height))
    });
    assert!(most > first && window - most >= 200., "{most} of {window}");
}

#[test]
fn a_press_on_the_line_is_not_the_rows_under_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_with_mail(&mut app, 40);
    // A row the first height shows whole, well below the one lit: the line is put across it.
    let scale = cx.update(|window, _| window.scale_factor());
    let (first, _, _) = sizes(&nimbra, cx);
    let mut rows: Vec<(f32, f32)> = A11yTree::of(cx)
        .with_role("ListBoxOption")
        .iter()
        .filter_map(|row| row.bounds())
        .map(|[_, top, _, bottom]| {
            let y = |v: f64| crate::ui::from_screen(gpui::px(v as f32 / scale));
            (y(top), y(bottom))
        })
        .filter(|(_, bottom)| *bottom < first)
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(rows.len() > 2, "{rows:?}");
    let (top, bottom) = rows[rows.len() - 1];
    let line = (top + bottom) / 2.;
    nimbra.update(cx, |n, cx| {
        n.drag_list_height(Some(line));
        cx.notify();
    });
    redraw(cx);
    assert!((sizes(&nimbra, cx).0 - line).abs() < 0.5);

    let x = nimbra.read_with(cx, |n, _| crate::ui::to_screen(n.reader_at().0 + 200.));
    let at = |y: f32| gpui::point(x, crate::ui::to_screen(y));
    let lit = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| (n.selected, n.reader_waits()))
    };
    let before = lit(cx);
    let none = gpui::Modifiers::none();
    // A click on the line opens nothing, where one just over it opens the row.
    cx.simulate_click(at(line - 2.), none);
    redraw(cx);
    assert_eq!(lit(cx), before);
    cx.simulate_click(at(line - 8.), none);
    redraw(cx);
    let opened = lit(cx);
    assert_ne!(opened, before);

    // Dragged, across as well as up, it sizes the list: the row is neither carried nor,
    // with Swipe with the mouse on, swiped.
    let mut line = line;
    for mouse in [false, true] {
        nimbra.update(cx, |n, cx| {
            n.swipes.mouse = mouse;
            cx.notify();
        });
        redraw(cx);
        cx.simulate_mouse_down(at(line - 2.), MouseButton::Left, none);
        for step in 1..=4 {
            let to = at(line - 2. - step as f32)
                + gpui::point(gpui::px(20. * step as f32), gpui::px(0.));
            cx.simulate_mouse_move(to, MouseButton::Left, none);
        }
        assert!(!cx.update(|_, cx| cx.has_active_drag()));
        nimbra.read_with(cx, |n, _| assert!(!n.swiping.swiped_by_mouse()));
        cx.simulate_mouse_up(at(line - 6.), MouseButton::Left, none);
        redraw(cx);
        let now = sizes(&nimbra, cx).0;
        assert!((line - now - 4.).abs() < 0.5, "{line} to {now}");
        line = now;
        assert_eq!(lit(cx), opened);
    }

    // Twice: back to the first height, and no window of the row's own.
    let windows = cx.windows().len();
    for click_count in [1, 2] {
        cx.simulate_event(gpui::MouseDownEvent {
            position: at(line - 2.),
            modifiers: none,
            button: MouseButton::Left,
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            position: at(line - 2.),
            modifiers: none,
            button: MouseButton::Left,
            click_count,
        });
    }
    redraw(cx);
    assert!((sizes(&nimbra, cx).0 - first).abs() < 0.5);
    assert_eq!(cx.windows().len(), windows);
    assert_eq!(lit(cx), opened);
}

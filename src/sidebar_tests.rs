//! The sidebar's labels in a window too short for them all: only those in view are made
//! (`Nimbra::label_in_view`), and nothing shows, scrolls, drags or opens otherwise for it.

use super::super::app_tests::{OneApp, launched_with, rows, server_with};
use super::super::bulk_tests::both_connected;
use super::super::spaces_tests::launched_in_spaces;
use super::*;
use gpui::{Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, VisualTestContext, point};
use nimbra_core::listing::NamedLabel;
use nimbra_core::settings::CategoryStyle;
use nimbra_core::testing::Fake;
use std::cell::Cell;
use std::rc::Rc;

/// The window's next frames, a little apart, as while something moves.
fn frames(cx: &mut VisualTestContext, n: usize) {
    for _ in 0..n {
        std::thread::sleep(Duration::from_millis(4));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

/// The app on an account with these labels, in a window too short for them.
fn with_labels(
    app: &mut gpui::TestAppContext,
    labels: Vec<mail::Label>,
) -> (OneApp, Entity<Nimbra>, &mut VisualTestContext) {
    let (one, _, nimbra, cx) = launched_with(app, &[server_with("me@example.com", "t1")]);
    cx.simulate_resize(gpui::size(px(1200.), px(560.)));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.labels = labels;
        cx.notify();
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

/// `n` labels, every fifth inside the one before it, with unread mail in some.
fn a_tree_of(n: usize) -> Vec<mail::Label> {
    (0..n)
        .map(|i| match i % 5 {
            4 => mail::Label::new(format!("L{i}"), format!("Label {:03}/Inside", i - 1)),
            _ => mail::Label::new(format!("L{i}"), format!("Label {i:03}")),
        })
        .collect()
}

/// Where the row of the label `view` was drawn last, if it was made.
fn row_of(cx: &mut VisualTestContext, view: View) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(format!("sidebar-label-{}", view_key(view)).leak())
}

/// The rows of the account's first `n` labels that were made, and where.
fn made(cx: &mut VisualTestContext, n: usize) -> Vec<(usize, Bounds<Pixels>)> {
    (0..n)
        .filter_map(|i| Some((i, row_of(cx, View::Label(i))?)))
        .collect()
}

/// Scrolls the sidebar to `y` from its top, and draws it.
fn scroll_to(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, y: Pixels) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.sidebar_scroll.set_offset(point(px(0.), -y));
        cx.notify();
    });
    cx.run_until_parked();
}

/// What the window painted last in the sidebar, whose rows are in `view`, but for the order
/// it was numbered in.
fn painted(cx: &mut VisualTestContext, view: Bounds<Pixels>) -> Vec<String> {
    let (quads, end) = cx.update(|window, _| {
        let end = view.right().scale(window.scale_factor());
        (window.painted_quads(), end)
    });
    quads
        .into_iter()
        .filter(|quad| quad.bounds.origin.x < end)
        .map(|quad| format!("{:?}", gpui::Quad { order: 0, ..quad }))
        .collect()
}

/// Moves the start of every fold under way (sections' and labels') `by` ahead of now
/// (`ahead`), so it is still folding, or back, so it is over: by the clock the test sets,
/// not by how long the machine took to get here.
fn fold_started(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, by: Duration, ahead: bool) {
    nimbra.update(cx, |nimbra, cx| {
        let now = std::time::Instant::now();
        let at = if ahead { now + by } else { now - by };
        for (start, _) in nimbra.folding.values_mut() {
            *start = at;
        }
        for (start, _) in nimbra.label_folding.values_mut() {
            *start = at;
        }
        cx.notify();
    });
    cx.run_until_parked();
}

/// Makes every label's row whether it shows or not, as while a section folds, or no longer.
fn make_every_row(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, every: bool) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.folding.remove("test");
        if every {
            let later = std::time::Instant::now() + Duration::from_secs(3600);
            nimbra.folding.insert("test", (later, 0));
        }
        cx.notify();
    });
    cx.run_until_parked();
}

#[test]
fn the_labels_in_view_are_drawn_as_when_every_one_is_made() {
    const N: usize = 60;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_labels(&mut app, a_tree_of(N));
    nimbra.update(cx, |nimbra, _| {
        for i in (0..N).step_by(3) {
            nimbra.counts.insert(format!("L{i}"), (i as u32 + 1, 200));
        }
        // An open label, its pill drawn behind it.
        nimbra.mailbox = View::Label(30);
    });
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.clone());
    // One row is under the pointer, lit.
    cx.simulate_mouse_move(scroll.bounds().center(), None, Modifiers::none());
    for zoom in [1., 1.1, 1.25, 1.75] {
        crate::ui::set_zoom(zoom);
        // As much of the app in the window at each size.
        cx.simulate_resize(gpui::size(px(1200. * zoom), px(560. * zoom)));
        scroll_to(&nimbra, cx, px(0.));
        let end = scroll.max_offset().y;
        assert!(end > px(1000.), "more labels than fit: {end:?}");
        for y in [px(0.), px(333.3), end / 2., end - px(7.), end] {
            scroll_to(&nimbra, cx, y);
            let (some, view) = (made(cx, N), scroll.bounds());
            let shown = painted(cx, view);
            make_every_row(&nimbra, cx, true);
            let every = made(cx, N);
            assert_eq!(painted(cx, view), shown, "zoom {zoom}, at {y:?}");
            make_every_row(&nimbra, cx, false);
            assert_eq!(every.len(), N);
            // Exactly the rows that show between the docked titles, where they are when all
            // are made.
            let mut open = view;
            for title in ["mailbox", "labels"].map(|key| docked(cx, key)) {
                let Some(title) = title else { continue };
                if title.center().y < view.center().y {
                    open.size.height = open.bottom() - title.bottom();
                    open.origin.y = title.bottom();
                } else {
                    open.size.height = open.size.height.min(title.top() - open.top());
                }
            }
            let in_view: Vec<_> = every
                .into_iter()
                .filter(|(_, row)| row.intersects(&open))
                .collect();
            assert_eq!(some, in_view, "zoom {zoom}, at {y:?}");
            assert!(some.len() < N / 2, "{} rows made", some.len());
        }
    }
}

#[test]
fn a_wheel_brings_labels_into_view_ready_to_open() {
    const N: usize = 60;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_labels(&mut app, a_tree_of(N));
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.clone());
    let view = scroll.bounds();
    assert_eq!(row_of(cx, View::Label(40)), None, "out of view, not made");
    for _ in 0..12 {
        cx.simulate_event(ScrollEvent {
            position: view.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-113.))),
            ..Default::default()
        });
        // Each step's own frame has its rows, one under the other with no gap.
        let mut rows = made(cx, N);
        rows.sort_by_key(|(_, row)| f32::from(row.top()) as i32);
        for pair in rows.windows(2) {
            assert_eq!(pair[0].1.bottom(), pair[1].1.top());
        }
        let last = rows.last().expect("labels in view").1;
        assert!(last.bottom() >= view.bottom(), "down to the bottom");
    }
    let (label, row) = made(cx, N)
        .into_iter()
        .find(|(_, row)| row.contains(&view.center()))
        .expect("a label at the middle");
    cx.simulate_click(row.center(), Modifiers::none());
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.mailbox, View::Label(label))
    });
}

#[test]
fn the_keys_reach_a_label_out_of_view() {
    const N: usize = 60;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_labels(&mut app, a_tree_of(N));
    let far = View::Label(50);
    assert_eq!(row_of(cx, far), None);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.focus_sidebar(cx);
        let rows = nimbra.sidebar_now().rows();
        let to = SidebarRow::Mailbox(far);
        nimbra.sidebar_cursor = rows.iter().position(|row| *row == to).expect("its row");
        nimbra.reveal_cursor.set(true);
        cx.notify();
    });
    cx.run_until_parked();
    frames(cx, 1);
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    let row = row_of(cx, far).expect("the row the keys are on");
    assert!(
        row.top() > view.top() && row.bottom() < view.bottom(),
        "scrolled to: {row:?} in {view:?}"
    );
    assert_eq!(cx.debug_bounds("sidebar-cursor"), Some(row), "its ring");
    // Scrolled away with the wheel, it stays made: the next key starts from it.
    scroll_to(&nimbra, cx, px(0.));
    assert!(row_of(cx, far).is_some());
    let made = made(cx, N);
    assert!(made.len() < N / 2, "only it, and those in view");
}

#[test]
fn a_label_scrolled_to_folds_those_inside_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_labels(&mut app, a_tree_of(60));
    let end = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.max_offset().y);
    scroll_to(&nimbra, cx, end / 2.);
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    let (_, row) = made(cx, 60)
        .into_iter()
        .filter(|(i, _)| i % 5 == 3)
        .find(|(_, row)| row.top() > view.top() + px(60.))
        .expect("a label with one inside");
    // Along the row to where its arrow is: a click there folds it.
    let mut x = row.left() + px(40.);
    let folded = loop {
        assert!(x < row.right(), "an arrow on the row");
        cx.simulate_click(point(x, row.center().y), Modifiers::none());
        cx.run_until_parked();
        let folded = nimbra.read_with(cx, |nimbra, _| nimbra.settings.collapsed.clone());
        if !folded.is_empty() {
            break folded;
        }
        x += px(4.);
    };
    assert_eq!(folded.len(), 1);
    // Every row is made while those under it fold, and no more once they have. The fold's
    // start is set here, so a slow machine can't let it end before the rows are counted.
    fold_started(&nimbra, cx, Duration::from_secs(3600), true);
    assert_eq!(made(cx, 60).len(), 60);
    fold_started(&nimbra, cx, FOLD * 2, false);
    assert!(made(cx, 60).len() < 30);
}

/// The labels' rows, drawn as when a fold ends once its lines are read and before its rows
/// are made, and how high they are together.
struct FoldEnding {
    nimbra: Entity<Nimbra>,
    key: String,
    height: Rc<Cell<Pixels>>,
}

impl Render for FoldEnding {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let key = self.key.clone();
        let rows: Vec<AnyElement> = self.nimbra.update(cx, |nimbra, cx| {
            let now = std::time::Instant::now();
            nimbra.settings.collapsed = vec![key.clone()];
            nimbra.label_folding.insert(key.clone(), (now, 1));
            let lines = nimbra.label_lines(nimbra.sidebar_now().label_rows());
            nimbra.label_folding.insert(key, (now - FOLD, 1));
            let t = nimbra.theme();
            lines
                .into_iter()
                .filter_map(|line| {
                    nimbra.label_in_view(&t, line, false, false, &None, "labels", 2, cx)
                })
                .collect()
        });
        let height = self.height.clone();
        let measure = gpui::canvas(
            move |bounds, _, _| height.set(bounds.size.height),
            |_, _, _, _| {},
        );
        let rows = div().relative().flex().flex_col().children(rows);
        div()
            .w(px(235.))
            .child(rows.child(measure.absolute().size_full()))
    }
}

#[test]
fn labels_folding_away_never_take_their_height_back_as_the_fold_ends() {
    let mut app = gpui::TestAppContext::single();
    let mut labels = vec![mail::Label::new("W", "Work")];
    let inside = |i| mail::Label::new(format!("W{i}"), format!("Work/{i:02}"));
    labels.extend((0..10).map(inside));
    labels.push(mail::Label::new("Z", "Zoo"));
    let (_one, nimbra, cx) = with_labels(&mut app, labels);
    let key = nimbra.read_with(cx, |nimbra, _| {
        let mut rows = nimbra.sidebar_now().label_rows().into_iter();
        let parent = rows.find(|row| row.label.parent);
        parent.expect("the label over the others").label.fold_key
    });
    let height = Rc::new(Cell::new(px(0.)));
    let ending = cx.new(|_| FoldEnding {
        nimbra: nimbra.clone(),
        key,
        height: height.clone(),
    });
    // Drawn until the fold has played.
    for _ in 0..3 {
        let ending = ending.clone();
        let space = gpui::size(px(235.), px(900.));
        cx.draw(point(px(0.), px(0.)), space, |_, _| {
            ending.into_any_element()
        });
        cx.executor().advance_clock(FOLD / 2);
    }
    // "Work" and "Zoo" alone.
    assert_eq!(height.get(), px(NAV_ROW * 2.));
}

#[test]
fn a_tag_dropped_on_one_that_was_out_of_view_takes_its_place() {
    use gpui::MouseButton;
    const N: usize = 40;
    let mut app = gpui::TestAppContext::single();
    let tags = (0..N).map(|i| mail::Label::tag(format!("T{i}"), format!("Tag {i:02}")));
    let (_one, nimbra, cx) = with_labels(&mut app, tags.collect());
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.clone());
    let (view, none) = (scroll.bounds(), Modifiers::none());
    scroll_to(&nimbra, cx, scroll.max_offset().y / 3.);
    assert_eq!(
        row_of(cx, View::Label(N - 1)),
        None,
        "the last is out of view"
    );
    let (held, from) = made(cx, N)
        .into_iter()
        .find(|(_, row)| row.contains(&view.center()))
        .expect("a tag at the middle");
    cx.simulate_mouse_down(from.center(), MouseButton::Left, none);
    cx.simulate_mouse_move(
        from.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(cx.update(|_, cx| cx.has_active_drag()), "a tag drags");
    cx.run_until_parked();
    assert_eq!(
        made(cx, N).len(),
        N,
        "each can take the drop once scrolled to"
    );
    // Held at the bottom until the last one shows, and let go on it.
    let last = point(view.center().x, view.bottom() - px(20.));
    cx.simulate_mouse_move(last, MouseButton::Left, none);
    for _ in 0..600 {
        if scroll.offset().y == -scroll.max_offset().y {
            break;
        }
        frames(cx, 1);
    }
    cx.simulate_mouse_move(last + point(px(1.), px(0.)), MouseButton::Left, none);
    frames(cx, 2);
    cx.simulate_mouse_up(last, MouseButton::Left, none);
    cx.run_until_parked();
    let order = nimbra.read_with(cx, |nimbra, _| {
        let order = nimbra.settings.sidebar_order.values().next().cloned();
        order.expect("the tags in a new order")
    });
    assert_eq!(order[N - 1], format!("T{held}"), "{order:?}");
    // Its card landed and the rows back in their places: only those in view again, there.
    let key = view_key(View::Label(held)) as u64;
    for _ in 0..600 {
        if !crate::glide::flying(key) {
            break;
        }
        frames(cx, 1);
    }
    frames(cx, 2);
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    let shown = painted(cx, view);
    let some = made(cx, N);
    assert!(some.len() < N, "{} rows made", some.len());
    make_every_row(&nimbra, cx, true);
    assert_eq!(painted(cx, view), shown);
    let every = made(cx, N);
    assert!(some.iter().all(|row| every.contains(row)));
}

#[test]
fn a_folded_section_keeps_only_the_open_label() {
    const N: usize = 60;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_labels(&mut app, a_tree_of(N));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.mailbox = View::Label(20);
        nimbra.toggle_fold("labels", cx);
    });
    fold_started(&nimbra, cx, FOLD * 2, false);
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.clone());
    scroll_to(&nimbra, cx, scroll.max_offset().y);
    let rows: Vec<usize> = made(cx, N).into_iter().map(|(i, _)| i).collect();
    assert_eq!(rows, [20]);
}

#[test]
fn a_swipe_shows_the_labels_of_the_space_beside() {
    use crate::swipe::Phase;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, _home) = launched_in_spaces(&mut app);
    // The Space shown has no label, the one beside it ten.
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.every_labels.is_empty());
        nimbra.account_labels.insert(ids[2].clone(), a_tree_of(10));
        let start = std::time::Instant::now();
        nimbra.space_step(Phase::Started, 0., 0., start, cx);
        for i in 1..=3 {
            let at = start + Duration::from_millis(8 * i);
            nimbra.space_step(Phase::Moved, 50., 0., at, cx);
        }
        assert!(nimbra.space_pager.moving());
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(made(cx, 10).len(), 10, "its own, on its page");
    nimbra.read_with(cx, |nimbra, _| assert!(nimbra.labels.is_empty()));
}

#[test]
fn all_inboxes_labels_are_made_in_view_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, ..) = launched_in_spaces(&mut app);
    cx.simulate_resize(gpui::size(px(1200.), px(560.)));
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.every_mode());
        nimbra.every_labels = (0..60)
            .map(|i| NamedLabel {
                name: format!("Label {i:02}"),
                ids: vec![(ids[0].clone(), format!("L{i}"))],
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    let row = |i| View::every(View::Label(i));
    assert_eq!(row_of(cx, row(50)), None);
    let end = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.max_offset().y);
    scroll_to(&nimbra, cx, end);
    assert!(row_of(cx, row(59)).is_some());
    assert_eq!(row_of(cx, row(0)), None);
}

/// Labels that fill more than the window, and a tag under them.
fn labels_and_a_tag() -> Vec<mail::Label> {
    let mut labels = a_tree_of(60);
    let mut tag = mail::Label::new("T", "Todo");
    tag.kind = mail::LabelKind::Tag;
    labels.push(tag);
    labels
}

/// Where the docked title of the section `key` was drawn last, if it is docked.
fn docked(cx: &mut VisualTestContext, key: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(format!("docked-{key}").leak())
}

/// Clicks the docked title of the section `key`, and waits until the sidebar is there.
fn go_to(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, key: &str) {
    let title = docked(cx, key).expect("docked");
    cx.simulate_click(title.center(), Modifiers::default());
    for _ in 0..500 {
        if nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_glide.is_none()) {
            break;
        }
        frames(cx, 1);
    }
    frames(cx, 2);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_glide.is_none()));
}

#[gpui::test]
fn a_docked_title_scrolls_to_its_section_and_back(app: &mut gpui::TestAppContext) {
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    frames(cx, 3);
    let tag = View::Label(60);
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    // The tags are far below: their title is at the bottom, and no label shows under it.
    let title = docked(cx, "tags").expect("the tags' title is docked");
    assert!((title.bottom() - view.bottom()).abs() < px(1.));
    assert_eq!(docked(cx, "mailbox"), None);

    go_to(&nimbra, cx, "tags");
    assert_eq!(docked(cx, "tags"), None);
    let row = row_of(cx, tag).expect("the tag is drawn");
    assert!(row.top() >= view.top() && row.bottom() <= view.bottom());
    // What is above is at the top now, in order.
    let (mailbox, labels) = (docked(cx, "mailbox"), docked(cx, "labels"));
    let (mailbox, labels) = (mailbox.expect("docked"), labels.expect("docked"));
    assert_eq!(mailbox.bottom(), labels.top());

    go_to(&nimbra, cx, "mailbox");
    assert_eq!(docked(cx, "mailbox"), None);
    assert!(docked(cx, "tags").is_some());
}

#[gpui::test]
fn each_account_docks_its_tags_after_all_inboxes_too(app: &mut gpui::TestAppContext) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (_one, ids, nimbra, cx) = launched_with(app, &servers);
    cx.simulate_resize(gpui::size(px(1200.), px(640.)));
    let go = |row: SidebarRow, cx: &mut VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.go_to_row(row, cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |nimbra, cx| {
            nimbra.labels = labels_and_a_tag();
            nimbra.every_labels = (0..60)
                .map(|i| NamedLabel {
                    name: format!("Label {i:02}"),
                    ids: vec![(ids[0].clone(), format!("L{i}"))],
                })
                .collect();
            nimbra.sidebar_scroll.set_offset(point(px(0.), px(0.)));
            cx.notify();
        });
        frames(cx, 4);
    };
    for id in [&ids[1], &ids[0]] {
        go(SidebarRow::Account(id.clone()), cx);
        assert!(docked(cx, "tags").is_some(), "at the top");
        scroll_to(&nimbra, cx, px(700.));
        frames(cx, 2);
        for key in ["accounts", "mailbox", "labels", "tags"] {
            assert!(docked(cx, key).is_some(), "{key} halfway");
        }
        go_to(&nimbra, cx, "tags");
        assert!(row_of(cx, View::Label(60)).is_some());
        // And from every account's mailboxes to the next account.
        go(SidebarRow::AllInboxes, cx);
        assert!(nimbra.read_with(cx, |nimbra, _| nimbra.every_mode()));
    }
}

#[gpui::test]
fn no_title_docks_with_the_setting_off(app: &mut gpui::TestAppContext) {
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    let set = |on: bool, cx: &mut VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            let mut prefs = nimbra.sidebar_prefs;
            prefs.titles_in_view = on;
            nimbra.set_sidebar_prefs(prefs, cx);
        });
        frames(cx, 3);
    };
    scroll_to(&nimbra, cx, px(700.));
    frames(cx, 2);
    assert!(docked(cx, "mailbox").is_some() && docked(cx, "tags").is_some());
    set(false, cx);
    for key in ["mailbox", "labels", "tags"] {
        assert_eq!(docked(cx, key), None, "{key}");
    }
    // The rows go up to the sidebar's own edges again.
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    let rows = made(cx, 60);
    assert!(rows.first().expect("rows").1.top() <= view.top());
    assert!(rows.last().expect("rows").1.bottom() >= view.bottom());
    set(true, cx);
    assert!(docked(cx, "mailbox").is_some() && docked(cx, "tags").is_some());
}

#[gpui::test]
fn a_docked_title_unfolds_its_section(app: &mut gpui::TestAppContext) {
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    nimbra.update(cx, |nimbra, cx| {
        nimbra.settings.collapsed.push("tags".into());
        cx.notify();
    });
    frames(cx, 3);
    go_to(&nimbra, cx, "tags");
    let open = nimbra.read_with(cx, |n, _| !n.settings.collapsed.iter().any(|k| k == "tags"));
    assert!(open);
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    let row = row_of(cx, View::Label(60)).expect("the tag is drawn");
    assert!(row.bottom() <= view.bottom());
}

#[gpui::test]
fn the_wheel_scrolls_the_rows_over_a_docked_title_and_stops_its_glide(
    app: &mut gpui::TestAppContext,
) {
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    frames(cx, 3);
    let title = docked(cx, "tags").expect("docked");
    cx.simulate_click(title.center(), Modifiers::default());
    cx.simulate_event(ScrollEvent {
        position: title.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-100.))),
        ..Default::default()
    });
    frames(cx, 3);
    let (at, gliding) = nimbra.read_with(cx, |nimbra, _| {
        (
            nimbra.sidebar_scroll.offset().y,
            nimbra.sidebar_glide.is_some(),
        )
    });
    // The wheel's way, and no more than the glide's first steps with it.
    assert!(at <= px(-100.) && at > px(-200.), "{at:?}");
    assert!(!gliding);
}

/// The sidebar's titles that are docked.
fn docked_titles(cx: &mut VisualTestContext) -> Vec<&'static str> {
    let keys = ["accounts", "mailbox", "labels", "tags"];
    keys.into_iter()
        .filter(|key| docked(cx, key).is_some())
        .collect()
}

/// Turns the wheel far past the sidebar's top (`up`) or bottom, where it is: its very next
/// frame docks the titles the last one did.
fn wheel_past(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, up: bool) {
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    frames(cx, 2);
    let titles = docked_titles(cx);
    cx.simulate_event(ScrollEvent {
        position: view.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(if up { 900. } else { -900. }))),
        ..Default::default()
    });
    assert_eq!(docked_titles(cx), titles, "up: {up}");
}

#[gpui::test]
fn no_title_docks_when_the_wheel_turns_over_a_sidebar_that_fits(app: &mut gpui::TestAppContext) {
    let (_one, nimbra, cx) = with_labels(app, a_tree_of(3));
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    frames(cx, 3);
    let end = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.max_offset().y);
    assert_eq!(end, px(0.), "everything fits");
    assert!(docked_titles(cx).is_empty());
    for up in [false, true] {
        wheel_past(&nimbra, cx, up);
    }
}

#[gpui::test]
fn the_wheel_past_an_end_docks_no_other_title(app: &mut gpui::TestAppContext) {
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    frames(cx, 3);
    wheel_past(&nimbra, cx, true);
    let end = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.max_offset().y);
    scroll_to(&nimbra, cx, end);
    assert!(!docked_titles(cx).contains(&"tags"), "in view at the end");
    wheel_past(&nimbra, cx, false);
}

#[gpui::test]
fn a_row_held_at_the_docked_titles_scrolls_the_rows_beside_them(app: &mut gpui::TestAppContext) {
    use gpui::MouseButton;
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    let none = Modifiers::none();
    scroll_to(&nimbra, cx, px(700.));
    frames(cx, 2);
    let (labels, tags) = (docked(cx, "labels"), docked(cx, "tags"));
    let (labels, tags) = (labels.expect("docked"), tags.expect("docked"));
    let middle = labels.bottom() + (tags.top() - labels.bottom()) / 2.;
    let from = point(labels.center().x, middle);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(from + point(px(0.), px(6.)), MouseButton::Left, none);
    assert!(cx.update(|_, cx| cx.has_active_drag()), "a label drags");
    frames(cx, 3);
    let at = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.offset().y)
    };
    let start = at(cx);
    assert_eq!(start, px(-700.), "it holds still in the middle");
    // Over the last row before the titles at the bottom, then the first after those on top.
    cx.simulate_mouse_move(point(from.x, tags.top() - px(6.)), MouseButton::Left, none);
    frames(cx, 10);
    let down = at(cx);
    assert!(down < start, "{down:?}");
    cx.simulate_mouse_move(
        point(from.x, labels.bottom() + px(6.)),
        MouseButton::Left,
        none,
    );
    frames(cx, 10);
    assert!(at(cx) > down, "{:?}", at(cx));
    cx.simulate_mouse_up(from, MouseButton::Left, none);
}

#[gpui::test]
fn the_keys_keep_their_row_clear_of_the_docked_titles(app: &mut gpui::TestAppContext) {
    let (_one, nimbra, cx) = with_labels(app, labels_and_a_tag());
    frames(cx, 3);
    nimbra.update(cx, |nimbra, cx| nimbra.focus_sidebar(cx));
    let rows = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_now().rows());
    let steps = (0..rows.len()).chain((0..rows.len()).rev());
    for at in steps {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.sidebar_cursor = at;
            nimbra.reveal_cursor.set(true);
            cx.notify();
        });
        frames(cx, 2);
        let SidebarRow::Mailbox(view @ View::Label(_)) = rows[at] else {
            continue;
        };
        let row = row_of(cx, view).expect("the row with the keys is made");
        for key in ["mailbox", "labels", "tags"] {
            if let Some(title) = docked(cx, key) {
                assert!(!title.intersects(&row), "{key} covers row {at}");
            }
        }
    }
}

/// Two accounts with mail in their inbox categories, signed in, with these styles, on All
/// inboxes.
fn all_inboxes_with(
    app: &mut gpui::TestAppContext,
    styles: [CategoryStyle; 2],
) -> (OneApp, Vec<String>, Entity<Nimbra>, &mut VisualTestContext) {
    let (work, home) = (Fake::new("me@work.example"), Fake::new("me@home.example"));
    let mail = [
        (&work, "w-ann", "CATEGORY_PERSONAL", 5_000),
        (&work, "w-news", "CATEGORY_PROMOTIONS", 4_000),
        (&home, "h-bob", "CATEGORY_PERSONAL", 3_000),
        (&home, "h-bill", "CATEGORY_UPDATES", 2_000),
    ];
    for (server, id, category, at) in mail {
        server.add(Fake::thread(id, &["INBOX", "UNREAD", category], at));
    }
    let (one, ids, nimbra, cx) = both_connected(app, &[work, home]);
    nimbra.update(cx, |nimbra, cx| {
        for (id, style) in ids.iter().zip(styles) {
            nimbra.settings.inbox_categories.insert(id.clone(), style);
        }
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    (one, ids, nimbra, cx)
}

/// The inbox categories the sidebar lists.
fn categories(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<View> {
    nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_now().section("split"))
}

#[test]
fn a_category_under_all_inboxes_lists_every_accounts_mail() {
    let mut app = gpui::TestAppContext::single();
    let on = CategoryStyle::Categories;
    let (_one, _, nimbra, cx) = all_inboxes_with(&mut app, [on, on]);
    let [people, notifications, newsletters] =
        [View::Primary, View::Updates, View::Promotions].map(View::every);
    // Newest first, `*` for unread.
    let listed = [
        (people, vec!["w-ann*", "h-bob*"]),
        (notifications, vec!["h-bill*"]),
        (newsletters, vec!["w-news*"]),
    ];
    for (view, ids) in listed {
        nimbra.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(view), cx));
        cx.run_until_parked();
        assert_eq!(rows(&nimbra, cx), ids, "{view:?}");
        // Every account's categories still, each with every account's unread.
        assert_eq!(
            categories(&nimbra, cx),
            [people, notifications, newsletters]
        );
        let count = nimbra.read_with(cx, |n, _| n.every_count(view));
        assert_eq!(count, Some(ids.len().to_string()), "{view:?}");
    }
    // Archiving there takes it out of the category and its count, in its own account.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.go_to_row(SidebarRow::Mailbox(people), cx)
    });
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = (0..nimbra.mails.len())
            .find(|&i| nimbra.mails[i].id.as_deref() == Some("h-bob"))
            .expect("the other account's is listed");
        nimbra.remove_selected(mail::Change::Archive, cx);
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["w-ann*"]);
    let count = nimbra.read_with(cx, |n, _| n.every_count(people));
    assert_eq!(count, Some("1".to_string()));
}

#[test]
fn all_inboxes_lists_only_the_categories_some_account_has() {
    let mut app = gpui::TestAppContext::single();
    let (on, off) = (CategoryStyle::Categories, CategoryStyle::Off);
    let (_one, ids, nimbra, cx) = all_inboxes_with(&mut app, [on, off]);
    // One account has them: listed, with its mail alone.
    let people = View::every(View::Primary);
    nimbra.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(people), cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["w-ann*"]);
    // None has: no section, nor its title.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.settings.inbox_categories.insert(ids[0].clone(), off);
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    assert!(categories(&nimbra, cx).is_empty());
    assert!(!nimbra.read_with(cx, |n, _| n.sidebar_now().titled("split")));
}

#[test]
fn moving_a_category_under_all_inboxes_keeps_the_inbox_first() {
    let mut app = gpui::TestAppContext::single();
    let on = CategoryStyle::Categories;
    let (_one, ids, nimbra, cx) = all_inboxes_with(&mut app, [on, on]);
    let people = View::every(View::Primary);
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.move_sidebar_row(people, 1, cx))
    });
    assert_eq!(
        categories(&nimbra, cx),
        [View::Updates, View::Primary, View::Promotions].map(View::every)
    );
    // An account's own section has the same order, under its Inbox.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert_eq!(
        categories(&nimbra, cx),
        [View::Inbox, View::Updates, View::Primary, View::Promotions]
    );
}

#[test]
fn a_category_has_only_the_mail_of_accounts_with_it() {
    let mut app = gpui::TestAppContext::single();
    let styles = [CategoryStyle::Categories, CategoryStyle::ImportantOther];
    let (_one, _, nimbra, cx) = all_inboxes_with(&mut app, styles);
    // Work has People and the like, home Important and Other: each its own mail alone.
    for (view, ids) in [
        (View::Primary, vec!["w-ann*"]),
        (View::Updates, vec![]),
        (View::Priority, vec!["h-bob*", "h-bill*"]),
        (View::Other, vec![]),
    ] {
        let view = View::every(view);
        nimbra.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(view), cx));
        cx.run_until_parked();
        assert_eq!(rows(&nimbra, cx), ids, "{view:?}");
        let count = nimbra.read_with(cx, |n, _| n.every_count(view));
        let unread = (!ids.is_empty()).then(|| ids.len().to_string());
        assert_eq!(count, unread, "{view:?}");
    }
}

#[test]
fn new_mail_of_an_account_without_categories_stays_out_of_them() {
    let mut app = gpui::TestAppContext::single();
    let styles = [CategoryStyle::Categories, CategoryStyle::Off];
    let (_one, ids, nimbra, cx) = all_inboxes_with(&mut app, styles);
    let people = View::every(View::Primary);
    nimbra.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(people), cx));
    cx.run_until_parked();
    let arrive = |cx: &mut VisualTestContext, account: &String, id: &str| {
        let mut mail = nimbra.read_with(cx, |n, _| n.mails[0].clone());
        (mail.id, mail.account) = (Some(id.to_string()), Some(account.clone()));
        nimbra.update(cx, |n, cx| n.arrived(account, vec![mail], cx));
        cx.run_until_parked();
    };
    arrive(cx, &ids[1], "h-new");
    assert_eq!(rows(&nimbra, cx), ["w-ann*"]);
    // The other account's does show.
    arrive(cx, &ids[0], "w-new");
    let mut listed = rows(&nimbra, cx);
    listed.sort();
    assert_eq!(listed, ["w-ann*", "w-new*"]);
}

#[test]
fn a_category_no_account_has_any_more_gives_way_to_all_inboxes() {
    let mut app = gpui::TestAppContext::single();
    let styles = [CategoryStyle::Categories, CategoryStyle::Off];
    let (_one, ids, nimbra, cx) = all_inboxes_with(&mut app, styles);
    let people = View::every(View::Primary);
    let open = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.mailbox);
    nimbra.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(people), cx));
    cx.run_until_parked();
    assert_eq!(open(cx), people);
    // As when its account is turned off or leaves the Space: the list is checked again.
    nimbra.update(cx, |nimbra, cx| {
        let off = CategoryStyle::Off;
        nimbra.settings.inbox_categories.insert(ids[0].clone(), off);
        nimbra.refresh(cx);
    });
    cx.run_until_parked();
    assert_eq!(open(cx), View::ALL_INBOXES);
    // Nor is it gone back to.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(people, cx));
    cx.run_until_parked();
    assert_eq!(open(cx), View::ALL_INBOXES);
}

#[test]
fn a_notification_leaves_a_category_its_account_does_not_have() {
    let mut app = gpui::TestAppContext::single();
    let styles = [CategoryStyle::Categories, CategoryStyle::Off];
    let (_one, ids, nimbra, cx) = all_inboxes_with(&mut app, styles);
    let people = View::every(View::Primary);
    for (account, thread, view) in [(0, "w-ann", people), (1, "h-bob", View::ALL_INBOXES)] {
        nimbra.update(cx, |n, cx| n.go_to_row(SidebarRow::Mailbox(people), cx));
        cx.run_until_parked();
        let id = format!("acct:{}:{thread}", ids[account]);
        nimbra.update(cx, |nimbra, cx| nimbra.open_thread(id, cx));
        cx.run_until_parked();
        let (open, selected) = nimbra.read_with(cx, |nimbra, _| {
            (nimbra.mailbox, nimbra.mails[nimbra.selected].id.clone())
        });
        assert_eq!((open, selected.as_deref()), (view, Some(thread)));
    }
}

#[test]
fn reset_order_on_a_category_under_all_inboxes_resets_the_categories() {
    let mut app = gpui::TestAppContext::single();
    let on = CategoryStyle::Categories;
    let (_one, _, nimbra, cx) = all_inboxes_with(&mut app, [on, on]);
    let before = categories(&nimbra, cx);
    let mailboxes = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.sidebar_now().section("mailbox"))
    };
    let first = mailboxes(cx)[0];
    nimbra.update(cx, |nimbra, cx| {
        nimbra.move_sidebar_row(before[0], 1, cx);
        nimbra.set_hidden(before[2], true, cx);
        nimbra.move_sidebar_row(first, 1, cx);
    });
    let moved = mailboxes(cx);
    assert_eq!(categories(&nimbra, cx), [before[1], before[0]]);
    nimbra.update(cx, |nimbra, cx| {
        let reset = super::super::keyboard_menus::SideAction::ResetOrder;
        nimbra.run_side_action(Menu::Mailbox(before[0]), reset, cx)
    });
    assert_eq!(categories(&nimbra, cx), before);
    // The mailboxes keep the order they were put in.
    assert_eq!(mailboxes(cx), moved);
}

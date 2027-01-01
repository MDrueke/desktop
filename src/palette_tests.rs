//! The command palette, as a user does it: ⌘K, words typed, Return on the first row.

use super::*;
use crate::app::app_tests::{asked_of, launched_with, open_the_top, rows, wait};
use crate::app::spaces_tests::launched_in_spaces;
use gpui::{Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, VisualTestContext, point};
use nimbra_core::testing::Fake;

/// An account whose inbox has `w1`, and whose older mail, out of the inbox, has `old`.
fn server() -> Arc<Fake> {
    let fake = Fake::new("me@work.example");
    fake.add(Fake::thread("w1", &["INBOX"], 2_000));
    fake.add(Fake::thread("old", &[], 1_000));
    fake
}

/// ⌘K, `words` typed: what the first row does.
fn palette(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, words: &str) -> PaletteRun {
    cx.simulate_keystrokes("secondary-k");
    cx.simulate_input(words);
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        nimbra.palette_rows.first().expect("a row").run.clone()
    })
}

#[test]
fn a_command_found_by_its_name_runs_on_return() {
    let work = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    open_the_top(cx);
    assert_eq!(
        palette(&nimbra, cx, "star"),
        PaletteRun::Command("toggle-star")
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(
        !nimbra.read_with(cx, |n, _| n.palette),
        "the palette closes"
    );
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert_eq!(rows(&nimbra, cx), ["w1+"]);
}

#[test]
fn a_mailbox_found_by_its_name_opens_on_return() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    palette(&nimbra, cx, "sent");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == View::Sent));
}

/// An empty mailbox has no list, but the palette still shows over it and takes the keys:
/// its field has the keyboard, so a palette not drawn would leave every key with nothing.
#[test]
fn the_palette_opens_over_an_empty_mailbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Spam, cx));
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty(), "nothing in Spam");
    cx.simulate_keystrokes("secondary-k escape");
    cx.run_until_parked();
    assert!(
        !nimbra.read_with(cx, |n, _| n.palette),
        "Esc closes the palette"
    );
    palette(&nimbra, cx, "sent");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == View::Sent));
}

#[test]
fn a_conversations_commands_are_listed_only_with_one_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let offered = |cx: &mut VisualTestContext, words: &str| {
        nimbra.read_with(cx, |nimbra, _| {
            let rows = nimbra.command_rows(words);
            rows.iter()
                .any(|row| row.run == PaletteRun::Command("toggle-star"))
        })
    };
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    assert!(nimbra.read_with(cx, |n, _| n.aimless()), "none opened yet");
    assert!(!offered(cx, ""));
    assert!(!offered(cx, "star"));
    open_the_top(cx);
    assert!(offered(cx, ""));
    assert!(offered(cx, "star"));
}

/// The mailboxes ⌘K lists for `words`.
fn mailboxes_found(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, words: &str) -> Vec<View> {
    nimbra.read_with(cx, |nimbra, _| {
        let rows = nimbra.command_rows(words).into_iter();
        rows.filter_map(|row| match row.run {
            PaletteRun::Go(SidebarRow::Mailbox(view)) => Some(view.base()),
            _ => None,
        })
        .collect()
    })
}

#[test]
fn words_find_what_the_sidebar_folds_away_or_hides() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    nimbra.update(cx, |nimbra, _| {
        nimbra.settings.collapsed = vec!["mailbox".into()];
        nimbra.settings.sidebar_hidden = vec!["trash".into()];
    });
    // With nothing typed, as the sidebar shows.
    let listed = mailboxes_found(&nimbra, cx, "");
    assert!(!listed.contains(&View::Sent), "{listed:?}");
    assert!(!listed.contains(&View::Trash), "{listed:?}");
    assert!(mailboxes_found(&nimbra, cx, "sent").contains(&View::Sent));
    assert!(mailboxes_found(&nimbra, cx, "trash").contains(&View::Trash));
    palette(&nimbra, cx, "sent");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == View::Sent));
}

#[test]
fn a_space_found_by_its_name_opens_on_return() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    assert_eq!(
        palette(&nimbra, cx, "space home"),
        PaletteRun::GoSpace(home.clone())
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.settings.active_space_id() == home));
}

#[test]
fn words_no_command_has_search_the_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    assert_eq!(
        palette(&nimbra, cx, "Subject old"),
        PaletteRun::Search("Subject old".into())
    );
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == View::Search));
    assert_eq!(rows(&nimbra, cx), ["old"]);
}

/// The labels ⌘K lists for the open account, or with `every` for All inboxes, by their
/// places in its list, each with its name and how much of it is its path.
fn labels_to_go_to(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    every: bool,
) -> Vec<(usize, String, usize)> {
    let mut found: Vec<_> = nimbra.read_with(cx, |nimbra, _| {
        let rows = nimbra.command_rows("").into_iter();
        rows.filter_map(|row| match row.run {
            PaletteRun::Go(SidebarRow::Mailbox(view)) if view.is_every() == every => {
                match view.base() {
                    View::Label(index) => Some((index, row.label, row.path)),
                    _ => None,
                }
            }
            _ => None,
        })
        .collect()
    });
    found.sort();
    found
}

/// The labels Move to lists, by their ids, each with its name.
fn labels_to_move_to(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<(String, String)> {
    nimbra.read_with(cx, |nimbra, _| {
        let rows = nimbra.move_rows("").into_iter();
        rows.filter_map(|row| match row.run {
            PaletteRun::Move(MoveTarget::Label(id)) => Some((id, row.label)),
            _ => None,
        })
        .collect()
    })
}

#[test]
fn labels_are_listed_by_their_names_as_the_sidebar_shows_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    open_the_top(cx);
    let own = |labels: Vec<mail::Label>, cx: &mut VisualTestContext| {
        nimbra.update(cx, |nimbra, _| nimbra.labels = labels);
        let named = |(id, name): (String, String)| format!("{id} {name}");
        (
            labels_to_go_to(&nimbra, cx, false),
            labels_to_move_to(&nimbra, cx)
                .into_iter()
                .map(named)
                .collect::<Vec<_>>(),
        )
    };
    let team = |id: &str, name: &str, role| mail::Label {
        shared: Some(mail::Shared {
            group: "shared/team".into(),
            name: "Team".into(),
            role,
        }),
        ..mail::Label::new(id, name)
    };
    // Kept inside the inbox: without its part, but for a shared mailbox's folders.
    let (go, to) = own(
        vec![
            mail::Label::new("L1", "Home"),
            mail::Label::new("L2", "INBOX/Work/Taxes"),
            team("S1", "Inbox", Some(mail::Role::Inbox)),
            team("S2", "INBOX/Old", None),
        ],
        cx,
    );
    assert_eq!(
        go,
        [
            (0, "Home".to_string(), 0),
            (1, "Work/Taxes".to_string(), 5),
            (2, "Team/Inbox".to_string(), 5),
            (3, "Team/INBOX/Old".to_string(), 11),
        ]
    );
    assert_eq!(to, ["L1 Home", "L2 Work/Taxes"]);
    // Inside a label named as the inbox is: the whole name.
    let (go, to) = own(
        vec![
            mail::Label::new("L1", "INBOX"),
            mail::Label::new("L2", "INBOX/Work"),
        ],
        cx,
    );
    assert_eq!(
        go,
        [
            (0, "INBOX".to_string(), 0),
            (1, "INBOX/Work".to_string(), 6)
        ]
    );
    assert_eq!(to, ["L1 INBOX", "L2 INBOX/Work"]);
    // Proton Mail Bridge's, without its Folders and Labels.
    let bridge = |id: &str, name: &str, part| mail::Label {
        proton: Some(part),
        ..mail::Label::new(id, name)
    };
    let (go, to) = own(
        vec![
            bridge("F1", "Folders/Work/Clients", mail::Proton::Folders),
            bridge("T1", "Labels/Todo", mail::Proton::Labels),
        ],
        cx,
    );
    assert_eq!(
        go,
        [
            (0, "Work/Clients".to_string(), 5),
            (1, "Todo".to_string(), 0)
        ]
    );
    assert!(to.contains(&"F1 Work/Clients".to_string()), "{to:?}");
}

#[test]
fn every_accounts_labels_are_listed_as_their_own_account_shows_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, ..) = launched_in_spaces(&mut app);
    nimbra.update(cx, |nimbra, _| {
        assert!(nimbra.every_mode());
        nimbra.labels = ["Folders/Home", "INBOX/Work"]
            .map(|name| mail::Label::new(name, name))
            .into();
        nimbra.every_labels = ["Folders/Home", "INBOX/Work"]
            .map(|name| nimbra_core::listing::NamedLabel {
                name: name.into(),
                ids: vec![(ids[0].clone(), name.into())],
            })
            .into();
    });
    assert_eq!(
        labels_to_go_to(&nimbra, cx, true),
        [
            (0, "Folders/Home".to_string(), 0),
            (1, "Work".to_string(), 0),
        ]
    );
}

/// Off a Mac these are Compose and Print, everywhere but here.
#[test]
fn ctrl_n_and_ctrl_p_move_through_the_palette() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    cx.simulate_keystrokes("secondary-k");
    cx.run_until_parked();
    let mut lit_after = |key: &str| {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| (n.palette, n.compose.is_some(), n.palette_sel))
    };
    assert_eq!(lit_after("ctrl-n"), (true, false, 1));
    assert_eq!(lit_after("ctrl-n"), (true, false, 2));
    assert_eq!(lit_after("ctrl-p"), (true, false, 1));
}

/// ⌘K on an account with `n` labels, many more rows than the bar shows at once: how many
/// it lists.
fn a_long_palette(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, n: usize) -> usize {
    nimbra.update(cx, |nimbra, _| {
        nimbra.labels = (0..n)
            .map(|i| mail::Label::new(format!("L{i}"), format!("Label {i:03}")))
            .collect();
    });
    cx.simulate_keystrokes("secondary-k");
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| nimbra.palette_rows.len())
}

/// The rows of the bar that were made, of its first `n`, and where.
fn made(cx: &mut VisualTestContext, n: usize) -> Vec<(usize, Bounds<Pixels>)> {
    (0..n)
        .filter_map(|i| Some((i, cx.debug_bounds(format!("palette-row-{i}").leak())?)))
        .collect()
}

/// Every row that shows in the bar is made, and few others: with the list's place, `rows`.
fn made_where_they_show(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    rows: usize,
) -> Vec<usize> {
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.palette_scroll.clone());
    let lit = nimbra.read_with(cx, |nimbra, _| nimbra.palette_sel);
    let view = scroll.bounds();
    let made = made(cx, rows);
    for i in 0..rows {
        // A row's line is at the bottom of its place, under its heading if it has one.
        let mut place = scroll.bounds_for_item(i).expect("its place");
        place.origin.y += scroll.offset().y;
        let height = crate::ui::to_screen(PALETTE_ROW);
        let line = Bounds::from_corners(
            point(place.left(), place.bottom() - height),
            place.bottom_right(),
        );
        let found = made.iter().find(|(row, _)| *row == i).map(|(_, at)| *at);
        let shows = line.intersects(&view) || i == lit;
        assert_eq!(found, shows.then_some(line), "row {i} in {view:?}");
    }
    made.into_iter().map(|(i, _)| i).collect()
}

#[test]
fn a_long_palette_makes_only_the_rows_it_shows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let rows = a_long_palette(&nimbra, cx, 80);
    assert!(rows > 80, "{rows}");
    let made = made_where_they_show(&nimbra, cx, rows);
    assert!(made.len() < 20, "{made:?}");
    // ↑ from the first is the last, scrolled to; ↓ goes back to the first.
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    let last = made_where_they_show(&nimbra, cx, rows);
    assert_eq!(last.last(), Some(&(rows - 1)));
    assert!(last.len() > 5, "and those over it: {last:?}");
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    assert_eq!(made_where_they_show(&nimbra, cx, rows), made);
    // ↓ through them all, each scrolled to as it is lit.
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.palette_scroll.clone());
    for i in 1..rows {
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        made_where_they_show(&nimbra, cx, rows);
        let row = cx
            .debug_bounds(format!("palette-row-{i}").leak())
            .expect("the lit row");
        let view = scroll.bounds();
        assert!(
            row.top() >= view.top() && row.bottom() <= view.bottom(),
            "row {i} whole in view: {row:?} in {view:?}"
        );
    }
}

#[test]
fn a_row_of_the_palette_scrolled_to_opens_with_a_click() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let rows = a_long_palette(&nimbra, cx, 80);
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.palette_scroll.bounds());
    for _ in 0..12 {
        cx.simulate_event(ScrollEvent {
            position: view.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-131.))),
            ..Default::default()
        });
        made_where_they_show(&nimbra, cx, rows);
    }
    let (row, at) = made(cx, rows)
        .into_iter()
        .find(|(_, at)| at.contains(&view.center()))
        .expect("a row at the middle");
    let run = nimbra.read_with(cx, |nimbra, _| nimbra.palette_rows[row].run.clone());
    let PaletteRun::Go(SidebarRow::Mailbox(view)) = run else {
        panic!("a label's row: {run:?}");
    };
    cx.simulate_click(at.center(), Modifiers::none());
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        assert!(!nimbra.palette);
        assert_eq!(nimbra.mailbox, view);
    });
}

#[test]
fn words_typed_with_the_palette_scrolled_show_their_first_rows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    a_long_palette(&nimbra, cx, 80);
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    cx.simulate_input("label");
    cx.run_until_parked();
    let rows = nimbra.read_with(cx, |nimbra, _| nimbra.palette_rows.len());
    assert!(rows >= 80, "{rows}");
    let made = made_where_they_show(&nimbra, cx, rows);
    assert_eq!(made.first(), Some(&0));
    assert!(made.len() > 5 && made.len() < 20, "{made:?}");
}

#[test]
fn a_quick_action_runs_by_its_name_only_where_it_can() {
    let work = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    crate::quick_actions::set_current(vec![crate::quick_actions::QuickAction {
        id: "quick-1".into(),
        name: "Zebra".into(),
        key: Some("q".into()),
        star: Some(true),
        then: crate::quick_actions::Then::Archive,
        ..Default::default()
    }]);
    open_the_top(cx);
    assert_eq!(
        palette(&nimbra, cx, "zebra"),
        PaletteRun::Quick("quick-1".into())
    );
    let row = nimbra.read_with(cx, |n, _| n.palette_rows[0].clone());
    assert_eq!(
        (row.hint.as_str(), row.key.as_ref()),
        ("Star · Archive", "Q")
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(asked_of(&work, "w1"), ["Star", "Archive"]);
    // In the Trash there is nothing for it to do.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Trash, cx));
    cx.run_until_parked();
    assert_ne!(
        palette(&nimbra, cx, "zebra"),
        PaletteRun::Quick("quick-1".into())
    );
}

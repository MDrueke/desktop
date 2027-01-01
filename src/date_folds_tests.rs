//! The list's date groups folded under their headings (in GPUI's test app, with a server in
//! memory, as `app_tests`).

use super::app_tests::{launched_with, open_the_top, rows};
use super::list::Slot;
use super::sender_groups_tests::{group, inbox_of};
use super::sidebar::FOLD;
use super::*;
use crate::when::Age;
use gpui::{Modifiers, VisualTestContext, point};

/// Gives the conversations their dates, whatever the time it is, in the list's order.
fn dated(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, ages: &[Age]) {
    nimbra.update(cx, |n, cx| {
        for (mail, age) in n.mails.iter_mut().zip(ages) {
            mail.age = *age;
        }
        cx.notify();
    });
    cx.run_until_parked();
}

/// A click on a date's heading, and its rows done moving (timed on the clock).
fn click(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, heading: &'static str) {
    let at = cx.debug_bounds(heading).expect("the heading").origin;
    cx.simulate_click(
        point(at.x + gpui::px(20.), at.y + gpui::px(20.)),
        Modifiers::none(),
    );
    std::thread::sleep(FOLD + Duration::from_millis(30));
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// The list as drawn: each heading, and each conversation by its id.
fn shown(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.list_slots(&n.shown_rows())
            .into_iter()
            .filter_map(|slot| match slot {
                Slot::Header(age) => Some(format!("{age:?}")),
                Slot::Row(i) => n.mails[i].id.clone(),
                Slot::Group(i) => Some(format!("{} and more", n.mails[i].id.clone()?)),
                _ => None,
            })
            .collect()
    })
}

const FOUR: [(&str, &str); 4] = [
    ("a1", "ana@x.example"),
    ("b1*", "ben@x.example"),
    ("c1", "cleo@x.example"),
    ("a2", "ana@x.example"),
];
const AGES: [Age; 4] = [Age::Today, Age::LastWeek, Age::LastWeek, Age::Month(3)];

#[test]
fn a_click_on_a_date_folds_its_group_away_and_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    dated(&nimbra, cx, &AGES);
    let whole = ["Today", "a1", "LastWeek", "b1", "c1", "Month(3)", "a2"];
    assert_eq!(shown(&nimbra, cx), whole);

    click(&nimbra, cx, "list-heading-LastWeek");
    let folded = ["Today", "a1", "LastWeek", "Month(3)", "a2"];
    assert_eq!(shown(&nimbra, cx), folded);
    // The keys go past it, and what is unread in it still counts.
    open_the_top(cx);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let (open, listed, sidebar) = nimbra.read_with(cx, |n, _| {
        let open = n.mails[n.selected].id.clone();
        (open, n.unread_listed(), n.inbox_unread())
    });
    assert_eq!((open.as_deref(), listed, sidebar), (Some("a2"), 1, 1));

    click(&nimbra, cx, "list-heading-LastWeek");
    assert_eq!(shown(&nimbra, cx), whole);
}

#[test]
fn what_is_open_stays_open_and_what_is_picked_is_let_go() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    dated(&nimbra, cx, &AGES);
    open_the_top(cx);
    nimbra.update(cx, |n, _| n.picked = [0, 1, 2].into_iter().collect());
    click(&nimbra, cx, "list-heading-LastWeek");
    let picked = nimbra.read_with(cx, |n, _| n.picked.iter().copied().collect::<Vec<_>>());
    assert_eq!(picked, [0]);

    nimbra.update(cx, |n, _| n.picked.clear());
    click(&nimbra, cx, "list-heading-Today");
    assert_eq!(shown(&nimbra, cx), ["Today", "LastWeek", "Month(3)", "a2"]);
    let open = nimbra.read_with(cx, |n, _| n.mails[n.selected].id.clone());
    assert_eq!(open.as_deref(), Some("a1"));
    assert_eq!(rows(&nimbra, cx), ["a1", "a2"]);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let open = nimbra.read_with(cx, |n, _| n.mails[n.selected].id.clone());
    assert_eq!(open.as_deref(), Some("a2"));
}

#[test]
fn a_sender_s_group_folds_whole_with_the_date_it_is_under() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    group(&nimbra, cx, true);
    dated(&nimbra, cx, &AGES);
    assert_eq!(
        shown(&nimbra, cx),
        ["Today", "a1 and more", "LastWeek", "b1", "c1"]
    );
    nimbra.update(cx, |n, _| n.picked = (0..n.mails.len()).collect());
    click(&nimbra, cx, "list-heading-Today");
    // Ana's older conversation does not come out on its own in March, nor stay picked.
    assert_eq!(shown(&nimbra, cx), ["Today", "LastWeek", "b1", "c1"]);
    let picked = nimbra.read_with(cx, |n, _| {
        let ids = n.picked.iter().map(|&i| n.mails[i].id.clone().unwrap());
        ids.collect::<Vec<_>>()
    });
    assert_eq!(picked, ["b1", "c1"]);
}

#[test]
fn each_list_has_its_own_folds_until_the_day_changes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    dated(&nimbra, cx, &AGES);
    click(&nimbra, cx, "list-heading-Today");
    nimbra.update(cx, |n, _| {
        assert!(n.date_folded(Age::Today));
        let inbox = std::mem::replace(&mut n.mailbox, View::AllMail);
        assert!(!n.date_folded(Age::Today), "another mailbox");
        n.mailbox = inbox;
        assert!(n.date_folded(Age::Today), "back in the inbox");
        n.day_ends = Some(std::time::SystemTime::now() - Duration::from_secs(1));
    });
    nimbra.update(cx, |n, cx| n.roll_day(cx));
    assert!(!nimbra.read_with(cx, |n, _| n.date_folded(Age::Today)));
}

#[test]
fn a_date_folded_at_the_end_does_not_load_all_of_it_from_the_server() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    dated(&nimbra, cx, &AGES);
    click(&nimbra, cx, "list-heading-LastWeek");
    nimbra.update(cx, |n, _| {
        n.pages_here = false;
        assert!(!n.ends_folded(), "March is open under it");
    });
    click(&nimbra, cx, "list-heading-Month(3)");
    nimbra.update(cx, |n, _| {
        n.next_pages.insert(View::Inbox, "more".into());
        n.pages_here = false;
        assert!(n.ends_folded());
        let waits = |n: &Nimbra| {
            n.list_slots(&n.shown_rows())
                .iter()
                .any(|s| matches!(s, Slot::Waiting(_)))
        };
        assert!(!waits(n), "nothing is on its way");
        // Read from the mail kept here, what is older comes in under it.
        n.pages_here = true;
        assert!(!n.ends_folded() && waits(n));
        n.next_pages.clear();
    });
}

#[test]
fn a_heading_pinned_over_its_rows_stays_at_the_top_as_they_fold() {
    let ids: Vec<String> = (0..30).map(|i| format!("m{i}")).collect();
    let many: Vec<(&str, &str)> = ids.iter().map(|id| (&**id, "ana@x.example")).collect();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &many)]);
    let ages: Vec<Age> = (0..30)
        .map(|i| if i < 20 { Age::Today } else { Age::LastWeek })
        .collect();
    dated(&nimbra, cx, &ages);
    nimbra.update(cx, |n, cx| {
        n.list_scroll
            .set_offset(point(gpui::px(0.), crate::ui::to_screen(-400.)));
        cx.notify();
    });
    cx.run_until_parked();
    let was = nimbra.read_with(cx, |n, _| (n.selected, n.reader_idle));
    let pinned = cx.debug_bounds("list-pinned-heading").expect("pinned");
    click(&nimbra, cx, "list-pinned-heading");
    let heading = cx.debug_bounds("list-heading-Today").expect("the heading");
    assert_eq!(heading.origin.y, pinned.origin.y);
    assert!(nimbra.read_with(cx, |n, _| n.date_folded(Age::Today)));
    let now = nimbra.read_with(cx, |n, _| (n.selected, n.reader_idle));
    assert_eq!(now, was, "the row under it is not opened");
    let next = cx.debug_bounds("list-heading-LastWeek").expect("the next");
    assert!(next.origin.y > heading.origin.y && next.origin.y < heading.origin.y + gpui::px(80.));
}

#[test]
fn a_folded_open_conversation_cannot_be_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    dated(&nimbra, cx, &AGES);
    open_the_top(cx);
    nimbra.update(cx, |n, _| {
        n.picked = [0, 1, 2].into_iter().collect();
        n.pick_end = Some(1);
    });
    click(&nimbra, cx, "list-heading-LastWeek");
    assert_eq!(nimbra.read_with(cx, |n, _| n.pick_end), None);

    click(&nimbra, cx, "list-heading-LastWeek");
    nimbra.update(cx, |n, _| n.picked.clear());
    click(&nimbra, cx, "list-heading-Today");
    let open = nimbra.read_with(cx, |n, _| n.mails[n.selected].id.clone());
    assert_eq!(open.as_deref(), Some("a1"));

    nimbra.update(cx, |n, cx| n.pick_thread(cx));
    assert!(nimbra.read_with(cx, |n, _| n.picked.is_empty()));

    nimbra.update(cx, |n, cx| n.select_all(cx));
    let picked: Vec<String> = nimbra.read_with(cx, |n, _| {
        n.picked
            .iter()
            .filter_map(|&i| n.mails[i].id.clone())
            .collect()
    });
    assert_eq!(picked, ["b1", "c1", "a2"]);
}

#[test]
fn all_inboxes_keeps_its_folds_across_accounts() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(
        &mut app,
        &[
            inbox_of("me@work.example", &FOUR[..2]),
            inbox_of("me@home.example", &FOUR[2..]),
        ],
    );
    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    dated(&nimbra, cx, &AGES);
    click(&nimbra, cx, "list-heading-Today");
    assert!(nimbra.read_with(cx, |n, _| n.date_folded(Age::Today)));

    nimbra.update(cx, |n, cx| {
        n.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.date_folded(Age::Today)));

    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.account_id.clone()), ids[1]);
    assert!(nimbra.read_with(cx, |n, _| n.date_folded(Age::Today)));
}

#[test]
fn switching_lists_mid_fold_does_not_animate_the_new_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[inbox_of("me@work.example", &FOUR)]);
    dated(&nimbra, cx, &AGES);
    nimbra.update(cx, |n, cx| n.toggle_date(Age::Today, cx));
    if crate::system::reduces_motion() {
        return;
    }
    nimbra.update(cx, |n, _| {
        assert_eq!(n.date_moving().map(|(age, _)| age), Some(Age::Today));
        let inbox = std::mem::replace(&mut n.mailbox, View::AllMail);
        assert_eq!(n.date_moving(), None, "another mailbox does not animate");
        n.mailbox = inbox;
        assert_eq!(n.date_moving().map(|(age, _)| age), Some(Age::Today));
    });
}

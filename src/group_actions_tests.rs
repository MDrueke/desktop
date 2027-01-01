//! What the menu of a group's row offers, and what it does to the whole group (in GPUI's
//! test app, with a server in memory, as `app_tests`).

use super::app_tests::{asked_of, launched_with, notice, open_the_top, queue_pill, rows};
use super::sender_groups_tests::{
    all_kept, changed, check, deep, from, group, in_reader, inbox_of, mixed, popup, settle, shown,
};
use super::*;
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

const MINUTE: i64 = 60_000;
const NEWS: &str = "news@linear.app";

/// Right-clicks the first group's row: what its menu offers.
fn menu(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    let row = cx.debug_bounds("group-row").expect("the group's row");
    cx.simulate_mouse_down(row.center(), MouseButton::Right, gpui::Modifiers::default());
    cx.run_until_parked();
    offered(nimbra, cx)
}

fn offered(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    let (_, items) = popup(nimbra, cx).expect("the menu");
    // Done's own icon is a tick.
    let items = items.iter().map(|item| item.trim_start_matches("✓ "));
    items.map(str::to_string).collect()
}

/// Picks `action` from the first group's menu.
fn choose(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, action: RowAction) {
    menu(nimbra, cx);
    let (menu, _) = popup(nimbra, cx).expect("its menu");
    let at = nimbra.read_with(cx, |n, _| n.row_actions.iter().position(|a| *a == action));
    let at = at.expect("the menu offers it");
    nimbra.update(cx, |n, cx| n.menu_choice(menu, at, cx));
    cx.run_until_parked();
}

/// Moves the first group into the label `name`, from the menu beside its own.
fn move_to(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, name: &str) {
    menu(nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let at = n.row_actions.iter().position(|a| *a == RowAction::MoveTo);
        n.row_sub(at.expect("the menu offers it"), true, cx)
    });
    cx.run_until_parked();
    let (_, places) = popup(nimbra, cx).expect("the places beside it");
    let at = places.iter().position(|place| place == name);
    let at = at.expect("the label among them");
    nimbra.update(cx, |n, cx| n.menu_choice(Menu::MoveTo, at, cx));
    cx.run_until_parked();
}

fn yes(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update(cx, |n, cx| n.confirm_yes(cx));
    cx.run_until_parked();
}

fn undo(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
}

fn asked(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Option<GroupAsk> {
    nimbra.read_with(cx, |n, _| match &n.confirm {
        Some(Ask::DoneGroup(ask) | Ask::TrashGroup(ask) | Ask::DeleteGroupForever(ask)) => {
            Some(ask.clone())
        }
        _ => None,
    })
}

/// Two from the news with these labels, one from someone else, and two more in the inbox.
fn put_away(labels: &[&str]) -> Arc<Fake> {
    let fake = mixed();
    for (n, id) in ["p1", "p2"].into_iter().enumerate() {
        fake.add(from(id, NEWS, labels, (n as i64 + 1) * MINUTE));
    }
    fake.add(from("other", "eve@example.com", labels, 9 * MINUTE));
    fake
}

fn go(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, view: View) {
    nimbra.update(cx, |n, cx| n.select_mailbox(view, cx));
    cx.run_until_parked();
}

#[test]
fn the_menu_offers_what_the_mailbox_allows() {
    let read = ["Mark done", "Move to", "Move to trash"];
    for (view, labels, offered) in [
        (View::Inbox, &["INBOX"][..], &read[..]),
        (View::AllMail, &["INBOX"][..], &read[1..]),
        (View::Done, &[][..], &read[1..]),
        (View::Trash, &["TRASH"][..], &["Delete permanently"][..]),
        (View::Spam, &["SPAM"][..], &["Move to trash"][..]),
    ] {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(&mut app, &[put_away(labels)]);
        group(&nimbra, cx, true);
        go(&nimbra, cx, view);
        assert_eq!(menu(&nimbra, cx), offered, "{view:?}");
    }
}

#[test]
fn a_group_with_unread_mail_can_be_marked_read() {
    let fake = inbox_of("me@example.com", &[("n1", NEWS), ("n2*", NEWS)]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    group(&nimbra, cx, true);
    assert_eq!(
        menu(&nimbra, cx),
        ["Mark as read", "Mark done", "Move to", "Move to trash"]
    );
}

#[test]
fn a_group_of_two_accounts_has_no_move_to() {
    let work = inbox_of("me@work.example", &[("w1", NEWS)]);
    let home = inbox_of("me@home.example", &[("h1", NEWS)]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[work, home]);
    group(&nimbra, cx, true);
    go(&nimbra, cx, View::ALL_INBOXES);
    assert_eq!(menu(&nimbra, cx), ["Mark done", "Move to trash"]);
}

#[test]
fn shift_f10_opens_the_menu_of_the_group_the_keys_are_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[mixed()]);
    group(&nimbra, cx, true);
    open_the_top(cx);
    cx.simulate_keystrokes("k");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx)[0], "[news@linear.app ×2]");
    cx.simulate_keystrokes("shift-f10");
    cx.run_until_parked();
    assert_eq!(
        offered(&nimbra, cx),
        ["Mark done", "Move to", "Move to trash"]
    );
}

#[test]
fn mail_that_came_while_asking_stays() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    choose(&nimbra, cx, RowAction::Trash);
    assert_eq!(asked(&nimbra, cx).expect("the question").threads.len(), 2);
    fake.add(from("n3", NEWS, &["INBOX"], 0));
    changed(&fake, "n3");
    check(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×3");
    yes(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["n3", "ann", "bob"]);
    assert!(asked_of(&fake, "n3").is_empty());
    assert_eq!(asked_of(&fake, "n1"), ["Trash"]);
}

#[test]
fn a_group_gone_while_asking_changes_nothing() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    choose(&nimbra, cx, RowAction::Trash);
    go(&nimbra, cx, View::AllMail);
    yes(&nimbra, cx);
    assert!(asked_of(&fake, "n1").is_empty());
    assert_eq!(notice(&nimbra, cx), Some(t!("app-list-changed")));
}

#[test]
fn the_question_counts_starred_and_says_older_stay() {
    // More of the inbox than one page: there may be older mail of theirs.
    let fake = deep("me@example.com", "d");
    fake.add(from("s1", NEWS, &["INBOX", "STARRED"], 0));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    group(&nimbra, cx, true);
    choose(&nimbra, cx, RowAction::Done);
    let ask = asked(&nimbra, cx).expect("the question");
    assert_eq!((ask.starred, ask.more), (1, true));
    assert_eq!(
        ask.said(),
        "1 of them is starred. Older conversations with this sender stay."
    );
    let plain = GroupAsk {
        starred: 0,
        more: false,
        ..ask
    };
    assert_eq!(plain.said(), "");
    assert_eq!(plain.said_forever(), t!("app-delete-forever-body"));
}

#[test]
fn one_undo_brings_the_whole_group_back() {
    for (action, change, back) in [
        (RowAction::Done, "Archive", "Unarchive"),
        (RowAction::Trash, "Trash", "Untrash"),
    ] {
        let fake = mixed();
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
        group(&nimbra, cx, true);
        choose(&nimbra, cx, action);
        assert_eq!(rows(&nimbra, cx).len(), 4, "asked first");
        yes(&nimbra, cx);
        assert_eq!(shown(&nimbra, cx).len(), 2);
        assert_eq!(rows(&nimbra, cx), ["ann", "bob"]);
        assert_eq!(asked_of(&fake, "n2"), [change]);
        undo(&nimbra, cx);
        assert_eq!(rows(&nimbra, cx), ["n1", "ann", "n2", "bob"]);
        assert_eq!(asked_of(&fake, "n1"), [change, back]);
        assert_eq!(asked_of(&fake, "n2"), [change, back]);
    }
}

#[test]
fn a_group_is_trashed_whole_with_what_the_list_has_not_loaded() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let theirs: Vec<String> = std::iter::once(0)
        .chain(161..200)
        .map(|n| format!("news{n}"))
        .collect();
    choose(&nimbra, cx, RowAction::Trash);
    let ask = asked(&nimbra, cx).expect("the question");
    assert_eq!(ask.threads.len(), theirs.len());
    yes(&nimbra, cx);
    settle(cx);
    for id in &theirs {
        assert_eq!(asked_of(&fake, id), ["Trash"], "{id}");
    }
    for n in 1..=160 {
        assert!(asked_of(&fake, &n.to_string()).is_empty(), "{n}");
    }
    undo(&nimbra, cx);
    settle(cx);
    for id in &theirs {
        assert_eq!(asked_of(&fake, id), ["Trash", "Untrash"], "{id}");
    }
}

#[test]
fn a_group_of_two_accounts_goes_and_comes_back_in_both() {
    let work = inbox_of(
        "me@work.example",
        &[("w1", NEWS), ("w2", "ann@example.com")],
    );
    let home = inbox_of(
        "me@home.example",
        &[("h1", NEWS), ("h2", "bob@example.com")],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
    group(&nimbra, cx, true);
    go(&nimbra, cx, View::ALL_INBOXES);
    choose(&nimbra, cx, RowAction::Trash);
    yes(&nimbra, cx);
    assert_eq!(asked_of(&work, "w1"), ["Trash"]);
    assert_eq!(asked_of(&home, "h1"), ["Trash"]);
    undo(&nimbra, cx);
    for (fake, id, other) in [(&work, "w1", "w2"), (&home, "h1", "h2")] {
        assert_eq!(asked_of(fake, id), ["Trash", "Untrash"]);
        assert!(asked_of(fake, other).is_empty());
    }
    assert_eq!(rows(&nimbra, cx).len(), 4);
}

#[test]
fn a_group_moves_to_a_label_and_one_undo_moves_it_back() {
    let fake = mixed();
    let trips = mail::Label::new("Label_9", "Trips");
    fake.labels.lock().unwrap().push(trips);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    move_to(&nimbra, cx, "Trips");
    assert_eq!(rows(&nimbra, cx), ["ann", "bob"]);
    for id in ["n1", "n2"] {
        assert_eq!(fake.labels_of(id), ["Label_9"]);
    }
    undo(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["n1", "ann", "n2", "bob"]);
    for id in ["n1", "n2"] {
        assert_eq!(fake.labels_of(id), ["INBOX"]);
    }
}

#[test]
fn what_is_open_and_picked_stays_as_it_is() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("n1*", NEWS),
            ("bob*", "bob@example.com"),
            ("n2", NEWS),
            ("cat*", "cat@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    let picked = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let ids = n.picked.iter().map(|&i| n.mails[i].id.clone().unwrap());
            ids.collect::<Vec<_>>()
        })
    };
    nimbra.update(cx, |n, _| {
        let of = |id: &str| n.mails.iter().position(|m| m.id.as_deref() == Some(id));
        n.picked = [of("bob").unwrap(), of("cat").unwrap()].into();
    });
    choose(&nimbra, cx, RowAction::Trash);
    yes(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["ann", "bob*", "cat*"]);
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("ann"));
    assert_eq!(picked(cx), ["bob", "cat"]);
    undo(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["ann", "n1*", "bob*", "n2", "cat*"]);
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("ann"));
}

#[test]
fn undo_of_a_group_alone_in_the_list_opens_nothing_of_it() {
    let fake = inbox_of("me@example.com", &[("n1*", NEWS), ("n2*", NEWS)]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    choose(&nimbra, cx, RowAction::Trash);
    yes(&nimbra, cx);
    assert!(rows(&nimbra, cx).is_empty());
    undo(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["n1*", "n2*"]);
    assert_eq!(in_reader(&nimbra, cx), None);
}

#[test]
fn undo_of_read_unreads_only_what_was_unread() {
    let fake = inbox_of(
        "me@example.com",
        &[("n1*", NEWS), ("n2", NEWS), ("n3*", NEWS)],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    choose(&nimbra, cx, RowAction::MarkRead);
    assert!(asked(&nimbra, cx).is_none());
    assert_eq!(rows(&nimbra, cx), ["n1", "n2", "n3"]);
    assert!(asked_of(&fake, "n2").is_empty());
    undo(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["n1*", "n2", "n3*"]);
    assert!(asked_of(&fake, "n2").is_empty());
    assert!(fake.labels_of("n3").contains(&"UNREAD".to_string()));
}

#[test]
fn delete_forever_asks_and_cancel_keeps_all() {
    let fake = put_away(&["TRASH"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    go(&nimbra, cx, View::Trash);
    choose(&nimbra, cx, RowAction::DeleteForever);
    assert_eq!(asked(&nimbra, cx).expect("the question").threads.len(), 2);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.confirm.is_none()));
    assert_eq!(rows(&nimbra, cx), ["p1", "p2", "other"]);
    choose(&nimbra, cx, RowAction::DeleteForever);
    yes(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["other"]);
    let left = fake.threads.lock().unwrap();
    assert!(!left.iter().any(|t| t.id == "p1" || t.id == "p2"));
}

#[test]
fn delete_forever_leaves_what_was_restored_while_asking() {
    let fake = put_away(&["TRASH"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    go(&nimbra, cx, View::Trash);
    choose(&nimbra, cx, RowAction::DeleteForever);
    // Taken out of Trash on the phone.
    fake.add(from("p1", NEWS, &["INBOX"], MINUTE));
    changed(&fake, "p1");
    check(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["p2", "other"]);
    yes(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["other"]);
    let left = fake.threads.lock().unwrap();
    assert!(left.iter().any(|t| t.id == "p1"));
    assert!(!left.iter().any(|t| t.id == "p2"));
}

#[test]
fn delete_forever_asked_in_another_mailbox_deletes_nothing() {
    let fake = put_away(&["TRASH"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    go(&nimbra, cx, View::Trash);
    choose(&nimbra, cx, RowAction::DeleteForever);
    go(&nimbra, cx, View::Inbox);
    yes(&nimbra, cx);
    assert_eq!(notice(&nimbra, cx), Some(t!("app-list-changed")));
    let left = fake.threads.lock().unwrap();
    assert_eq!(left.iter().filter(|t| t.id.starts_with('p')).count(), 2);
}

#[test]
fn without_gmails_permission_nothing_is_deleted() {
    let fake = put_away(&["TRASH"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    go(&nimbra, cx, View::Trash);
    choose(&nimbra, cx, RowAction::DeleteForever);
    // What Gmail's refusal asks next: its permission, for the same conversations.
    nimbra.update(cx, |n, cx| {
        let Some(Ask::DeleteGroupForever(ask)) = n.confirm.take() else {
            panic!("the question");
        };
        n.confirm = Some(Ask::GrantFullAccess(Granted::Delete(ask.threads)));
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.confirm.is_none()));
    assert_eq!(rows(&nimbra, cx), ["p1", "p2", "other"]);
    let left = fake.threads.lock().unwrap();
    assert_eq!(left.iter().filter(|t| t.id.starts_with('p')).count(), 2);
}

#[test]
fn what_the_server_refused_comes_back_and_is_counted() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("n1", NEWS),
            ("n2", NEWS),
            ("n3", NEWS),
            ("ann", "ann@example.com"),
        ],
    );
    *fake.refused_threads.lock().unwrap() = vec!["n1".into(), "n3".into()];
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    choose(&nimbra, cx, RowAction::Trash);
    yes(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["n1", "n3", "ann"]);
    assert_eq!(
        queue_pill(&nimbra, cx),
        Some(queue::Pill::Failed {
            threads: 2,
            moves: true
        })
    );
}

#[test]
fn no_swipe_drag_or_action_key_on_a_group() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    cx.simulate_keystrokes("k");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx)[0], "[news@linear.app ×2]");
    for key in ["e", "#", "delete", "backspace", "s", "u", "x"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(rows(&nimbra, cx), ["n1", "ann", "n2", "bob"], "{key}");
    }
    let row = cx.debug_bounds("group-row").expect("the group's row");
    cx.simulate_event(gpui::ScrollEvent {
        position: row.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-400.), px(0.))),
        ..Default::default()
    });
    cx.simulate_mouse_down(row.center(), MouseButton::Left, gpui::Modifiers::default());
    cx.simulate_mouse_move(
        row.center() + gpui::point(px(-80.), px(60.)),
        MouseButton::Left,
        gpui::Modifiers::default(),
    );
    cx.run_until_parked();
    assert!(
        !cx.update(|_, cx| cx.has_active_drag()),
        "nothing is dragged"
    );
    for id in ["n1", "n2", "ann"] {
        assert!(asked_of(&fake, id).is_empty());
    }
}

/// With duplicate emails combined, each account's copy goes with the group, those the list
/// has not loaded too.
#[test]
fn a_group_is_trashed_in_every_account_with_duplicates_combined() {
    let accounts = ["me@work.example", "me@home.example"].map(|email| deep(email, ""));
    for fake in &accounts {
        for row in fake.threads.lock().unwrap().iter_mut() {
            row.message_ids = vec![format!("<{}@example.com>", row.id)];
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &accounts);
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.set_deduplicate_mail(true, cx);
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], format!("{NEWS} ×40"));
    choose(&nimbra, cx, RowAction::Trash);
    yes(&nimbra, cx);
    settle(cx);
    for fake in &accounts {
        for id in ["news0", "news161", "news199"] {
            assert_eq!(asked_of(fake, id), ["Trash"], "{id}");
        }
    }
}

/// Only a group's menu leaves out Create new: several picked conversations keep it.
#[test]
fn picked_conversations_can_still_go_to_a_new_label() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| {
        n.picked = [1, 3].into_iter().collect();
        n.selected = 1;
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, cx| nimbra.update(cx, |n, cx| n.toggle_menu(Menu::Row(1), window, cx)));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let at = n.row_actions.iter().position(|a| *a == RowAction::MoveTo);
        n.row_sub(at.expect("the menu offers it"), true, cx)
    });
    cx.run_until_parked();
    let (_, places) = popup(&nimbra, cx).expect("the places beside it");
    let new = t!("actions-menu-create-new").to_string();
    assert!(places.contains(&new), "{places:?}");
}

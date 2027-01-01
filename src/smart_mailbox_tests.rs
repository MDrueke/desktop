//! Smart mailboxes in the window: made in the sheet, listed, counted, changed and deleted.
//!
//! They are the whole app's, so every test here holds the `OneApp` while it has some
//! (`Smart` takes them away before it goes).

use super::a11y_tests::{A11yTree, press, screen_reader_on};
use super::app_tests::launched_with;
use super::*;
use crate::smart_mailboxes::{self, Condition, Field, How, SmartMailbox};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

pub(super) struct Smart;

impl Smart {
    pub(super) fn new(list: Vec<SmartMailbox>) -> Self {
        smart_mailboxes::show_sample(list);
        Smart
    }
}

impl Drop for Smart {
    fn drop(&mut self) {
        smart_mailboxes::show_sample(Vec::new());
    }
}

/// An inbox of three: two from Dana, the first unread, and one of Raj's, unread.
fn server() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for (id, from, labels, ago) in [
        ("t1", "dana@example.com", &["INBOX", "UNREAD"][..], 1_000),
        ("t2", "raj@example.com", &["INBOX", "UNREAD"][..], 2_000),
        ("t3", "dana@example.com", &["INBOX"][..], 3_000),
    ] {
        let mut thread = Fake::thread(id, labels, now - ago);
        thread.sender_address = from.into();
        thread.senders = vec![from.into()];
        fake.add(thread);
    }
    fake
}

pub(super) fn danas() -> SmartMailbox {
    SmartMailbox {
        id: "dana".into(),
        name: "Dana's".into(),
        any: true,
        conditions: vec![Condition {
            field: Field::From,
            how: How::Begins,
            value: "dana@".into(),
        }],
        trash: false,
        sent: false,
    }
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..5 {
        cx.executor().advance_clock(Duration::from_millis(500));
        cx.run_until_parked();
    }
}

fn listed(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |nimbra, _| {
        let rows = nimbra.visible().into_iter();
        rows.map(|i| nimbra.mails[i].id.clone().unwrap_or_default())
            .collect()
    })
}

#[test]
fn one_lists_and_counts_the_mail_its_conditions_take() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(vec![danas()]);
    screen_reader_on(cx);
    nimbra.update(cx, |nimbra, cx| nimbra.smart_changed(cx));
    settle(cx);
    let count = nimbra.read_with(cx, |nimbra, _| nimbra.smart_counts.get("dana").copied());
    assert_eq!(count, Some(1), "the unread one of the two");

    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("dana", cx));
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["t1", "t3"]);
    let tree = A11yTree::of(cx);
    assert_eq!(tree.expect("TreeItem", "Dana's").selected(), Some(true));

    // The inbox is as it was: nothing went anywhere.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["t1", "t2", "t3"]);
}

#[test]
fn one_is_made_in_the_sheet_then_deleted() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(Vec::new());
    screen_reader_on(cx);
    // With nothing selected, it starts blank.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.targets_for = Some(Vec::new());
        nimbra.open_smart_sheet(None, cx);
        nimbra.targets_for = None;
    });
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    tree.expect("Dialog", &t!("smart-title-new"));
    assert!(tree.expect("Button", &t!("smart-save")).disabled(), "blank");
    assert!(
        nimbra.read_with(cx, |nimbra, _| nimbra.modal_open()),
        "the open message goes from over it"
    );

    // Typed where the keyboard is: the name, then four stops on, the first value.
    cx.simulate_input("Raj");
    cx.simulate_keystrokes("tab tab tab tab");
    cx.simulate_input("raj@example.com");
    cx.run_until_parked();
    let made = nimbra.read_with(cx, |nimbra, cx| nimbra.smart_sheet_mailbox(cx));
    assert_eq!(made.name, "Raj");
    assert_eq!(made.conditions[0].value, "raj@example.com");
    cx.simulate_keystrokes("enter");
    settle(cx);
    let all = smart_mailboxes::all();
    assert_eq!(all.len(), 1);
    assert!(
        nimbra.read_with(cx, |nimbra, _| nimbra.smart_shown().is_some()),
        "a new one opens"
    );

    nimbra.update(cx, |nimbra, cx| nimbra.delete_smart(&all[0].id, cx));
    settle(cx);
    assert!(smart_mailboxes::all().is_empty());
    let mailbox = nimbra.read_with(cx, |nimbra, _| nimbra.mailbox);
    assert_ne!(mailbox.base(), View::Search, "back in the inbox");
}

#[test]
fn a_new_one_starts_with_the_sender_of_the_selected_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(Vec::new());
    let row = |nimbra: &Nimbra, id: &str| {
        let at = |i: &usize| nimbra.mails[*i].id.as_deref() == Some(id);
        nimbra.visible().into_iter().find(at).expect("listed")
    };
    nimbra.update(cx, |nimbra, cx| {
        let raj = row(nimbra, "t2");
        nimbra.mails[raj].sender = "Raj Patel".into();
        nimbra.selected = raj;
        nimbra.open_smart_sheet(None, cx);
    });
    cx.run_until_parked();
    let made = nimbra.read_with(cx, |nimbra, cx| nimbra.smart_sheet_mailbox(cx));
    assert_eq!(made.name, "Raj Patel");
    assert_eq!(made.conditions, [from("raj@example.com")]);
    assert!(!made.any);

    // The name proposed is selected: typing takes its place, and Return keeps it.
    cx.simulate_input("Raj");
    cx.simulate_keystrokes("enter");
    settle(cx);
    let all = smart_mailboxes::all();
    assert_eq!(all[0].name, "Raj");
    assert_eq!(all[0].conditions, [from("raj@example.com")]);
    assert_eq!(listed(&nimbra, cx), ["t2"]);
}

#[test]
fn a_new_one_in_settings_starts_blank_whatever_is_selected() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(Vec::new());
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = nimbra.visible()[0];
        nimbra.open_smart_sheet_in_settings(None, cx);
    });
    let made = nimbra.read_with(cx, |nimbra, cx| nimbra.smart_sheet_mailbox(cx));
    assert_eq!(made.name, "");
    assert_eq!(made.conditions, [Condition::blank(Field::Recipient)]);
}

#[test]
fn a_new_one_from_mail_the_user_sent_is_about_whom_it_went_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(Vec::new());
    nimbra.update(cx, |nimbra, cx| {
        let row = nimbra.visible()[0];
        nimbra.selected = row;
        let mail = &mut nimbra.mails[row];
        mail.sender_address = "me@example.com".into();
        mail.sender = "Me".into();
        mail.header.to = vec![mail::Person {
            name: "Raj Patel".into(),
            address: "raj@example.com".into(),
        }];
        nimbra.open_smart_sheet(None, cx);
    });
    let made = nimbra.read_with(cx, |nimbra, cx| nimbra.smart_sheet_mailbox(cx));
    assert_eq!(made.name, "raj@example.com");
    assert_eq!(made.conditions, [from("raj@example.com")]);
}

#[test]
fn one_too_long_to_open_is_not_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(vec![danas()]);
    screen_reader_on(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_smart_sheet(Some("dana".into()), cx)
    });
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    assert!(!tree.expect("Button", &t!("smart-save")).disabled());
    assert!(tree.find("Status", &t!("smart-too-long")).is_none());

    cx.simulate_keystrokes("tab tab tab tab");
    cx.simulate_input(&"x".repeat(nimbra_core::query::MAX_LEN));
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    tree.expect("Status", &t!("smart-too-long"));
    let save = tree.expect("Button", &t!("smart-save"));
    assert!(save.disabled());
    press(cx, &save);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(smart_mailboxes::all(), [danas()]);

    // Shortening it back clears the error and lets Save run again.
    cx.simulate_keystrokes("secondary-a backspace");
    cx.simulate_input("dana@example.com");
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    assert!(tree.find("Status", &t!("smart-too-long")).is_none());
    assert!(!tree.expect("Button", &t!("smart-save")).disabled());
}

#[test]
fn escape_leaves_the_sheet_and_keeps_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(vec![danas()]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_smart_sheet(Some("dana".into()), cx)
    });
    cx.run_until_parked();
    cx.simulate_input("x");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.smart_sheet.is_none()));
    assert_eq!(smart_mailboxes::all(), [danas()]);
}

fn from(value: &str) -> Condition {
    Condition {
        field: Field::From,
        how: How::Contains,
        value: value.into(),
    }
}

/// Dana's unread.
fn unread() -> SmartMailbox {
    SmartMailbox {
        id: "unread".into(),
        name: "To read".into(),
        any: false,
        conditions: vec![Condition::blank(Field::Unread), from("dana")],
        trash: false,
        sent: false,
    }
}

#[test]
fn what_is_read_in_one_stays_listed_and_is_counted_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(vec![danas(), unread()]);
    nimbra.update(cx, |nimbra, cx| nimbra.smart_changed(cx));
    settle(cx);
    let count = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| nimbra.smart_counts.get("dana").copied())
    };
    assert_eq!(count(cx), Some(1));
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("unread", cx));
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["t1"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.click_row(0, Default::default(), 1, cx);
        nimbra.set_unread(0, false, cx);
    });
    cx.run_until_parked();
    assert_eq!(listed(&nimbra, cx), ["t1"], "still there once read");
    settle(cx);
    assert_eq!(count(cx), Some(0), "without opening it");
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("unread", cx));
    settle(cx);
    assert!(listed(&nimbra, cx).is_empty(), "gone once opened again");
}

#[test]
fn its_unread_are_all_listed_though_far_down() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for n in 0..100 {
        // The unread are the oldest four.
        let labels = &["INBOX", "UNREAD"][..if n < 96 { 1 } else { 2 }];
        let mut thread = Fake::thread(&format!("t{n:02}"), labels, now - 1_000 * (n + 1));
        thread.sender_address = "dana@example.com".into();
        thread.senders = vec![thread.sender_address.clone()];
        fake.add(thread);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    super::app_tests::downloaded(&nimbra, cx);
    let _smart = Smart::new(vec![danas()]);
    nimbra.update(cx, |nimbra, cx| nimbra.smart_changed(cx));
    settle(cx);
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("dana", cx));
    settle(cx);
    let shown = nimbra.read_with(cx, |nimbra, _| nimbra.unread_shown());
    assert_eq!(shown, 4, "told while they are not listed yet");

    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(true, cx));
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["t96", "t97", "t98", "t99"]);
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.unread_only && nimbra.unread_shown() == 4);
        assert!(nimbra.smart_shown().is_some_and(|m| m.id == "dana"));
    });

    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(false, cx));
    settle(cx);
    assert_eq!(listed(&nimbra, cx)[0], "t00");
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.unread_only));
}

#[test]
fn only_the_one_open_is_marked_in_the_sidebar() {
    let other = Fake::new("me@home.example");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server(), other]);
    let _smart = Smart::new(vec![danas()]);
    screen_reader_on(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.smart_changed(cx);
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    settle(cx);
    let every = t!("sidebar-all-inboxes").to_string();
    let marked = |cx: &mut VisualTestContext| {
        let tree = A11yTree::of(cx);
        [every.as_str(), "Dana's"].map(|name| tree.expect("TreeItem", name).selected())
    };
    assert_eq!(marked(cx), [Some(true), Some(false)]);
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("dana", cx));
    settle(cx);
    assert_eq!(marked(cx), [Some(false), Some(true)]);
}

#[test]
fn search_opens_empty_in_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(vec![danas()]);
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("dana", cx));
    settle(cx);
    nimbra.update(cx, |nimbra, cx| nimbra.focus_search(cx));
    cx.run_until_parked();
    let typed = nimbra.read_with(cx, |nimbra, cx| nimbra.finder.read(cx).text().to_string());
    assert_eq!(typed, "");
}

#[test]
fn its_menu_opens_from_the_keyboard() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let _smart = Smart::new(vec![danas(), unread()]);
    nimbra.update(cx, |nimbra, cx| nimbra.smart_changed(cx));
    settle(cx);
    cx.simulate_keystrokes("left");
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        let rows = nimbra.sidebar_now().rows();
        let row = SidebarRow::Smart("unread".into());
        nimbra.sidebar_cursor = rows.iter().position(|r| *r == row).expect("its row");
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-f10");
    cx.run_until_parked();
    let menu = cx.update(|_, cx| {
        let nimbra = nimbra.read(cx);
        match (&nimbra.menu_window, &nimbra.menu_inline) {
            (Some(handle), _) => handle.read(cx).ok().map(|popup| popup.menu),
            (None, Some((view, ..))) => Some(view.read(cx).menu),
            _ => None,
        }
    });
    assert!(menu == Some(Menu::Smart(1)));
}

#[test]
fn one_on_an_account_asks_that_account_alone() {
    let work = Fake::new("work@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    let mut thread = Fake::thread("w1", &["INBOX"], now - 1_000);
    thread.sender_address = "dana@example.com".into();
    thread.senders = vec!["dana@example.com".into()];
    work.add(thread);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server(), work]);
    let _smart = Smart::new(vec![SmartMailbox {
        conditions: vec![
            from("dana"),
            Condition {
                field: Field::Account,
                how: How::Is,
                value: "work@example.com".into(),
            },
        ],
        ..unread()
    }]);
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("unread", cx));
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.search_scope == finder::Scope::Account(ids[1].clone()));
    });
    assert_eq!(listed(&nimbra, cx), ["w1"]);
}

/// How long the list takes to be worked out with many rows, as it is several times a frame:
/// `cargo test --bin nimbra how_long_a_large_one -- --ignored --nocapture`
#[test]
#[ignore = "a measure"]
fn how_long_a_large_one_takes_to_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let words = SmartMailbox {
        any: true,
        conditions: vec![
            Condition {
                field: Field::Message,
                how: How::Contains,
                value: "weekly".into(),
            },
            Condition {
                field: Field::Recipient,
                how: How::Contains,
                value: "emailings@example.com".into(),
            },
        ],
        ..unread()
    };
    let _smart = Smart::new(vec![words]);
    nimbra.update(cx, |nimbra, cx| nimbra.open_smart("unread", cx));
    settle(cx);
    nimbra.update(cx, |nimbra, cx| {
        let mut row = Mail::from(nimbra_core::listing::Row::from_summary(Fake::thread(
            "x",
            &["INBOX"],
            1_000,
        )));
        row.snippet = "Words and more words, some of them long. ".repeat(4);
        let rows = (0..2_000).map(|n| {
            let mut row = row.clone();
            row.id = Some(format!("x{n}"));
            row
        });
        nimbra.mails = rows.collect();
        nimbra.done = vec![false; nimbra.mails.len()];
        for pass in ["first", "then"] {
            let began = std::time::Instant::now();
            for _ in 0..10 {
                assert_eq!(nimbra.visible().len(), 2_000);
            }
            eprintln!("{pass}: {:?} a pass", began.elapsed() / 10);
        }
        nimbra.smart_judged.take();
        let began = std::time::Instant::now();
        nimbra.visible();
        eprintln!("judging them all: {:?}", began.elapsed());
        cx.notify();
    });
}

#[test]
fn a_mailbox_is_chosen_by_its_name_here_and_kept_by_one_name_everywhere() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    let inbox = SmartMailbox {
        conditions: vec![Condition {
            field: Field::InMailbox,
            how: How::Is,
            value: "Inbox".into(),
        }],
        ..danas()
    };
    let _smart = Smart::new(vec![inbox]);
    screen_reader_on(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_smart_sheet(Some("dana".into()), cx)
    });
    cx.run_until_parked();
    // To the value, past the name, any or all and the condition's field: its list, then two down.
    cx.simulate_keystrokes("tab tab tab enter");
    // A field opens its list as the key comes up.
    let keystroke = gpui::Keystroke::parse("enter").expect("a key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    for name in [
        t!("app-view-inbox"),
        t!("app-view-sent"),
        t!("app-view-trash"),
    ] {
        tree.expect("ListBoxOption", &name);
    }
    cx.simulate_keystrokes("down down enter");
    cx.run_until_parked();
    let kept = nimbra.read_with(cx, |nimbra, cx| nimbra.smart_sheet_mailbox(cx));
    assert_eq!(kept.conditions[0].value, "Drafts");
}

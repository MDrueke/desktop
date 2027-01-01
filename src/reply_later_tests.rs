//! Reply later in the window: put on the pile, listed, answered one after another.
//!
//! The pile is the whole app's, so every test here holds the `OneApp` while it has some
//! (`Pile` empties it before and after).

use super::a11y_tests::{A11yTree, press, screen_reader_on};
use super::app_tests::{launched_with, open_the_top, sent, undo_time};
use super::*;
use crate::reply_later;
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering;

struct Pile;

impl Pile {
    fn new() -> Self {
        reply_later::reset();
        Pile
    }
}

impl Drop for Pile {
    fn drop(&mut self) {
        reply_later::reset();
    }
}

/// An inbox with one conversation from each of `names`, newest first.
fn server(email: &str, names: &[&str]) -> Arc<Fake> {
    let fake = Fake::new(email);
    let now = chrono::Utc::now().timestamp_millis();
    for (i, name) in names.iter().enumerate() {
        let mut thread = Fake::thread(name, &["INBOX"], now - 1_000 * (i as i64 + 1));
        thread.sender_address = format!("{name}@example.com");
        thread.senders = vec![thread.sender_address.clone()];
        fake.add(thread);
        fake.add_message(
            name,
            &format!("m-{name}"),
            &["INBOX"],
            now - 1_000 * (i as i64 + 1),
        );
    }
    fake
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(300));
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

/// The conversation the open reply answers.
fn answering(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |nimbra, _| {
        let answers = nimbra.compose.as_ref()?.answers.clone();
        answers.map(|(_, thread)| thread)
    })
}

fn put(nimbra: &Entity<Nimbra>, ids: &[&str], cx: &mut VisualTestContext) {
    nimbra.update(cx, |nimbra, cx| {
        for id in ids {
            let row = (nimbra.mails.iter())
                .position(|m| m.id.as_deref() == Some(id))
                .expect("listed");
            nimbra.toggle_later_of(&[row], cx);
        }
    });
    settle(cx);
}

fn open_pile(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update(cx, |nimbra, cx| nimbra.open_later(cx));
    settle(cx);
}

#[test]
fn its_key_puts_a_conversation_on_the_pile_which_stays_in_the_inbox() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "raj"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _pile = Pile::new();
    screen_reader_on(cx);
    settle(cx);
    assert!(
        !nimbra.read_with(cx, |n, _| n.sidebar_now().later),
        "no row for an empty pile"
    );

    open_the_top(cx);
    cx.simulate_keystrokes("shift-r");
    settle(cx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.later_count()), 1);
    assert_eq!(listed(&nimbra, cx), ["dana", "raj"]);
    A11yTree::of(cx).expect("TreeItem", &t!("reply-later-title"));

    open_pile(&nimbra, cx);
    assert_eq!(listed(&nimbra, cx), ["dana"]);
    let title = nimbra.read_with(cx, |n, _| n.title(n.mailbox));
    assert_eq!(title, t!("reply-later-title"));

    // The same key takes it off, and it leaves the list at once.
    cx.simulate_keystrokes("shift-r");
    settle(cx);
    assert_eq!(listed(&nimbra, cx), Vec::<String>::new());
    assert_eq!(nimbra.read_with(cx, |n, _| n.later_count()), 0);
}

#[test]
fn a_reply_sent_opens_the_next_and_undo_brings_it_back() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "raj", "mira"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let _pile = Pile::new();
    // The replies are formatted, and there is no web view here to show them in.
    nimbra.update(cx, |n, _| n.original = false);
    settle(cx);
    put(&nimbra, &["dana", "mira"], cx);
    open_pile(&nimbra, cx);
    assert_eq!(listed(&nimbra, cx), ["dana", "mira"]);

    nimbra.update(cx, |nimbra, cx| nimbra.start_later(cx));
    settle(cx);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("dana"));
    cx.simulate_input("Yes, Tuesday works.");
    cx.simulate_keystrokes("secondary-enter");
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["mira"]);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("mira"));

    // Taken back, it is to answer again.
    nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["dana", "mira"]);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("dana"));

    for _ in 0..2 {
        cx.simulate_input("Done.");
        cx.simulate_keystrokes("secondary-enter");
        settle(cx);
    }
    assert_eq!(listed(&nimbra, cx), Vec::<String>::new());
    assert_eq!(answering(&nimbra, cx), None);
    let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(notice, Some(t!("reply-later-all-answered")));
    let undo = undo_time(&nimbra, cx);
    cx.executor().advance_clock(undo * 3);
    settle(cx);
    assert_eq!(sent(&fake).len(), 2, "each once");
}

#[test]
fn a_reply_refused_while_the_next_is_written_goes_back_on_the_pile() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "mira"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let _pile = Pile::new();
    settle(cx);
    put(&nimbra, &["dana", "mira"], cx);
    open_pile(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| nimbra.start_later(cx));
    settle(cx);
    fake.refuses_sending.store(true, Ordering::SeqCst);
    cx.simulate_input("Yes, Tuesday works.");
    cx.simulate_keystrokes("secondary-enter");
    settle(cx);
    cx.simulate_input("And you?");
    let undo = undo_time(&nimbra, cx);
    cx.executor().advance_clock(undo * 2);
    settle(cx);
    assert!(sent(&fake).is_empty());
    assert_eq!(listed(&nimbra, cx), ["dana", "mira"]);
    assert_eq!(
        answering(&nimbra, cx).as_deref(),
        Some("mira"),
        "still open"
    );
}

#[test]
fn skip_leaves_one_on_the_pile() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "raj"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _pile = Pile::new();
    settle(cx);
    put(&nimbra, &["dana", "raj"], cx);
    open_pile(&nimbra, cx);
    let click = |id: &'static str, cx: &mut VisualTestContext| {
        let at = cx.debug_bounds(id).expect(id).center();
        cx.simulate_click(at, gpui::Modifiers::default());
        settle(cx);
    };
    click("later-start", cx);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("dana"));
    click("later-skip", cx);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("raj"));
    click("later-stop", cx);
    assert_eq!(answering(&nimbra, cx), None);
    assert_eq!(listed(&nimbra, cx), ["dana", "raj"]);
}

#[test]
fn a_reply_from_the_inbox_takes_its_conversation_off_the_pile() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "raj"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _pile = Pile::new();
    settle(cx);
    put(&nimbra, &["dana", "raj"], cx);
    open_the_top(cx);
    nimbra.update(cx, |nimbra, cx| nimbra.open_compose(ComposeKind::Reply, cx));
    settle(cx);
    cx.simulate_input("On it.");
    cx.simulate_keystrokes("secondary-enter");
    settle(cx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.later_count()), 1);
    assert_eq!(answering(&nimbra, cx), None, "no run was started");
}

#[test]
fn the_pile_lists_every_account_and_says_when_it_cannot() {
    let mut app = gpui::TestAppContext::single();
    let work = server("me@work.example", &["dana"]);
    let home = server("me@home.example", &["mira"]);
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
    let _pile = Pile::new();
    settle(cx);
    reply_later::set(&ids[0], "dana", true);
    reply_later::set(&ids[1], "mira", true);
    open_pile(&nimbra, cx);
    let mut both = listed(&nimbra, cx);
    both.sort();
    assert_eq!(both, ["dana", "mira"]);

    let here = nimbra.read_with(cx, |n, _| n.server_search.is_none());
    assert!(here, "from the mail kept here: no server asked");

    // Offline too: another mailbox, then the pile again.
    work.offline.store(true, Ordering::SeqCst);
    home.offline.store(true, Ordering::SeqCst);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    settle(cx);
    open_pile(&nimbra, cx);
    let mut both = listed(&nimbra, cx);
    both.sort();
    assert_eq!(both, ["dana", "mira"]);

    // Offline, nothing leaves the pile: only a conversation the server no longer has does.
    assert!(reply_later::found(&*work, &ids[0]).is_err());
    assert_eq!(nimbra.read_with(cx, |n, _| n.later_count()), 2);
}

#[test]
fn what_is_not_kept_here_comes_from_the_server() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana"]);
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let _pile = Pile::new();
    settle(cx);
    let mut old = Fake::thread("old", &["INBOX"], 1_000_000);
    old.sender_address = "old@example.com".into();
    fake.add(old);
    for id in ["dana", "old", "gone"] {
        reply_later::set(&ids[0], id, true);
    }
    open_pile(&nimbra, cx);
    assert_eq!(listed(&nimbra, cx), ["dana", "old"]);
    let count = nimbra.read_with(cx, |n, _| n.later_count());
    assert_eq!(count, 2, "the one the server no longer has left it");
}

#[test]
fn done_leaves_a_conversation_on_the_pile() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "raj"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _pile = Pile::new();
    settle(cx);
    put(&nimbra, &["dana"], cx);
    open_the_top(cx);
    cx.simulate_keystrokes("e");
    settle(cx);
    assert_eq!(listed(&nimbra, cx), ["raj"]);
    open_pile(&nimbra, cx);
    assert_eq!(listed(&nimbra, cx), ["dana"]);
}

#[test]
fn screen_reader_hears_later_rows_and_presses_run_buttons() {
    let mut app = gpui::TestAppContext::single();
    let fake = server("me@example.com", &["dana", "raj", "mira"]);
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _pile = Pile::new();
    screen_reader_on(cx);
    settle(cx);
    put(&nimbra, &["dana", "raj"], cx);

    // In the inbox, rows on the pile say so in their spoken label; others do not.
    let tree = A11yTree::of(cx);
    let rows = tree.with_role("ListBoxOption");
    let row_of = |name: &str| {
        rows.iter()
            .find(|n| n.label().is_some_and(|l| l.contains(name)))
            .unwrap_or_else(|| panic!("no row for {name}:\n{}", tree.dump()))
    };
    let later = t!("reply-later-title");
    assert!(
        row_of("dana")
            .label()
            .is_some_and(|l| l.contains(later.as_ref())),
        "marked row says Reply later: {:?}",
        row_of("dana").label()
    );
    assert!(
        !row_of("mira")
            .label()
            .is_some_and(|l| l.contains(later.as_ref())),
        "unmarked row does not say Reply later: {:?}",
        row_of("mira").label()
    );

    // In the pile, Answer in a row, Skip and Stop are named buttons a screen reader can press.
    open_pile(&nimbra, cx);
    let start = A11yTree::of(cx).expect("Button", &t!("reply-later-start"));
    press(cx, &start);
    settle(cx);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("dana"));

    let skip = A11yTree::of(cx).expect("Button", &t!("reply-later-skip"));
    press(cx, &skip);
    settle(cx);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("raj"));

    let stop = A11yTree::of(cx).expect("Button", &t!("reply-later-stop"));
    press(cx, &stop);
    settle(cx);
    assert_eq!(answering(&nimbra, cx), None);
    assert_eq!(listed(&nimbra, cx), ["dana", "raj"]);

    // Tab reaches Answer in a row and Return starts the run.
    cx.simulate_keystrokes("tab");
    settle(cx);
    assert!(cx.update(|window, cx| nimbra.read(cx).later_has_focus(window)));
    cx.simulate_keystrokes("enter");
    let keystroke = gpui::Keystroke::parse("enter").expect("a key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    settle(cx);
    assert_eq!(answering(&nimbra, cx).as_deref(), Some("raj"));
}

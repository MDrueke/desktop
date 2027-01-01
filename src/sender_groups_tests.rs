//! The inbox with mail grouped by sender: which conversations share a row, and
//! what the keys do on it (in GPUI's test app, with a server in memory, as `app_tests`).

use super::app_tests::{launched_after, launched_with, left_on_all_inboxes, open_the_top, rows};
use super::group_row::GroupRow;
use super::grouped_list::SenderGroup;
use super::list::Slot;
use super::*;
use nimbra_core::testing::Fake;

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// A conversation `id` from `address`, `ago` milliseconds old.
pub(super) fn from(id: &str, address: &str, labels: &[&str], ago: i64) -> mail::Summary {
    let mut row = Fake::thread(id, labels, chrono::Utc::now().timestamp_millis() - ago);
    row.sender_address = address.into();
    written_by(&mut row, &[address]);
    row
}

/// Names `addresses` as who wrote `row`, oldest first, as a server lists them.
fn written_by(row: &mut mail::Summary, addresses: &[&str]) {
    row.senders = addresses.iter().map(|a| a.to_string()).collect();
    row.people = addresses
        .iter()
        .map(|address| mail::Met {
            from: mail::Person {
                name: row.sender.clone(),
                address: address.to_string(),
            },
            timestamp_ms: row.timestamp_ms,
            ..Default::default()
        })
        .collect();
}

/// An account with these conversations in its inbox, `(id, address)`, the newest first, a
/// minute apart. An id ending in `*` is unread.
pub(super) fn inbox_of(email: &str, listed: &[(&str, &str)]) -> Arc<Fake> {
    let fake = Fake::new(email);
    for (n, (id, address)) in listed.iter().enumerate() {
        let labels: &[&str] = if id.ends_with('*') {
            &["INBOX", "UNREAD"]
        } else {
            &["INBOX"]
        };
        let id = id.trim_end_matches('*');
        fake.add(from(id, address, labels, (n as i64 + 1) * MINUTE));
    }
    fake
}

pub(super) fn group(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, on: bool) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.look.group_by_sender = on;
        cx.notify();
    });
    cx.run_until_parked();
}

/// The list as shown, without its days: a conversation by its id, a group as what it is
/// grouped under and how many conversations it has. The one the keys are on is in brackets.
pub(super) fn shown(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |nimbra, _| {
        let visible = nimbra.shown_rows();
        let groups = nimbra.sender_groups_in(&visible);
        nimbra
            .list_slots(&visible)
            .into_iter()
            .filter_map(|slot| match slot {
                Slot::Row(i) => {
                    let id = nimbra.mails[i].id.clone().unwrap_or_default();
                    let lit =
                        i == nimbra.selected && !nimbra.aimless() && nimbra.group_cursor.is_none();
                    Some(if lit { format!("[{id}]") } else { id })
                }
                Slot::Group(i) => {
                    let group = groups.iter().find(|g| g.rows[0] == i).expect("its group");
                    let said = format!("{} ×{}", group.entry, group.rows.len());
                    let lit = nimbra.group_cursor.as_ref() == Some(&group.entry);
                    Some(if lit { format!("[{said}]") } else { said })
                }
                _ => None,
            })
            .collect()
    })
}

pub(super) fn check(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    cx.run_until_parked();
}

pub(super) fn changed(fake: &Fake, id: &str) {
    fake.changes.lock().unwrap().threads = vec![id.to_string()];
}

/// Two from `news@linear.app` around one from someone else, and one from a third.
pub(super) fn mixed() -> Arc<Fake> {
    inbox_of(
        "me@example.com",
        &[
            ("n1", "news@linear.app"),
            ("ann", "ann@example.com"),
            ("n2", "News@Linear.app"),
            ("bob", "bob@example.com"),
        ],
    )
}

#[test]
fn a_grouped_senders_conversations_share_a_row_and_one_alone_stays_plain() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    assert_eq!(shown(&nimbra, cx), ["n1", "ann", "n2", "bob"]);
    group(&nimbra, cx, true);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "ann", "bob"]);
    // The mailbox still holds every one of them.
    assert_eq!(rows(&nimbra, cx), ["n1", "ann", "n2", "bob"]);
    group(&nimbra, cx, false);
    assert_eq!(shown(&nimbra, cx), ["n1", "ann", "n2", "bob"]);
}

#[test]
fn a_group_stands_under_the_day_of_its_newest_mail() {
    let fake = Fake::new("me@example.com");
    fake.add(from("ann", "ann@example.com", &["INBOX"], 40 * DAY));
    fake.add(from("n1", "news@linear.app", &["INBOX"], 80 * DAY));
    fake.add(from("n2", "news@linear.app", &["INBOX"], 160 * DAY));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    let headings = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            nimbra
                .list_slots(&nimbra.visible())
                .iter()
                .filter(|slot| matches!(slot, Slot::Header(_)))
                .count()
        })
    };
    // Nothing is left under the day of its older one.
    assert_eq!(shown(&nimbra, cx), ["ann", "news@linear.app ×2"]);
    let before = headings(cx);
    // New mail of theirs lifts it to the top.
    fake.add(from("n3", "news@linear.app", &["INBOX"], MINUTE));
    changed(&fake, "n3");
    check(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×3", "ann"]);
    assert!(headings(cx) <= before + 1);
}

fn person(address: &str) -> mail::Person {
    mail::Person {
        name: String::new(),
        address: address.into(),
    }
}

/// `row` with its newest message one of mine to `to`.
pub(super) fn answered(mut row: mail::Summary, to: &str) -> mail::Summary {
    row.sender_address = "me@example.com".into();
    row.people = vec![mail::Met {
        from: person("me@example.com"),
        to: vec![person(to)],
        cc: Vec::new(),
        timestamp_ms: row.timestamp_ms,
        sent: true,
    }];
    row
}

#[test]
fn a_conversation_with_more_than_one_other_keeps_its_own_row() {
    let fake = mixed();
    // Mail to myself is no one's.
    fake.add(answered(
        from("note", "", &["INBOX"], 5 * MINUTE),
        "me@example.com",
    ));
    let mut shared = from("shared", "news@linear.app", &["INBOX"], 6 * MINUTE);
    shared.people = vec![mail::Met {
        from: person("news@linear.app"),
        to: vec![person("me@example.com")],
        cc: vec![person("maria@example.com")],
        timestamp_ms: shared.timestamp_ms,
        ..Default::default()
    }];
    fake.add(shared);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(
        shown(&nimbra, cx),
        ["news@linear.app ×2", "ann", "bob", "note", "shared"]
    );
}

#[test]
fn an_address_no_one_reads_among_the_recipients_is_not_another_person() {
    let fake = mixed();
    let mut row = from("n3", "news@linear.app", &["INBOX"], 5 * MINUTE);
    row.people = vec![mail::Met {
        from: person("news@linear.app"),
        to: vec![person("repo@noreply.linear.app")],
        cc: vec![person("no-reply@linear.app"), person("me@example.com")],
        timestamp_ms: row.timestamp_ms,
        ..Default::default()
    }];
    fake.add(row);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×3", "ann", "bob"]);
}

#[test]
fn a_conversation_someone_else_joins_leaves_its_group() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "ann", "bob"]);
    let mut joined = from("n1", "maria@example.com", &["INBOX"], 0);
    written_by(&mut joined, &["news@linear.app", "maria@example.com"]);
    fake.add(joined);
    changed(&fake, "n1");
    check(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["n1", "ann", "n2", "bob"]);
}

#[test]
fn with_conversations_off_a_message_is_grouped_by_who_wrote_it() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    // Each message's sender is its own id at example.com.
    fake.add_message("t", "ann", &["INBOX"], now - 3 * MINUTE);
    fake.add_message("t", "bob", &["INBOX"], now - 2 * MINUTE);
    fake.add_message("u", "ann", &["INBOX"], now - MINUTE);
    for message in fake.messages.lock().unwrap().iter_mut() {
        let address = message.sender_address.clone();
        written_by(message, &[&address]);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    let bob = mail::message_row_id("t", "bob");
    assert_eq!(shown(&nimbra, cx).len(), 2, "one of ann's, one of bob's");
    nimbra.update(cx, |nimbra, cx| nimbra.set_conversations(false, cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann@example.com ×2", bob.as_str()]);
}

#[test]
fn a_group_takes_in_every_account_in_all_inboxes() {
    let work = inbox_of(
        "me@work.example",
        &[("w1", "news@linear.app"), ("w2", "ann@example.com")],
    );
    let home = inbox_of("me@home.example", &[("h1", "news@linear.app")]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    group(&nimbra, cx, true);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "w2"]);
}

#[test]
fn under_unread_a_group_is_its_unread_mail() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("n1*", "news@linear.app"),
            ("n2", "news@linear.app"),
            ("n3*", "news@linear.app"),
            ("ann*", "ann@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    let counts = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, _| {
            nimbra.count_listed();
            (nimbra.unread_shown(), nimbra.inbox_unread())
        })
    };
    // Grouped or not, the unread are counted alike.
    let grouped = counts(cx);
    group(&nimbra, cx, false);
    assert_eq!(grouped, counts(cx));
    assert_eq!(grouped, (3, 3));
    group(&nimbra, cx, true);
    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(true, cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "ann"]);
}

#[test]
fn with_starred_first_a_starred_conversation_stands_apart_from_its_group() {
    let fake = mixed();
    fake.add(from(
        "star",
        "news@linear.app",
        &["INBOX", "STARRED"],
        9 * MINUTE,
    ));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×3", "ann", "bob"]);
    nimbra.update(cx, |nimbra, cx| {
        let mut look = nimbra.look;
        look.starred_first = true;
        nimbra.set_look(look, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        shown(&nimbra, cx),
        ["star", "news@linear.app ×2", "ann", "bob"]
    );
}

#[test]
fn all_mail_done_trash_and_spam_group_senders_and_no_other_mailbox_does() {
    let fake = inbox_of("me@example.com", &[("ann", "ann@example.com")]);
    for (ids, labels) in [
        (["d1", "d2"], &[][..]),
        (["t1", "t2"], &["TRASH"][..]),
        (["s1", "s2"], &["SPAM"][..]),
        (["f1", "f2"], &["STARRED"][..]),
    ] {
        for id in ids {
            fake.add(from(id, "news@linear.app", labels, MINUTE));
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    // Starred first puts no section outside an inbox, so a starred one groups there.
    nimbra.update(cx, |nimbra, _| nimbra.look.starred_first = true);
    for (view, grouped) in [
        (View::AllMail, true),
        (View::Done, true),
        (View::Trash, true),
        (View::Spam, true),
        (View::Starred, false),
    ] {
        nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(view, cx));
        cx.run_until_parked();
        let listed = shown(&nimbra, cx);
        let rows = listed.iter().any(|r| r.starts_with("news@linear.app ×"));
        assert_eq!(rows, grouped, "{view:?}: {listed:?}");
    }
}

#[test]
fn the_keys_stop_on_a_group_and_open_nothing_of_it() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("n1*", "news@linear.app"),
            ("n2*", "news@linear.app"),
            ("bob", "bob@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    assert_eq!(shown(&nimbra, cx), ["[ann]", "news@linear.app ×2", "bob"]);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "[news@linear.app ×2]", "bob"]);
    // The reader keeps what was open, nothing is read, and a key that acts does nothing.
    cx.simulate_keystrokes("e backspace s x u h v");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["ann", "n1*", "n2*", "bob"]);
    assert!(fake.asked().is_empty(), "{:?}", fake.asked());
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.picked.is_empty()));
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "news@linear.app ×2", "[bob]"]);
    cx.simulate_keystrokes("k k");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["[ann]", "news@linear.app ×2", "bob"]);
}

#[test]
fn a_row_dragged_while_a_group_is_lit_goes_alone() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("n1", "news@linear.app"),
            ("n2", "news@linear.app"),
            ("bob", "bob@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let bob = n.mails.iter().position(|m| m.id.as_deref() == Some("bob"));
            let dragged = n
                .dragged_threads(bob.expect("its row"), false)
                .expect("its card");
            n.drop_threads(&dragged, View::Trash, None, window, cx)
        })
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["ann", "n1", "n2"]);
}

#[test]
fn the_first_key_lights_a_group_at_the_top_and_opens_nothing() {
    let fake = inbox_of(
        "me@example.com",
        &[("n1*", "news@linear.app"), ("n2*", "news@linear.app")],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    assert_eq!(shown(&nimbra, cx), ["[news@linear.app ×2]"]);
    assert_eq!(rows(&nimbra, cx), ["n1*", "n2*"]);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.reader_waits()));
}

#[test]
fn the_next_unread_after_the_open_one_can_be_a_group() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("r1", "read@example.com"),
            ("r2", "read@example.com"),
            ("n1", "news@linear.app"),
            ("n2*", "news@linear.app"),
            ("bob*", "bob@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    nimbra.update(cx, |nimbra, cx| nimbra.open_next_unread(cx));
    cx.run_until_parked();
    assert_eq!(
        shown(&nimbra, cx),
        ["ann", "read@example.com ×2", "[news@linear.app ×2]", "bob"]
    );
    nimbra.update(cx, |nimbra, cx| nimbra.open_next_unread(cx));
    cx.run_until_parked();
    assert_eq!(
        shown(&nimbra, cx),
        ["ann", "read@example.com ×2", "news@linear.app ×2", "[bob]"]
    );
}

#[test]
fn done_moves_past_a_group_and_with_only_groups_left_nothing_opens() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("n1*", "news@linear.app"),
            ("n2*", "news@linear.app"),
            ("bob", "bob@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "[bob]"]);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2"]);
    assert_eq!(rows(&nimbra, cx), ["n1*", "n2*"], "none of it is read");
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.reader_waits()));
}

#[test]
fn select_all_leaves_the_groups_out() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    nimbra.update(cx, |nimbra, cx| nimbra.select_all(cx));
    cx.run_until_parked();
    let mut picked: Vec<String> = nimbra.read_with(cx, |nimbra, _| {
        let picked = nimbra.picked.iter();
        picked.filter_map(|&i| nimbra.mails[i].id.clone()).collect()
    });
    picked.sort();
    assert_eq!(picked, ["ann", "bob"]);
}

#[test]
fn a_picked_conversation_that_joins_a_group_is_picked_no_more() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, cx| nimbra.select_all(cx));
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |nimbra, _| nimbra.picked.len()), 4);
    group(&nimbra, cx, true);
    assert_eq!(nimbra.read_with(cx, |nimbra, _| nimbra.picked.len()), 2);
}

#[test]
fn an_inbox_of_groups_alone_is_not_empty() {
    let fake = inbox_of(
        "me@example.com",
        &[("n1", "news@linear.app"), ("n2", "news@linear.app")],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.any_visible()));
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2"]);
}

#[test]
fn with_no_split_the_keys_move_along_the_groups_too() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, cx| {
        let mut look = nimbra.look;
        look.no_split = true;
        nimbra.set_look(look, cx);
    });
    group(&nimbra, cx, true);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["[news@linear.app ×2]", "ann", "bob"]);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "[ann]", "bob"]);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.list_fills()));
}

#[test]
fn mail_back_from_a_snooze_is_in_its_group_again() {
    let fake = mixed();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    group(&nimbra, cx, true);
    let mut left = shown(&nimbra, cx);
    left.iter_mut()
        .for_each(|row| *row = row.trim_matches(['[', ']']).to_string());
    assert_eq!(left, ["ann", "n2", "bob"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.snoozed[0].until_ms = 0;
        nimbra.wake_due(cx);
    });
    cx.run_until_parked();
    changed(&fake, "n1");
    check(&nimbra, cx);
    assert!(
        shown(&nimbra, cx).contains(&"news@linear.app ×2".to_string()),
        "{:?}",
        shown(&nimbra, cx)
    );
}

/// A mailbox deeper than a page: `news@linear.app` wrote its newest conversation and its 39
/// oldest, with 160 from others between. All of them kept on this Mac.
pub(super) fn deep(email: &str, id: &str) -> Arc<Fake> {
    let fake = Fake::new(email);
    for n in 0..200 {
        let (id, address) = if n == 0 || n > 160 {
            (format!("{id}news{n}"), "news@linear.app".to_string())
        } else {
            (format!("{id}{n}"), format!("p{n}@example.org"))
        };
        fake.add(from(&id, &address, &["INBOX"], (n + 1) * MINUTE));
    }
    fake
}

/// Lets the mail be kept: the download of older mail runs in the background.
pub(super) fn settle(cx: &mut gpui::VisualTestContext) {
    for _ in 0..20 {
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        // The next page is asked for after a frame, which the test window has when told.
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

/// Once the older mail of these mailboxes is downloaded, in every account.
pub(super) fn all_kept(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, views: &[View]) {
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        for (account, db) in &nimbra.dbs {
            let client = nimbra.client_for(Some(account)).expect("connected");
            for view in views {
                let mut cursor: Option<String> = None;
                loop {
                    let from = cursor.as_deref();
                    let page = kept::page_of(&*client, db, *view, None, from, 100, false);
                    let page = page.expect("a page of it");
                    cursor = page.cursor.filter(|_| page.more);
                    if cursor.is_none() {
                        break;
                    }
                }
            }
        }
    });
    settle(cx);
}

/// How many the list has loaded itself, without what is there for a group alone.
fn loaded(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.read_with(cx, |nimbra, _| nimbra.listed_rows().count())
}

#[test]
fn a_group_has_all_its_kept_conversations_not_only_the_loaded() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    let before = loaded(&nimbra, cx);
    assert!(before < 160, "{before} loaded");
    group(&nimbra, cx, true);
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×40");
    // Newest first, and none of the rest of the mailbox came with them.
    nimbra.read_with(cx, |nimbra, _| {
        let group = nimbra.sender_groups_in(&nimbra.visible())[0].clone();
        let times: Vec<i64> = group
            .rows
            .iter()
            .map(|&i| nimbra.mails[i].timestamp_ms)
            .collect();
        assert!(times.is_sorted_by(|a, b| a > b));
    });
    assert_eq!(loaded(&nimbra, cx), before);
    // Ungrouped, the list ends where it did.
    group(&nimbra, cx, false);
    assert_eq!(rows(&nimbra, cx).len(), before);
}

#[test]
fn a_page_that_brings_a_groups_conversations_lists_none_twice() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let mut before = loaded(&nimbra, cx);
    for _ in 0..20 {
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        settle(cx);
        let now = loaded(&nimbra, cx);
        assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×40", "{now} loaded");
        if now == 200 {
            break;
        }
        assert!(now > before, "stuck at {now}");
        before = now;
    }
    assert_eq!(rows(&nimbra, cx).len(), 200);
    assert_eq!(shown(&nimbra, cx).len(), 161);
}

#[test]
fn a_group_has_every_accounts_kept_conversations_in_all_inboxes() {
    let mine = deep("me@example.com", "a");
    let work = deep("work@example.com", "b");
    let mut app = gpui::TestAppContext::single();
    let accounts = [mine, work];
    let (_one, _, nimbra, cx) =
        launched_after(&mut app, &accounts, |ids| left_on_all_inboxes(&ids[0]));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    assert!(loaded(&nimbra, cx) < 320);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×80");
}

#[test]
fn a_sender_further_down_has_no_row_until_the_list_comes_to_them() {
    let fake = deep("me@example.com", "");
    for n in 0..3 {
        let id = format!("late{n}");
        fake.add(from(
            &id,
            "late@example.com",
            &["INBOX"],
            (300 + n) * MINUTE,
        ));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let listed = shown(&nimbra, cx);
    assert_eq!(listed.len(), loaded(&nimbra, cx));
    assert!(!listed.iter().any(|row| row.contains("late")), "{listed:?}");
}

#[test]
fn done_on_a_groups_conversation_lowers_its_number_at_once_and_undo_brings_it_back() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let last = nimbra.read_with(cx, |nimbra, _| {
        let group = nimbra.sender_groups_in(&nimbra.visible())[0].clone();
        *group.rows.last().unwrap()
    });
    assert!(nimbra.update(cx, |nimbra, cx| nimbra.done_thread(last, cx)));
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×39");
    settle(cx);
    check(&nimbra, cx);
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×39");
    nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×40");
}

#[test]
fn a_group_is_whole_again_on_the_way_back_to_the_inbox() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let before = loaded(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Trash, cx));
    settle(cx);
    assert_eq!(rows(&nimbra, cx), Vec::<String>::new());
    // With its number from the first frame.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×40");
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×40");
    assert_eq!(loaded(&nimbra, cx), before);
}

#[test]
fn a_split_inboxs_tab_counts_only_its_own_kept_conversations() {
    let fake = Fake::new("me@example.com");
    for n in 0..120 {
        let news = n == 0 || n > 100;
        let address = if news {
            "news@linear.app".to_string()
        } else {
            format!("p{n}@example.org")
        };
        let tab = if n % 2 == 0 || n == 1 {
            "CATEGORY_UPDATES"
        } else {
            "CATEGORY_PROMOTIONS"
        };
        fake.add(from(
            &format!("t{n}"),
            &address,
            &["INBOX", tab],
            (n + 1) * MINUTE,
        ));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox, View::Updates]);
    group(&nimbra, cx, true);
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×20");
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Updates, cx));
    settle(cx);
    // 0, 102, 104 … 118.
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×10");
}

/// What the row of the first group listed says.
fn said(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> GroupRow {
    nimbra.read_with(cx, |nimbra, _| {
        let groups = nimbra.sender_groups_in(&nimbra.visible());
        nimbra.group_said(groups.first().expect("a group"))
    })
}

#[test]
fn a_groups_row_says_its_newest_mail_and_the_second_ones_subject() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("n1", "news@linear.app"),
            ("ann", "ann@example.com"),
            ("n2", "news@linear.app"),
            ("n3*", "news@linear.app"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    let row = said(&nimbra, cx);
    assert_eq!(row.name, "Sender n1");
    assert_eq!(row.subject, "Subject n1");
    assert_eq!(row.second, "Subject n2");
    assert_eq!(row.count, 3);
    // Its third is unread, its newest is not.
    assert!(row.unread);
    assert!(!row.newest_unread);
}

#[test]
fn a_groups_row_names_whom_the_user_wrote_to_when_the_newest_is_theirs() {
    let fake = Fake::new("me@example.com");
    let mut mine = from("n1", "me@example.com", &["INBOX"], MINUTE);
    mine.people = vec![mail::Met {
        from: person("me@example.com"),
        to: vec![mail::Person {
            name: "Ann Lee".into(),
            address: "ann@example.org".into(),
        }],
        sent: true,
        ..Default::default()
    }];
    fake.add(mine);
    fake.add(from("n2", "ann@example.org", &["INBOX"], 2 * MINUTE));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    let row = said(&nimbra, cx);
    assert_eq!(row.name, "Ann Lee");
    assert_eq!(row.person.address, "ann@example.org");
}

#[test]
fn a_groups_row_is_as_tall_as_any_with_the_second_subject_where_the_preview_goes() {
    use crate::list_look::Density;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[mixed()]);
    group(&nimbra, cx, true);
    // Three lines, three with a preview of two, two, and one across the window.
    for (own_line, two_lines, density, no_split) in [
        (true, false, Density::Default, false),
        (true, true, Density::Default, false),
        (false, false, Density::Default, false),
        (false, false, Density::Compact, true),
    ] {
        let height = nimbra.update(cx, |nimbra, cx| {
            nimbra.settings.subject_own_line = own_line;
            nimbra.look.two_line_preview = two_lines;
            nimbra.look.density = density;
            nimbra.look.no_split = no_split;
            nimbra.list_open = true;
            cx.notify();
            nimbra.row_text().height()
        });
        cx.run_until_parked();
        let which = format!("{own_line} {two_lines} {density:?} {no_split}");
        let row = cx.debug_bounds("group-row").expect("the group's row");
        assert!(
            (from_screen(row.size.height) - height).abs() < 0.5,
            "{which}"
        );
        let name = cx.debug_bounds("group-name").expect("its name");
        let subject = cx.debug_bounds("group-subject").expect("its subject");
        let second = cx.debug_bounds("group-second").expect("the second's");
        assert!(second.bottom() <= row.bottom(), "{which}");
        if own_line {
            assert!(second.top() >= subject.bottom(), "{which}");
        } else {
            assert!(second.left() >= subject.right(), "{which}");
        }
        assert_eq!(subject.left() > name.right(), no_split, "{which}");
    }
}

pub(super) fn open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, entry: &str) {
    nimbra.update(cx, |nimbra, cx| nimbra.open_group(entry, false, cx));
    cx.run_until_parked();
}

fn is_open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
    nimbra.read_with(cx, |nimbra, _| nimbra.open_entry().is_some())
}

/// The id of the conversation the reader shows, if any.
pub(super) fn in_reader(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> Option<String> {
    nimbra.read_with(cx, |nimbra, _| {
        (!nimbra.reader_waits()).then(|| nimbra.mails[nimbra.selected].id.clone())?
    })
}

/// Three unread from `news@linear.app`, between ann's and bob's.
fn news() -> Arc<Fake> {
    inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("n1*", "news@linear.app"),
            ("n2*", "news@linear.app"),
            ("n3*", "news@linear.app"),
            ("bob", "bob@example.com"),
        ],
    )
}

#[test]
fn a_click_opens_a_group_as_its_own_list_and_reads_nothing() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    let row = cx.debug_bounds("group-row").expect("the group's row");
    cx.simulate_click(row.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["n1", "n2", "n3"]);
    // The reader keeps what was open, and all of it is unread still.
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("ann"));
    assert_eq!(rows(&nimbra, cx), ["ann", "n1*", "n2*", "n3*", "bob"]);
    assert!(cx.debug_bounds("group-heading").is_some());
    let back = cx.debug_bounds("group-back").expect("the way back");
    cx.simulate_click(back.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["[ann]", "news@linear.app ×3", "bob"]);
    assert!(cx.debug_bounds("group-heading").is_none());
}

#[test]
fn return_opens_the_lit_group_and_esc_goes_back_to_its_row() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    cx.simulate_keystrokes("j enter");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["n1", "n2", "n3"]);
    assert_eq!(rows(&nimbra, cx)[1], "n1*");
    // The first key goes to the first of it, the next along it.
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["[n1]", "n2", "n3"]);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["n1", "[n2]", "n3"]);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "[news@linear.app ×3]", "bob"]);
    // What was open in it stays open.
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.mails[nimbra.selected].id.clone()),
        Some("n2".into())
    );
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.reader_idle));
}

#[test]
fn done_in_a_group_moves_along_it_and_takes_one_off_its_number() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["[n2]", "n3"]);
    nimbra.update(cx, |nimbra, cx| nimbra.close_group(cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "news@linear.app ×2", "bob"]);
}

#[test]
fn a_group_with_one_left_stays_open_and_an_emptied_one_goes_back_opening_nothing() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    fake.add(from("new", "carol@example.com", &["INBOX", "UNREAD"], 0));
    changed(&fake, "new");
    check(&nimbra, cx);
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    for key in ["j", "e", "e"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    assert_eq!(shown(&nimbra, cx), ["[n3]"]);
    assert!(is_open(&nimbra, cx));
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert!(!is_open(&nimbra, cx));
    assert_eq!(shown(&nimbra, cx), ["new", "ann", "bob"]);
    assert_eq!(rows(&nimbra, cx), ["new*", "ann", "bob"]);
    assert_eq!(in_reader(&nimbra, cx), None);
}

#[test]
fn all_of_a_group_picked_and_done_goes_back_opening_nothing() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    nimbra.update(cx, |nimbra, cx| nimbra.select_all(cx));
    cx.run_until_parked();
    // Only its own are picked.
    let picked = nimbra.read_with(cx, |nimbra, _| {
        let picked = nimbra.picked.iter();
        let mut ids: Vec<_> = picked.filter_map(|&i| nimbra.mails[i].id.clone()).collect();
        ids.sort();
        ids
    });
    assert_eq!(picked, ["n1", "n2", "n3"]);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "bob"]);
    assert_eq!(in_reader(&nimbra, cx), None);
}

#[test]
fn done_on_the_conversation_kept_open_opens_none_of_the_group() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    open(&nimbra, cx, "news@linear.app");
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["n1*", "n2*", "n3*", "bob"]);
    assert_eq!(in_reader(&nimbra, cx), None);
    assert!(is_open(&nimbra, cx));
}

#[test]
fn esc_clears_the_picked_before_it_leaves_the_group() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    nimbra.update(cx, |nimbra, cx| nimbra.select_all(cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(is_open(&nimbra, cx));
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.picked.is_empty()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!is_open(&nimbra, cx));
}

#[test]
fn mail_that_comes_shows_in_the_open_group() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    fake.add(from("n0", "news@linear.app", &["INBOX", "UNREAD"], 0));
    fake.add(from("zoe", "zoe@example.com", &["INBOX"], 0));
    fake.changes.lock().unwrap().threads = vec!["n0".into(), "zoe".into()];
    check(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["n0", "n1", "n2", "n3"]);
}

#[test]
fn a_conversation_that_leaves_the_open_group_stays_in_the_reader() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    fake.add(from("n1", "carol@example.com", &["INBOX"], 0));
    changed(&fake, "n1");
    check(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["n2", "n3"]);
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("n1"));
}

#[test]
fn unread_inside_a_group_is_the_groups_own() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann*", "ann@example.com"),
            ("n1", "news@linear.app"),
            ("n2*", "news@linear.app"),
            ("n3", "news@linear.app"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    let unread = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            (nimbra.unread_here(), nimbra.unread_shown())
        })
    };
    assert_eq!(unread(cx), (1, 2));
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_unread_only(cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["n2"]);
    // Read, with none left: back to all of it, still in the group.
    let row = nimbra.read_with(cx, |nimbra, _| nimbra.shown_rows()[0]);
    nimbra.update(cx, |nimbra, cx| nimbra.set_unread(row, false, cx));
    settle(cx);
    assert!(is_open(&nimbra, cx));
    assert_eq!(shown(&nimbra, cx).len(), 3);
}

#[test]
fn another_mailbox_or_the_same_one_again_closes_the_group() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    assert!(!is_open(&nimbra, cx));
    open(&nimbra, cx, "news@linear.app");
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Trash, cx));
    cx.run_until_parked();
    assert!(!is_open(&nimbra, cx));
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "news@linear.app ×3", "bob"]);
}

#[test]
fn a_group_no_longer_grouped_closes_and_what_is_open_stays() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let before = loaded(&nimbra, cx);
    open(&nimbra, cx, "news@linear.app");
    // Its oldest, further down than the inbox is loaded.
    cx.simulate_keystrokes("j end");
    settle(cx);
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("news199"));
    group(&nimbra, cx, false);
    settle(cx);
    check(&nimbra, cx);
    settle(cx);
    assert!(!is_open(&nimbra, cx));
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("news199"));
    assert_eq!(shown(&nimbra, cx).len(), before);
    // And it can be acted on.
    cx.simulate_keystrokes("e");
    settle(cx);
    let archived = nimbra.read_with(cx, |nimbra, _| {
        let row = |m: &Mail| m.id.as_deref() == Some("news199");
        nimbra
            .mails
            .iter()
            .position(row)
            .is_none_or(|i| nimbra.done[i])
    });
    assert!(archived);
}

#[test]
fn an_open_group_shows_all_its_kept_mail_and_loads_no_pages() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let before = loaded(&nimbra, cx);
    open(&nimbra, cx, "news@linear.app");
    settle(cx);
    let ids = shown(&nimbra, cx);
    assert_eq!(ids.len(), 40);
    assert_eq!((ids[0].as_str(), ids[39].as_str()), ("news0", "news199"));
    nimbra.update(cx, |nimbra, cx| nimbra.select_all(cx));
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!((nimbra.picked.len(), nimbra.selecting_all), (40, None));
    });
    // To its end, where the inbox would load its next page.
    cx.simulate_keystrokes("end");
    settle(cx);
    assert_eq!(loaded(&nimbra, cx), before);
    let slots = nimbra.read_with(cx, |nimbra, _| nimbra.list_slots(&nimbra.shown_rows()));
    assert!(!slots.iter().any(|slot| matches!(slot, Slot::Waiting(_))));
}

#[test]
fn back_from_a_group_the_inbox_is_where_it_was() {
    let fake = deep("me@example.com", "");
    fake.add(from("x", "mid@example.com", &["INBOX"], 40 * MINUTE + 1));
    fake.add(from("y", "mid@example.com", &["INBOX"], 41 * MINUTE + 1));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    settle(cx);
    let offset = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| nimbra.list_scroll.offset().y)
    };
    nimbra.update(cx, |nimbra, cx| {
        nimbra
            .list_scroll
            .set_offset(gpui::point(px(0.), to_screen(-900.)));
        cx.notify();
    });
    cx.run_until_parked();
    let was = offset(cx);
    assert!(was < px(0.));
    open(&nimbra, cx, "mid@example.com");
    assert_eq!(offset(cx), px(0.));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(offset(cx), was);
}

#[test]
fn a_double_click_on_a_group_opens_no_conversation() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open(&nimbra, cx, "news@linear.app");
    let first = nimbra.read_with(cx, |nimbra, _| nimbra.shown_rows()[0]);
    // Its second click lands on a row of the list just opened.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.click_row(first, gpui::Modifiers::default(), 2, cx)
    });
    cx.run_until_parked();
    assert_eq!(in_reader(&nimbra, cx), None);
    assert_eq!(rows(&nimbra, cx)[1], "n1*");
    nimbra.update(cx, |nimbra, cx| {
        nimbra.click_row(first, gpui::Modifiers::default(), 1, cx)
    });
    cx.run_until_parked();
    assert_eq!(in_reader(&nimbra, cx).as_deref(), Some("n1"));
}

#[test]
fn with_no_split_a_group_opens_in_the_lists_place_and_esc_steps_back_out() {
    let fake = news();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, cx| {
        let mut look = nimbra.look;
        look.no_split = true;
        nimbra.set_look(look, cx);
    });
    group(&nimbra, cx, true);
    cx.simulate_keystrokes("j j");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "[news@linear.app ×3]", "bob"]);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["[n1]", "n2", "n3"]);
    assert_eq!(rows(&nimbra, cx)[1], "n1*");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.list_fills()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.list_fills()));
    assert!(is_open(&nimbra, cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ann", "[news@linear.app ×3]", "bob"]);
}

/// With duplicate emails combined too, a copy a row stands for gets no row of its own from
/// the mail read for the groups.
#[test]
fn a_group_counts_an_email_in_two_accounts_once_when_duplicates_are_combined() {
    let mut app = gpui::TestAppContext::single();
    let work = Fake::new("me@work.example");
    let home = Fake::new("me@home.example");
    for (server, id, message, ago) in [
        (&work, "w1", "<one@example.com>", MINUTE),
        (&home, "h1", "<one@example.com>", MINUTE),
        (&work, "w2", "<two@example.com>", DAY),
    ] {
        let mut row = from(id, "ana@example.com", &["INBOX"], ago);
        row.message_ids = vec![message.into()];
        server.add(row);
    }
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    group(&nimbra, cx, true);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.set_deduplicate_mail(true, cx);
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ["ana@example.com ×2"]);
    // Come back to it: what was kept is shown at once, before the mail is checked again.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::Inbox, cx);
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    assert_eq!(shown(&nimbra, cx), ["ana@example.com ×2"]);
}

pub(super) type Popup = (Menu, Vec<String>);

/// The menu open, the one beside a row's menu before that, and its items, the
/// ticked one with a ✓.
pub(super) fn popup(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<Popup> {
    cx.update(|_, cx| {
        let nimbra = nimbra.read(cx);
        let window = nimbra.sub_window.map(|(_, w)| w).or(nimbra.menu_window);
        let beside = nimbra.sub_inline.as_ref().map(|(_, view, ..)| view);
        let inline = beside.or(nimbra.menu_inline.as_ref().map(|(view, ..)| view));
        let popup = match (window, inline) {
            (Some(handle), _) => handle.read(cx).ok(),
            (None, inline) => inline.map(|view| view.read(cx)),
        }?;
        let items = popup.items.iter().map(|(icon, label, tint)| {
            let ticked = *icon == "done" && tint.a > 0.;
            format!("{}{label}", if ticked { "✓ " } else { "" })
        });
        Some((popup.menu, items.collect()))
    })
}

#[test]
fn the_palette_on_a_groups_row_offers_nothing_for_a_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[mixed()]);
    group(&nimbra, cx, true);
    cx.simulate_keystrokes("j j k");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx)[0], "[news@linear.app ×2]");
    cx.simulate_keystrokes("secondary-k");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.palette);
        assert!(!n.palette_rows.iter().any(|r| matches!(
            r.run,
            super::palette::PaletteRun::MoveMode | super::palette::PaletteRun::Labels
        )));
    });
}

/// `row` as a conversation in which `address` wrote once to `to`, before its latest message.
fn after_one_to(mut row: mail::Summary, address: &str, to: &str) -> mail::Summary {
    let met = |to: &str, timestamp_ms: i64| mail::Met {
        from: person(address),
        to: vec![person(to)],
        timestamp_ms,
        ..Default::default()
    };
    let now = row.timestamp_ms;
    row.people = vec![met(to, now - MINUTE), met("me@example.com", now)];
    row
}

#[test]
fn a_third_person_on_an_old_message_keeps_the_conversation_apart() {
    let fake = mixed();
    let row = from("n3", "news@linear.app", &["INBOX"], 5 * MINUTE);
    fake.add(after_one_to(row, "news@linear.app", "maria@example.com"));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(
        shown(&nimbra, cx),
        ["news@linear.app ×2", "ann", "bob", "n3"]
    );
}

#[test]
fn mail_to_my_address_with_a_tag_is_in_the_group() {
    let fake = mixed();
    let row = from("n3", "news@linear.app", &["INBOX"], 5 * MINUTE);
    fake.add(after_one_to(row, "news@linear.app", "me+shop@example.com"));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×3", "ann", "bob"]);
}

#[test]
fn a_forged_sender_keeps_a_row_of_its_own() {
    let fake = mixed();
    let mut forged = from("forged", "news@linear.app", &["INBOX"], 5 * MINUTE);
    forged.authenticity = mail::Authenticity::Fail;
    fake.add(forged);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    assert_eq!(
        shown(&nimbra, cx),
        ["news@linear.app ×2", "ann", "bob", "forged"]
    );
}

/// The groups as the list has them now, drawn again first.
fn drawn_groups(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> std::rc::Rc<[SenderGroup]> {
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        nimbra.sender_groups_in(&nimbra.shown_rows())
    })
}

#[test]
fn a_frame_does_not_group_again() {
    use std::rc::Rc;
    let fake = inbox_of(
        "me@example.com",
        &[
            ("n1*", "news@linear.app"),
            ("ann", "ann@example.com"),
            ("n2", "news@linear.app"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    let first = drawn_groups(&nimbra, cx);
    assert!(Rc::ptr_eq(&first, &drawn_groups(&nimbra, cx)));
    let counts = |groups: &[SenderGroup]| -> Vec<(String, usize)> {
        groups
            .iter()
            .map(|g| (g.entry.clone(), g.rows.len()))
            .collect()
    };
    let news = |n: usize| vec![("news@linear.app".to_string(), n)];
    assert_eq!(counts(&first), news(2));

    // The mail changed in place: its second is from someone else now.
    let cast = nimbra.update(cx, |nimbra, _| {
        nimbra.mails[2].sender_address = "carol@example.com".into();
        std::mem::take(&mut nimbra.mails[2].cast)
    });
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), []);
    nimbra.update(cx, |nimbra, _| {
        nimbra.mails[2].sender_address = "news@linear.app".into();
        nimbra.mails[2].cast = cast;
    });
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), news(2));
    // The filter.
    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(true, cx));
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), []);
    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(false, cx));
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), news(2));
    // The settings: whether mail is grouped, and Starred first.
    nimbra.update(cx, |nimbra, _| nimbra.look.group_by_sender = false);
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), []);
    nimbra.update(cx, |nimbra, _| {
        nimbra.look.group_by_sender = true;
        nimbra.mails[0].starred = true;
    });
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), news(2));
    nimbra.update(cx, |nimbra, _| nimbra.look.starred_first = true);
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), []);
    nimbra.update(cx, |nimbra, _| nimbra.look.starred_first = false);
    // An alias of mine.
    nimbra.update(cx, |nimbra, _| {
        nimbra.settings.accounts[0].aliases = vec![crate::settings::Alias {
            address: "news@linear.app".into(),
            ..Default::default()
        }];
    });
    assert_eq!(counts(&drawn_groups(&nimbra, cx)), []);
}

#[test]
fn a_group_that_may_have_older_mail_says_so() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    let row = said(&nimbra, cx);
    assert!(row.more);
    assert_eq!(row.counted(), "40+");
    assert_eq!(row.count_spoken(), "40 or more");
    // With all of the mailbox loaded the number is the whole one.
    for _ in 0..20 {
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        settle(cx);
    }
    let row = said(&nimbra, cx);
    assert!(!row.more);
    assert_eq!(row.counted(), "40");
    assert_eq!(row.count_spoken(), "40 conversations");
    // A check after that reads as many as are listed, and finds nothing past them. Before:
    // it said there was more.
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    settle(cx);
    assert_eq!(said(&nimbra, cx).counted(), "40");
}

/// How long a frame of a list of 20,000 conversations takes: plain, grouped, and with a
/// group open. Run by hand:
/// `cargo test --release frame_of_20_000 -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, not a check"]
fn the_time_of_a_frame_of_20_000_conversations() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[mixed()]);
    group(&nimbra, cx, true);
    nimbra.update(cx, |nimbra, _| {
        nimbra.mails = (0..20_000)
            .map(|n: i64| {
                let address = format!("p{}@example.org", n * 7919 % 4_000);
                let mut row = from(&format!("t{n}"), &address, &["INBOX"], n * MINUTE);
                row.people = vec![mail::Met {
                    from: person(&address),
                    to: vec![person("me@example.com")],
                    cc: vec![person("no-reply@example.org")],
                    timestamp_ms: row.timestamp_ms,
                    ..Default::default()
                }];
                Mail::from(crate::data::Row::from_summary(row))
            })
            .collect();
        nimbra.done = vec![false; nimbra.mails.len()];
    });
    let frames = |what: &str, cx: &mut gpui::VisualTestContext| {
        let mut took: Vec<f64> = (0..60)
            .map(|_| {
                // A test's window is drawn as the update ends.
                let start = std::time::Instant::now();
                nimbra.update(cx, |_, cx| cx.notify());
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        took.sort_by(f64::total_cmp);
        println!(
            "{what}: median {:.2} ms, longest {:.2} ms",
            took[30], took[59]
        );
    };
    nimbra.update(cx, |nimbra, _| nimbra.look.group_by_sender = false);
    frames("plain", cx);
    nimbra.update(cx, |nimbra, _| nimbra.look.group_by_sender = true);
    frames("grouped", cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_group("p0@example.org", false, cx)
    });
    frames("a group open", cx);
}

/// How a long list holds up: a frame, and a page added at its end, at three lengths.
/// Run by hand: `cargo test --profile flows long_list_costs -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, not a check"]
fn long_list_costs() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[mixed()]);
    let rows = |first: i64, count: i64| -> Vec<Mail> {
        (first..first + count)
            .map(|n| {
                let address = format!("p{}@example.org", n * 7919 % 4_000);
                let at = 200_000 * MINUTE - n * MINUTE;
                let mut row = from(&format!("t{n}"), &address, &["INBOX"], at);
                (row.has_attachments, row.has_invite) = (Some(false), Some(false));
                Mail::from(crate::data::Row::from_summary(row))
            })
            .collect()
    };
    for count in [1_000, 20_000, 100_000] {
        nimbra.update(cx, |nimbra, _| {
            nimbra.look.group_by_sender = false;
            nimbra.mails = rows(0, count);
            nimbra.done = vec![false; nimbra.mails.len()];
        });
        let mut frames: Vec<f64> = (0..40)
            .map(|_| {
                let start = std::time::Instant::now();
                nimbra.update(cx, |_, cx| cx.notify());
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        frames.sort_by(f64::total_cmp);
        // A scroll draws the list alone (`panes.rs`).
        let list = nimbra.read_with(cx, |n, _| n.panes.clone().expect("drawn").list);
        let mut scrolls: Vec<f64> = (0..40)
            .map(|k| {
                let start = std::time::Instant::now();
                nimbra.read_with(cx, |n, _| {
                    let down = gpui::px(-40. * (count / 2 + k) as f32);
                    n.list_scroll.set_offset(gpui::point(gpui::px(0.), down));
                });
                list.update(cx, |_, cx| cx.notify());
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        scrolls.sort_by(f64::total_cmp);
        let mut pages: Vec<f64> = (0..10)
            .map(|k| {
                let fresh = rows(count + k * 50, 50);
                nimbra.update(cx, |nimbra, cx| {
                    let start = std::time::Instant::now();
                    let known = nimbra.loaded_among(fresh.iter().filter_map(|m| m.id.as_deref()));
                    let fresh = fresh
                        .into_iter()
                        .filter(|m| m.id.as_ref().is_none_or(|id| !known.contains(id)))
                        .collect();
                    nimbra.append_page(fresh, cx);
                    start.elapsed().as_secs_f64() * 1000.
                })
            })
            .collect();
        pages.sort_by(f64::total_cmp);
        println!(
            "{count} rows: frame {:.2} ms, scroll {:.2} ms (longest {:.2}), page {:.2} ms",
            frames[20], scrolls[20], scrolls[39], pages[5]
        );
    }
}

/// What was kept for the groups while conversations were on is not added to the messages.
#[test]
fn with_conversations_turned_off_a_group_is_its_messages_alone() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    fake.add_message("t", "ann", &["INBOX"], now - 3 * MINUTE);
    fake.add_message("u", "ann", &["INBOX"], now - 2 * MINUTE);
    fake.add_message("v", "bob", &["INBOX"], now - MINUTE);
    for message in fake.messages.lock().unwrap().iter_mut() {
        let address = message.sender_address.clone();
        written_by(message, &[&address]);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    // Read for the groups as conversations, as they are after a while.
    nimbra.update(cx, |nimbra, _| {
        let mut kept = nimbra.listed();
        kept.retain(|mail| mail.sender_address == "ann@example.com");
        kept.iter_mut().for_each(|mail| mail.beyond = true);
        assert_eq!(kept.len(), 2);
        nimbra.group_mail.insert(View::Inbox, kept);
    });
    nimbra.update(cx, |nimbra, cx| nimbra.set_conversations(false, cx));
    cx.run_until_parked();
    let bob = mail::message_row_id("v", "bob");
    assert_eq!(shown(&nimbra, cx), [bob.as_str(), "ann@example.com ×2"]);
}

/// Labels' mailboxes go by position: a label's groups are not another's once it moved.
#[test]
fn a_labels_kept_groups_go_when_another_label_takes_its_place() {
    let fake = mixed();
    let trips = mail::Label::new("Label_9", "Trips");
    fake.labels.lock().unwrap().push(trips);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    nimbra.update(cx, |nimbra, _| {
        let at = nimbra.labels.iter().position(|l| l.id == "Label_9");
        let trips = View::Label(at.expect("listed"));
        nimbra.group_mail.insert(trips, nimbra.listed());
        let before = nimbra.grouped_labels();
        nimbra.forget_moved_groups(before.clone());
        assert!(nimbra.group_mail.contains_key(&trips), "nothing moved");
        nimbra.labels.insert(0, mail::Label::new("Label_1", "Art"));
        nimbra.forget_moved_groups(before);
        assert!(!nimbra.group_mail.contains_key(&trips));
        assert!(nimbra.group_mail.contains_key(&View::Inbox));
    });
}

/// What was done since the groups' mail was read is not in the group on the way back, from
/// the first frame.
#[test]
fn a_conversation_done_in_a_group_is_not_in_it_on_the_way_back() {
    let fake = deep("me@example.com", "");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    all_kept(&nimbra, cx, &[View::Inbox]);
    group(&nimbra, cx, true);
    settle(cx);
    nimbra.update(cx, |nimbra, cx| {
        let group = nimbra.sender_groups_in(&nimbra.visible())[0].clone();
        assert!(nimbra.done_thread(*group.rows.last().unwrap(), cx));
        nimbra.select_mailbox(View::Trash, cx);
        nimbra.select_mailbox(View::Inbox, cx);
    });
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×39");
    settle(cx);
    assert_eq!(shown(&nimbra, cx)[0], "news@linear.app ×39");
}

/// A quick action that takes the open conversation away opens the next row, never one in a
/// group.
#[test]
fn a_quick_action_moves_past_a_group_and_opens_nothing_of_it() {
    let fake = inbox_of(
        "me@example.com",
        &[
            ("ann", "ann@example.com"),
            ("n1*", "news@linear.app"),
            ("n2*", "news@linear.app"),
            ("bob", "bob@example.com"),
        ],
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group(&nimbra, cx, true);
    open_the_top(cx);
    let archive = crate::quick_actions::QuickAction {
        id: "quick-1".into(),
        name: "File".into(),
        then: crate::quick_actions::Then::Archive,
        ..Default::default()
    };
    let run = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| n.run_quick(&archive, vec![n.selected], &[], cx));
        cx.run_until_parked();
    };
    run(cx);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2", "[bob]"]);
    run(cx);
    assert_eq!(shown(&nimbra, cx), ["news@linear.app ×2"]);
    assert_eq!(rows(&nimbra, cx), ["n1*", "n2*"], "none of it is read");
}

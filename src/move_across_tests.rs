//! Moving a conversation into a folder of another account (`move_across.rs`): every message
//! is put there first, and only then is the conversation trashed where it was (in GPUI's
//! test app, with two servers in memory, as `bulk_tests`).

use super::app_tests::{rows, server_with};
use super::bulk_tests::both_connected;
use super::move_across::Across;
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering;

const RAW: &[u8] = b"Message-ID: <w1@work.example>\r\nSubject: Offers\r\n\r\nText\r\n";

/// `w1` at work, shown, with its message as the server has it, and `h1` at home.
fn work_and_home() -> [Arc<Fake>; 2] {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w1-1".into(), RAW.to_vec());
    drop(originals);
    servers
}

fn home_inbox(ids: &[String]) -> Across {
    Across {
        account: ids[1].clone(),
        label: "INBOX".into(),
        name: "Inbox".into(),
        copy: false,
    }
}

#[test]
fn a_conversation_is_put_in_the_other_account_then_trashed_in_its_own() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    let [work, home] = &servers;
    let imported = home.imported.lock().unwrap().clone();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].label, "INBOX");
    assert_eq!(imported[0].raw, RAW);
    assert_eq!(work.asked(), [("w1".to_string(), "Trash".to_string())]);
    assert!(home.asked().is_empty());
    assert!(rows(&nimbra, cx).is_empty());
}

/// What the other account does not take stays where it is, untouched.
#[test]
fn a_conversation_the_other_account_refuses_stays() {
    let servers = work_and_home();
    servers[1].refuses_import.store(true, Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    assert!(servers[1].imported.lock().unwrap().is_empty());
    assert!(servers[0].asked().is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    let said = nimbra
        .read_with(cx, |n, _| n.notice.clone())
        .expect("a notice");
    assert!(said.contains("me@home.example"), "{said}");
}

/// Move to offers the other account's folders, its inbox first, never the own account's.
#[test]
fn the_other_accounts_folders_are_offered() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let places = nimbra.read_with(cx, |n, _| n.across_places());
    assert_eq!(places.len(), 1, "{places:?}");
    assert_eq!(places[0].0, "me@home.example");
    assert_eq!(places[0].1[0], home_inbox(&ids));
}

/// A copy is put in the other account, and the conversation is left as it is.
#[test]
fn a_copy_leaves_the_conversation_where_it_is() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let copy = Across {
        copy: true,
        ..home_inbox(&ids)
    };
    nimbra.update(cx, |n, cx| n.move_across(copy, cx));
    cx.run_until_parked();
    let imported = servers[1].imported.lock().unwrap().clone();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].raw, RAW);
    assert!(servers[0].asked().is_empty(), "nothing is trashed");
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

/// Dropped on the other account's row in the sidebar: the bar lists that account's folders
/// alone, and the one picked takes the conversation.
#[test]
fn a_drop_on_the_other_accounts_row_asks_for_one_of_its_folders() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let home = ids[1].clone();
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let dragged = n.dragged_threads(0, false).expect("its card");
            n.drop_threads(&dragged, View::Inbox, Some(&home), window, cx)
        })
    });
    cx.run_until_parked();
    let (open, mode, first) = nimbra.read_with(cx, |n, _| {
        let first = n.palette_rows.first().map(|row| row.run.clone());
        (n.palette, n.palette_mode, first)
    });
    assert!(open);
    assert_eq!(mode, palette::PaletteMode::Into);
    assert_eq!(
        first,
        Some(palette::PaletteRun::MoveAcross(home_inbox(&ids)))
    );
    assert!(
        servers[0].asked().is_empty(),
        "nothing moves before a folder is picked"
    );
    nimbra.update(cx, |n, cx| n.run_palette(cx));
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert_eq!(
        servers[0].asked(),
        [("w1".to_string(), "Trash".to_string())]
    );
    assert!(rows(&nimbra, cx).is_empty());
}

/// Dropped on its own account's row, a conversation still only goes back to its inbox.
#[test]
fn a_drop_on_its_own_accounts_row_opens_no_picker() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let work = ids[0].clone();
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let dragged = n.dragged_threads(0, false).expect("its card");
            n.drop_threads(&dragged, View::Inbox, Some(&work), window, cx)
        })
    });
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.palette));
    assert!(servers[1].imported.lock().unwrap().is_empty());
}

/// Several picked at once: each is put in the other account, and all are trashed together.
#[test]
fn several_conversations_go_at_once() {
    let servers = work_and_home();
    servers[0].add(Fake::thread("w2", &["INBOX"], 2_000));
    let second = b"Message-ID: <w2@work.example>\r\nSubject: More\r\n\r\nText\r\n";
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w2-1".into(), second.to_vec());
    drop(originals);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    assert_eq!(rows(&nimbra, cx).len(), 2);
    nimbra.update(cx, |n, cx| {
        n.targets_for = Some(vec![0, 1]);
        n.move_across(home_inbox(&ids), cx);
        n.targets_for = None;
    });
    cx.run_until_parked();
    let mut raws: Vec<Vec<u8>> = servers[1]
        .imported
        .lock()
        .unwrap()
        .iter()
        .map(|one| one.raw.clone())
        .collect();
    raws.sort();
    assert_eq!(raws, [RAW.to_vec(), second.to_vec()]);
    let mut trashed = servers[0].asked();
    trashed.sort();
    assert_eq!(
        trashed,
        [
            ("w1".to_string(), "Trash".to_string()),
            ("w2".to_string(), "Trash".to_string())
        ]
    );
    assert!(rows(&nimbra, cx).is_empty());
}

/// A conversation of several messages: each goes over, oldest first, but not what is in
/// its Trash.
#[test]
fn every_message_of_a_conversation_goes_but_what_is_in_its_trash() {
    let servers = work_and_home();
    let raw =
        |id: &str| format!("Message-ID: <{id}@work.example>\r\n\r\nText {id}\r\n").into_bytes();
    for (message, labels, at) in [
        ("first", ["INBOX"], 1_000),
        ("second", ["INBOX"], 2_000),
        ("binned", ["TRASH"], 3_000),
    ] {
        servers[0].add_message("w1", message, &labels, at);
        let mut originals = servers[0].originals.lock().unwrap();
        originals.insert(message.into(), raw(message));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    let raws: Vec<Vec<u8>> = servers[1]
        .imported
        .lock()
        .unwrap()
        .iter()
        .map(|one| one.raw.clone())
        .collect();
    assert_eq!(raws, [raw("first"), raw("second")]);
    assert_eq!(
        servers[0].asked(),
        [("w1".to_string(), "Trash".to_string())]
    );
}

/// An account that is not connected takes nothing: a notice says so, and all stays.
#[test]
fn an_account_that_is_not_connected_is_refused() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = both_connected(&mut app, &servers);
    let gone = Across {
        account: "no-such-account".into(),
        label: "INBOX".into(),
        name: "Inbox".into(),
        copy: false,
    };
    nimbra.update(cx, |n, cx| n.move_across(gone, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.notice.is_some()));
    assert!(servers[1].imported.lock().unwrap().is_empty());
    assert!(servers[0].asked().is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

/// Copy to, clicked in the bar: only the other account's folders are listed, each for a
/// copy; Move to brings the account's own places back.
#[test]
fn copy_to_lists_the_other_accounts_folders_for_a_copy() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let runs = |n: &Nimbra| -> Vec<palette::PaletteRun> {
        n.palette_rows.iter().map(|row| row.run.clone()).collect()
    };
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Move, cx);
        n.set_palette_copy(true, cx);
    });
    let copying = nimbra.read_with(cx, |n, _| runs(n));
    let copy = Across {
        copy: true,
        ..home_inbox(&ids)
    };
    assert_eq!(copying, [palette::PaletteRun::MoveAcross(copy)]);
    nimbra.update(cx, |n, cx| n.set_palette_copy(false, cx));
    let moving = nimbra.read_with(cx, |n, _| runs(n));
    assert!(moving.len() > 1, "{moving:?}");
    assert!(moving.contains(&palette::PaletteRun::MoveAcross(home_inbox(&ids))));
    // Opened again, it is Move to.
    nimbra.update(cx, |n, cx| {
        n.set_palette_copy(true, cx);
        n.close_palette(cx);
        n.open_palette(palette::PaletteMode::Move, cx);
    });
    assert!(!nimbra.read_with(cx, |n, _| n.palette_copy));
}

/// The Move to menu ends with a row for the other account: picked, the bar lists that
/// account's folders.
#[test]
fn the_move_to_menu_ends_with_the_other_account() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    cx.update(|window, cx| nimbra.update(cx, |n, cx| n.toggle_menu(Menu::MoveTo, window, cx)));
    cx.run_until_parked();
    let (first, accounts) = nimbra.read_with(cx, |n, _| n.move_accounts.clone());
    assert_eq!(accounts, [ids[1].clone()]);
    assert!(first > 0, "after the account's own places");
    nimbra.update(cx, |n, cx| n.menu_choice(Menu::MoveTo, first, cx));
    cx.run_until_parked();
    let (open, mode, into) = nimbra.read_with(cx, |n, _| {
        (n.palette, n.palette_mode, n.palette_into.clone())
    });
    assert!(open);
    assert_eq!(mode, palette::PaletteMode::Into);
    assert_eq!(into, Some(ids[1].clone()));
    assert!(servers[1].imported.lock().unwrap().is_empty());
}

/// The sample with its Spaces (`NIMBRA_DEMO=1 NIMBRA_SPACES=1`), which has no server: on
/// Work's All inboxes, as it opens.
fn sample(
    app: &mut gpui::TestAppContext,
) -> (
    super::app_tests::OneApp,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let (one, nimbra, cx) = super::app_tests::open(app);
    nimbra.update(cx, |n, cx| {
        n.use_sample_spaces();
        cx.notify();
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

/// The sample account that has `subject` listed in the mailbox shown, if any.
fn sample_listed(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    subject: &str,
) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.visible()
            .into_iter()
            .filter(|&i| n.mails[i].subject == subject)
            .map(|i| n.account_of(&n.mails[i]).to_string())
            .collect()
    })
}

/// Opens the sample row with `subject` in the mailbox shown.
fn sample_open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, subject: &str) {
    nimbra.update(cx, |n, _| {
        let row = n
            .visible()
            .into_iter()
            .find(|&i| n.mails[i].subject == subject)
            .expect("listed");
        n.picked.clear();
        n.selected = row;
    });
}

fn sample_inbox(account: &str, copy: bool) -> Across {
    Across {
        account: account.into(),
        label: "INBOX".into(),
        name: "Inbox".into(),
        copy,
    }
}

const ROADMAP: &str = "Q1 roadmap draft";

/// In the sample with its Spaces, a conversation can go to the inbox of the other accounts
/// of the Space shown, and to no other Space's.
#[test]
fn the_sample_offers_the_inbox_of_the_other_account_of_its_space() {
    use crate::data::sample_accounts::{HELLO, WORK};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = sample(&mut app);
    nimbra.update(cx, |n, cx| n.switch_account(WORK.to_string(), cx));
    cx.run_until_parked();
    sample_open(&nimbra, cx, ROADMAP);
    let places = nimbra.read_with(cx, |n, _| n.across_places());
    assert_eq!(
        places,
        [(
            "hello@northwind.studio".to_string(),
            vec![sample_inbox(HELLO, false)]
        )]
    );
}

/// Without its Spaces the sample is one inbox shared by every account: nowhere to go.
#[test]
fn the_sample_without_spaces_offers_no_other_account() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = super::app_tests::open(&mut app);
    nimbra.read_with(cx, |n, _| {
        assert!(n.is_demo());
        assert!(n.across_places().is_empty());
        assert!(n.across_accounts(&n.account_id).is_empty());
    });
}

/// Moved in the sample, from All inboxes: listed in the other account, gone from its own,
/// and Undo brings back the original while the one moved stays.
#[test]
fn a_sample_conversation_moves_to_the_other_account_and_undo_brings_the_original_back() {
    use crate::data::sample_accounts::{HELLO, WORK};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = sample(&mut app);
    nimbra.read_with(cx, |n, _| assert_eq!(n.mailbox, View::ALL_INBOXES));
    assert_eq!(sample_listed(&nimbra, cx, ROADMAP), [WORK]);
    sample_open(&nimbra, cx, ROADMAP);
    let unread = nimbra.read_with(cx, |n, _| {
        (n.inbox_unread_of(WORK), n.inbox_unread_of(HELLO))
    });
    nimbra.update(cx, |n, cx| n.move_across(sample_inbox(HELLO, false), cx));
    cx.run_until_parked();
    assert_eq!(sample_listed(&nimbra, cx, ROADMAP), [HELLO]);
    // It was unread, and is so where it went.
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.inbox_unread_of(WORK), unread.0 - 1);
        assert_eq!(n.inbox_unread_of(HELLO), unread.1 + 1);
        assert!(n.notice.is_some());
    });
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    let mut both = sample_listed(&nimbra, cx, ROADMAP);
    both.sort();
    assert_eq!(both, [WORK, HELLO]);
}

/// Copied in the sample: listed in both accounts.
#[test]
fn a_sample_conversation_copied_is_in_both_accounts() {
    use crate::data::sample_accounts::{HELLO, WORK};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = sample(&mut app);
    sample_open(&nimbra, cx, ROADMAP);
    nimbra.update(cx, |n, cx| n.move_across(sample_inbox(HELLO, true), cx));
    cx.run_until_parked();
    let mut both = sample_listed(&nimbra, cx, ROADMAP);
    both.sort();
    assert_eq!(both, [WORK, HELLO]);
    // Asked again for the one it is in already: nothing more.
    let rows = nimbra.read_with(cx, |n, _| n.mails.len());
    sample_open(&nimbra, cx, "New project enquiry: patient app");
    nimbra.update(cx, |n, cx| n.move_across(sample_inbox(HELLO, true), cx));
    assert_eq!(nimbra.read_with(cx, |n, _| n.mails.len()), rows);
}

/// The whole way in the sample: Move to, Copy to clicked, the other account's inbox picked.
#[test]
fn the_samples_bar_copies_into_the_other_account() {
    use crate::data::sample_accounts::{HELLO, WORK};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = sample(&mut app);
    nimbra.update(cx, |n, cx| n.switch_account(WORK.to_string(), cx));
    cx.run_until_parked();
    sample_open(&nimbra, cx, ROADMAP);
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Move, cx);
        n.set_palette_copy(true, cx);
    });
    let runs: Vec<palette::PaletteRun> = nimbra.read_with(cx, |n, _| {
        n.palette_rows.iter().map(|row| row.run.clone()).collect()
    });
    assert_eq!(
        runs,
        [palette::PaletteRun::MoveAcross(sample_inbox(HELLO, true))]
    );
    nimbra.update(cx, |n, cx| n.run_palette(cx));
    cx.run_until_parked();
    assert_eq!(sample_listed(&nimbra, cx, ROADMAP), [WORK]);
    nimbra.update(cx, |n, cx| n.switch_account(HELLO.to_string(), cx));
    cx.run_until_parked();
    assert_eq!(sample_listed(&nimbra, cx, ROADMAP), [HELLO]);
}

/// Dropped on the other sample account's row: the bar asks for its inbox, and picking it
/// moves the conversation.
#[test]
fn a_sample_drop_on_the_other_accounts_row_moves_it_there() {
    use crate::data::sample_accounts::{HELLO, WORK};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = sample(&mut app);
    nimbra.update(cx, |n, cx| n.switch_account(WORK.to_string(), cx));
    cx.run_until_parked();
    sample_open(&nimbra, cx, ROADMAP);
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let dragged = n.dragged_threads(n.selected, false).expect("its card");
            n.drop_threads(&dragged, View::Inbox, Some(HELLO), window, cx)
        })
    });
    cx.run_until_parked();
    let (open, mode) = nimbra.read_with(cx, |n, _| (n.palette, n.palette_mode));
    assert!(open);
    assert_eq!(mode, palette::PaletteMode::Into);
    nimbra.update(cx, |n, cx| n.run_palette(cx));
    cx.run_until_parked();
    assert!(sample_listed(&nimbra, cx, ROADMAP).is_empty());
    nimbra.update(cx, |n, cx| n.switch_account(HELLO.to_string(), cx));
    cx.run_until_parked();
    assert_eq!(sample_listed(&nimbra, cx, ROADMAP), [HELLO]);
}

/// The second of two fails: the first is in the other account and trashed here, the
/// second stays, and the notice says so instead of "the original is unchanged".
#[test]
fn after_one_went_and_the_next_failed_the_notice_says_which() {
    let servers = work_and_home();
    servers[0].add(Fake::thread("w2", &["INBOX"], 2_000));
    // No Message-ID: refused.
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w2-1".into(), b"Subject: None\r\n\r\nText\r\n".to_vec());
    drop(originals);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let order = rows(&nimbra, cx);
    let first = order.iter().position(|id| id == "w1").unwrap();
    nimbra.update(cx, |n, cx| {
        n.targets_for = Some(vec![first, 1 - first]);
        n.move_across(home_inbox(&ids), cx);
        n.targets_for = None;
    });
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert_eq!(
        servers[0].asked(),
        [("w1".to_string(), "Trash".to_string())]
    );
    assert_eq!(rows(&nimbra, cx), ["w2"]);
    let said = nimbra.read_with(cx, |n, _| n.notice.clone().unwrap().to_string());
    assert!(said.starts_with("One is in me@home.example"), "{said}");
}

/// A conversation with a draft that was not sent is not moved (the draft would go to
/// Trash with it), but it can be copied.
#[test]
fn a_conversation_with_an_unsent_draft_is_only_copied() {
    let servers = work_and_home();
    servers[0].add_message("w1", "first", &["INBOX"], 1_000);
    servers[0].add_message("w1", "unsent", &["DRAFT"], 2_000);
    let raw = b"Message-ID: <first@work.example>\r\n\r\nText\r\n";
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("first".into(), raw.to_vec());
    drop(originals);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    assert!(servers[1].imported.lock().unwrap().is_empty());
    assert!(servers[0].asked().is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    let copy = Across {
        copy: true,
        ..home_inbox(&ids)
    };
    nimbra.update(cx, |n, cx| n.move_across(copy, cx));
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert!(servers[0].asked().is_empty());
}

/// What a message kept where it was goes with it: unread, its star, when it came.
#[test]
fn a_message_goes_with_its_state() {
    let servers = work_and_home();
    let mut row = Fake::thread("w1", &["INBOX", "UNREAD", "STARRED"], 5_000);
    row.message_ids = vec!["<w1@work.example>".into()];
    servers[0].add(row);
    let mut app = gpui::TestAppContext::single();
    // Whose messages say whether they are unread.
    let (_one, ids, nimbra, cx) = super::app_tests::launched_dedup(&mut app, &servers);
    for _ in 0..50 {
        if nimbra.read_with(cx, |n, _| n.others.contains_key(&ids[1])) {
            break;
        }
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    let imported = servers[1].imported.lock().unwrap().clone();
    assert_eq!(imported.len(), 1);
    let state = &imported[0].state;
    assert!(state.unread && state.starred);
    assert_eq!(state.received_ms, Some(5_000));
}

/// From Drafts, Trash and Spam nothing goes to another account: none is offered.
#[test]
fn drafts_trash_and_spam_offer_no_other_account() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.across_accounts(&ids[0])),
        [ids[1].clone()]
    );
    for view in [View::Drafts, View::Trash, View::Spam] {
        nimbra.update(cx, |n, cx| n.select_mailbox(view, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert!(n.across_accounts(&ids[0]).is_empty(), "{view:?}");
            assert!(n.across_places().is_empty(), "{view:?}");
        });
    }
}

/// Tab in Move to is Copy to, and back, where another account can take a copy; a drop on
/// an account that takes none picks nothing.
#[test]
fn tab_switches_to_copy_to_and_a_refused_drop_picks_nothing() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Move, cx);
        n.palette_tab(false, cx);
    });
    assert!(nimbra.read_with(cx, |n, _| n.palette_copy));
    nimbra.update(cx, |n, cx| {
        n.palette_tab(true, cx);
        assert!(!n.palette_copy);
        n.close_palette(cx);
    });
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            let dragged = n.dragged_threads(0, false).expect("its card");
            n.drop_threads(&dragged, View::Inbox, Some("no-such-account"), window, cx)
        })
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.palette);
        assert!(n.picked.is_empty());
        assert!(n.notice.is_some());
    });
}

/// Move to and Copy to for a screen reader: two buttons, the one in use said as selected,
/// and Copy to pressed is Copy to.
#[test]
fn a_screen_reader_gets_move_to_and_copy_to_as_buttons() {
    use super::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = both_connected(&mut app, &servers);
    screen_reader_on(cx);
    nimbra.update(cx, |n, cx| n.open_palette(palette::PaletteMode::Move, cx));
    cx.run_until_parked();
    redraw(cx);
    let tree = A11yTree::of(cx);
    let moves = tree.expect("Button", &t!("palette-move-to-badge"));
    let copies = tree.expect("Button", &t!("palette-across-copy-badge"));
    assert_eq!(moves.selected(), Some(true));
    assert_eq!(copies.selected(), Some(false));
    press(cx, &copies);
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.palette_copy));
    redraw(cx);
    let tree = A11yTree::of(cx);
    let copies = tree.expect("Button", &t!("palette-across-copy-badge"));
    assert_eq!(copies.selected(), Some(true));
}

/// The star and date the account itself has for a message go before its row's.
#[test]
fn what_the_account_knows_of_a_message_goes_with_it() {
    let servers = work_and_home();
    let known = mail::Carried {
        unread: false,
        starred: true,
        received_ms: Some(7_000),
    };
    servers[0]
        .carried
        .lock()
        .unwrap()
        .insert("w1-1".into(), known.clone());
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    let imported = servers[1].imported.lock().unwrap().clone();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].state, known);
}

/// The messages of `w1`, each with its original but those in `without`.
fn messages_of_w1(server: &Fake, messages: &[&str], without: &[&str]) {
    for (at, id) in (1i64..).zip(messages) {
        server.add_message("w1", id, &["INBOX"], at * 1_000);
        let raw = match without.contains(id) {
            true => "Subject: None\r\n\r\nText\r\n".to_string(),
            false => format!("Message-ID: <{id}@work.example>\r\n\r\nText {id}\r\n"),
        };
        let mut originals = server.originals.lock().unwrap();
        originals.insert(id.to_string(), raw.into_bytes());
    }
}

/// The second message of one conversation fails: it stays whole where it was, and the
/// notice says some of it is in the other account already.
#[test]
fn a_conversation_that_went_in_part_stays_and_the_notice_says_so() {
    let servers = work_and_home();
    messages_of_w1(&servers[0], &["first", "second"], &["second"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert!(servers[0].asked().is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    let said = nimbra.read_with(cx, |n, _| n.notice.clone().unwrap().to_string());
    let some = t!("palette-across-some-there", account = "me@home.example");
    let why = t!("errors-no-message-id");
    assert!(said.contains(some.as_ref()), "{said}");
    assert!(said.contains(why.as_ref()), "{said}");
}

/// A message that comes while the others go over is nowhere else: the conversation stays,
/// though the list does not have the new one yet.
#[test]
fn a_message_that_comes_meanwhile_keeps_the_conversation() {
    let servers = work_and_home();
    messages_of_w1(&servers[0], &["first"], &[]);
    let work = servers[0].clone();
    *servers[1].on_import.lock().unwrap() = Some(Box::new(move || {
        work.add_message("w1", "late", &["INBOX"], 9_000);
    }));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert!(servers[0].asked().is_empty(), "nothing is trashed");
    let said = nimbra.read_with(cx, |n, _| n.notice.clone().unwrap().to_string());
    assert!(said.contains("the original was not moved"), "{said}");
}

/// Another mailbox opened before it is done: the original still goes to Trash.
#[test]
fn another_mailbox_opened_meanwhile_does_not_leave_the_original() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| {
        n.move_across(home_inbox(&ids), cx);
        n.select_mailbox_now(View::Sent, cx);
    });
    cx.run_until_parked();
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert_eq!(
        servers[0].asked(),
        [("w1".to_string(), "Trash".to_string())]
    );
    let said = nimbra.read_with(cx, |n, _| n.notice.clone().unwrap().to_string());
    assert!(said.contains("The original is in Trash"), "{said}");
}

/// Undo after a move takes the original out of Trash; the one put in the other account is
/// not touched.
#[test]
fn undo_brings_the_original_back() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty());
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    assert_eq!(servers[0].asked().len(), 2, "to Trash and back");
    assert_eq!(servers[1].imported.lock().unwrap().len(), 1);
    assert!(servers[1].asked().is_empty());
}

/// Two picked in the list and moved: neither stays picked, and the list still draws.
#[test]
fn picked_conversations_that_went_are_no_longer_picked() {
    let servers = work_and_home();
    servers[0].add(Fake::thread("w2", &["INBOX"], 2_000));
    let second = b"Message-ID: <w2@work.example>\r\n\r\nText\r\n".to_vec();
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w2-1".into(), second);
    drop(originals);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| {
        n.picked.extend([0, 1]);
        n.move_across(home_inbox(&ids), cx);
        cx.notify();
    });
    cx.run_until_parked();
    super::a11y_tests::redraw(cx);
    assert_eq!(servers[0].asked().len(), 2);
    assert!(nimbra.read_with(cx, |n, _| n.picked.is_empty()));
    assert!(rows(&nimbra, cx).is_empty());
}

/// With duplicates combined, a row stands for the other account's copy too, which may be
/// the one just put there: only its own account's goes to Trash.
#[test]
fn the_other_accounts_copy_of_a_combined_row_is_never_trashed() {
    use super::app_tests::{combine_in_all_inboxes, dedup_summary, launched_dedup};
    let now = chrono::Utc::now().timestamp_millis();
    let servers = [Fake::new("me@work.example"), Fake::new("me@home.example")];
    let shared = "<shared@work.example>";
    servers[0].add(dedup_summary("w1", &["INBOX"], now - 9_000, "Hi", shared));
    servers[1].add(dedup_summary("h1", &["INBOX"], now - 10_000, "Hi", shared));
    let raw = format!("Message-ID: {shared}\r\n\r\nHi\r\n").into_bytes();
    let mut originals = servers[0].originals.lock().unwrap();
    originals.insert("w1-1".into(), raw.clone());
    drop(originals);
    let mut originals = servers[1].originals.lock().unwrap();
    originals.insert("h1-1".into(), raw);
    drop(originals);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_dedup(&mut app, &servers);
    combine_in_all_inboxes(&nimbra, cx);
    let own = nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mails.len(), 1);
        assert_eq!(n.mails[0].duplicates.len(), 1);
        n.account_of(&n.mails[0]).to_string()
    });
    let (from, to) = match own == ids[0] {
        true => (0, 1),
        false => (1, 0),
    };
    let there = Across {
        account: ids[to].clone(),
        label: "INBOX".into(),
        name: "Inbox".into(),
        copy: false,
    };
    nimbra.update(cx, |n, cx| n.move_across(there, cx));
    cx.run_until_parked();
    assert_eq!(servers[to].imported.lock().unwrap().len(), 1);
    assert_eq!(servers[from].asked().len(), 1);
    assert_eq!(servers[from].asked()[0].1, "Trash");
    assert!(servers[to].asked().is_empty(), "{:?}", servers[to].asked());
}

/// An account that opens the same mailbox is not offered: the message would be found there
/// as itself, and then trashed.
#[test]
fn an_account_on_the_same_mailbox_is_not_offered() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, _| {
        assert_eq!(n.across_accounts(&ids[0]), [ids[1].clone()]);
        let same = super::app_tests::imap_servers("Me@Work.example");
        let mut accounts = n.settings.accounts.iter_mut();
        accounts.find(|a| a.id == ids[1]).unwrap().servers = Some(same);
        assert!(n.across_accounts(&ids[0]).is_empty());
    });
}

/// Nor one that opens it in another way: Gmail with Google's sign-in and with an app
/// password, or one server over JMAP and over IMAP.
#[test]
fn an_account_on_the_same_mailbox_signed_in_another_way_is_not_offered() {
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, _| {
        let set = |n: &mut Nimbra, at: usize, email: &str, username: Option<&str>| {
            let mut accounts = n.settings.accounts.iter_mut();
            let account = accounts.find(|a| a.id == ids[at]).unwrap();
            account.email = email.into();
            account.servers = username.map(super::app_tests::imap_servers);
        };
        // An app password, and Google's sign-in to the same Gmail written another way.
        set(n, 0, "jo.doe@gmail.com", Some("jo.doe@gmail.com"));
        set(n, 1, "JoDoe@googlemail.com", None);
        assert!(n.across_accounts(&ids[0]).is_empty());
        assert!(n.across_accounts(&ids[1]).is_empty());
        // Another Gmail account is.
        set(n, 1, "jo.roe@gmail.com", None);
        assert_eq!(n.across_accounts(&ids[0]), [ids[1].clone()]);
        // An alias over IMAP, and the address it signs in with over JMAP.
        set(n, 0, "jo@alias.example", Some("jo@mail.example"));
        set(n, 1, "hello@mail.example", None);
        let mut accounts = n.settings.accounts.iter_mut();
        accounts.find(|a| a.id == ids[1]).unwrap().jmap = Some(crate::jmap::Server {
            login: None,
            session_url: "https://mail.example/jmap/session".into(),
            username: "Jo@mail.example".into(),
        });
        assert!(n.across_accounts(&ids[0]).is_empty());
        assert!(n.across_accounts(&ids[1]).is_empty());
    });
}

/// Whatever the other account signs in with, it is offered: with Google, over JMAP, or
/// with its own servers.
#[test]
fn an_account_of_every_kind_is_offered() {
    use nimbra_core::accounts::Kind;
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, _| {
        let kind = |n: &Nimbra| n.kind_of(&ids[1]).unwrap();
        let home = |n: &mut Nimbra, change: &dyn Fn(&mut nimbra_core::settings::AccountRef)| {
            let mut accounts = n.settings.accounts.iter_mut();
            change(accounts.find(|a| a.id == ids[1]).unwrap());
        };
        home(n, &|a| {
            a.servers = Some(super::app_tests::imap_servers("me@home.example"))
        });
        assert_eq!(kind(n), Kind::Imap);
        assert_eq!(n.across_accounts(&ids[0]), [ids[1].clone()]);
        home(n, &|a| a.servers = None);
        assert_eq!(kind(n), Kind::Gmail);
        assert_eq!(n.across_accounts(&ids[0]), [ids[1].clone()]);
        home(n, &|a| {
            a.jmap = Some(crate::jmap::Server {
                login: None,
                session_url: "https://mail.home.example/jmap/session".into(),
                username: "me@home.example".into(),
            })
        });
        assert_eq!(kind(n), Kind::Jmap);
        assert_eq!(n.across_accounts(&ids[0]), [ids[1].clone()]);
    });
}

/// A name typed for a new folder offers the new folder first, never another account's
/// folder of that name.
#[test]
fn a_new_folder_comes_before_another_accounts() {
    let servers = work_and_home();
    let receipts = mail::Label {
        id: "receipts".into(),
        name: "Receipts".into(),
        color: None,
        proton: None,
        shared: None,
        fixed: false,
        kind: Default::default(),
    };
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    nimbra.update(cx, |n, cx| {
        n.relisted_elsewhere(&ids[1], vec![receipts], cx);
        n.open_palette(palette::PaletteMode::Move, cx);
        n.palette_input
            .update(cx, |input, cx| input.set("Receipts".into(), usize::MAX, cx));
        n.palette_changed(cx);
    });
    cx.run_until_parked();
    let runs: Vec<palette::PaletteRun> = nimbra.read_with(cx, |n, _| {
        n.palette_rows.iter().map(|row| row.run.clone()).collect()
    });
    assert_eq!(runs.first(), Some(&palette::PaletteRun::NewLabel));
    let theirs = Across {
        label: "receipts".into(),
        name: "Receipts".into(),
        ..home_inbox(&ids)
    };
    assert!(
        runs.contains(&palette::PaletteRun::MoveAcross(theirs)),
        "{runs:?}"
    );
}

/// Mail put in the inbox by hand does not wait in the other account's Gatekeeper.
#[test]
fn mail_moved_into_an_inbox_passes_its_gatekeeper() {
    use nimbra_core::screener;
    let servers = work_and_home();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = both_connected(&mut app, &servers);
    let store = nimbra
        .read_with(cx, |n, _| n.store_of(&ids[1]))
        .expect("its store");
    screener::set_on(&store, true, 1).unwrap();
    nimbra.update(cx, |n, cx| n.move_across(home_inbox(&ids), cx));
    cx.run_until_parked();
    let row = servers[1].imported.lock().unwrap()[0].row.clone();
    let passed = screener::load(&store).passed;
    assert!(passed.contains_key(mail::thread_of_row(&row)), "{passed:?}");
}

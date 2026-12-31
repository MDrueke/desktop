//! Mail that is not on a server yet (unsent messages, changes waiting for the connection)
//! outlives what happens to its account here, and nothing is deleted that was being kept. In
//! GPUI's test app with servers in memory, as `app_tests`.

use super::app_tests::{
    asked_of, expire_shown, launched_after, launched_with, rows, sent, server_with, signed_in,
    undo_time, wait, write_new,
};
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

fn two_servers() -> [Arc<Fake>; 2] {
    [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ]
}

/// The messages kept on disk to be sent.
fn unsent(account: &str) -> usize {
    crate::store::flush(std::time::Instant::now() + Duration::from_secs(10));
    let store = crate::store::Store::open(account).expect("its store");
    store.names("sending-").len()
}

/// A message to Mira left in `account`'s store by an earlier run.
fn left_unsent(account: &str, client: Arc<Fake>) {
    let store = Arc::new(crate::store::Store::open(account).expect("its store"));
    let client: Arc<mail::Client> = client;
    let outgoing = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        ..Default::default()
    };
    let mail = QueuedMail {
        draft_id: None,
        outgoing,
    };
    let job = Job::queued(account, &client, &store, mail).expect("a job");
    assert!(job.keep());
}

#[test]
fn an_expired_sign_in_keeps_the_unsent_mail() {
    let [work, _] = two_servers();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    // One waits for the connection, another can still be taken back.
    work.sending_unreachable.store(true, SeqCst);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    write_new(cx, "mira@example.com", "Dinner", "See you at eight");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    expire_shown(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(unsent(&ids[0]), 2, "both are there for the next sign-in");
}

#[test]
fn clearing_the_kept_mail_keeps_what_waits() {
    let [work, _] = two_servers();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    work.sending_unreachable.store(true, SeqCst);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    nimbra.update(cx, |n, cx| n.clear_local_mail(cx));
    cx.run_until_parked();
    assert_eq!(unsent(&ids[0]), 1);
}

#[test]
fn another_accounts_message_left_unsent_goes_without_opening_it() {
    let servers = two_servers();
    let mut app = gpui::TestAppContext::single();
    let home = servers[1].clone();
    // Its server cannot be reached at first either.
    home.sending_unreachable.store(true, SeqCst);
    let (_one, ids, nimbra, cx) = launched_after(&mut app, &servers, |ids| {
        left_unsent(&ids[1], home.clone());
    });
    cx.run_until_parked();
    assert!(sent(&home).is_empty());
    home.sending_unreachable.store(false, SeqCst);
    wait(cx, Duration::from_secs(60));
    assert_eq!(sent(&home).len(), 1);
    assert_eq!(unsent(&ids[1]), 0);
    let (shown, left) = nimbra.read_with(cx, |n, _| (n.account_id.clone(), n.queue.len()));
    assert_eq!((shown, left), (ids[0].clone(), 0));
}

#[test]
fn trash_is_emptied_after_what_is_being_restored() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["TRASH"], 2_000));
    fake.add(Fake::thread("t2", &["TRASH"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    // Restored, but only in the queue: the server drops that request.
    fake.unreachable_threads.lock().unwrap().push("t1".into());
    nimbra.update(cx, |n, cx| {
        let client = n.connection.clone().expect("connected");
        let account = n.account_id.clone();
        n.sync_thread(
            client,
            account,
            "t1".into(),
            mail::Change::Untrash,
            true,
            cx,
        );
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.empty_bin(mail::Bin::Trash, vec![account], cx);
    });
    cx.run_until_parked();
    fake.unreachable_threads.lock().unwrap().clear();
    wait(cx, crate::outbox::RETRY_EVERY);
    let left: Vec<String> = fake
        .threads
        .lock()
        .unwrap()
        .iter()
        .map(|t| t.id.clone())
        .collect();
    assert_eq!(left, ["t1"], "restored, and the rest deleted");
    assert!(!asked_of(&fake, "t1").is_empty());
}

#[test]
fn a_reply_that_stays_when_its_trashed_conversation_is_deleted_stays_listed() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["TRASH"], 1_000);
    fake.add_message("t1", "m2", &["INBOX"], 2_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Trash, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx).len(), 1);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.delete_forever(vec![("t1".into(), account)], cx);
    });
    cx.run_until_parked();
    assert_eq!(fake.messages_of("t1").len(), 1);
    assert!(rows(&nimbra, cx).is_empty(), "gone from Trash");
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx).len(), 1, "and in the inbox still");
}

#[test]
fn a_snooze_is_over_only_after_the_change_that_made_it_went_out() {
    let fake = server_with("me@example.com", "t1");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| {
        n.outbox
            .changes
            .push(("t1".into(), mail::Change::Archive.into()));
        let snooze = Snooze::new(&n.mails[0].row, 1, false);
        n.snoozed.push(snooze);
        n.wake_due(cx);
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), Vec::<String>::new());
    nimbra.update(cx, |n, cx| {
        n.outbox.changes.clear();
        n.wake_due(cx);
    });
    cx.run_until_parked();
    assert!(!asked_of(&fake, "t1").is_empty());
}

#[test]
fn a_snooze_due_at_launch_waits_for_the_changes_still_being_read() {
    // Each message a row of its own too, whose archive waits under that row's id.
    for waiting in ["t1".to_string(), mail::message_row_id("t1", "m1")] {
        let fake = server_with("me@example.com", "t1");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        nimbra.update(cx, |n, cx| {
            let snooze = Snooze::new(&n.mails[0].row, 1, false);
            n.snoozed.push(snooze);
            n.outbox_pending = Some(0);
            n.watch_schedule(cx);
        });
        cx.run_until_parked();
        // Before: it was woken here, and the archive that waited put it away again.
        assert_eq!(asked_of(&fake, "t1"), Vec::<String>::new());
        nimbra.update(cx, |n, cx| {
            let mut read = crate::outbox::Outbox::default();
            read.changes.push((waiting, mail::Change::Archive.into()));
            n.outbox_read(n.account_gen, Some(read), cx);
        });
        cx.run_until_parked();
        assert_eq!(asked_of(&fake, "t1"), Vec::<String>::new());
        assert_eq!(nimbra.read_with(cx, |n, _| n.snoozed.len()), 1);
        nimbra.update(cx, |n, cx| {
            n.outbox.changes.clear();
            n.wake_due(cx);
        });
        cx.run_until_parked();
        assert!(!asked_of(&fake, "t1").is_empty(), "back once it went out");
    }
}

#[test]
fn a_message_being_written_when_the_sign_in_expires_is_kept_for_its_drafts() {
    let [work, _] = two_servers();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    expire_shown(&nimbra, cx);
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_none()), "closed");
    assert_eq!(
        unsent(&ids[0]),
        1,
        "kept for its Drafts at the next sign-in"
    );
}

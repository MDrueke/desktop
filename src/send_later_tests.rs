//! Send later: each message is kept by the account it is sent from, and goes out once. In
//! GPUI's test app with servers in memory, as `app_tests`.

use super::app_tests::{launched_after, one_app, sent, server_with, signed_in, wait};
use super::scheduled_view::{SENDING, hand_over};
use super::*;
use crate::store::Store;
use nimbra_core::testing::Fake;

const DAY: i64 = 86_400_000;

fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn item(draft_id: &str, at_ms: i64, account: Option<&str>) -> Scheduled {
    Scheduled {
        draft_id: draft_id.into(),
        at_ms,
        subject: "Lunch".into(),
        account: account.map(Into::into),
    }
}

/// A draft to Mira on `server`. Its id is the same on each server, as two accounts' can be.
fn draft(server: &Fake) -> String {
    let outgoing = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: "See you at noon".into(),
        ..Default::default()
    };
    let saved = mail::Provider::save_draft(server, None, &outgoing);
    saved.expect("saved").id
}

fn servers() -> [Arc<Fake>; 3] {
    [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
        server_with("me@club.example", "c1"),
    ]
}

/// What an account's list has on disk: each draft, when, and for which account.
fn listed(account: &str) -> Vec<(String, i64, Option<String>)> {
    let store = Store::open(account).expect("its store");
    let list = scheduled::list(&store).into_iter();
    list.map(|s| (s.draft_id, s.at_ms, s.account)).collect()
}

/// Waits for what is done on a thread of its own.
fn until(cx: &mut gpui::VisualTestContext, done: impl Fn(&mut gpui::VisualTestContext) -> bool) {
    let limit = std::time::Instant::now() + Duration::from_secs(10);
    while !done(cx) {
        assert!(std::time::Instant::now() < limit, "not done in time");
        std::thread::sleep(Duration::from_millis(10));
        cx.run_until_parked();
    }
}

#[test]
fn messages_kept_by_the_account_shown_go_out_once_each_from_their_own() {
    let servers = servers();
    let ids = servers.each_ref().map(|server| draft(server));
    assert_eq!(ids[1], ids[2]);
    let mut app = gpui::TestAppContext::single();
    // As 0.1.85 left the second's, due while Nimbra was closed.
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        let [first, second, third] = accounts else {
            unreachable!()
        };
        let keep = |account: &str, list: &Vec<Scheduled>| {
            let store = Store::open(account).expect("its store");
            store.save("scheduled", list).expect("kept");
        };
        let another = item("another", now() + DAY, None);
        keep(first, &vec![another, item(&ids[1], 1_000, Some(second))]);
        keep(third, &vec![item(&ids[2], 1_000, None)]);
    });
    cx.run_until_parked();
    wait(cx, Duration::from_secs(45));
    let went = servers.each_ref().map(|server| sent(server).len());
    assert_eq!(went, [0, 1, 1]);
    let left = nimbra.read_with(cx, |n, _| n.waiting(true).len());
    assert_eq!(left, 1);
    assert_eq!(listed(&accounts[0]).len(), 1);
}

#[test]
fn signing_out_hands_others_their_messages_and_the_record_of_a_send_cut_short() {
    let _one = one_app();
    let [gone, own] = [(); 2].map(|()| mail::new_account_id().expect("an account id"));
    let from = Store::open(&gone).unwrap();
    let kept = vec![item("mine", 1, None), item("d1", 5, Some(&own))];
    from.save("scheduled", &kept).unwrap();
    let sending = format!("{SENDING}1");
    from.save(&sending, &5).unwrap();
    hand_over(&gone, &[(own.clone(), None)]).unwrap();
    assert_eq!(listed(&own), [("d1".to_string(), 5, None)]);
    assert_eq!(Store::open(&own).unwrap().names(SENDING), [sending]);
}

#[test]
fn a_message_handed_over_at_sign_out_is_scheduled_with_the_account_shown_next() {
    let servers = servers();
    let mut app = gpui::TestAppContext::single();
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        let store = Store::open(&accounts[0]).expect("its store");
        scheduled::add(&store, item("d1", now() + DAY, Some(&accounts[1]))).expect("scheduled");
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.sign_out(cx));
    until(cx, |cx| {
        nimbra.read_with(cx, |n, _| {
            n.account_id == accounts[1] && n.scheduled.iter().any(|s| s.account.is_none())
        })
    });
}

#[test]
fn a_draft_saved_once_its_account_is_off_stays_scheduled() {
    let servers = servers();
    let at = now() + DAY;
    let mut app = gpui::TestAppContext::single();
    // The first keeps the second's, as up to 0.1.85; the third has its own.
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        for (keeper, account) in [(0, Some(accounts[1].as_str())), (2, None)] {
            let store = Store::open(&accounts[keeper]).expect("its store");
            scheduled::add(&store, item("before", at, account)).expect("scheduled");
        }
    });
    cx.run_until_parked();
    for account in &accounts[1..] {
        nimbra.update(cx, |n, cx| {
            n.turn_account_off(account.clone(), cx);
            n.draft_resaved(account, Some("before"), "after", cx);
        });
    }
    let after = |account: Option<&String>| [("after".to_string(), at, account.cloned())];
    until(cx, |_| listed(&accounts[0]) == after(Some(&accounts[1])));
    until(cx, |_| listed(&accounts[2]) == after(None));
}

#[test]
fn scheduled_under_all_inboxes_stays_listed_when_mail_comes_in() {
    let servers = servers();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        for account in accounts {
            let store = Store::open(account).expect("its store");
            scheduled::add(&store, item("d1", now() + DAY, None)).expect("scheduled");
        }
    });
    wait(cx, Duration::from_secs(5));
    nimbra.update(cx, |n, cx| {
        n.select_mailbox(View::every(View::Scheduled), cx)
    });
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.visible().len()), 3);
    nimbra.update(cx, |n, cx| {
        n.sync_owed = true;
        n.keep_up(cx);
        assert!(!n.sync_owed);
    });
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.visible().len()), 3);
}

#[test]
fn a_message_stays_scheduled_when_the_account_shown_signs_out_and_leaves_with_its_own() {
    let servers = servers();
    let mut app = gpui::TestAppContext::single();
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |_| ());
    cx.run_until_parked();
    let at = now() + DAY;
    nimbra.update(cx, |n, cx| {
        for account in &accounts[1..] {
            n.add_scheduled(item("d1", at, Some(account)), None, cx);
        }
    });
    cx.run_until_parked();
    // Cancelled and undone at once: scheduled as it was.
    nimbra.update(cx, |n, cx| {
        let w = n.waiting_for(&accounts[1], "d1").expect("scheduled");
        n.drop_schedule(&w, cx);
        n.put_waiting(&accounts[1], None, Some(item("d1", at, None)), cx);
    });
    cx.run_until_parked();
    assert_eq!(listed(&accounts[1]), [("d1".to_string(), at, None)]);
    let waiting = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let waiting = n.waiting(true).into_iter();
            waiting.map(|w| w.account).collect::<Vec<_>>()
        })
    };
    assert_eq!(waiting(cx).len(), 2, "one draft id, two accounts");
    nimbra.update(cx, |n, cx| n.clear_local_mail(cx));
    nimbra.update(cx, |n, cx| n.remove_account(accounts[0].clone(), cx));
    cx.run_until_parked();
    assert_eq!(waiting(cx).len(), 2);
    nimbra.update(cx, |n, cx| n.turn_account_off(accounts[2].clone(), cx));
    cx.run_until_parked();
    assert_eq!(waiting(cx), [accounts[1].clone()]);
    nimbra.update(cx, |n, cx| n.turn_account_on(accounts[2].clone(), cx));
    cx.run_until_parked();
    assert_eq!(waiting(cx).len(), 2);
}

#[test]
fn a_scheduled_draft_given_another_time_goes_at_that_one_only() {
    let fake = Fake::new("me@example.com");
    let id = draft(&fake);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    // Its time passed while it was edited, and the save gave it another id, as IMAP does.
    let (before, at) = ("before".to_string(), now() + DAY);
    nimbra.update(cx, |n, cx| {
        n.scheduled = vec![item(&before, now() - 1_000, None)];
        let store = n.store.clone().expect("its store");
        store.save("scheduled", &n.scheduled).expect("scheduled");
        n.put_waiting(&account, None, Some(item(&before, at, None)), cx);
        n.draft_resaved(&account, Some(&before), &id, cx);
        n.add_scheduled(item(&id, at, None), None, cx);
    });
    wait(cx, Duration::from_secs(45));
    assert!(sent(&fake).is_empty());
    assert_eq!(listed(&account), [(id, at, None)]);
}

#[test]
fn quitting_keeps_both_of_two_messages_for_the_same_time() {
    // A draft saved again keeps its id here, as Gmail's do.
    let fake = Fake::new("me@example.com");
    let [first, second] = [(); 2].map(|()| draft(&fake));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let at = now() + DAY;
    let drafts = [&first, &second].map(|id| mail::Provider::draft(&*fake, id).expect("the draft"));
    nimbra.update(cx, |n, cx| {
        n.add_scheduled(item(&first, at, None), None, cx);
        let [edited, set] = drafts;
        // Closed with edits not saved yet.
        assert!(n.edit_draft(edited, None, cx));
        let mut closed = n.compose.take().expect("the draft open");
        closed.edits += 1;
        n.parked.push((Parked::Closing, closed));
        // Just set for the same time.
        assert!(n.edit_draft(set, None, cx));
        let composer = n.compose.as_mut().expect("the draft open");
        composer.after_save = Some(composer::After::Schedule(at));
        n.finish_before_quit(cx);
    });
    let mut kept: Vec<_> = listed(&account).into_iter().map(|s| s.0).collect();
    kept.sort();
    assert_eq!(kept, [first, second]);
}

#[test]
fn a_scheduled_draft_keeps_its_time_from_another_account() {
    let servers = servers();
    let id = draft(&servers[0]);
    let at = now() + DAY;
    let mut app = gpui::TestAppContext::single();
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        let store = Store::open(&accounts[0]).expect("its store");
        scheduled::add(&store, item(&id, at, None)).expect("scheduled");
    });
    cx.run_until_parked();
    let open = mail::Provider::draft(&*servers[0], &id).expect("the draft");
    nimbra.update(cx, |n, cx| {
        assert!(n.edit_draft(open, Some(accounts[0].clone()), cx));
        n.set_compose_account(accounts[1].clone(), None, cx);
    });
    cx.run_until_parked();
    assert!(listed(&accounts[0]).is_empty());
    let moved: Vec<_> = listed(&accounts[1]).into_iter().map(|s| s.1).collect();
    assert_eq!(moved, [at]);
}

#[test]
fn nothing_scheduled_goes_out_while_it_is_edited_or_being_sent() {
    let fake = Fake::new("me@example.com");
    let id = draft(&fake);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let open = mail::Provider::draft(&*fake, &id).expect("the draft");
    nimbra.update(cx, |n, cx| {
        assert!(n.edit_draft(open, None, cx));
        n.add_scheduled(item(&id, 1_000, None), None, cx);
    });
    wait(cx, Duration::from_secs(45));
    assert!(sent(&fake).is_empty());
    nimbra.update(cx, |n, cx| {
        n.compose = None;
        let sending = (n.account_id.clone(), id.clone());
        n.sending_scheduled.insert(sending.clone());
        n.watch_schedule(cx);
        n.sending_scheduled.remove(&sending);
    });
    cx.run_until_parked();
    assert!(sent(&fake).is_empty());
    wait(cx, Duration::from_secs(20));
    assert_eq!(sent(&fake).len(), 1);
}

/// A scheduled draft discarded from its row in Drafts, then what is still scheduled once
/// Undo is over, on screen and on disk.
fn scheduled_after_discarding_its_row(undone: bool) -> [usize; 2] {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["DRAFT"], now() - 60_000);
    let outgoing = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        reply: Some(mail::ReplyTo {
            thread_id: "t1".into(),
            message_id: "<m1@example.com>".into(),
            references: Vec::new(),
        }),
        ..Default::default()
    };
    let id = mail::Provider::save_draft(&*fake, None, &outgoing)
        .expect("saved")
        .id;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    nimbra.update(cx, |n, cx| {
        n.add_scheduled(item(&id, now() + DAY, None), None, cx);
        n.select_mailbox(View::Drafts, cx);
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        n.selected = n.row_of("t1", &account).expect("in Drafts");
        n.remove_selected(mail::Change::Trash, cx);
        if undone {
            n.undo(cx);
        }
    });
    wait(cx, Duration::from_secs(10));
    assert_eq!(fake.drafts.lock().unwrap().is_empty(), !undone);
    let shown = nimbra.read_with(cx, |n, _| n.waiting(true).len());
    [shown, listed(&account).len()]
}

#[test]
fn a_scheduled_draft_discarded_from_its_row_is_off_the_schedule() {
    assert_eq!(scheduled_after_discarding_its_row(false), [0, 0]);
}

#[test]
fn a_scheduled_draft_whose_discard_is_undone_stays_scheduled() {
    assert_eq!(scheduled_after_discarding_its_row(true), [1, 1]);
}

#[test]
fn quitting_right_after_signing_out_keeps_what_it_kept_for_another() {
    let servers = servers();
    let at = now() + DAY;
    let mut app = gpui::TestAppContext::single();
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        let store = Store::open(&accounts[1]).expect("its store");
        scheduled::add(&store, item("d1", at, Some(&accounts[2]))).expect("scheduled");
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        n.remove_account(accounts[1].clone(), cx);
        n.finish_before_quit(cx);
    });
    assert_eq!(listed(&accounts[2]), [("d1".to_string(), at, None)]);
}

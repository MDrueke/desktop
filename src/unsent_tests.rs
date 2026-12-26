use super::super::app_tests::{launched_after, server_with, signed_in};
use super::*;
use nimbra_core::testing::Fake;

const LATER: i64 = 4_000_000_000_000;

fn scheduled_for(draft: &str, account: Option<&str>) -> Scheduled {
    Scheduled {
        draft_id: draft.into(),
        at_ms: LATER,
        subject: "Lunch".into(),
        account: account.map(Into::into),
    }
}

fn unsent(nimbra: &Entity<Nimbra>, account: &str, cx: &mut gpui::VisualTestContext) -> Unsent {
    nimbra.read_with(cx, |n, _| n.unsent(account).1())
}

#[test]
fn what_waits_is_counted_for_an_account_shown_not_shown_or_off() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, accounts, nimbra, cx) = launched_after(&mut app, &servers, |accounts| {
        let store = Store::open(&accounts[1]).expect("its store");
        let change = ("h1".to_string(), mail::Change::Star.into());
        outbox::queue_all(&store, vec![change]).expect("queued");
        let own = scheduled_for("d1", None);
        let others = scheduled_for("d2", Some(&accounts[0]));
        store.save("scheduled", &vec![own, others]).expect("kept");
        let record = |stage: &str| serde_json::json!({ "stage": stage, "mail": null });
        store.save("sending-1", &record("Held")).expect("kept");
        store.save("sending-2", &record("Discarded")).expect("kept");
    });
    // As each stands on disk before the app does anything with it.
    let home = Store::open(&accounts[1]).expect("its store");
    let kept = Unsent::kept(&home);
    assert_eq!((kept.messages, kept.scheduled), (1, 1));
    cx.run_until_parked();
    let shown = unsent(&nimbra, &accounts[0], cx);
    assert_eq!((shown.messages, shown.changes, shown.scheduled), (0, 0, 1));
    // Turned off, its store is closed: read all the same.
    nimbra.update(cx, |n, cx| n.turn_account_off(accounts[1].clone(), cx));
    cx.run_until_parked();
    assert_eq!(unsent(&nimbra, &accounts[1], cx).messages, 1);
}

#[test]
fn nothing_is_said_of_an_account_with_nothing_waiting() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let unsent = unsent(&nimbra, &account, cx);
    assert_eq!(unsent, Unsent::default());
    assert!(unsent.lines().is_empty());
}

#[test]
fn a_line_is_said_of_each_kind_waiting() {
    let unsent = Unsent {
        messages: 1,
        changes: 0,
        scheduled: 2,
    };
    assert_eq!(unsent.lines().len(), 2);
}

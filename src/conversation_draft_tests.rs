//! A conversation with a draft in it, in the Inbox: its row says Draft from the moment the
//! draft is saved until it is discarded or sent. In GPUI's test app with a server in memory,
//! as `app_tests`.

use super::app_tests::{downloaded, launched_with, sent, signed_in, undo_time, wait};
use super::*;
use nimbra_core::testing::Fake;

const REPLY: &str = "Nah all good. Thanks.";

/// `seconds` before now, in milliseconds.
fn ago(seconds: i64) -> i64 {
    super::composer::now_ms() - seconds * 1_000
}

/// A server whose inbox has one conversation of one message, t1.
fn one_conversation() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], ago(3_600));
    fake
}

/// The server's change feed says t1 changed.
fn t1_changed(fake: &Fake, latest: &str) {
    let mut changes = fake.changes.lock().unwrap();
    changes.latest = latest.into();
    changes.threads.push("t1".into());
}

/// Takes the draft out of t1 on the server (discarded, or sent and filed elsewhere).
fn draft_gone_from_t1(fake: &Fake) {
    fake.messages
        .lock()
        .unwrap()
        .retain(|m| !m.labels.iter().any(|label| label == "DRAFT"));
    fake.add_message("t1", "m1", &["INBOX"], ago(3_600));
    t1_changed(fake, "3");
}

fn open_t1(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
}

/// A reply to t1 written in the Inbox and saved as typing paused. As a real server does,
/// the fake lists its draft in the conversation from then on.
fn reply_saved(fake: &Fake, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    open_t1(nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input(REPLY);
    wait(cx, Duration::from_secs(5));
    let draft = nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("the reply");
        composer.saved_messages.last().cloned().expect("saved")
    });
    downloaded(nimbra, cx);
    fake.add_message("t1", &draft, &["DRAFT"], ago(1));
    t1_changed(fake, "2");
}

/// Closes the composer and keeps its draft, as Escape then Return do.
fn close_and_keep(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    if nimbra.read_with(cx, |n, _| n.compose_ask) {
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
    }
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_none()), "closed");
}

/// Whether t1's row says Draft; none while it is not in the list on screen.
fn row_says_draft(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<bool> {
    nimbra.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id)?;
        let on_screen = n.visible().contains(&row);
        on_screen.then(|| n.holds_draft(&n.mails[row]))
    })
}

fn drafts_on(fake: &Fake) -> usize {
    fake.drafts.lock().unwrap().len()
}

#[test]
fn a_reply_kept_as_a_draft_says_so_on_its_inbox_row_as_it_closes() {
    let fake = one_conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    reply_saved(&fake, &nimbra, cx);
    // No time passes: not at the next check of the mail.
    close_and_keep(&nimbra, cx);
    assert_eq!(row_says_draft(&nimbra, cx), Some(true));
}

#[test]
fn in_every_accounts_inbox_a_kept_reply_says_draft_as_it_closes() {
    let fake = one_conversation();
    let other = Fake::new("me@work.example");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake.clone(), other]);
    nimbra.update(cx, |n, cx| n.go_to(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    reply_saved(&fake, &nimbra, cx);
    close_and_keep(&nimbra, cx);
    assert_eq!(row_says_draft(&nimbra, cx), Some(true));
}

#[test]
fn a_discarded_reply_no_longer_says_draft_on_its_row() {
    let fake = one_conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    reply_saved(&fake, &nimbra, cx);
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert_eq!(row_says_draft(&nimbra, cx), Some(true));
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    draft_gone_from_t1(&fake);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(drafts_on(&fake), 0, "deleted");
    assert_eq!(row_says_draft(&nimbra, cx), Some(false));
}

#[test]
fn a_reply_saved_as_a_draft_then_sent_no_longer_says_draft() {
    let fake = one_conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    reply_saved(&fake, &nimbra, cx);
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert_eq!(row_says_draft(&nimbra, cx), Some(false), "on its way");
    draft_gone_from_t1(&fake);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    assert_eq!(row_says_draft(&nimbra, cx), Some(false), "sent");
}

/// A reply saved as a draft leaves its conversation where the Inbox had it, at the time
/// its last message came in, as Gmail does: only Drafts lists it by the draft.
#[test]
fn a_reply_s_draft_leaves_its_conversation_s_time_in_the_inbox() {
    let fake = one_conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let time = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            n.mails[row].timestamp_ms
        })
    };
    let before = time(&nimbra, cx);
    reply_saved(&fake, &nimbra, cx);
    close_and_keep(&nimbra, cx);
    assert_eq!(time(&nimbra, cx), before);
    // Nor once the server lists the draft in the conversation.
    wait(cx, Duration::from_secs(60));
    assert_eq!(row_says_draft(&nimbra, cx), Some(true));
    assert_eq!(time(&nimbra, cx), before);
}

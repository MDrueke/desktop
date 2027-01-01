//! A draft its server cannot take (offline, or no answer) is kept on this computer: it
//! stays listed in Drafts, opens again, and is saved again until the server has it, once.
//! In GPUI's test app with a server in memory, as `app_tests`.

use super::app_tests::{sent, signed_in, undo_time, wait, write_new};
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

fn server() -> Arc<Fake> {
    Fake::new("me@example.com")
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

/// The bodies of the drafts the server has.
fn drafts_on_server(fake: &Fake) -> Vec<String> {
    let drafts = fake.drafts.lock().unwrap();
    let mut bodies: Vec<String> = drafts.values().map(|d| d.body.trim().to_string()).collect();
    bodies.sort();
    bodies
}

/// How many drafts wait on this computer.
fn local(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.read_with(cx, |n, _| n.local_waiting())
}

/// A new message to Mira written and closed to keep while the server cannot be reached.
fn kept_offline(fake: &Fake, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    fake.offline.store(true, SeqCst);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    close_and_keep(nimbra, cx);
    wait(cx, Duration::from_secs(1));
}

/// Its row in Drafts, made up while the server has not listed it.
fn drafts_row(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<usize> {
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_millis(500));
    nimbra.read_with(cx, |n, _| n.mails.iter().position(|m| m.subject == "Lunch"))
}

#[test]
fn a_draft_closed_while_offline_stays_closed_and_listed_as_kept_here() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    // Before: it came back on screen saying it was not saved, and showed nowhere else.
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_none()),
        "not back on screen"
    );
    assert_eq!(local(&nimbra, cx), 1);
    let row = drafts_row(&nimbra, cx).expect("listed in Drafts");
    nimbra.read_with(cx, |n, _| {
        let mail = &n.mails[row];
        assert!(n.kept_locally(mail), "says it is kept here");
        assert!(!n.draft_saving(mail), "not dimmed: it opens");
    });
    assert!(drafts_on_server(&fake).is_empty());
}

#[test]
fn a_draft_kept_here_is_saved_once_the_server_answers_again() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    // Still offline: tried again, still kept.
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(local(&nimbra, cx), 1);
    fake.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, Duration::from_secs(1));
    assert_eq!(drafts_on_server(&fake), ["See you at noon"]);
    assert_eq!(local(&nimbra, cx), 0, "nothing kept here any more");
    wait(cx, Duration::from_secs(1));
    assert_eq!(kept_on_disk(&nimbra, cx), 0, "nor on disk");
    // And no more saves after: one draft, saved once.
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert_eq!(drafts_on_server(&fake).len(), 1);
}

#[test]
fn a_draft_kept_here_opens_again_and_only_its_latest_text_reaches_the_server() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    let row = drafts_row(&nimbra, cx).expect("listed in Drafts");
    nimbra.update(cx, |n, cx| {
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx))
    });
    cx.run_until_parked();
    let status = nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.local));
    assert_eq!(status, Some(true), "its own composer, still kept here");
    // As any draft opened from Drafts, with the cursor at the start of its text.
    cx.simulate_keystrokes("end");
    cx.simulate_input(" sharp");
    wait(cx, Duration::from_secs(3));
    close_and_keep(&nimbra, cx);
    fake.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, Duration::from_secs(1));
    assert_eq!(drafts_on_server(&fake), ["See you at noon sharp"]);
    assert_eq!(local(&nimbra, cx), 0);
}

#[test]
fn a_draft_kept_here_and_sent_goes_once_and_is_kept_no_more() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    let row = drafts_row(&nimbra, cx).expect("listed in Drafts");
    nimbra.update(cx, |n, cx| {
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx))
    });
    cx.run_until_parked();
    fake.offline.store(false, SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert_eq!(sent(&fake).len(), 1);
    assert_eq!(local(&nimbra, cx), 0);
    assert!(drafts_on_server(&fake).is_empty(), "no draft left behind");
}

#[test]
fn an_open_draft_whose_save_cannot_reach_the_server_says_saved_locally() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    fake.offline.store(true, SeqCst);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    wait(cx, Duration::from_secs(5));
    let (local, error) = nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("open");
        (composer.local, composer.error.clone())
    });
    // Before: "The draft was not saved: You're offline…" under the composer.
    assert!(local);
    assert_eq!(error, None);
}

#[test]
fn only_a_save_that_did_not_reach_the_server_is_kept_here() {
    use super::outgoing::draft_waits as waits_for_server;
    assert!(waits_for_server(&anyhow::Error::from(mail::Offline)));
    assert!(waits_for_server(
        &anyhow::Error::from(mail::Offline).context("APPEND")
    ));
    assert!(waits_for_server(&anyhow::Error::from(mail::Busy)));
    // A server that took too long ("The mail server took too long"), not offline.
    let slow = mail::NoAnswer {
        host: "imap.zoho.com".into(),
    };
    let slow = anyhow::Error::from(mail::Offline).context(slow);
    assert!(waits_for_server(&slow));
    // A refusal is said in the composer, as before: kept here, it would never get through.
    assert!(!waits_for_server(&anyhow::anyhow!("Message too large")));
}

/// The messages kept on disk for the shown account, that the next launch picks up.
fn kept_on_disk(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.read_with(cx, |n, _| {
        let store = n.store_of(&n.account_id.clone()).expect("its store");
        store.names("sending-").len()
    })
}

#[test]
fn a_draft_kept_here_is_on_disk_once_and_still_once_after_quitting() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    // A crash now would not lose it.
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
    // Tried again and kept again: still one copy.
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
    // Quitting writes it as it is then, in place of that copy.
    nimbra.update(cx, |n, cx| n.finish_before_quit(cx));
    wait(cx, Duration::from_secs(1));
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
}

#[test]
fn a_reply_kept_here_says_draft_on_its_conversation() {
    let fake = server();
    let at = super::composer::now_ms() - 3_600_000;
    fake.add_message("t1", "m1", &["INBOX"], at);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Sounds good");
    close_and_keep(&nimbra, cx);
    wait(cx, Duration::from_secs(1));
    nimbra.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 listed");
        assert!(n.local_draft_in(&n.mails[row]), "its draft is kept here");
        assert!(n.holds_draft(&n.mails[row]), "says Draft");
    });
}

#[test]
fn a_draft_left_kept_here_by_an_earlier_run_shows_in_drafts_until_it_is_saved() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    fake.offline.store(true, SeqCst);
    // What quitting left: a draft its server could not take, picked up at launch.
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let client = n.client_for(None).expect("signed in");
        let store = n.store_of(&account);
        let mail = crate::sending::QueuedMail {
            draft_id: None,
            outgoing: mail::Outgoing {
                to: "mira@example.com".into(),
                subject: "Lunch".into(),
                body: "See you at noon".into(),
                ..Default::default()
            },
        };
        let stage = crate::sending::Stage::Writing;
        let job =
            crate::sending::Job::unfinished(account, 0, client, store, mail, stage).expect("a job");
        assert!(job.keep());
        n.pick_up_send(job, cx);
    });
    wait(cx, Duration::from_secs(1));
    // Before: only a notice said it was kept; nothing showed it.
    let row = drafts_row(&nimbra, cx).expect("listed in Drafts");
    nimbra.read_with(cx, |n, _| assert!(n.kept_locally(&n.mails[row])));
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_none()),
        "not opened on screen"
    );
    fake.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, Duration::from_secs(1));
    assert_eq!(drafts_on_server(&fake), ["See you at noon"]);
    assert_eq!(local(&nimbra, cx), 0);
    assert_eq!(kept_on_disk(&nimbra, cx), 0);
}

#[test]
fn a_reply_kept_here_opens_again_from_its_conversation() {
    let fake = server();
    let at = super::composer::now_ms() - 3_600_000;
    fake.add_message("t1", "m1", &["INBOX"], at);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Sounds good");
    close_and_keep(&nimbra, cx);
    wait(cx, Duration::from_secs(1));
    // Edit draft on the conversation, not in Drafts: before, it asked the server, which
    // has no copy, and nothing opened.
    nimbra.update(cx, |n, cx| {
        let row = n.row_of("t1", &n.account_id).expect("t1 listed");
        n.selected = row;
        n.open_draft(row, false, cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("its composer is back");
        assert!(composer.local, "the one kept here");
    });
    close_and_keep(&nimbra, cx);
    fake.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, Duration::from_secs(1));
    let saved = drafts_on_server(&fake);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert!(saved[0].starts_with("Sounds good"), "{saved:?}");
}

#[test]
fn a_draft_left_kept_here_shows_at_launch_before_its_save_is_answered() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let client = n.client_for(None).expect("signed in");
        let store = n.store_of(&account);
        let mail = crate::sending::QueuedMail {
            draft_id: None,
            outgoing: mail::Outgoing {
                to: "mira@example.com".into(),
                subject: "Lunch".into(),
                body: "See you at noon".into(),
                ..Default::default()
            },
        };
        let stage = crate::sending::Stage::Writing;
        let job =
            crate::sending::Job::unfinished(account, 0, client, store, mail, stage).expect("a job");
        assert!(job.keep());
        n.pick_up_send(job, cx);
        // Before: hidden until the server answered (on a lost connection, minutes).
        assert_eq!(n.local_waiting(), 1, "shown at once, kept here");
    });
    wait(cx, Duration::from_secs(2));
    assert_eq!(drafts_on_server(&fake).len(), 1, "saved once");
    nimbra.read_with(cx, |n, _| assert_eq!(n.local_waiting(), 0));
    assert_eq!(kept_on_disk(&nimbra, cx), 0, "nothing left on disk");
}

/// Puts on disk what quitting left of `outgoing`, and picks it up as a launch does.
fn left_from_before(
    nimbra: &Entity<Nimbra>,
    draft_id: Option<&str>,
    outgoing: mail::Outgoing,
    cx: &mut gpui::VisualTestContext,
) {
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let client = n.client_for(None).expect("signed in");
        let store = n.store_of(&account);
        let mail = QueuedMail {
            draft_id: draft_id.map(String::from),
            outgoing,
        };
        let job = Job::unfinished(account, 0, client, store, mail, Stage::Writing).expect("a job");
        assert!(job.keep());
        n.pick_up_send(job, cx);
    });
    wait(cx, Duration::from_secs(1));
}

fn lunch() -> mail::Outgoing {
    mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: "See you at noon".into(),
        ..Default::default()
    }
}

/// Opens the first closed draft kept here, as Edit draft does.
fn open_kept(nimbra: &Entity<Nimbra>, in_window: bool, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        n.on_desk(None, cx, |n, cx| n.open_local(0, in_window, cx))
    });
    cx.run_until_parked();
}

#[test]
fn quitting_with_its_account_gone_leaves_a_draft_kept_here_on_disk() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    open_kept(&nimbra, false, cx);
    // No connection to write it down again through: what is there stays.
    nimbra.update(cx, |n, cx| {
        n.connection = None;
        n.finish_before_quit(cx);
    });
    wait(cx, Duration::from_secs(1));
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
}

#[test]
fn a_draft_kept_here_then_sent_or_discarded_is_not_on_disk_when_quitting_within_undo() {
    for send in [true, false] {
        let fake = server();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        kept_offline(&fake, &nimbra, cx);
        open_kept(&nimbra, false, cx);
        nimbra.update(cx, |n, cx| {
            if send {
                n.send_mail(cx)
            } else {
                n.discard_compose(cx)
            }
        });
        nimbra.update(cx, |n, cx| n.finish_before_quit(cx));
        wait(cx, Duration::from_secs(1));
        // Sent, the message waits to go; nothing for Drafts beside it.
        assert_eq!(kept_on_disk(&nimbra, cx), usize::from(send), "send: {send}");
    }
}

#[test]
fn undoing_a_discard_keeps_the_draft_on_disk_again() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    open_kept(&nimbra, false, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    assert_eq!(kept_on_disk(&nimbra, cx), 0);
    nimbra.update(cx, |n, cx| {
        let serial = n.parked[0].1.serial;
        n.unpark(serial, cx);
    });
    wait(cx, Duration::from_secs(1));
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
}

#[test]
fn a_draft_kept_here_that_the_server_then_refuses_is_not_saved_again_by_itself() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let job = n.local_drafts[0].job.clone();
        let no = Err(anyhow::anyhow!("Message too large"));
        n.drafts_went(vec![(job, None, no)], cx);
        assert_eq!(n.drafts_to_go(), 0, "no longer waits");
        assert!(n.notice.is_some(), "said");
    });
    fake.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert!(drafts_on_server(&fake).is_empty());
    assert_eq!(kept_on_disk(&nimbra, cx), 1, "still kept");
    // Opened, it says why rather than "Saved locally".
    open_kept(&nimbra, false, cx);
    nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("open");
        assert!(composer.error.is_some());
        assert!(!composer.local);
    });
}

#[test]
fn a_draft_refused_while_another_message_is_open_is_kept_and_opens_again() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    fake.refuses_saving.store(true, SeqCst);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Another message takes its place before its save is answered.
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.read_with(cx, |n, cx| {
        let open = n.compose.as_ref().expect("the new message stays");
        assert_eq!(open.subject.read(cx).text(), "");
        assert!(n.notice.is_some(), "said");
    });
    // Before: it was let go of, and nothing had its text any more.
    assert_eq!(local(&nimbra, cx), 1);
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    cx.run_until_parked();
    assert!(drafts_row(&nimbra, cx).is_some(), "listed in Drafts");
    open_kept(&nimbra, false, cx);
    nimbra.read_with(cx, |n, cx| {
        let composer = n.compose.as_ref().expect("opens again");
        assert_eq!(composer.subject.read(cx).text(), "Lunch");
        assert!(composer.error.is_some(), "says why");
    });
    // The notice that said so goes first, with an Escape of its own.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.notice.is_none(), "the notice is gone");
        assert!(n.compose.is_some(), "the message stays");
    });
    // The server takes drafts again: saved once it is edited.
    fake.refuses_saving.store(false, SeqCst);
    cx.simulate_keystrokes("end");
    cx.simulate_input(" sharp");
    close_and_keep(&nimbra, cx);
    wait(cx, Duration::from_secs(5));
    assert_eq!(drafts_on_server(&fake), ["See you at noon sharp"]);
    assert_eq!(local(&nimbra, cx), 0, "nothing kept here any more");
}

#[test]
fn a_draft_opened_while_it_is_being_saved_is_saved_over_that_one() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    // A save of it is on its way as Edit draft is pressed.
    let job = nimbra.update(cx, |n, _| {
        let job = n.local_drafts[0].job.clone();
        n.drafts_asked(std::slice::from_ref(&job));
        job
    });
    open_kept(&nimbra, false, cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().expect("open").saving));
    cx.simulate_input(" sharp");
    fake.offline.store(false, SeqCst);
    let saved = job.save_draft();
    let id = saved.as_ref().expect("saved").clone();
    nimbra.update(cx, |n, cx| n.drafts_went(vec![(job, None, saved)], cx));
    wait(cx, Duration::from_secs(5));
    close_and_keep(&nimbra, cx);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    let drafts = fake.drafts.lock().unwrap();
    assert_eq!(drafts.len(), 1, "one draft, not a copy beside it");
    assert!(drafts.contains_key(&id));
}

#[test]
fn a_reply_left_from_before_opens_with_its_quote_and_signature_apart() {
    let html = crate::editor::message_html(
        "<p>Sounds good</p>",
        Some("<p>Ana</p>"),
        Some("On Monday, Mira wrote:\n> Lunch?"),
    );
    let out = mail::Outgoing {
        body: "Sounds good\n\n-- \nAna\n\nOn Monday, Mira wrote:\n> Lunch?".into(),
        html: Some(html),
        ..lunch()
    };
    let draft = super::local_drafts::as_draft(None, &out);
    assert_eq!(draft.body, "Sounds good\n\n-- \nAna");
    assert_eq!(
        draft.quoted.as_deref(),
        Some("On Monday, Mira wrote:\n> Lunch?")
    );
    // And a line typed with ">" is no quote where the formatted text has none.
    let typed = mail::Outgoing {
        body: "a\n> b".into(),
        html: Some("<p>a</p><p>&gt; b</p>".into()),
        ..lunch()
    };
    let draft = super::local_drafts::as_draft(None, &typed);
    assert_eq!((draft.body.as_str(), draft.quoted), ("a\n> b", None));
}

#[test]
fn a_draft_left_from_before_opens_no_window_by_itself() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |n, _| n.settings.compose_in_window = true);
    let windows = cx.windows().len();
    left_from_before(&nimbra, None, lunch(), cx);
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), windows);
    assert_eq!(local(&nimbra, cx), 1);
}

#[test]
fn a_draft_kept_here_still_shows_in_drafts_after_minutes_offline() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    // What other changes are shown for is over by then (`pending::KEPT`).
    nimbra.read_with(cx, |n, _| {
        let row = &n.local_drafts[0].row;
        assert!(n.pending.is_held(View::Drafts, &n.account_id, row));
    });
}

#[test]
fn a_draft_kept_here_and_deleted_in_drafts_comes_back_with_undo_and_not_without() {
    for undo in [true, false] {
        let fake = server();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        kept_offline(&fake, &nimbra, cx);
        let row = drafts_row(&nimbra, cx).expect("listed in Drafts");
        nimbra.update(cx, |n, cx| {
            n.sync(row, mail::Change::Trash, true, cx);
            assert_eq!(n.local_waiting(), 0, "not saved meanwhile");
            if undo {
                n.sync(row, mail::Change::Untrash, false, cx);
            }
        });
        fake.offline.store(false, SeqCst);
        wait(cx, UNDO_DELAY + crate::outbox::RETRY_EVERY * 2);
        assert_eq!(drafts_on_server(&fake).len(), usize::from(undo));
        assert_eq!(kept_on_disk(&nimbra, cx), 0);
    }
}

#[test]
fn an_expired_sign_in_leaves_one_copy_of_an_open_draft_kept_here() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    open_kept(&nimbra, false, cx);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.keep_writing_of(&account, cx);
    });
    cx.run_until_parked();
    assert_eq!(kept_on_disk(&nimbra, cx), 1);
}

#[test]
fn a_scheduled_draft_kept_here_keeps_its_time_under_the_id_its_save_gives_it() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    fake.offline.store(true, SeqCst);
    let at_ms = super::composer::now_ms() + 3_600_000;
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let item = Scheduled {
            draft_id: "old".into(),
            at_ms,
            subject: "Lunch".into(),
            account: None,
        };
        n.put_waiting(&account, None, Some(item), cx);
    });
    left_from_before(&nimbra, Some("old"), lunch(), cx);
    // IMAP saves a draft as a new message, with an id of its own.
    nimbra.update(cx, |n, cx| {
        let job = n.local_drafts[0].job.clone();
        n.drafts_went(vec![(job, Some("old".into()), Ok("new".into()))], cx);
        let account = n.account_id.clone();
        assert!(n.waiting_for(&account, "old").is_none());
        let waiting = n.waiting_for(&account, "new").expect("still scheduled");
        assert_eq!(waiting.item.at_ms, at_ms);
    });
}

#[test]
fn the_cloud_of_a_draft_kept_here_stays_in_sight_under_the_pointer() {
    let fake = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    kept_offline(&fake, &nimbra, cx);
    drafts_row(&nimbra, cx).expect("listed in Drafts");
    let cloud = cx.debug_bounds("row-kept-cloud").expect("on its row");
    cx.simulate_mouse_move(cloud.center(), None, gpui::Modifiers::default());
    cx.run_until_parked();
    // Before: hidden there, the row's buttons in its place.
    assert_eq!(cx.debug_bounds("row-kept-cloud"), Some(cloud));
}

#[test]
fn a_reply_kept_here_and_discarded_from_its_conversation_never_reaches_the_server() {
    use super::menus::MessageAction;
    for (undo, quit) in [(false, false), (true, false), (false, true)] {
        let fake = server();
        let at = super::composer::now_ms() - 3_600_000;
        fake.add_message("t1", "m1", &["INBOX"], at);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        nimbra.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
        });
        wait(cx, Duration::from_secs(1));
        fake.offline.store(true, SeqCst);
        nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
        cx.run_until_parked();
        cx.simulate_input("Sounds good");
        close_and_keep(&nimbra, cx);
        wait(cx, Duration::from_secs(1));
        let shown = |n: &Nimbra| n.mails[n.selected].header.draft;
        nimbra.update(cx, |n, cx| {
            assert!(shown(n), "in its conversation");
            let last = n.message_menu(0).last().map(|(action, ..)| *action);
            assert!(last == Some(MessageAction::DiscardDraft));
            n.discard_message(0, cx);
            assert_eq!(n.local_waiting(), 0, "not saved meanwhile");
            assert!(!shown(n), "gone at once");
            if undo {
                n.undo(cx);
                assert!(shown(n), "back");
            }
            if quit {
                n.finish_before_quit(cx);
            }
        });
        wait(cx, Duration::from_secs(1));
        if !undo {
            assert!(!nimbra.read_with(cx, |n, _| shown(n)));
        }
        if quit {
            assert_eq!(kept_on_disk(&nimbra, cx), 0, "nor at the next launch");
            continue;
        }
        fake.offline.store(false, SeqCst);
        wait(cx, UNDO_DELAY + crate::outbox::RETRY_EVERY * 2);
        // Before: only the server was asked to delete it, and this one was saved there later.
        assert_eq!(drafts_on_server(&fake).len(), usize::from(undo));
        assert_eq!(kept_on_disk(&nimbra, cx), 0);
    }
}

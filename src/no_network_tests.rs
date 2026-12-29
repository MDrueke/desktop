//! What goes out while there is no network waits at once and says so, Send now always
//! answers, and Cancel puts a waiting message in Drafts. In GPUI's test app with servers
//! in memory, as `app_tests`.

use super::app_tests::{
    asked_of, launched_after, launched_with, sent, server_with, undo_time, wait, write_new,
};
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn with_no_network_what_goes_out_waits_at_once_and_says_so() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    // Not found out by asking: a kept connection takes a minute to time out.
    nimbra.update(cx, |n, cx| {
        n.on_system_event(crate::integration::Event::NoNetwork, cx)
    });
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    // A save of its draft is still waiting for that connection.
    nimbra.update(cx, |n, _| n.parked[0].1.saving = true);
    let waits = |n: &Nimbra| (n.offline, n.mail_to_go(), n.outbox.changes.len());
    let undoable = |n: &Nimbra| (n.undo_window.is_some(), n.can_undo());
    assert_eq!(nimbra.read_with(cx, |n, _| waits(n)), (false, 0, 0));
    nimbra.update(cx, |n, cx| n.send_now(cx));
    assert_eq!(nimbra.read_with(cx, |n, _| waits(n)), (true, 1, 0));
    assert_eq!(nimbra.read_with(cx, |n, _| undoable(n)), (false, false));
    // Archived meanwhile: it waits as well, and Undo brings back that, not the message.
    let archived = nimbra.update(cx, |n, cx| {
        let id = n.mails[0].id.clone().expect("a thread");
        let client = n.connection.clone().expect("connected");
        n.sync_thread(
            client,
            ids[0].clone(),
            id.clone(),
            mail::Change::Archive,
            true,
            cx,
        );
        id
    });
    cx.run_until_parked();
    assert!(
        asked_of(&work, &archived).is_empty(),
        "not asked for nothing"
    );
    assert_eq!(nimbra.read_with(cx, |n, _| waits(n)), (true, 1, 1));
    // The save gives up, the network comes back, and both go once.
    nimbra.update(cx, |n, _| n.parked[0].1.saving = false);
    wait(cx, Duration::from_secs(1));
    assert_eq!(nimbra.read_with(cx, |n, _| n.queue.len()), 1);
    assert!(sent(&work).is_empty());
    nimbra.update(cx, |n, cx| {
        n.on_system_event(crate::integration::Event::Online, cx)
    });
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&work).len(), 1);
    assert_eq!(asked_of(&work, &archived).len(), 1);
    assert_eq!(nimbra.read_with(cx, |n, _| waits(n)), (false, 0, 0));
}

#[test]
fn send_now_answers_while_the_draft_is_still_being_saved() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    nimbra.update(cx, |n, _| n.parked[0].1.saving = true);
    nimbra.update(cx, |n, cx| n.send_now(cx));
    assert!(!nimbra.read_with(cx, |n, _| n.can_undo()), "on its way");
    assert!(sent(&work).is_empty());
    nimbra.update(cx, |n, _| n.parked[0].1.saving = false);
    wait(cx, Duration::from_secs(1));
    assert_eq!(sent(&work).len(), 1);
}

/// Sends "Lunch" while a save of its draft never answers: past the time to undo it.
fn sent_over_a_stuck_save(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> u64 {
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let serial = nimbra.update(cx, |n, _| {
        n.parked[0].1.saving = true;
        n.parked[0].1.serial
    });
    let undo = undo_time(nimbra, cx);
    wait(cx, undo);
    serial
}

/// The save of `serial`'s draft answers at last, with a draft of its own on `fake`.
fn save_answers(
    fake: &Arc<Fake>,
    nimbra: &Entity<Nimbra>,
    serial: u64,
    cx: &mut gpui::VisualTestContext,
) -> String {
    let client: Arc<mail::Client> = fake.clone();
    let out = mail::Outgoing {
        subject: "Lunch".into(),
        ..Default::default()
    };
    let saved = client.save_draft(None, &out).expect("saved");
    let id = saved.id.clone();
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.composer_saved(serial, 1, false, Ok(saved), (account, client), cx);
    });
    cx.run_until_parked();
    id
}

#[test]
fn a_draft_save_that_never_answers_does_not_hold_up_sending() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let serial = sent_over_a_stuck_save(&nimbra, cx);
    assert!(sent(&work).is_empty(), "a moment for the save to end");
    for _ in 0..10 {
        wait(cx, Duration::from_millis(400));
    }
    assert_eq!(sent(&work).len(), 1, "sent without it");
    // What the save leaves in Drafts once it ends goes.
    save_answers(&work, &nimbra, serial, cx);
    wait(cx, Duration::from_secs(1));
    assert!(drafts(&work).is_empty());
    assert_eq!(sent(&work).len(), 1, "once");
    assert!(nimbra.read_with(cx, |n, _| n.late_saves.is_empty()));
}

/// "Lunch", sent while a save over the draft it has on `fake` never answers, and changed by
/// `change` meanwhile: past the time given to that save.
fn sent_over_its_draft(
    fake: &Arc<Fake>,
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    change: impl FnOnce(&mut Nimbra),
) -> u64 {
    let client: Arc<mail::Client> = fake.clone();
    let out = mail::Outgoing {
        subject: "Lunch".into(),
        ..Default::default()
    };
    let draft = client.save_draft(None, &out).expect("saved");
    let serial = sent_over_a_stuck_save(nimbra, cx);
    nimbra.update(cx, |n, _| {
        n.parked[0].1.draft_id = Some(draft.id);
        change(n);
    });
    for _ in 0..20 {
        wait(cx, Duration::from_millis(400));
    }
    serial
}

/// On IMAP a message is sent as it was written, whatever becomes of its draft.
#[test]
fn a_save_over_a_draft_that_never_answers_does_not_hold_up_sending() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let serial = sent_over_its_draft(&work, &nimbra, cx, |_| {});
    let went = sent(&work);
    assert_eq!(went.len(), 1, "sent without it");
    assert!(drafts(&work).is_empty(), "the draft it had went with it");
    // So does the one the save leaves once it ends.
    save_answers(&work, &nimbra, serial, cx);
    wait(cx, Duration::from_secs(1));
    assert!(drafts(&work).is_empty());
    assert_eq!(sent(&work).len(), 1, "once");
    assert!(nimbra.read_with(cx, |n, _| n.late_saves.is_empty()));
}

/// Refused, it is back in its composer over the draft the save left, not the one before.
#[test]
fn a_message_refused_over_its_draft_keeps_the_late_one() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let refuses = work.clone();
    let serial = sent_over_its_draft(&work, &nimbra, cx, move |_| {
        refuses.refuses_sending.store(true, SeqCst);
    });
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_some()),
        "back on screen"
    );
    let id = save_answers(&work, &nimbra, serial, cx);
    wait(cx, Duration::from_secs(1));
    let draft = nimbra.read_with(cx, |n, _| n.compose.as_ref().unwrap().draft_id.clone());
    assert_eq!(draft, Some(id));
    assert!(sent(&work).is_empty());
}

/// Lets the save of a message that waits for it end: it goes then, once.
fn goes_once_saved(
    fake: &Arc<Fake>,
    nimbra: &Entity<Nimbra>,
    serial: u64,
    cx: &mut gpui::VisualTestContext,
) {
    assert!(sent(fake).is_empty(), "not while it is saved");
    save_answers(fake, nimbra, serial, cx);
    for _ in 0..5 {
        wait(cx, Duration::from_millis(400));
    }
    assert_eq!(sent(fake).len(), 1, "then once");
}

/// Gmail sends the draft as it is: a late save over it could change what is sent.
#[test]
fn on_gmail_a_message_with_a_draft_waits_for_its_save() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let serial = sent_over_its_draft(&work, &nimbra, cx, |n| {
        n.settings.accounts[0].servers = None;
    });
    goes_once_saved(&work, &nimbra, serial, cx);
}

/// The save takes the draft before it away, and its files with it.
#[test]
fn a_message_with_files_of_its_draft_waits_for_its_save() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let serial = sent_over_its_draft(&work, &nimbra, cx, |n| {
        n.parked[0].1.kept.push(mail::Attachment {
            message_id: "draft".into(),
            attachment_id: "a1".into(),
            name: "menu.txt".into(),
            mime: "text/plain".into(),
            size: 4,
            rfc_message_id: None,
        });
    });
    goes_once_saved(&work, &nimbra, serial, cx);
}

#[test]
fn a_late_draft_of_a_message_that_waits_is_used_up_when_it_goes() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let serial = sent_over_a_stuck_save(&nimbra, cx);
    work.offline.store(true, SeqCst);
    for _ in 0..10 {
        wait(cx, Duration::from_millis(400));
    }
    assert_eq!(nimbra.read_with(cx, |n, _| n.queue.len()), 1, "it waits");
    work.offline.store(false, SeqCst);
    let id = save_answers(&work, &nimbra, serial, cx);
    let draft = nimbra.read_with(cx, |n, _| n.sends[0].mail().0);
    assert_eq!(draft, Some(id));
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&work).len(), 1);
    assert!(drafts(&work).is_empty());
}

#[test]
fn a_late_draft_of_a_message_refused_stays_with_its_composer() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let serial = sent_over_a_stuck_save(&nimbra, cx);
    work.refuses_sending.store(true, SeqCst);
    for _ in 0..10 {
        wait(cx, Duration::from_millis(400));
    }
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_some()),
        "back on screen"
    );
    let id = save_answers(&work, &nimbra, serial, cx);
    wait(cx, Duration::from_secs(1));
    assert!(work.drafts.lock().unwrap().contains_key(&id), "kept");
    let draft = nimbra.read_with(cx, |n, _| n.compose.as_ref().unwrap().draft_id.clone());
    assert_eq!(draft, Some(id));
    assert!(sent(&work).is_empty());
}

/// (subject, files) of each draft on the server.
fn drafts(fake: &Fake) -> Vec<(String, usize)> {
    let drafts = fake.drafts.lock().unwrap();
    let mut drafts: Vec<_> = drafts
        .values()
        .map(|draft| (draft.subject.clone(), draft.files.len()))
        .collect();
    drafts.sort();
    drafts
}

/// Each row of Actions: its count, and whether it can be cancelled.
fn listed(n: &Nimbra) -> Vec<(&'static str, String, bool)> {
    let rows = n.queue_rows().now;
    rows.into_iter()
        .map(|row| (row.icon, row.count, row.press.is_some()))
        .collect()
}

#[test]
fn cancel_all_puts_the_messages_waiting_in_drafts_with_their_files_once_online() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    work.offline.store(true, SeqCst);
    let undo = undo_time(&nimbra, cx);
    for subject in ["Lunch", "Report"] {
        write_new(cx, "mira@example.com", subject, "See you at noon");
        if subject == "Report" {
            let file = mail::OutgoingFile {
                name: "a.txt".into(),
                mime: "text/plain".into(),
                bytes: vec![1, 2],
            };
            nimbra.update(cx, |n, _| n.compose.as_mut().unwrap().files.push(file));
        }
        cx.simulate_keystrokes("secondary-enter");
        wait(cx, undo);
    }
    let of = |n: &str| n.to_string();
    assert_eq!(
        nimbra.read_with(cx, |n, _| listed(n)),
        [("send", of("0 of 2"), true)]
    );
    nimbra.update(cx, |n, cx| n.queue_press(queue::Press::CancelAll, cx));
    assert_eq!(
        nimbra.read_with(cx, |n, _| listed(n)),
        [("draft", of("0 of 2"), false)]
    );
    // Still offline: they wait on.
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(nimbra.read_with(cx, |n, _| n.drafts_to_go()), 2);
    work.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(drafts(&work), [(of("Lunch"), 0), (of("Report"), 1)]);
    let left = |n: &Nimbra| (n.offline, n.queue.len(), n.sends.len());
    assert_eq!(nimbra.read_with(cx, |n, _| left(n)), (false, 0, 0));
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(drafts(&work).len(), 2, "once");
    assert!(sent(&work).is_empty());
}

#[test]
fn a_cancelled_message_goes_to_drafts_though_another_account_is_shown_by_then() {
    let work = server_with("me@work.example", "w1");
    let home = server_with("me@home.example", "h1");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work.clone(), home.clone()]);
    work.offline.store(true, SeqCst);
    let undo = undo_time(&nimbra, cx);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    wait(cx, undo);
    nimbra.update(cx, |n, cx| n.queue_press(queue::Press::CancelMail, cx));
    nimbra.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    work.offline.store(false, SeqCst);
    wait(cx, Duration::from_secs(5 * 60));
    assert_eq!(drafts(&work), [("Lunch".to_string(), 0)]);
    assert!(sent(&work).is_empty() && drafts(&home).is_empty());
}

#[test]
fn a_message_cancelled_while_its_draft_is_being_saved_leaves_that_one_draft() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    nimbra.update(cx, |n, cx| {
        n.on_system_event(crate::integration::Event::NoNetwork, cx)
    });
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    nimbra.update(cx, |n, _| n.parked[0].1.saving = true);
    nimbra.update(cx, |n, cx| n.send_now(cx));
    nimbra.update(cx, |n, cx| n.queue_press(queue::Press::CancelMail, cx));
    assert_eq!(
        nimbra.read_with(cx, |n, _| (n.mail_to_go(), n.drafts_to_go())),
        (0, 1)
    );
    // The save got through after all, and gave the draft its id.
    let client: Arc<mail::Client> = work.clone();
    let saved = client.save_draft(None, &Default::default()).expect("saved");
    nimbra.update(cx, |n, _| {
        let composer = &mut n.parked[0].1;
        (composer.saving, composer.draft_id) = (false, Some(saved.id.clone()));
    });
    wait(cx, Duration::from_secs(1));
    // It can't be opened meanwhile, and says why.
    assert!(nimbra.read_with(cx, |n, _| n.goes_to_drafts(&ids[0], &saved.id)));
    nimbra.update(cx, |n, cx| {
        n.on_system_event(crate::integration::Event::Online, cx)
    });
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(drafts(&work), [("Lunch".to_string(), 0)]);
    assert!(sent(&work).is_empty());
    assert_eq!(nimbra.read_with(cx, |n, _| n.sends.len()), 0);
}

#[test]
fn a_cancelled_message_found_at_launch_offline_goes_to_drafts_once_online() {
    let work = server_with("me@work.example", "w1");
    let client: Arc<mail::Client> = work.clone();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_after(&mut app, std::slice::from_ref(&work), |ids| {
        let store = Arc::new(crate::store::Store::open(&ids[0]).expect("its store"));
        let mail = QueuedMail {
            draft_id: None,
            outgoing: mail::Outgoing {
                to: "mira@example.com".into(),
                subject: "Lunch".into(),
                ..Default::default()
            },
        };
        let job = Job::queued(&ids[0], &client, &store, mail).expect("a job");
        assert!(job.call_back() && job.keep());
        work.offline.store(true, SeqCst);
    });
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.drafts_to_go()), 1);
    work.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(drafts(&work), [("Lunch".to_string(), 0)]);
    assert!(sent(&work).is_empty());
}

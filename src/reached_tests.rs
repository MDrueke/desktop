//! Accounts whose servers stop answering: tried again quietly, said once it lasts, and
//! gone once they answer (in GPUI's test app, with servers in memory, as `app_tests`).

use super::app_tests::{launched_with, wait};
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering;

fn slow() -> anyhow::Error {
    anyhow::Error::new(mail::Offline).context(mail::NoAnswer {
        host: "imap.example.com".into(),
    })
}

fn two() -> [Arc<Fake>; 2] {
    ["work", "home"].map(|name| {
        let fake = Fake::new(&format!("me@{name}.example"));
        fake.add(Fake::thread(&name[..1], &["INBOX"], 1_000));
        fake
    })
}

fn said(n: &Nimbra) -> Option<String> {
    n.notice.as_ref().map(|text| text.to_string())
}

#[test]
fn an_account_is_said_to_be_behind_only_after_a_while_once_and_until_it_answers() {
    let servers = two();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    let home = ids[1].clone();
    let fails = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            n.unanswered(&home, &slow(), cx);
            said(n)
        })
    };
    nimbra.update(cx, |n, _| n.answered(&home));
    // Its own checks in the background find it silent too.
    servers[1].offline.store(true, Ordering::SeqCst);
    assert_eq!(fails(cx), None, "one failure is nothing to say");
    wait(cx, reached::SAY_AFTER - Duration::from_secs(1));
    assert_eq!(fails(cx), None);
    wait(cx, Duration::from_secs(1));
    let text = fails(cx).expect("it has lasted");
    assert!(text.starts_with("me@home.example: last updated "), "{text}");
    nimbra.update(cx, |n, _| {
        let (on, action) = n.notice_action.clone().expect("a button");
        assert_eq!(on.to_string(), text);
        assert!(matches!(action, NoticeAction::CheckAgain));
        // Put away: not said again while it lasts.
        n.notice = None;
    });
    wait(cx, reached::SAY_AFTER);
    assert_eq!(fails(cx), None, "said once");
    // It answers, then stops again: another silence, said after as long.
    nimbra.update(cx, |n, _| n.answered(&home));
    assert_eq!(fails(cx), None);
    wait(cx, reached::SAY_AFTER);
    assert!(fails(cx).is_some());
    nimbra.update(cx, |n, _| {
        n.answered(&home);
        assert_eq!(said(n), None, "it goes by itself");
    });
}

#[test]
fn waking_starts_the_wait_again_and_a_limit_is_not_a_silence() {
    let servers = two();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    let home = ids[1].clone();
    servers[1].offline.store(true, Ordering::SeqCst);
    nimbra.update(cx, |n, cx| n.unanswered(&home, &slow(), cx));
    wait(cx, reached::SAY_AFTER - Duration::from_secs(1));
    nimbra.update(cx, |n, _| n.start_afresh());
    wait(cx, Duration::from_secs(2));
    nimbra.update(cx, |n, cx| {
        n.unanswered(&home, &slow(), cx);
        assert_eq!(said(n), None);
        n.start_afresh();
        n.unanswered(&home, &anyhow::Error::new(mail::RateLimited), cx);
        assert!(!n.is_behind(&home));
    });
}

#[test]
fn an_expired_sign_in_is_said_at_once_and_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &two());
    let home = ids[1].clone();
    nimbra.update(cx, |n, cx| {
        let out = || {
            anyhow::Error::new(mail::SignedOut {
                account: home.clone(),
            })
        };
        n.unanswered(&home, &out(), cx);
        assert!(said(n).expect("said at once").contains("me@home.example"));
        let action = n.notice_action.clone().expect("a button").1;
        assert!(matches!(action, NoticeAction::SignInAgain(id) if id == home));
        n.notice = None;
        n.unanswered(&home, &out(), cx);
        assert_eq!(said(n), None);
    });
}

#[test]
fn no_account_reached_at_all_is_offline_said_by_the_pill() {
    let servers = two();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    for server in &servers {
        server.offline.store(true, Ordering::SeqCst);
    }
    let fail = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            for id in &ids {
                n.unanswered(id, &anyhow::Error::new(mail::Offline), cx);
            }
            assert_eq!(said(n), None);
            n.offline
        })
    };
    fail(cx);
    wait(cx, reached::SAY_AFTER);
    assert!(fail(cx));
}

#[test]
fn a_check_of_all_inboxes_that_fails_for_one_is_quiet_unless_asked_for() {
    let servers = two();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &servers);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    servers[1].offline.store(true, Ordering::SeqCst);
    let check = |cx: &mut gpui::VisualTestContext, asked: bool| {
        nimbra.update(cx, |n, cx| {
            n.notice = None;
            if asked { n.reload(cx) } else { n.refresh(cx) }
        });
        wait(cx, crate::checking::EVERY_GRACE);
        nimbra.read_with(cx, |n, _| (said(n), n.mails.len()))
    };
    assert_eq!(check(cx, false), (None, 2), "quiet, and its mail stays");
    let (text, listed) = check(cx, true);
    assert!(text.expect("asked for").starts_with("me@home.example: "));
    assert_eq!(listed, 2);
    // It answers again: checked by itself, and the notice goes.
    servers[1].offline.store(false, Ordering::SeqCst);
    wait(cx, reached::AGAIN[3]);
    assert_eq!(nimbra.read_with(cx, |n, _| said(n)), None);
}

#[test]
fn a_slow_check_of_the_shown_account_is_quiet_unless_asked_for_or_a_search() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &two()[..1]);
    nimbra.update(cx, |n, cx| {
        n.check_failed(false, crate::checking::TooSlow.into(), cx);
        assert_eq!(said(n), None);
        assert!(n.sync_owed, "checked again by itself");
        n.reached.asked = true;
        n.check_failed(true, crate::checking::TooSlow.into(), cx);
        assert!(said(n).is_some(), "asked for");
        n.notice = None;
        n.mailbox = View::Search;
        n.check_failed(true, crate::checking::TooSlow.into(), cx);
        assert!(said(n).is_some(), "a search does not run again");
    });
}

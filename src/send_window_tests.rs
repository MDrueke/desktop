//! An assistant's questions: the small window over other apps, the main window's sheet
//! where there is none, and what a yes there does.

use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use gpui::{Entity, VisualTestContext};
use nimbra_core::mail::Provider as _;

use super::a11y_tests::{A11yTree, press, screen_reader_on};
use super::app_tests::{open_the_top, sent, signed_in, wait, write_new};
use super::send_window::{Did, SendWindow, TEST_ON};
use super::*;
use crate::integration::Event;
use crate::mcp::choices::{Choice, ChoiceAsked, ChoiceWarning};
use crate::mcp::{SEND_WAIT, SendAsked, SendEnded};
use nimbra_core::testing::Fake;

/// What the assistant hears.
struct Heard {
    answer: oneshot::Receiver<Result<String, String>>,
    ended: oneshot::Receiver<SendEnded>,
}

impl Heard {
    fn yes(&mut self) -> bool {
        matches!(self.answer.try_recv(), Ok(Some(Ok(_))))
    }

    /// Why not, when it was told.
    fn why(&mut self) -> String {
        match self.answer.try_recv() {
            Ok(Some(Err(why))) => why,
            other => panic!("not told why: {other:?}"),
        }
    }
}

/// The user said no, or nobody waits any more.
fn dropped(answer: &mut oneshot::Receiver<Result<String, String>>) -> bool {
    answer.try_recv().is_err()
}

fn saved(mail: &Fake) -> mail::Draft {
    let out = mail::Outgoing {
        to: "ana@example.com".into(),
        subject: "Lunch".into(),
        body: "Friday?".into(),
        ..Default::default()
    };
    let id = mail.save_draft(None, &out).unwrap().id;
    mail.draft(&id).unwrap()
}

fn account_of(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> String {
    nimbra.update(cx, |n, _| {
        n.settings.undo_send = 10;
        n.account_id.clone()
    })
}

fn event(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, event: Event) {
    nimbra.update(cx, |n, cx| n.on_system_event(event, cx));
    cx.run_until_parked();
}

/// The assistant asks to send `draft` (or `delete` it), which says more than the server's
/// where that isn't the same.
fn ask(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    server: &Fake,
    draft: mail::Draft,
    delete: bool,
    until: Instant,
) -> Heard {
    let account = account_of(nimbra, cx);
    let (answer, answered) = oneshot::channel();
    let (ended, after) = oneshot::channel();
    let was = crate::mcp::says(&server.draft(&draft.id).unwrap());
    let asked = SendAsked {
        client: "Claude".into(),
        account,
        email: "me@example.com".into(),
        edited: crate::mcp::says(&draft) != was,
        was,
        draft,
        delete,
        until,
        answer,
        ended,
    };
    event(nimbra, cx, Event::McpSend(Box::new(asked)));
    Heard {
        answer: answered,
        ended: after,
    }
}

fn soon() -> Instant {
    Instant::now() + SEND_WAIT
}

fn window(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> Option<gpui::WindowHandle<SendWindow>> {
    nimbra.read_with(cx, |n, _| n.assistant_window)
}

/// The user answers in the small window.
fn answer(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, did: Did) {
    window(nimbra, cx)
        .unwrap_or_else(|| panic!("no window to press {did:?} in"))
        .update(cx, |window, _, cx| window.answer(did, cx))
        .expect("still open");
    cx.run_until_parked();
}

/// The window, driven as the user does.
fn inside(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> VisualTestContext {
    let handle = window(nimbra, cx).expect("the question's window");
    VisualTestContext::from_window(handle.into(), &cx.cx)
}

fn settle(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    window(nimbra, cx)
        .expect("the question's window")
        .update(cx, |window, _, _| window.settle())
        .expect("still open");
}

fn held(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> bool {
    nimbra.read_with(cx, |n, _| n.assistant_held.is_some())
}

fn bodies(server: &Fake) -> Vec<String> {
    let drafts = server.drafts.lock().unwrap();
    drafts.values().map(|d| d.body.clone()).collect()
}

#[test]
fn only_a_yes_sends_and_closing_the_question_is_a_no() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let again = || server.draft(&draft.id).unwrap();
    // Nothing covers the main window, and a second question waits for the first.
    let mut first = ask(&nimbra, cx, &server, again(), false, soon());
    assert!(nimbra.read_with(cx, |n, _| n.confirm.is_none()));
    assert_eq!(first.answer.try_recv(), Ok(None));
    let mut second = ask(&nimbra, cx, &server, again(), false, soon());
    assert!(second.why().contains("something else"));
    answer(&nimbra, cx, Did::Cancel);
    wait(cx, Duration::from_secs(1));
    assert!(dropped(&mut first.answer), "a no");
    assert!(nimbra.read_with(cx, |n, _| n.sends.is_empty()));
    // A yes counts down there too. No other question cuts that short: it comes after.
    let mut yes = ask(&nimbra, cx, &server, again(), false, soon());
    answer(&nimbra, cx, Did::Send);
    assert!(yes.yes() && held(&nimbra, cx));
    assert_eq!(yes.ended.try_recv(), Ok(None));
    let other = saved(&server);
    let mut later = ask(&nimbra, cx, &server, other, false, soon());
    assert_eq!(later.answer.try_recv(), Ok(None));
    assert!(held(&nimbra, cx));
    assert!(sent(&server).is_empty());
    wait(cx, Duration::from_secs(12));
    assert_eq!(yes.ended.try_recv(), Ok(Some(SendEnded::Left)));
    assert_eq!(sent(&server).len(), 1);
    assert!(nimbra.update(cx, |n, cx| n.assistant_asking(cx)));
    // Nobody answers: the question goes when the assistant stops waiting.
    wait(cx, SEND_WAIT);
    wait(cx, Duration::from_secs(1));
    assert!(dropped(&mut later.answer));
    assert!(window(&nimbra, cx).is_none());
    assert_eq!(sent(&server).len(), 1);
}

#[test]
fn a_key_says_yes_only_once_the_user_has_brought_the_keyboard_there() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
    let mut question = inside(&nimbra, cx);
    assert!(!question.update(|window, _| window.is_window_active()));
    let picked = |cx: &mut VisualTestContext| {
        window(&nimbra, cx)
            .and_then(|w| w.read_with(cx, |w, _| w.picked()).ok())
            .flatten()
    };
    // Typing meant for another window: also with Tab, nothing is sent.
    settle(&nimbra, cx);
    question.simulate_keystrokes("enter space shift-tab");
    assert_eq!(picked(cx), Some(Did::Cancel), "never Send at once");
    question.simulate_keystrokes("tab");
    assert_eq!(picked(cx), Some(Did::Send));
    settle(&nimbra, cx);
    question.simulate_keystrokes("enter space");
    assert_eq!(heard.answer.try_recv(), Ok(None));
    // Nimbra brought forward: the question has the keyboard, and Send still takes a Tab
    // there and a moment.
    nimbra.update(cx, |n, cx| n.question_takes_keys(cx));
    cx.run_until_parked();
    assert!(question.update(|window, _| window.is_window_active()));
    question.simulate_keystrokes("enter");
    assert_eq!(heard.answer.try_recv(), Ok(None), "too soon");
    while picked(cx) != Some(Did::Send) {
        question.simulate_keystrokes("tab");
    }
    question.simulate_keystrokes("enter");
    assert_eq!(heard.answer.try_recv(), Ok(None), "too soon after Tab");
    settle(&nimbra, cx);
    question.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(heard.yes());
}

#[test]
fn a_question_gives_the_keyboard_back_and_does_not_take_it_again() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let _heard = ask(&nimbra, cx, &server, draft, false, soon());
    let mut question = inside(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.question_takes_keys(cx));
    cx.run_until_parked();
    assert!(question.update(|window, _| window.is_window_active()));
    // Back to the main window to look something up.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.run_until_parked();
    assert!(cx.update(|window, _| window.is_window_active()));
    assert!(!question.update(|window, _| window.is_window_active()));
}

#[test]
fn a_yes_after_the_assistant_gave_up_does_nothing() {
    for on in [true, false] {
        TEST_ON.set(Some(on));
        let mut app = gpui::TestAppContext::single();
        let server = Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
        let draft = saved(&server);
        let again = || server.draft(&draft.id).unwrap();
        let up = |cx: &mut VisualTestContext| nimbra.update(cx, |n, cx| n.asking(cx));
        let yes = |cx: &mut VisualTestContext| {
            if on {
                answer(&nimbra, cx, Did::Send);
            } else {
                nimbra.update(cx, |n, cx| n.confirm_yes(cx));
                cx.run_until_parked();
            }
        };
        for delete in [false, true] {
            // Nobody waits: the question goes at once.
            let heard = ask(&nimbra, cx, &server, again(), delete, soon());
            assert!(up(cx));
            drop(heard);
            cx.run_until_parked();
            assert!(!up(cx));
            // Past its time, before anything closed it.
            let until = Instant::now() + Duration::from_millis(400);
            let mut heard = ask(&nimbra, cx, &server, again(), delete, until);
            assert!(up(cx));
            std::thread::sleep(until.saturating_duration_since(Instant::now()));
            yes(cx);
            assert!(!heard.yes());
            assert!(nimbra.read_with(cx, |n, _| n.sends.is_empty()));
            // Asked too late, it isn't shown at all.
            let _late = ask(&nimbra, cx, &server, again(), delete, Instant::now());
            assert!(!up(cx));
            wait(cx, Duration::from_secs(1));
        }
    }
}

#[test]
fn a_second_click_on_send_neither_sends_twice_nor_closes_its_undo() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
    let question = window(&nimbra, cx).unwrap();
    answer(&nimbra, cx, Did::Send);
    let pill = window(&nimbra, cx);
    assert!(pill.is_some() && pill != Some(question));
    // It is still fading out.
    question.update(cx, |w, _, cx| w.answer(Did::Send, cx)).ok();
    cx.run_until_parked();
    assert_eq!(window(&nimbra, cx), pill);
    assert!(heard.yes());
    assert_eq!(nimbra.read_with(cx, |n, _| n.sends.len()), 1);
    wait(cx, Duration::from_secs(12));
    assert_eq!(sent(&server).len(), 1);
}

#[test]
fn a_draft_already_on_its_way_is_not_sent_again() {
    TEST_ON.set(Some(false));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let again = || server.draft(&draft.id).unwrap();
    let mut first = ask(&nimbra, cx, &server, again(), false, soon());
    nimbra.update(cx, |n, cx| n.confirm_yes(cx));
    cx.run_until_parked();
    assert!(first.yes());
    let mut second = ask(&nimbra, cx, &server, again(), false, soon());
    nimbra.update(cx, |n, cx| n.confirm_yes(cx));
    cx.run_until_parked();
    assert!(second.why().contains("since"));
    wait(cx, Duration::from_secs(12));
    assert_eq!(sent(&server).len(), 1);
}

#[test]
fn undo_in_the_main_window_is_for_what_the_user_did_there_since() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    for n in ["t1", "t2"] {
        server.add(Fake::thread(n, &["INBOX"], 1_000));
    }
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    cx.run_until_parked();
    let done = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.history.len());
    let archive = |cx: &mut VisualTestContext| {
        open_the_top(cx);
        cx.simulate_keystrokes("e");
        cx.run_until_parked();
    };
    archive(cx);
    assert_eq!(done(cx), 1);
    // The pill on screen is the archive's: its Undo is for that, though older.
    let draft = saved(&server);
    let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
    answer(&nimbra, cx, Did::Send);
    assert!(heard.yes() && held(&nimbra, cx));
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(done(cx), 0);
    assert!(held(&nimbra, cx));
    // Archived since: that first, then the message, the only thing left.
    archive(cx);
    assert_eq!(done(cx), 1);
    nimbra.update(cx, |n, cx| n.undo(cx));
    assert!(done(cx) == 0 && held(&nimbra, cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.undo(cx));
    assert!(!held(&nimbra, cx));
    assert!(matches!(
        heard.ended.try_recv(),
        Ok(Some(SendEnded::Back(_)))
    ));
}

#[test]
fn the_small_windows_undo_is_the_messages_whatever_the_user_did_since() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    server.add(Fake::thread("t1", &["INBOX"], 1_000));
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let _heard = ask(&nimbra, cx, &server, draft, false, soon());
    answer(&nimbra, cx, Did::Send);
    open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    answer(&nimbra, cx, Did::Undo);
    assert!(!held(&nimbra, cx));
    assert_eq!(nimbra.read_with(cx, |n, _| n.history.len()), 1);
    wait(cx, Duration::from_secs(12));
    assert!(sent(&server).is_empty());
}

#[test]
fn a_draft_changed_since_the_question_is_not_sent() {
    for on in [true, false] {
        TEST_ON.set(Some(on));
        let mut app = gpui::TestAppContext::single();
        let server = Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
        let yes = |cx: &mut VisualTestContext| {
            if on {
                answer(&nimbra, cx, Did::Send);
            } else {
                nimbra.update(cx, |n, cx| n.confirm_yes(cx));
                cx.run_until_parked();
            }
        };
        let draft = saved(&server);
        let id = draft.id.clone();
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        server.drafts.lock().unwrap().get_mut(&id).unwrap().body = "Sunday?".into();
        yes(cx);
        assert!(heard.why().contains("changed"));
        assert!(!held(&nimbra, cx));
        wait(cx, Duration::from_secs(1));
        // Changed in the conversation only: what the server has is as it was.
        let mut draft = server.draft(&id).unwrap();
        draft.body = "Saturday?".into();
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        yes(cx);
        assert!(heard.yes());
        wait(cx, Duration::from_secs(12));
        assert_eq!(sent(&server)[0].2, "Saturday?");
        // Gone since.
        let draft = saved(&server);
        let id = draft.id.clone();
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        server.drafts.lock().unwrap().remove(&id);
        yes(cx);
        assert!(heard.why().contains("gone"));
        assert_eq!(sent(&server).len(), 1);
    }
}

#[test]
fn a_yes_while_offline_waits_with_the_rest() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
    server.offline.store(true, SeqCst);
    answer(&nimbra, cx, Did::Send);
    assert!(heard.yes());
    wait(cx, Duration::from_secs(12));
    assert!(sent(&server).is_empty());
    server.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&server).len(), 1);
}

#[test]
fn undoing_a_send_from_the_conversation_keeps_what_was_changed_there() {
    for on in [true, false] {
        TEST_ON.set(Some(on));
        let mut app = gpui::TestAppContext::single();
        let server = Fake::new("me@example.com");
        server.new_draft_each_save.store(true, SeqCst);
        let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
        let account = account_of(&nimbra, cx);
        let mut draft = saved(&server);
        let id = draft.id.clone();
        draft.body = "Saturday?".into();
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        assert_eq!(bodies(&server), ["Friday?"], "asked, nothing changed yet");
        if on {
            answer(&nimbra, cx, Did::Send);
        } else {
            nimbra.update(cx, |n, cx| n.confirm_yes(cx));
            cx.run_until_parked();
        }
        assert!(heard.yes());
        nimbra.update(cx, |n, cx| {
            assert!(n.undo_assistant_send(cx));
            // Until it is saved, nothing else opens or sends that draft.
            assert!(n.draft_holder(&account, &id).is_some());
            assert_eq!(n.mail_to_go(), 0);
        });
        cx.run_until_parked();
        assert_eq!(bodies(&server), ["Saturday?"]);
        let now = server.drafts.lock().unwrap().keys().next().cloned();
        assert_eq!(heard.ended.try_recv(), Ok(now.map(SendEnded::Back)));
        assert!(nimbra.read_with(cx, |n, _| n.sends.is_empty() && n.drafts_ready.is_empty()));
        wait(cx, Duration::from_secs(12));
        assert!(sent(&server).is_empty());
    }
}

#[test]
fn undone_while_offline_nothing_is_left_to_send_and_the_draft_is_saved_later() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let mut draft = saved(&server);
    let id = draft.id.clone();
    draft.body = "Saturday?".into();
    let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
    answer(&nimbra, cx, Did::Send);
    assert!(heard.yes());
    server.offline.store(true, SeqCst);
    answer(&nimbra, cx, Did::Undo);
    assert_eq!(
        heard.ended.try_recv(),
        Ok(Some(SendEnded::Back(id.clone())))
    );
    // On disk it is for Drafts, never to be sent.
    let store = nimbra.read_with(cx, |n, _| n.store.clone().expect("its store"));
    assert!(!nimbra_core::sending::on_its_way(&store, &id));
    assert_eq!(
        nimbra.read_with(cx, |n, _| (n.mail_to_go(), n.drafts_to_go())),
        (0, 1)
    );
    server.offline.store(false, SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(bodies(&server), ["Saturday?"]);
    assert!(nimbra.read_with(cx, |n, _| n.sends.is_empty()));
    assert!(sent(&server).is_empty());
}

fn open_draft(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    draft: mail::Draft,
) -> Result<(), String> {
    let (answer, mut answered) = oneshot::channel();
    let account = account_of(nimbra, cx);
    let asked = crate::mcp::OpenAsked {
        account,
        draft,
        edited: false,
        answer,
    };
    event(nimbra, cx, Event::McpOpenDraft(Box::new(asked)));
    answered.try_recv().unwrap().expect("answered at once")
}

#[test]
fn an_assistants_draft_never_takes_the_place_of_what_the_user_writes() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let subject = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, cx| {
            let composer = n.compose.as_ref()?;
            Some(composer.subject.read(cx).text().to_string())
        })
    };
    let draft = saved(&server);
    let again = || server.draft(&draft.id).unwrap();
    // Asked first, and Edit pressed once the user has begun writing.
    let mut heard = ask(&nimbra, cx, &server, again(), false, soon());
    write_new(cx, "mira@example.com", "Mine", "Still writing");
    answer(&nimbra, cx, Did::Edit);
    assert!(heard.why().contains("another message"));
    assert_eq!(subject(cx).as_deref(), Some("Mine"));
    assert!(open_draft(&nimbra, cx, again()).is_err());
    assert_eq!(subject(cx).as_deref(), Some("Mine"));
}

#[test]
fn an_assistants_draft_opened_takes_no_key_before_the_user_goes_there() {
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    assert_eq!(open_draft(&nimbra, cx, draft), Ok(()));
    let text = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, cx| {
            let composer = n.compose.as_ref().expect("the composer");
            composer.outgoing(cx).body
        })
    };
    let before = text(cx);
    cx.simulate_input("typed for another app");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert_eq!(text(cx), before, "still open, as it was");
    assert!(nimbra.read_with(cx, |n, _| n.sends.is_empty()));
}

fn choice(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    choice: Choice,
    warning: Option<ChoiceWarning>,
) -> oneshot::Receiver<Result<(), String>> {
    let account = account_of(nimbra, cx);
    let (answer, answered) = oneshot::channel();
    let asked = ChoiceAsked {
        choice,
        account,
        emails: vec!["me@example.com".into()],
        people: vec![("Ana".into(), "ana@example.com".into())],
        warning,
        until: soon(),
        answer,
    };
    event(nimbra, cx, Event::McpChoice(Box::new(asked)));
    answered
}

#[test]
fn a_change_pressed_in_the_conversation_waits_for_a_yes_in_the_window() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let mut first = choice(&nimbra, cx, Choice::Archive, None);
    assert_eq!(first.try_recv(), Ok(None));
    // One question at a time.
    let mut other = choice(&nimbra, cx, Choice::Archive, None);
    assert!(matches!(other.try_recv(), Ok(Some(Err(_)))));
    answer(&nimbra, cx, Did::Cancel);
    wait(cx, Duration::from_secs(1));
    assert!(first.try_recv().is_err(), "dropped: a no");
    let mut second = choice(&nimbra, cx, Choice::Archive, None);
    answer(&nimbra, cx, Did::Send);
    assert_eq!(second.try_recv(), Ok(Some(Ok(()))));
    assert!(window(&nimbra, cx).is_none());
}

#[test]
fn no_question_takes_the_place_of_one_on_screen() {
    for on in [true, false] {
        TEST_ON.set(Some(on));
        let mut app = gpui::TestAppContext::single();
        let server = Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
        let draft = saved(&server);
        nimbra.update(cx, |n, _| {
            n.confirm = Some(Ask::DeleteLabel(
                mail::Label::new("l1", "Trips"),
                "Trips".into(),
            ));
        });
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        assert!(heard.why().contains("something else"));
        let mut mail = choice(&nimbra, cx, Choice::Archive, None);
        assert!(matches!(mail.try_recv(), Ok(Some(Err(_)))));
        assert!(nimbra.read_with(cx, |n, _| {
            matches!(n.confirm, Some(Ask::DeleteLabel(..))) && n.assistant_window.is_none()
        }));
    }
}

#[test]
fn a_question_is_whole_for_a_screen_reader() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let mut draft = saved(&server);
    let file = |n: usize| mail::Attachment {
        message_id: String::new(),
        attachment_id: String::new(),
        name: format!("plan {n}.pdf"),
        mime: String::new(),
        size: 1,
        rfc_message_id: None,
    };
    draft.attachments = (1..=5).map(file).collect();
    draft.cc = "ben@example.com; Cy <cy@example.com>, dee@example.com".into();
    let _heard = ask(&nimbra, cx, &server, draft, false, soon());
    let mut question = inside(&nimbra, cx);
    screen_reader_on(&mut question);
    let tree = A11yTree::of(&mut question);
    tree.expect("AlertDialog", "Send for Claude?");
    tree.expect("Heading", "Lunch");
    tree.expect("Paragraph", "4 recipients");
    tree.expect("Paragraph", "To, ana@example.com new");
    tree.expect(
        "Paragraph",
        "Cc, ben@example.com new, Cy cy@example.com new, dee@example.com new",
    );
    tree.expect("Paragraph", "From, me@example.com");
    tree.expect(
        "Paragraph",
        "Files, plan 1.pdf, plan 2.pdf, plan 3.pdf, plan 4.pdf, plan 5.pdf",
    );
    tree.expect("Paragraph", "Friday?");
    let send = tree.expect("Button", "Send");
    settle(&nimbra, cx);
    press(&mut question, &send);
    cx.run_until_parked();
    // The pill says it once, not at each second.
    let mut pill = inside(&nimbra, cx);
    screen_reader_on(&mut pill);
    A11yTree::of(&mut pill).expect("Status", "Sending in 10 s");
}

#[test]
fn letting_in_someone_warned_about_says_so_first() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let warning = ChoiceWarning {
        strong: true,
        why: "This message may be a scam".into(),
    };
    let _answer = choice(&nimbra, cx, Choice::LetIn, Some(warning));
    let mut question = inside(&nimbra, cx);
    screen_reader_on(&mut question);
    let tree = A11yTree::of(&mut question);
    tree.expect("Note", "This message may be a scam");
    tree.expect("Button", "Accept");
}

/// What the composer has, and whether it is all saved.
fn written(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Option<(String, bool)> {
    nimbra.read_with(cx, |n, cx| {
        let composer = n.compose.as_ref()?;
        Some((composer.outgoing(cx).body, composer.saved))
    })
}

#[test]
fn edit_never_puts_what_was_asked_about_over_a_draft_changed_since() {
    for on in [true, false] {
        for edited in [false, true] {
            TEST_ON.set(Some(on));
            let mut app = gpui::TestAppContext::single();
            let server = Fake::new("me@example.com");
            let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
            let mut draft = saved(&server);
            let id = draft.id.clone();
            if edited {
                draft.body = "Saturday?".into();
            }
            let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
            server.drafts.lock().unwrap().get_mut(&id).unwrap().body = "Sunday?".into();
            edit(&nimbra, cx, on);
            assert!(heard.why().contains("had changed"));
            let (text, _) = written(&nimbra, cx).expect("the composer");
            assert!(text.contains("Sunday?"), "{text}");
            // What was changed in the conversation isn't there: that is said.
            let said = nimbra.read_with(cx, |n, _| n.notice.clone());
            assert_eq!(said == Some(t!("app-assistant-edit-changed")), edited);
            wait(cx, Duration::from_secs(30));
            assert_eq!(bodies(&server), ["Sunday?"]);
        }
    }
}

/// Edit, in the window or the sheet.
fn edit(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, on: bool) {
    if on {
        return answer(nimbra, cx, Did::Edit);
    }
    nimbra.update(cx, |n, cx| {
        let Some(Ask::SendForAssistant(send)) = n.confirm.take() else {
            panic!("no sheet");
        };
        n.edit_for_assistant(send, cx);
    });
    cx.run_until_parked();
}

#[test]
fn edit_brings_the_changes_made_in_the_conversation_and_saves_them_once_the_draft_is_read() {
    TEST_ON.set(Some(true));
    for offline in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let server = Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
        let mut draft = saved(&server);
        draft.body = "Saturday?".into();
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        server.offline.store(offline, SeqCst);
        edit(&nimbra, cx, true);
        assert!(heard.why().contains("opened the message"));
        let (text, saved) = written(&nimbra, cx).expect("the composer");
        assert!(text.contains("Saturday?") && !saved);
        server.offline.store(false, SeqCst);
        wait(cx, Duration::from_secs(30));
        let now = if offline { "Friday?" } else { "Saturday?" };
        assert!(bodies(&server)[0].contains(now), "{:?}", bodies(&server));
    }
}

#[test]
fn edit_says_when_the_draft_is_gone() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
    server.drafts.lock().unwrap().clear();
    edit(&nimbra, cx, true);
    assert!(heard.why().contains("the draft is gone"));
    assert!(written(&nimbra, cx).is_none());
    let said = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(said, Some(t!("mcp-view-gone")));
}

#[test]
fn the_palette_gives_a_waiting_question_the_keyboard() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let offered = |cx: &mut VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            n.open_palette(palette::PaletteMode::Commands, cx);
            let first = n.palette_rows.first().map(|row| row.run.clone());
            first == Some(palette::PaletteRun::AnswerQuestion)
        })
    };
    assert!(!offered(cx));
    nimbra.update(cx, |n, cx| n.close_palette(cx));
    let _heard = ask(&nimbra, cx, &server, draft, false, soon());
    let mut question = inside(&nimbra, cx);
    // Also when it has had the keyboard before.
    for _ in 0..2 {
        assert!(offered(cx));
        assert!(!question.update(|window, _| window.is_window_active()));
        nimbra.update(cx, |n, cx| n.run_palette(cx));
        cx.run_until_parked();
        assert!(question.update(|window, _| window.is_window_active()));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
    }
}

#[test]
fn the_pill_on_screen_is_what_undo_undoes_after_a_change_of_mailbox() {
    TEST_ON.set(Some(false));
    // Something of the user's done since takes the pill's place: that is undone then.
    for since in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let server = Fake::new("me@example.com");
        for n in ["t1", "t2"] {
            server.add(Fake::thread(n, &["INBOX"], 1_000));
        }
        let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
        let archived = |server: &Fake| {
            let left = |id: &&str| !server.labels_of(id).contains(&"INBOX".to_string());
            ["t1", "t2"].iter().filter(|id| left(id)).count()
        };
        let archive = |cx: &mut VisualTestContext| {
            open_the_top(cx);
            cx.simulate_keystrokes("e");
            cx.run_until_parked();
        };
        archive(cx);
        assert_eq!(archived(&server), 1);
        let draft = saved(&server);
        let mut heard = ask(&nimbra, cx, &server, draft, false, soon());
        nimbra.update(cx, |n, cx| n.confirm_yes(cx));
        cx.run_until_parked();
        assert!(heard.yes() && held(&nimbra, cx));
        if since {
            archive(cx);
            assert_eq!(archived(&server), 2);
        } else {
            nimbra.update(cx, |n, cx| n.select_mailbox(View::Sent, cx));
            cx.run_until_parked();
        }
        nimbra.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
        assert_eq!(archived(&server), 1);
        assert_eq!(held(&nimbra, cx), since);
        wait(cx, Duration::from_secs(12));
        assert_eq!(sent(&server).len(), usize::from(since));
    }
}

#[test]
fn a_double_click_in_the_conversation_does_not_answer_the_sheet() {
    TEST_ON.set(Some(false));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    screen_reader_on(cx);
    for delete in [false, true] {
        let draft = saved(&server);
        let mut heard = ask(&nimbra, cx, &server, draft, delete, soon());
        super::a11y_tests::redraw(cx);
        let yes = if delete { "Delete" } else { "Send" };
        let sheet = A11yTree::of(cx).by_element_id("confirm-yes");
        let sheet = sheet.unwrap_or_else(|| panic!("no {yes}"));
        assert_eq!(sheet.label(), Some(yes));
        press(cx, &sheet);
        cx.run_until_parked();
        assert_eq!(heard.answer.try_recv(), Ok(None));
        nimbra.update(cx, |n, _| n.assistant_asked -= super::send_window::SETTLE);
        press(cx, &sheet);
        cx.run_until_parked();
        assert!(heard.yes());
    }
    // One of Nimbra's own answers at once.
    nimbra.update(cx, |n, cx| {
        n.ask_in_sheet(Ask::DeleteLabel(
            mail::Label::new("l1", "Trips"),
            "Trips".into(),
        ));
        n.confirm_pressed(cx);
        assert!(n.confirm.is_none());
    });
}

#[test]
fn the_sheet_shows_a_message_without_the_characters_no_one_sees() {
    TEST_ON.set(Some(false));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let mut draft = saved(&server);
    draft.subject = "Lunch\u{202e}gnp".into();
    draft.body = "Fri\u{200b}day\u{2066}?".into();
    draft.attachments = vec![mail::Attachment {
        message_id: String::new(),
        attachment_id: String::new(),
        name: "plan\u{202e}fdp.exe".into(),
        mime: String::new(),
        size: 1,
        rfc_message_id: None,
    }];
    let _heard = ask(&nimbra, cx, &server, draft, false, soon());
    let shown = nimbra.read_with(cx, |n, _| match &n.confirm {
        Some(Ask::SendForAssistant(send)) => shown_of(send),
        _ => panic!("no sheet"),
    });
    assert_eq!(
        shown,
        (
            "Lunchgnp".into(),
            "Friday?".into(),
            vec!["planfdp.exe".to_string()]
        )
    );
}

#[test]
fn a_draft_taken_up_since_is_not_deleted_under_the_user() {
    TEST_ON.set(Some(true));
    let mut app = gpui::TestAppContext::single();
    let server = Fake::new("me@example.com");
    let (_one, nimbra, cx) = signed_in(&mut app, server.clone());
    let draft = saved(&server);
    let mut heard = ask(&nimbra, cx, &server, draft, true, soon());
    let id = server
        .drafts
        .lock()
        .unwrap()
        .keys()
        .next()
        .cloned()
        .unwrap();
    let draft = server.draft(&id).unwrap();
    nimbra.update(cx, |n, cx| n.edit_draft(draft, None, cx));
    cx.run_until_parked();
    answer(&nimbra, cx, Did::Send);
    assert!(heard.why().contains("opened or scheduled this draft"));
}

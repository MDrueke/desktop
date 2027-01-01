//! What Send asks about before a message goes: no subject, or an attachment mentioned and
//! none attached (`Composer::forgot_something`). Written and pressed as a user does.

use super::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use super::app_tests::{launched_with, sent, server_with, undo_time, wait, write_new};

fn press_on(cx: &mut gpui::VisualTestContext, name: &str) {
    let node = A11yTree::of(cx).expect("Button", name);
    press(cx, &node);
    cx.run_until_parked();
    redraw(cx);
}

fn send(cx: &mut gpui::VisualTestContext) {
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    redraw(cx);
}

fn says(cx: &mut gpui::VisualTestContext, name: &str) -> bool {
    A11yTree::of(cx).find("Alert", name).is_some()
}

#[test]
fn a_message_with_no_subject_asks_before_it_goes() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    screen_reader_on(cx);
    write_new(cx, "mira@example.com", " ", "See you at noon");
    send(cx);
    assert!(says(cx, &t!("compose-forgot-subject")));
    // Add a subject: the keyboard is in the field, and the question goes once it has one.
    press_on(cx, &t!("compose-add-subject"));
    cx.simulate_input("Lunch");
    send(cx);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let went: Vec<_> = sent(&work)
        .into_iter()
        .map(|(_, subject, _)| subject)
        .collect();
    assert_eq!(went.iter().map(|s| s.trim()).collect::<Vec<_>>(), ["Lunch"]);
}

#[test]
fn send_anyway_answers_one_question_at_a_time() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    screen_reader_on(cx);
    write_new(cx, "mira@example.com", "", "The menu is attached");
    send(cx);
    assert!(says(cx, &t!("compose-forgot-subject")));
    press_on(cx, &t!("compose-send-anyway"));
    // No file either: that is asked too, and the subject no more.
    assert!(!says(cx, &t!("compose-forgot-subject")));
    assert!(says(
        cx,
        &t!("compose-forgot-attachment", word = "attached")
    ));
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(sent(&work).is_empty(), "nothing goes while it asks");
    press_on(cx, &t!("compose-send-anyway"));
    wait(cx, undo);
    assert_eq!(sent(&work).len(), 1);
}

#[test]
fn a_reply_to_a_message_with_no_subject_goes_at_once() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let composer = n.compose.as_ref().expect("a reply");
        assert!(composer.reply.is_some());
        composer
            .subject
            .update(cx, |s, cx| s.set(String::new(), 0, cx));
    });
    cx.simulate_input("Yes, at noon");
    send(cx);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&work).len(), 1);
}

#[test]
fn send_later_asks_too_and_send_anyway_keeps_its_time() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    screen_reader_on(cx);
    write_new(cx, "mira@example.com", "", "See you at noon");
    let at = chrono::Utc::now().timestamp_millis() + 3_600_000;
    nimbra.update(cx, |n, cx| n.schedule_send(at, cx));
    redraw(cx);
    assert!(says(cx, &t!("compose-forgot-subject")));
    press_on(cx, &t!("compose-send-anyway"));
    nimbra.read_with(cx, |n, _| {
        assert!(n.compose.is_none());
        let times: Vec<_> = n.scheduled.iter().map(|s| s.at_ms).collect();
        assert_eq!(times, [at]);
    });
}

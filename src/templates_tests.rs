//! Templates (`templates.rs`): saved from the composer, put into another message, asked for
//! a name with Return and Escape, in GPUI's test app with a server in memory, as
//! `app_tests`.

use super::app_tests::{rewrite, sent, signed_in, undo_time, wait, write_new};
use super::templates::TemplateChoice;
use super::*;
use nimbra_core::testing::Fake;

fn asking(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
    nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| c.template_ask.is_some())
    })
}

/// (name, subject, text) of each template kept.
fn kept(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<(String, String, String)> {
    nimbra.read_with(cx, |n, _| {
        n.settings
            .templates
            .iter()
            .map(|t| {
                let text = nimbra_core::signature::to_text(&t.html);
                (t.name.clone(), t.subject.clone(), text.trim().to_string())
            })
            .collect()
    })
}

fn body(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    nimbra.read_with(cx, |n, cx| {
        n.compose.as_ref().expect("a composer").typed(cx)
    })
}

fn subject(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    nimbra.read_with(cx, |n, cx| {
        n.compose
            .as_ref()
            .expect("a composer")
            .subject
            .read(cx)
            .text()
    })
}

fn ask_name(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| n.ask_template_name(cx));
    cx.run_until_parked();
}

fn save_lunch(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(nimbra, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

/// The menu's choices, as it lists them.
fn choices(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<TemplateChoice> {
    nimbra.update(cx, |n, cx| {
        let t = n.theme();
        n.template_items(&t, cx);
        n.template_choices.clone()
    })
}

#[test]
fn a_message_is_saved_under_its_subject_with_return() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    save_lunch(&nimbra, cx);
    assert!(!asking(&nimbra, cx));
    assert_eq!(
        kept(&nimbra, cx),
        vec![("Lunch".into(), "Lunch".into(), "See you at noon".into())]
    );
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_some()),
        "still writing"
    );
    let notice = nimbra
        .read_with(cx, |n, _| n.notice.clone())
        .unwrap_or_default();
    assert!(notice.contains("Lunch"), "{notice}");
}

#[test]
fn escape_lets_the_question_go_and_keeps_writing() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(&nimbra, cx);
    assert!(asking(&nimbra, cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!asking(&nimbra, cx));
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_some()),
        "not closed"
    );
    assert!(kept(&nimbra, cx).is_empty());
}

#[test]
fn the_send_key_does_not_send_from_the_question() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(&nimbra, cx);
    cx.simulate_keystrokes("ctrl-enter cmd-enter");
    nimbra.update(cx, |n, cx| n.send_mail(cx));
    cx.run_until_parked();
    assert!(asking(&nimbra, cx));
    nimbra.read_with(cx, |n, _| {
        assert!(!n.compose.as_ref().unwrap().sending, "nothing is sent");
    });
}

#[test]
fn with_no_name_it_says_untitled_is_replaced() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    nimbra.update(cx, |n, _| {
        n.settings
            .save_template("", "Untitled", "", "<p>First</p>")
            .unwrap();
    });
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    ask_name(&nimbra, cx);
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    crate::app::a11y_tests::screen_reader_on(cx);
    let tree = crate::app::a11y_tests::A11yTree::of(cx);
    tree.expect("Status", &t!("compose-templates-replaces"));
    tree.expect("Button", &t!("compose-templates-replace"));
}

#[test]
fn a_name_typed_replaces_the_one_offered() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "", "Hi, thanks for writing");
    ask_name(&nimbra, cx);
    // No subject: the first line is offered, all of it picked.
    let offered = nimbra.read_with(cx, |n, cx| {
        n.compose
            .as_ref()
            .unwrap()
            .template_ask
            .as_ref()
            .unwrap()
            .name
            .read(cx)
            .text()
    });
    assert_eq!(offered, "Hi, thanks for writing");
    cx.simulate_input("Thanks");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(kept(&nimbra, cx)[0].0, "Thanks");
}

#[test]
fn nothing_written_is_not_asked_for_a_name() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    // A subject alone is no template.
    write_new(cx, "mira@example.com", "Lunch", "");
    ask_name(&nimbra, cx);
    assert!(!asking(&nimbra, cx));
    assert!(kept(&nimbra, cx).is_empty());
    assert!(nimbra.read_with(cx, |n, _| n.notice.is_some()));
}

#[test]
fn saved_again_under_its_name_it_is_changed_not_doubled() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    save_lunch(&nimbra, cx);
    nimbra.update(cx, |n, cx| rewrite(n, |_| "See you at one".into(), cx));
    cx.run_until_parked();
    ask_name(&nimbra, cx);
    cx.simulate_input("lunch");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        kept(&nimbra, cx),
        vec![("lunch".into(), "Lunch".into(), "See you at one".into())],
        "the one named so, under the name typed"
    );
}

#[test]
fn put_into_a_new_message_it_fills_the_subject_and_is_sent() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    save_lunch(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("c");
    cx.simulate_input("sam@example.com");
    cx.run_until_parked();
    assert_eq!(
        choices(&nimbra, cx),
        vec![
            TemplateChoice::Insert(nimbra.read_with(cx, |n, _| n.settings.templates[0].id.clone())),
            TemplateChoice::Save,
            TemplateChoice::Manage,
        ]
    );
    nimbra.update(cx, |n, cx| n.template_chosen(0, cx));
    cx.run_until_parked();
    assert_eq!(subject(&nimbra, cx), "Lunch");
    assert_eq!(body(&nimbra, cx), "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo + Duration::from_secs(2));
    assert_eq!(
        sent(&fake),
        vec![(
            "sam@example.com".into(),
            "Lunch".into(),
            "See you at noon".into()
        )]
    );
}

#[test]
fn put_after_what_is_written_it_keeps_the_subject_and_the_text() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    save_lunch(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    write_new(cx, "sam@example.com", "Re: Friday", "Hi Sam,");
    choices(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.template_chosen(0, cx));
    cx.run_until_parked();
    assert_eq!(subject(&nimbra, cx), "Re: Friday");
    // On a line of its own in the editor, a line apart in the plain fields.
    let rich = nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.rich));
    let gap = if rich { "\n" } else { "\n\n" };
    assert_eq!(body(&nimbra, cx), format!("Hi Sam,{gap}See you at noon"));
}

#[test]
fn with_none_saved_the_menu_says_so_and_the_pick_does_nothing() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    assert_eq!(
        choices(&nimbra, cx),
        vec![
            TemplateChoice::None,
            TemplateChoice::Save,
            TemplateChoice::Manage
        ]
    );
    nimbra.update(cx, |n, cx| n.template_chosen(0, cx));
    cx.run_until_parked();
    assert_eq!(body(&nimbra, cx), "");
    assert!(!asking(&nimbra, cx));
}

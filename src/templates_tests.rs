//! Templates (`templates.rs`): saved from the composer, put into another message, asked for
//! a name with Return and Escape, in GPUI's test app with a server in memory, as
//! `app_tests`.

use super::app_tests::{
    OneApp, open_the_top, rewrite, sent, server_with, signed_in, signed_in_to, undo_time, wait,
    write_new,
};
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
        n.template_items(Menu::Templates, &t, cx);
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

/// Keeps a template with this subject and HTML, and starts a message to `to` with it.
fn put_into_new(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    to: &str,
    (subject, html): (&str, &str),
) {
    let id = nimbra.update(cx, |n, _| {
        n.settings
            .save_template("Report", "Untitled", subject, html)
            .unwrap()
    });
    cx.simulate_keystrokes("c");
    cx.simulate_input(to);
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.insert_template(&id, cx));
    cx.run_until_parked();
}

#[test]
fn its_variables_are_filled_in_and_the_template_keeps_them() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    nimbra.update(cx, |n, _| n.settings.accounts[0].name = "Me & Co".into());
    let written = (
        "Report {{date_iso}}",
        "<p>To {{to_email}} from {{my_name}}, {{my_email}}</p>",
    );
    let before = crate::when::now_local().format("%Y-%m-%d").to_string();
    put_into_new(&nimbra, cx, "sam@example.com", written);
    let after = crate::when::now_local().format("%Y-%m-%d").to_string();
    let subject = subject(&nimbra, cx);
    assert!(
        [before, after]
            .map(|day| format!("Report {day}"))
            .contains(&subject),
        "{subject}"
    );
    assert_eq!(
        body(&nimbra, cx),
        "To sam@example.com from Me & Co, me@example.com"
    );
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
    assert!(kept(&nimbra, cx)[0].2.contains("{{to_email}}"));
}

#[test]
fn its_recipients_are_added_to_those_there() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let id = nimbra.update(cx, |n, _| {
        let id = n
            .settings
            .save_template("Report", "Untitled", "", "<p>To {{to_email}}</p>")
            .unwrap();
        let list = |of: &[&str]| of.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        n.settings.set_template_recipients(
            &id,
            &list(&["sam@example.com", "ana@example.com"]),
            &list(&["Bob@example.com", "kim@example.com"]),
            &list(&["log@example.com", "sam@example.com"]),
        );
        id
    });
    let recipients = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, cx| {
            let c = n.compose.as_ref().expect("a composer");
            let lists = [Field::To, Field::Cc, Field::Bcc].map(|f| c.recipients(f, cx));
            (lists, c.show_cc)
        })
    };
    // Into an empty message: its own first person is the one the variables name.
    cx.simulate_keystrokes("c");
    nimbra.update(cx, |n, cx| n.insert_template(&id, cx));
    cx.run_until_parked();
    assert_eq!(body(&nimbra, cx), "To sam@example.com");
    let all = [
        "sam@example.com, ana@example.com",
        "Bob@example.com, kim@example.com",
        "log@example.com",
    ];
    assert_eq!(recipients(cx), (all.map(String::from), true));
    // Again: nobody twice.
    nimbra.update(cx, |n, cx| n.insert_template(&id, cx));
    cx.run_until_parked();
    assert_eq!(recipients(cx).0, all.map(String::from));
}

#[test]
fn its_recipients_leave_who_is_typed_already() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let id = nimbra.update(cx, |n, _| {
        let id = n
            .settings
            .save_template("Report", "Untitled", "", "<p>Hi {{to_email}}</p>")
            .unwrap();
        let to = ["team@example.com".to_string()];
        let cc = ["Bob@example.com".to_string(), "kim@example.com".into()];
        n.settings.set_template_recipients(&id, &to, &cc, &[]);
        id
    });
    cx.simulate_keystrokes("c");
    cx.simulate_input("bob@example.com");
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.insert_template(&id, cx));
    cx.run_until_parked();
    // Typed recipient is chipified first so it stays first for `{{to_email}}`.
    assert_eq!(body(&nimbra, cx), "Hi bob@example.com");
    let (to, cc) = nimbra.read_with(cx, |n, cx| {
        let c = n.compose.as_ref().expect("a composer");
        (c.recipients(Field::To, cx), c.recipients(Field::Cc, cx))
    });
    assert_eq!(
        (to.as_str(), cc.as_str()),
        ("bob@example.com, team@example.com", "kim@example.com")
    );
}

#[test]
fn t_and_number_into_open_reply_and_save_as_template_recipients() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    // T + 1 into an already-open reply adds the template's Cc/Bcc too.
    nimbra.update(cx, |n, cx| {
        let id = n.settings.templates[0].id.clone();
        n.settings.set_template_recipients(
            &id,
            &[],
            &["kim@example.com".into()],
            &["log@example.com".into()],
        );
        n.open_compose(ComposeKind::Reply, cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| reply_with_the_first(n, cx));
    cx.run_until_parked();
    let (cc, bcc) = nimbra.read_with(cx, |n, cx| {
        let c = n.compose.as_ref().expect("open reply");
        (c.recipients(Field::Cc, cx), c.recipients(Field::Bcc, cx))
    });
    assert_eq!(cc, "kim@example.com");
    assert_eq!(bcc, "log@example.com");

    // Save as template leaves recipients out on create and keeps existing ones on replace.
    let existing_name = nimbra.read_with(cx, |n, _| n.settings.templates[0].name.clone());
    for name in [existing_name, "Fresh".to_string()] {
        ask_name(&nimbra, cx);
        cx.simulate_keystrokes("secondary-a backspace");
        cx.simulate_input(&name);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
    }
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.templates[0].cc, ["kim@example.com"]);
        assert_eq!(n.settings.templates[0].bcc, ["log@example.com"]);
        let fresh = n
            .settings
            .templates
            .iter()
            .find(|t| t.name == "Fresh")
            .expect("new template saved");
        assert!(fresh.to.is_empty() && fresh.cc.is_empty() && fresh.bcc.is_empty());
    });
}

#[test]
fn a_recipient_is_called_by_the_name_in_their_mail() {
    let fake = Arc::into_inner(Fake::new("me@example.com")).expect("the only one");
    let client = nimbra_core::contacts::wrap(fake, "me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", client);
    let met = nimbra_core::mail::Met {
        from: mail::Person {
            name: "Sam <b> Hill".into(),
            address: "sam@example.com".into(),
        },
        to: Vec::new(),
        cc: Vec::new(),
        timestamp_ms: 1_000,
        sent: false,
    };
    nimbra.read_with(cx, |n, _| {
        let client = n.client_for(None).expect("a connection");
        client.contacts().expect("its contacts").learn(&[met]);
    });
    let written = ("{{to_name}}", "<p>Hi {{to_first_name}}, {{to_name}}</p>");
    put_into_new(&nimbra, cx, "sam@example.com, ana@example.com", written);
    assert_eq!(subject(&nimbra, cx), "Sam <b> Hill");
    assert_eq!(body(&nimbra, cx), "Hi Sam, Sam <b> Hill");
}

#[test]
fn a_variable_with_nothing_to_say_stays_and_is_named() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    put_into_new(&nimbra, cx, "", ("", "<p>Hi {{to_first_name}}</p>"));
    assert_eq!(body(&nimbra, cx), "Hi {{to_first_name}}");
    let notice = nimbra
        .read_with(cx, |n, _| n.notice.clone())
        .unwrap_or_default();
    assert!(notice.contains("{{to_first_name}}"), "{notice}");
}

#[test]
fn replacing_one_says_which_variables_it_loses() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    // Not yet an address, so the first stays and only the year is lost.
    let written = ("Report", "<p>{{to_email}}, {{year}}</p>");
    put_into_new(&nimbra, cx, "sam", written);
    ask_name(&nimbra, cx);
    crate::app::a11y_tests::screen_reader_on(cx);
    let tree = crate::app::a11y_tests::A11yTree::of(cx);
    tree.expect("Status", &t!("template-variables-lost", names = "{{year}}"));
}

#[test]
fn a_backup_and_the_users_own_variables() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let written = (
        "{{amount}} for {{to_name|R&D}}",
        "<p>Hi {{to_first_name|R&amp;D}}, {{amount}}</p>",
    );
    put_into_new(&nimbra, cx, "sam@example.com", written);
    assert_eq!(subject(&nimbra, cx), "{{amount}} for R&D");
    assert_eq!(body(&nimbra, cx), "Hi R&D, {{amount}}");
    // Not Nimbra's to fill in: Send asks about it instead.
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
}

/// What the reminder about variables still to fill in says, as a screen reader hears it.
fn reminded(cx: &mut gpui::VisualTestContext, names: &str) -> bool {
    let said = t!("template-variables-left", names = names);
    let tree = crate::app::a11y_tests::A11yTree::of(cx);
    tree.find("Alert", &said).is_some()
}

#[test]
fn send_asks_about_variables_still_to_fill_in() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    crate::app::a11y_tests::screen_reader_on(cx);
    // It speaks of a file too: that question comes after this one, which stays answered.
    let text = "You owe {{amount}}, see the attached invoice";
    write_new(cx, "mira@example.com", "{{ref}}", text);
    nimbra.update(cx, |n, cx| n.send_mail(cx));
    cx.run_until_parked();
    assert!(reminded(cx, "{{ref}}, {{amount}}"));

    nimbra.update(cx, |n, cx| n.send_unfilled(cx));
    cx.run_until_parked();
    assert!(!reminded(cx, "{{ref}}, {{amount}}"));
    nimbra.update(cx, |n, cx| {
        let composer = n.compose.as_mut().expect("not sent yet");
        assert!(composer.forgot.take().is_some(), "asks about the file");
        composer.attach_checked = true;
        n.send_mail(cx);
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_none()));
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake)[0].1, "{{ref}}");
}

#[test]
fn filled_in_the_reminder_goes_and_the_message_is_sent() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    crate::app::a11y_tests::screen_reader_on(cx);
    write_new(cx, "mira@example.com", "Lunch", "See you at {{ref}}");
    nimbra.update(cx, |n, cx| n.send_mail(cx));
    cx.run_until_parked();
    assert!(reminded(cx, "{{ref}}"));
    for _ in "{{ref}}".chars() {
        cx.simulate_keystrokes("backspace");
    }
    cx.simulate_input("noon");
    cx.run_until_parked();
    assert!(!reminded(cx, "{{ref}}"));
    let asks = nimbra.read_with(cx, |n, _| n.compose.as_ref().unwrap().ask_unfilled);
    assert_eq!(asks, None, "one typed later must not bring it back");
    nimbra.update(cx, |n, cx| n.send_mail(cx));
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake)[0].2, "See you at noon");
}

#[test]
fn taken_back_a_message_is_asked_about_again() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "You owe {{amount}}");
    nimbra.update(cx, |n, cx| {
        n.send_mail(cx);
        n.send_unfilled(cx);
    });
    cx.run_until_parked();
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_none()),
        "on its way"
    );
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.send_mail(cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_some()), "asks");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo * 2);
    assert!(sent(&fake).is_empty());
}

#[test]
fn asking_about_variables_leaves_the_file_to_be_asked_about() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let text = "{{amount}}, see the attached invoice";
    write_new(cx, "mira@example.com", "Lunch", text);
    nimbra.update(cx, |n, cx| {
        // Send anyway in the file's reminder, with a variable typed since.
        n.compose.as_mut().unwrap().attach_checked = true;
        n.send_mail(cx);
        n.send_unfilled(cx);
        let composer = n.compose.as_ref().expect("asks about the file");
        assert!(composer.forgot.is_some());
    });
}

#[test]
fn send_later_asks_too_and_send_anyway_keeps_its_time() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    write_new(cx, "mira@example.com", "Lunch", "You owe {{amount}}");
    let at = chrono::Utc::now().timestamp_millis() + 3_600_000;
    nimbra.update(cx, |n, cx| n.schedule_send(at, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_some()), "asks");
    nimbra.update(cx, |n, cx| n.send_unfilled(cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.compose.is_none());
        assert_eq!(
            n.scheduled.iter().map(|s| s.at_ms).collect::<Vec<_>>(),
            [at]
        );
    });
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

/// Two templates to answer with, and a conversation open.
fn answering(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let (one, nimbra, cx) = signed_in(app, server_with("me@example.com", "a"));
    nimbra.update(cx, |n, _| {
        for (name, html) in [
            ("On it", "<div>Thank you, I am on it.</div>"),
            ("2027 rates", "<div>Here are our rates.</div>"),
        ] {
            let saved = n.settings.save_template(name, "Untitled", "Unused", html);
            assert!(saved.is_ok(), "{name} is saved");
        }
    });
    open_the_top(cx);
    (one, nimbra, cx)
}

/// The window the open menu takes keys in, once T opened it.
fn listed(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> gpui::AnyWindowHandle {
    cx.simulate_keystrokes("t");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, cx| n.is_open(Menu::ReplyWith, cx)));
    nimbra
        .read_with(cx, |n, _| {
            (n.menu_window.map(Into::into)).or(n.menu_inline.as_ref().map(|m| m.2))
        })
        .expect("the templates are listed")
}

#[test]
fn t_then_a_number_writes_that_answer_and_sends_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    let menu = listed(&nimbra, cx);
    cx.cx.simulate_keystrokes(menu, "1");
    cx.run_until_parked();
    assert_eq!(body(&nimbra, cx), "Thank you, I am on it.");
    assert!(subject(&nimbra, cx).starts_with("Re:"));
    nimbra.read_with(cx, |n, _| {
        assert!(!n.menu_open());
        let composer = n.compose.as_ref().expect("a reply");
        assert!(composer.reply.is_some() && !composer.sending);
        assert!(n.answer_with.is_none());
    });
}

#[test]
fn a_number_past_the_last_template_answers_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    let menu = listed(&nimbra, cx);
    cx.cx.simulate_keystrokes(menu, "9");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_none()));
}

#[test]
fn once_a_search_is_typed_a_number_is_part_of_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    let menu = listed(&nimbra, cx);
    cx.cx.simulate_keystrokes(menu, "r 1");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_none() && n.menu_open()));
}

#[test]
fn a_template_goes_after_what_the_open_reply_says() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    nimbra.update(cx, |n, cx| {
        n.open_compose(ComposeKind::Reply, cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        rewrite(n, |_| "Hi Sam,".into(), cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        n.answer_with = Some(n.settings.templates[1].id.clone());
        n.open_compose(ComposeKind::Reply, cx);
    });
    cx.run_until_parked();
    // On a line of its own in the editor, a line apart in the plain fields.
    let rich = nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.rich));
    let gap = if rich { "\n" } else { "\n\n" };
    assert_eq!(
        body(&nimbra, cx),
        format!("Hi Sam,{gap}Here are our rates.")
    );
}

/// Picks the first template of the menu T opens, "On it".
fn reply_with_the_first(n: &mut Nimbra, cx: &mut Context<Nimbra>) {
    let t = n.theme();
    n.template_items(Menu::ReplyWith, &t, cx);
    n.reply_with(0, cx);
}

#[test]
fn a_reply_started_with_a_template_has_its_variables_filled_in() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    nimbra.update(cx, |n, cx| {
        n.settings.templates[0].html =
            "<div>Hi {{to_first_name|there}} ({{to_email}}), {{to_name}} owes {{amount}}</div>"
                .into();
        reply_with_the_first(n, cx);
    });
    cx.run_until_parked();
    // The sender's name is not known, and the amount is the user's own to fill in.
    assert_eq!(
        body(&nimbra, cx),
        "Hi there (a@example.com), {{to_name}} owes {{amount}}"
    );
    let said = t!("template-variables-missing", names = "{{to_name}}");
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), Some(said));
}

#[test]
fn a_reply_started_with_a_template_goes_to_its_recipients_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    nimbra.update(cx, |n, cx| {
        let id = n.settings.templates[0].id.clone();
        let cc = ["kim@example.com".to_string(), "a@example.com".into()];
        n.settings.set_template_recipients(&id, &[], &cc, &[]);
        reply_with_the_first(n, cx);
    });
    cx.run_until_parked();
    let (to, cc) = nimbra.read_with(cx, |n, cx| {
        let c = n.compose.as_ref().expect("a reply");
        (c.recipients(Field::To, cx), c.recipients(Field::Cc, cx))
    });
    assert_eq!(
        (to.as_str(), cc.as_str()),
        ("a@example.com", "kim@example.com")
    );
}

#[test]
fn a_template_whose_answer_could_not_open_is_not_the_next_messages() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    nimbra.update(cx, |n, cx| {
        // Its message is still on its way.
        let row = n.selected;
        let thread = n.thread_key(&n.mails[row]);
        n.mails[row].loaded = false;
        reply_with_the_first(n, cx);
        assert!(n.compose.is_none() && n.answer_on_load.is_some());
        // It comes while the command bar is open.
        n.mails[row].loaded = true;
        n.palette = true;
        n.answer_waiting(&thread, cx);
        assert!(n.compose.is_none() && n.answer_on_load.is_none());
        n.palette = false;
        n.open_compose(ComposeKind::New, cx);
    });
    cx.run_until_parked();
    assert_eq!(body(&nimbra, cx), "");
}

#[test]
fn a_template_put_into_an_open_answer_leaves_it_to_the_same_people() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = answering(&mut app);
    nimbra.update(cx, |n, _| {
        let row = n.selected;
        n.mails[row].header.cc = vec![mail::Person {
            name: String::new(),
            address: "bo@example.com".into(),
        }];
    });
    for kind in [ComposeKind::ReplyAll, ComposeKind::Forward] {
        nimbra.update(cx, |n, cx| {
            n.open_compose(kind, cx);
            let composer = n.compose.as_mut().expect("an answer");
            composer.chips[0].push("cy@example.com".into());
            let before = composer.chips.clone();
            reply_with_the_first(n, cx);
            let composer = n.compose.as_ref().expect("the same answer");
            assert!(composer.answer_kind() == Some(kind));
            assert_eq!(composer.chips, before);
        });
        cx.run_until_parked();
        assert_eq!(body(&nimbra, cx), "Thank you, I am on it.");
        nimbra.update(cx, |n, cx| n.discard_compose(cx));
        cx.run_until_parked();
    }
}

#[test]
fn answering_offers_no_saving_and_says_when_there_is_none() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let offered = nimbra.update(cx, |n, cx| {
        let t = n.theme();
        n.template_items(Menu::ReplyWith, &t, cx);
        n.template_choices.clone()
    });
    assert_eq!(offered, [TemplateChoice::None, TemplateChoice::Manage]);
}

#[test]
fn with_none_saved_t_says_how_to_make_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, server_with("me@example.com", "a"));
    open_the_top(cx);
    cx.simulate_keystrokes("t");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.notice, Some(t!("compose-templates-none-yet")));
        assert!(!n.menu_open());
    });
}

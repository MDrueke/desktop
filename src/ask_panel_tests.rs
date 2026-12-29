use super::*;
use crate::ai::loopback::{Answer, LocalAi, Loopback};
use crate::app::app_tests::signed_in;
use nimbra_core::testing::Fake;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn a_search_is_said_in_words() {
    let day = chrono::NaiveDate::from_ymd_opt(2026, 9, 22).expect("a day");
    // Written as this computer writes dates.
    let day = crate::when::day(day, crate::when::DAY_MONTH_YEAR);
    assert_eq!(
        describe("from:orange facture OR invoice after:2026-09-22 has:attachment"),
        format!("from orange, “facture” or “invoice”, since {day}, with an attachment")
    );
    assert_eq!(describe("is:unread"), "is:unread");
}

#[test]
fn a_wider_search_leaves_the_dates_then_the_words_out() {
    assert_eq!(
        wider("from:orange facture after:2026-09-22"),
        [
            ("ask-wider-dates", "from:orange facture".to_string()),
            (
                "ask-wider-words",
                "from:orange after:2026-09-22".to_string()
            ),
        ]
    );
    assert_eq!(wider("facture"), []);
}

#[test]
fn each_thing_said_has_its_emails_under_it_once() {
    let said = |answer: &str| -> Vec<(String, Vec<usize>)> {
        statements(answer, 3)
            .into_iter()
            .map(|statement| (statement.said.text, statement.from))
            .collect()
    };
    assert_eq!(
        said("**Two wait.**\n\n- Mira wants a date [e1].\n- Daniel is ready [e2, e1]\n\nBye."),
        [
            ("Two wait.".to_string(), vec![]),
            ("Mira wants a date.".to_string(), vec![0]),
            // Mira's is right above.
            ("Daniel is ready".to_string(), vec![1]),
            ("Bye.".to_string(), vec![]),
        ]
    );
    // Its email on a line of its own; a point not written yet.
    assert_eq!(
        said("Three months.\n[e3]\n-"),
        [("Three months.".to_string(), vec![2])]
    );
    assert_eq!(said("[e1]"), []);
}

#[test]
fn this_week_is_the_last_seven_days_of_every_accounts_inbox() {
    let first = chrono::Local::now().date_naive() - chrono::Days::new(6);
    let search = readable(&last_days()).expect("a search");
    assert!(search.contains("in:inbox"), "{search}");
    assert!(search.contains(&first.to_string()), "{search}");
}

/// A model that gives these answers, one a request.
fn model(answers: &'static [&'static str]) -> Loopback {
    let next = AtomicUsize::new(0);
    Loopback::start(move |_| {
        let at = next.fetch_add(1, Ordering::SeqCst);
        Answer::Stream(vec![answers.get(at).copied().unwrap_or("none left").into()])
    })
}

fn open_panel(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Entity<AskPanel> {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.toggle_ask(cx);
        nimbra.ask.panel.clone().expect("the panel is open")
    })
}

/// Waits for the last answer, which comes from a thread of its own.
fn until(panel: &Entity<AskPanel>, cx: &mut gpui::VisualTestContext, done: impl Fn(&Turn) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        if panel.read_with(cx, |panel, _| panel.turns.last().is_some_and(&done)) {
            return;
        }
        let failed = panel.read_with(cx, |panel, _| match panel.turns.last()?.state {
            TurnState::Failed(why) => Some(why),
            _ => None,
        });
        assert_eq!(failed, None);
        assert!(Instant::now() < deadline, "the answer never came");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn two_threads() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    fake
}

#[test]
fn finding_lists_the_search_and_sends_no_mail() {
    let server = model(&[r#"{"do":"find","search":"from:orange facture"}"#]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        panel.ask("la facture d'Orange".into(), None, cx)
    });
    until(&panel, cx, |turn| {
        matches!(turn.state, TurnState::Found(Some(_)))
    });
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.mailbox.base(), View::Search);
        assert_eq!(nimbra.typed_query(), "from:orange facture");
    });
    let asked = server.asked();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].body.contains("la facture d'Orange"));
    assert!(!asked[0].body.contains("Subject t1"), "no email goes");
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.past(None).count(), 1);
        assert_eq!(
            panel.past(Some("OpenAI")).count(),
            0,
            "asked here, it stays here"
        );
    });
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.settings.recent_searches.is_empty(), "nor kept");
    });
}

#[test]
fn answering_reads_what_was_found_looks_again_and_names_its_emails() {
    let server = model(&[
        r#"{"do":"answer","search":"Subject"}"#,
        "SEARCH: t2",
        "Three months [e2].",
    ]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let before = nimbra.read_with(cx, |nimbra, _| nimbra.mailbox);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("what notice?".into(), None, cx));
    until(&panel, cx, |turn| {
        matches!(turn.state, TurnState::Done(Ending::Whole))
    });
    panel.read_with(cx, |panel, _| {
        let turn = panel.turns.last().expect("a turn");
        assert_eq!(turn.answer, "Three months.");
        assert_eq!(turn.statements.len(), 1);
        assert_eq!(turn.statements[0].from, [1]);
        let searches = turn.steps.iter().filter(|s| matches!(s, Step::Searched(_)));
        assert_eq!(searches.count(), 2);
    });
    assert!(server.asked()[1].body.contains("Subject t1"));
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.mailbox, before, "the list is left alone")
    });
}

#[test]
fn stopped_a_late_answer_changes_nothing() {
    let server = Loopback::start(|_| Answer::Hang(vec!["{".into()]));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        panel.ask("the invoice".into(), None, cx);
        panel.stop(cx);
    });
    cx.run_until_parked();
    panel.read_with(cx, |panel, _| {
        assert!(matches!(panel.turns[0].state, TurnState::Stopped));
        assert!(!panel.answering());
    });
    // Closed while it looks: nothing takes the window over later.
    panel.update(cx, |panel, cx| panel.ask("again".into(), None, cx));
    panel.read_with(cx, |panel, _| assert!(panel.answering()));
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_ask(cx));
    cx.run_until_parked();
    panel.read_with(cx, |panel, _| {
        assert!(matches!(panel.turns[1].state, TurnState::Stopped));
        assert!(!panel.answering());
    });
}

#[test]
fn a_company_is_agreed_to_once_and_a_local_model_never_asks() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    assert_eq!(missing(&ai_settings::load()), None);
    ai_settings::change(|s| {
        s.provider = ai_settings::Provider::OpenAi;
        s.openai_model = "gpt".into();
        s.set_has_key(ai_settings::Provider::OpenAi, true);
        // Agreed to for a summary, which sends one conversation: not for this.
        s.acknowledged.push(ai_settings::Provider::OpenAi);
    });
    assert_eq!(
        missing(&ai_settings::load()),
        Some(Missing::Consent("OpenAI".into()))
    );
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("anything".into(), None, cx));
    panel.read_with(cx, |panel, _| assert!(panel.turns.is_empty()));
    ai_settings::change(|s| s.accept_ask_notice());
    assert_eq!(missing(&ai_settings::load()), None);
    assert!(server.asked().is_empty());
}

#[test]
fn encrypted_mail_goes_to_no_company_that_did_not_ask_for_it() {
    use nimbra_core::smime::Encryption;
    let work = |local: bool| {
        let (say, _) = mpsc::unbounded();
        let mut settings = ai_settings::Settings::default();
        if !local {
            settings.provider = ai_settings::Provider::OpenAi;
        }
        let email = |subject: &str, encryption| {
            let mut mail = Mail::from(Row {
                subject: subject.into(),
                ..Row::default()
            });
            mail.header.security.encryption = encryption;
            mail
        };
        Work {
            question: String::new(),
            past: Vec::new(),
            start: Start::default(),
            open: None,
            place: Place::Sample(vec![
                email("Lease one", Encryption::None),
                email("Lease two", Encryption::Decrypted),
            ]),
            settings,
            sealed: false,
            cancel: Cancel::new(),
            say,
        }
    };
    let read = |local: bool| {
        let mut mails = Mails::default();
        let work = work(local);
        work.gather("lease", &mut mails).expect("mail");
        // A search's words go to the mail's servers: none once such an email was read.
        let kept = work.kept_from_searches(&mails.read);
        (mails.read.len(), mails.sealed.len(), kept)
    };
    assert_eq!((read(true), read(false)), ((2, 0, true), (1, 1, false)));
}

#[test]
fn a_provider_picked_since_is_asked_about_before_anything_goes_to_it() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.read_with(cx, |panel, _| assert_eq!(panel.missing, None));
    let pick = |provider: ai_settings::Provider| {
        ai_settings::change(|s| {
            s.provider = provider;
            s.openai_model = "gpt".into();
            s.anthropic_model = "claude".into();
            s.set_has_key(provider, true);
        });
    };
    // Nothing tells the panel.
    pick(ai_settings::Provider::OpenAi);
    cx.simulate_input("anything");
    panel.update_in(cx, |panel, window, cx| {
        panel.ask_typed(cx);
        assert!(panel.turns.is_empty());
        assert_eq!(panel.prompt.read(cx).text(), "anything", "still there");
        assert_eq!(panel.missing, Some(Missing::Consent("OpenAI".into())));
        pick(ai_settings::Provider::Anthropic);
        panel.allow(window, cx);
        assert!(panel.turns.is_empty());
        assert_eq!(panel.missing, Some(Missing::Consent("Anthropic".into())));
    });
    assert!(ai_settings::load().ask_acknowledged.is_empty());
}

#[test]
fn a_reply_is_never_opened_on_another_email_than_the_one_it_was_asked_for() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    let open = |row: usize, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open(row);
            nimbra.open_selected(cx);
        });
        cx.run_until_parked();
        nimbra
            .read_with(cx, |nimbra, _| nimbra.ask_open_key())
            .expect("an open email")
    };
    let (first, second) = (open(0, cx), open(1, cx));
    assert_ne!(first, second);
    let ask = |cx: &mut gpui::VisualTestContext| {
        panel.update(cx, |panel, cx| {
            panel.ask("say yes".into(), Some(Plan::Reply("yes".into())), cx)
        });
    };
    ask(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open(0);
        nimbra.open_selected(cx);
    });
    until(&panel, cx, |turn| !turn.working());
    panel.read_with(cx, |panel, _| {
        assert!(matches!(panel.turns[0].state, TurnState::Stopped))
    });
    nimbra.read_with(cx, |nimbra, _| assert!(nimbra.compose.is_none()));
    ask(cx);
    until(&panel, cx, |turn| !turn.working());
    panel.read_with(cx, |panel, _| {
        assert!(matches!(panel.turns[1].state, TurnState::Replying(true)))
    });
}

#[test]
fn each_space_has_its_own_conversation() {
    let server = Loopback::start(|_| Answer::Hang(vec!["{".into()]));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        let work = panel.space.clone();
        assert_eq!(work.len(), 1);
        panel.ask("the salary?".into(), None, cx);
        panel.follow_space(vec!["home".into()], cx);
        assert!(panel.turns.is_empty() && !panel.answering());
        assert_eq!(panel.past(None).count(), 0);
        panel.follow_space(work, cx);
        assert_eq!(panel.turns[0].question, "the salary?");
        assert!(matches!(panel.turns[0].state, TurnState::Stopped));
    });
}

#[test]
fn a_person_is_searched_by_name_and_said_as_one() {
    assert_eq!(
        readable("with:paul OR lease -with:\"Ana Roy\" with:bo@example.com").as_deref(),
        Ok("from:paul OR to:paul OR lease -from:\"Ana Roy\" -to:\"Ana Roy\" with:bo@example.com")
    );
    let search = readable("with:paul notice").expect("a search");
    assert_eq!(describe(&search), "with paul, \u{201c}notice\u{201d}");
    assert_eq!(describe("from:paul OR to:ana"), "from paul or to ana");
}

#[test]
fn what_is_offered_as_a_search_never_reads_mail() {
    let server = model(&[r#"{"do":"answer","search":"invoice"}"#]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        panel.ask("invoices".into(), Some(Plan::Find(String::new())), cx)
    });
    until(&panel, cx, |turn| {
        matches!(turn.state, TurnState::Found(Some(_)))
    });
    assert_eq!(server.asked().len(), 1);
}

#[test]
fn tab_goes_from_the_field_through_what_can_be_pressed_and_back() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    cx.run_until_parked();
    let typing = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| {
            panel
                .read(cx)
                .prompt
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        })
    };
    let on = |id: &'static str, cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| panel.read(cx).stops.is_on(id, window))
    };
    assert!(typing(cx));
    cx.simulate_keystrokes("shift-tab");
    assert!(
        on("ask-suggest-find", cx),
        "the last one, nearest the field"
    );
    cx.simulate_keystrokes("tab");
    assert!(typing(cx), "past the last, back to the field");
    cx.simulate_keystrokes("shift-tab shift-tab");
    assert!(on("ask-suggest-week", cx));
    // Pressed: asked, and the field has the keys for what comes next.
    cx.simulate_keystrokes("enter");
    let keystroke = gpui::Keystroke::parse("enter").expect("a key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    assert!(typing(cx));
    panel.read_with(cx, |panel, _| assert_eq!(panel.turns.len(), 1));
}

#[test]
fn a_screen_reader_is_told_the_answer_and_each_part_has_its_name() {
    use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let server = model(&[
        r#"{"do":"answer","search":"Subject"}"#,
        "Three months [e2].",
    ]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    screen_reader_on(cx);
    let panel = open_panel(&nimbra, cx);
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Complementary", "Ask");
    tree.expect("Button", "Find last month\u{2019}s invoices");
    assert!(tree.expect("Button", "Ask").disabled(), "nothing typed");
    panel.update(cx, |panel, cx| panel.ask("what notice?".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Done(_)));
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Status", "Three months.");
    assert_eq!(
        tree.expect("Button", "2 emails read by the AI").expanded(),
        Some(false)
    );
}

#[test]
fn return_asks_and_shift_return_starts_a_line() {
    let server = Loopback::start(|_| Answer::Hang(vec!["{".into()]));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    cx.run_until_parked();
    cx.simulate_input("one");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("two");
    panel.read_with(cx, |panel, cx| {
        assert_eq!(panel.prompt.read(cx).text(), "one\ntwo");
        assert!(panel.turns.is_empty());
    });
    cx.simulate_keystrokes("enter");
    panel.read_with(cx, |panel, cx| {
        assert_eq!(panel.turns[0].question, "one\ntwo");
        assert_eq!(panel.prompt.read(cx).text(), "");
    });
}

#[test]
fn in_a_small_window_the_sidebar_makes_room_and_comes_back() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let sidebar = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_open)
    };
    let (width, height) = crate::ui::MIN_WINDOW;
    cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
    assert!(sidebar(cx), "room for all without the panel");
    open_panel(&nimbra, cx);
    assert!(!sidebar(cx));
    // Brought back by hand, it stays.
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_sidebar(cx));
    assert!(sidebar(cx));
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_ask(cx));
    assert!(sidebar(cx));
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_ask(cx));
    assert!(!sidebar(cx));
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_ask(cx));
    assert!(sidebar(cx), "back once the panel is closed");
    cx.simulate_resize(gpui::size(gpui::px(1480.), gpui::px(height)));
    open_panel(&nimbra, cx);
    assert!(sidebar(cx), "a large window has room for both");
}

#[test]
fn stopped_while_it_thinks_it_still_says_what_the_model_was_given() {
    let server = Loopback::start({
        let next = AtomicUsize::new(0);
        move |_| match next.fetch_add(1, Ordering::SeqCst) {
            0 => Answer::Stream(vec![r#"{"do":"answer","search":"Subject"}"#.into()]),
            _ => Answer::Hang(vec![String::new()]),
        }
    });
    use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    screen_reader_on(cx);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("what notice?".into(), None, cx));
    until(&panel, cx, |turn| turn.handed);
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Heading", "what notice?");
    tree.expect("Status", "Thinking\u{2026}");
    panel.update(cx, |panel, cx| panel.stop(cx));
    redraw(cx);
    A11yTree::of(cx).expect("Button", "2 emails read by the AI");
}

#[test]
fn what_was_searched_can_be_seen_when_nothing_was_found() {
    use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let server = model(&[
        r#"{"do":"answer","search":"hotel"}"#,
        "No email talks about it.",
    ]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let _ai = LocalAi::on(&server);
    screen_reader_on(cx);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("which hotel?".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Done(_)));
    redraw(cx);
    let line = A11yTree::of(cx);
    let line = line.expect("Button", "No email read by the AI");
    assert_eq!(line.expanded(), Some(false), "it unfolds to the search");
}

/// What the buttons over the field say.
fn next(panel: &Entity<AskPanel>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    panel.read_with(cx, |panel, _| {
        let next = panel.next();
        next.iter().map(|offer| offer.words().to_string()).collect()
    })
}

fn press_next(panel: &Entity<AskPanel>, words: &str, cx: &mut gpui::VisualTestContext) {
    panel.update(cx, |panel, cx| {
        let next = panel.next();
        let offer = next.into_iter().find(|offer| offer.words() == words);
        panel.take(offer.expect("a button"), cx);
    });
}

#[test]
fn what_was_found_and_not_read_is_said_and_can_be_read_next() {
    let server = model(&[
        r#"{"do":"answer","search":"Subject"}"#,
        "60 \u{20ac} [e1].",
        "105 \u{20ac} [e7].",
    ]);
    let fake = Fake::new("me@example.com");
    for n in 1..=7 {
        fake.add(Fake::thread(&format!("t{n}"), &["INBOX"], 1_000 * n));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("how much?".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Done(_)));
    let found = |cx: &mut gpui::VisualTestContext| {
        panel.read_with(cx, |panel, _| {
            let mails = &panel.turns.last().expect("a turn").mails;
            (mails.read.len(), mails.found())
        })
    };
    assert_eq!(found(cx), (4, Some((7, false))));
    let asked = &server.asked()[1].body;
    assert!(asked.contains("You have 4 of the 7 emails found."));
    assert!(asked.contains("Subject t7") && !asked.contains("Subject t3"));
    assert_eq!(next(&panel, cx)[0], "Read 3 more");
    press_next(&panel, "Read 3 more", cx);
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Done(_)));
    assert_eq!(found(cx), (7, None));
    // The same question, with all of it, and nothing searched again.
    let asked = &server.asked()[2].body;
    assert!(asked.contains("Question: how much?") && !asked.contains("Read 3 more"));
    assert!(asked.contains("Subject t7") && asked.contains("Subject t1"));
    assert!(!asked.contains("emails found."));
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.turns[1].question, "Read 3 more");
        assert_eq!(panel.turns[1].past().question, "how much?");
    });
}

#[test]
fn the_questions_offered_are_asked_with_a_click_and_never_part_of_the_answer() {
    let server = model(&[
        r#"{"do":"answer","search":"Subject"}"#,
        "On the 9th [e1].\nNEXT: Who decided? | Where?",
        r#"{"do":"find","search":"t2"}"#,
    ]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("when?".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Done(_)));
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.turns[0].answer, "On the 9th.");
        assert_eq!(panel.turns[0].statements.len(), 1);
    });
    let offered = next(&panel, cx);
    assert!(offered.ends_with(&["Who decided?".into(), "Where?".into()]));
    press_next(&panel, "Who decided?", cx);
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Found(_)));
    // Planned with the question before it and its search.
    let asked = &server.asked()[2].body;
    assert!(asked.contains("Earlier question: when?") && asked.contains("Its search: Subject"));
}

#[test]
fn a_reply_to_someone_opens_their_newest_email_first() {
    let server = model(&[r#"{"do":"reply","search":"t2","say":"the 9th is fine"}"#]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        panel.ask("tell them the 9th is fine".into(), None, cx)
    });
    until(&panel, cx, |turn| {
        matches!(turn.state, TurnState::Replying(true))
    });
    panel.read_with(cx, |panel, _| {
        let to = panel.turns[0].to.clone();
        assert_eq!(to.as_deref(), Some("t2@example.com"));
    });
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.compose.is_some());
        let open = nimbra.ask_open().expect("an email");
        assert_eq!(open.id.as_deref(), Some("t2"));
    });
    // Nor over what is being written.
    panel.update(cx, |panel, cx| {
        let to = panel.turns[0].mails.read[0].clone();
        panel.push(
            Turn::new("again".into(), Start::default(), TurnState::Stopped),
            cx,
        );
        panel.reply_to(to, String::new(), None, cx);
        assert!(matches!(panel.turns[1].state, TurnState::Replying(false)));
    });
}

#[test]
fn an_archived_email_opens_from_the_answer_and_can_be_replied_to() {
    let server = model(&[r#"{"do":"reply","search":"old","say":"yes"}"#]);
    let fake = two_threads();
    fake.add(Fake::thread("old", &[], 500));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("tell old yes".into(), None, cx));
    until(&panel, cx, |turn| {
        matches!(turn.state, TurnState::Replying(true))
    });
    nimbra.read_with(cx, |nimbra, _| {
        let open = nimbra.ask_open().expect("an email");
        assert_eq!(open.id.as_deref(), Some("old"));
    });
}

/// The Subscriptions page is over the conversation: it isn't what a question is about, and
/// what the panel opens or finds takes the page's place.
#[test]
fn the_subscriptions_page_gives_way_to_what_the_panel_shows() {
    let server = model(&[r#"{"do":"find","search":"old"}"#]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        let mail = nimbra.mails[0].clone();
        nimbra.show_subscriptions(cx);
        assert!(nimbra.subscriptions.is_open() && nimbra.ask_open().is_none());
        nimbra.ask_show(&mail, None, cx);
        assert!(!nimbra.subscriptions.is_open());
        nimbra.show_subscriptions(cx);
        assert!(nimbra.subscriptions.is_open());
    });
    panel.update(cx, |panel, cx| panel.ask("old one".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Found(_)));
    nimbra.read_with(cx, |nimbra, _| assert!(!nimbra.subscriptions.is_open()));
}

/// The sample's messages to be sent later are listed with its mail, dated ahead of it all.
#[test]
fn what_is_still_to_be_sent_is_not_mail_to_answer_from() {
    let server = model(&[r#"{"do":"reply","search":"mira","say":"yes"}"#]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = crate::app::app_tests::open(&mut app);
    let _ai = LocalAi::on(&server);
    let later = |mail: &Mail| mail.id.as_deref().is_some_and(scheduled_row);
    nimbra.read_with(cx, |nimbra, _| assert!(nimbra.mails.iter().any(later)));
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("tell Mira yes".into(), None, cx));
    until(&panel, cx, |turn| {
        matches!(turn.state, TurnState::Replying(true))
    });
    panel.read_with(cx, |panel, _| {
        let read = &panel.turns[0].mails.read;
        assert!(!read.is_empty() && !read.iter().any(later));
    });
}

#[test]
fn encrypted_mail_left_out_is_said_and_can_be_opened() {
    use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    screen_reader_on(cx);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        let mail = Mail::from(Row {
            sender: "Ana Roy".into(),
            subject: "Lease".into(),
            ..Row::default()
        });
        let state = TurnState::Done(Ending::Whole);
        let mut turn = Turn::new("which rent?".into(), Start::default(), state);
        turn.company = Some("Anthropic".into());
        turn.mails.sealed = vec![mail];
        panel.push(turn, cx);
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect(
        "Note",
        "An email found is encrypted: it was not sent to Anthropic. The answer may be incomplete.",
    );
    tree.expect("Button", "Ana Roy, Lease");
}

#[test]
fn only_a_person_is_offered_a_reply() {
    let mail = |address: &str, labels: &[&str]| {
        let mut mail = Mail::from(Row {
            sender: "Ana Roy".into(),
            labels: labels.iter().map(|label| label.to_string()).collect(),
            ..Row::default()
        });
        mail.header.from.address = address.into();
        mail
    };
    assert!(answerable(&mail("ana@example.com", &["INBOX"])));
    assert!(answerable(&mail("ana@example.com", &["CATEGORY_PERSONAL"])));
    assert!(!answerable(&mail("no-reply@example.com", &["INBOX"])));
    assert!(!answerable(&mail("ana@example.com", &["CATEGORY_UPDATES"])));
}

/// Work on nothing asked yet, over the sample `mails`.
fn work(
    settings: ai_settings::Settings,
    mails: Vec<Mail>,
) -> (Work, mpsc::UnboundedReceiver<Said>) {
    let (say, heard) = mpsc::unbounded();
    let work = Work {
        question: "how much?".into(),
        past: Vec::new(),
        start: Start::default(),
        open: None,
        place: Place::Sample(mails),
        settings,
        sealed: false,
        cancel: Cancel::new(),
        say,
    };
    (work, heard)
}

fn from_a_company() -> ai_settings::Settings {
    ai_settings::Settings {
        provider: ai_settings::Provider::OpenAi,
        ..Default::default()
    }
}

fn email(subject: &str, encrypted: bool) -> Mail {
    use nimbra_core::smime::Encryption;
    let mut mail = Mail::from(Row {
        subject: subject.into(),
        ..Row::default()
    });
    if encrypted {
        mail.header.security.encryption = Encryption::Decrypted;
    }
    mail
}

/// Read by a model here, then "Try again" with a company picked since: it stays here.
#[test]
fn encrypted_mail_read_before_is_kept_from_a_company_picked_since() {
    let mut mails = Mails {
        read: vec![email("Lease", false), email("Salary", true)],
        ..Mails::default()
    };
    mails.keep_sealed();
    let subjects = |mails: &[Mail]| -> Vec<String> {
        mails.iter().map(|mail| mail.subject.to_string()).collect()
    };
    assert_eq!(subjects(&mails.read), ["Lease"]);
    assert_eq!(subjects(&mails.sealed), ["Salary"]);
}

/// The open email too: nothing is asked at all, and the panel says it was kept.
#[test]
fn an_encrypted_email_that_is_open_goes_to_no_company() {
    let (work, mut heard) = work(from_a_company(), Vec::new());
    let mails = Mails {
        read: vec![email("Salary", true)],
        ..Mails::default()
    };
    let over = work.answered(mails, Vec::new(), None);
    assert!(matches!(over, Ok(Ending::Whole)));
    let Ok(Said::Read(mails, may_offer)) = heard.try_recv() else {
        panic!("what was read");
    };
    assert_eq!((mails.read.len(), mails.sealed.len()), (0, 1));
    assert!(!may_offer);
}

#[test]
fn questions_offered_after_encrypted_mail_are_left_out() {
    let offers = |may_offer: bool| {
        let state = TurnState::Working {
            _stop: StopOnDrop(Cancel::new()),
        };
        let mut turn = Turn::new("rent?".into(), Start::default(), state);
        turn.hear(Said::Read(Mails::default(), may_offer));
        turn.hear(Said::Text("900.\nNEXT: Since when?".into()));
        assert_eq!(turn.answer.trim(), "900.");
        turn.offers.len()
    };
    assert_eq!((offers(true), offers(false)), (1, 0));
}

#[test]
fn a_question_never_reads_more_than_its_most_and_counts_what_is_left() {
    let mails = (0..60)
        .map(|n| {
            let mut mail = email(if n % 2 == 0 { "rent" } else { "lease" }, false);
            mail.timestamp_ms = 1_000 * n;
            mail
        })
        .collect();
    let (work, _heard) = work(from_a_company(), mails);
    let mut mails = Mails::default();
    work.gather("rent", &mut mails).expect("mail");
    assert_eq!((mails.read.len(), mails.count()), (8, 30));
    // Another search adds to what the first one found.
    work.gather("lease", &mut mails).expect("mail");
    assert_eq!((mails.read.len(), mails.count()), (16, 60));
    for _ in 0..4 {
        work.gather("lease", &mut mails).expect("mail");
    }
    assert_eq!((mails.read.len(), mails.count()), (32, 60));
}

#[test]
fn a_reply_goes_to_who_was_named_not_to_who_wrote_last() {
    let mut mail = email("Lease", false);
    mail.header.from.name = "Bo Lind".into();
    mail.header.from.address = "bo@example.com".into();
    let mut ana = nimbra_core::listing::Earlier {
        sender: "Ana Roy".into(),
        ..Default::default()
    };
    ana.header.from.name = "Ana Roy".into();
    ana.header.from.address = "ana@example.com".into();
    mail.earlier = vec![ana].into();
    assert_eq!(written_by(&mail, "from:aná"), To::Earlier(0));
    assert_eq!(written_by(&mail, "from:\"bo lind\""), To::Latest);
    assert_eq!(written_by(&mail, "lease"), To::Latest);
    assert_eq!(written_by(&mail, "from:mira"), To::Nobody);
    mail.earlier = Default::default();
    assert_eq!(written_by(&mail, "from:mira"), To::Latest, "only them");
}

#[test]
fn messages_set_aside_in_trash_or_spam_are_not_read() {
    let mut mail = email("Lease", false);
    mail.header.message_id = "<lease@example.com>".into();
    mail.aside = vec![nimbra_core::listing::Earlier::default()].into();
    assert_eq!(Thread::from_row(&mail).messages.len(), 2);
    assert_eq!(Thread::from_shown(&mail).messages.len(), 1);
}

#[test]
fn mail_from_a_blocked_sender_is_not_read() {
    let server = model(&[
        r#"{"do":"answer","search":"Subject"}"#,
        "Three months [e1].",
    ]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    nimbra.read_with(cx, |nimbra, _| {
        let store = nimbra.store.as_ref().expect("a store");
        assert!(crate::blocking::set(store, "t1@example.com", true).expect("kept"));
    });
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| panel.ask("what notice?".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Done(_)));
    let asked = &server.asked()[1].body;
    assert!(asked.contains("Subject t2") && !asked.contains("Subject t1"));
}

#[test]
fn a_question_one_company_wrote_goes_to_no_other() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    panel.update(cx, |panel, cx| {
        let start = Start {
            offered: true,
            ..Start::default()
        };
        let mut turn = Turn::new("Is it the 900 rent?".into(), start, TurnState::Stopped);
        turn.company = Some("Anthropic".into());
        panel.push(turn, cx);
        assert!(!panel.can_ask_again());
        panel.again(cx);
        assert_eq!(panel.turns.len(), 1, "still there");
        assert!(matches!(panel.turns[0].state, TurnState::Stopped));
        panel.turns[0].start.offered = false;
        assert!(panel.can_ask_again(), "the user's own can go to any");
    });
    assert!(server.asked().is_empty());
}

#[test]
fn a_hidden_list_stays_hidden_once_the_panel_is_closed() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let (width, height) = crate::ui::MIN_WINDOW;
    cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.toggle_list(cx);
        assert!(!nimbra.list_open);
    });
    open_panel(&nimbra, cx);
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.narrow.no_split, "the panel takes the split's room");
        nimbra.toggle_ask(cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        assert!(!nimbra.narrow.no_split && !nimbra.list_open);
    });
}

/// Beside an open conversation, it slides away as it was drawn, and back in with the panel
/// closing.
#[test]
fn the_list_slides_away_for_the_panel_and_back() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let (width, height) = crate::ui::MIN_WINDOW;
    cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open(0);
        nimbra.open_selected(cx);
    });
    cx.run_until_parked();
    let (beside, gen_before) = nimbra.read_with(cx, |n, _| {
        assert!(n.list_open && !n.no_split() && n.list_toggled.is_none());
        (n.list_shown(), n.list_gen)
    });
    // As the system animates it: the slide's start is the panel's.
    let toggle = |cx: &mut gpui::VisualTestContext| {
        let at = Instant::now() + Duration::from_secs(600);
        nimbra.update(cx, |n, cx| {
            n.toggle_ask(cx);
            n.ask.toggled = Some(at);
        });
        cx.run_until_parked();
        at
    };
    let at = toggle(cx);
    nimbra.read_with(cx, |n, _| {
        assert!(n.no_split() && !n.list_open);
        assert_eq!(n.list_toggled, Some(at), "in step with the panel");
        assert_eq!(n.list_shown(), beside, "no jump as it starts");
        assert_eq!(n.list_gen, gen_before + 1);
    });
    // The conversation is laid out once, as wide as it ends up.
    let sliding = nimbra.read_with(cx, |n, _| n.reader_w());
    nimbra.update(cx, |n, _| {
        let slides = (n.list_toggled.take(), n.sidebar_toggled.take());
        assert_eq!(n.reader_w(), sliding);
        assert!(sliding >= list::READER_MIN, "{sliding}");
        (n.list_toggled, n.sidebar_toggled) = slides;
    });
    let at = toggle(cx);
    nimbra.read_with(cx, |n, _| {
        assert!(n.list_open && !n.no_split());
        assert_eq!(n.list_toggled, Some(at));
        assert_eq!(n.list_shown(), beside);
    });
    // With less motion, at once.
    nimbra.update(cx, |n, cx| {
        n.toggle_ask(cx);
        n.ask.toggled = None;
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(!n.list_open && n.list_toggled.is_none()));
}

/// The list opened while the panel is there is not taken away with it.
#[test]
fn what_the_panel_found_stays_listed_once_it_is_closed() {
    let server = model(&[r#"{"do":"find","search":"Subject"}"#]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let (width, height) = crate::ui::MIN_WINDOW;
    cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open(0);
        nimbra.open_selected(cx);
        nimbra.toggle_list(cx);
    });
    let panel = open_panel(&nimbra, cx);
    cx.run_until_parked();
    panel.update(cx, |panel, cx| panel.ask("mine".into(), None, cx));
    until(&panel, cx, |turn| matches!(turn.state, TurnState::Found(_)));
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.list_fills());
        nimbra.toggle_ask(cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| assert!(nimbra.list_open));
}

/// Replies go to its Reply-To, and that is who the panel says.
#[test]
fn a_reply_says_the_address_it_goes_to_and_gives_up_on_mail_that_does_not_load() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    let panel = open_panel(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open(0);
        nimbra.open_selected(cx);
    });
    cx.run_until_parked();
    let mail = nimbra.read_with(cx, |nimbra, _| nimbra.mails[0].clone());
    panel.update(cx, |panel, cx| {
        let state = TurnState::Opening {
            mail: Box::new(mail.clone()),
            over: None,
            intent: String::new(),
            from: None,
        };
        panel.push(Turn::new("yes".into(), Start::default(), state), cx);
    });
    nimbra.update(cx, |nimbra, cx| {
        let key = nimbra.thread_key(&nimbra.mails[0]);
        nimbra.mails[0].loaded = false;
        nimbra.body_failed.insert(key);
        cx.notify();
    });
    cx.run_until_parked();
    panel.read_with(cx, |panel, _| {
        assert!(matches!(panel.turns[0].state, TurnState::Stopped));
    });
    nimbra.update(cx, |nimbra, cx| {
        let mut other = nimbra.mails[0].header.from.clone();
        other.address = "elsewhere@example.net".into();
        nimbra.mails[0].header.reply_to = Some(other);
        nimbra.mails[0].loaded = true;
        nimbra.body_failed.clear();
        let Answered::Open(to) = nimbra.ask_reply(String::new(), None, cx) else {
            panic!("a reply");
        };
        assert!(to.contains("elsewhere@example.net"), "{to}");
    });
}

#[test]
fn the_panel_does_not_open_behind_a_dialog() {
    let server = model(&[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, two_threads());
    let _ai = LocalAi::on(&server);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.confirm = Some(super::super::Ask::DeleteForever(Vec::new()));
        nimbra.toggle_ask(cx);
        assert!(!nimbra.ask.open);
        nimbra.confirm = None;
        nimbra.toggle_ask(cx);
        assert!(nimbra.ask.open);
    });
}

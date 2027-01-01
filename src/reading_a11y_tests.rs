//! The reading pane as a screen reader is handed it (`tasks/desktop/accessibility.md`): the
//! subject as the heading, the toolbar's labelled buttons, each message an article with its
//! sender and its text, and the same in a message's own window.

use super::*;
use crate::app::a11y_tests::{A11yTree, launched_accessible, press, redraw, screen_reader_on};
use crate::app::app_tests::open_the_top;

/// The app on one thread (`t1`, from "Sender t1"), opened in the reader, a screen reader on.
fn reading(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let (one, nimbra, cx) = launched_accessible(app);
    open_the_top(cx);
    redraw(cx);
    (one, nimbra, cx)
}

#[test]
fn the_reader_reads_as_a_document_under_its_subject() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = reading(&mut app);
    let tree = A11yTree::of(cx);
    let reader = tree.expect("Main", &t!("settings-reading-pane"));
    let inside = tree.descendants(&reader);

    // The subject: the one heading at level 1.
    let subject = nimbra.read_with(cx, |n, _| n.mails[n.selected].shown_subject());
    let heading = tree.expect("Heading", &subject);
    assert_eq!(heading.level(), Some(1));
    assert!(
        inside.iter().any(|n| n.key == heading.key),
        "{}",
        tree.dump()
    );

    // The message: an article named by its sender and when it came.
    let (said, text) = nimbra.read_with(cx, |n, _| {
        let m = &n.mails[n.selected];
        let blocks = n.latest_blocks(m);
        (
            t!(
                "reading-message-a11y",
                sender = n.latest_from(m),
                when = m.latest_time()
            ),
            blocks.first().map(|b| b.text.clone()),
        )
    });
    let article = tree.expect("Article", &said);
    let message = tree.descendants(&article);
    // Its header: from whom, and to whom.
    let from = message
        .iter()
        .find(|n| {
            n.role() == "Group"
                && n.element_id()
                    .is_some_and(|id| id.contains("\"header-row\""))
        })
        .unwrap_or_else(|| panic!("the header in the article:\n{}", tree.dump()));
    assert!(
        from.label().is_some_and(|l| l.contains("Sender t1")),
        "{:?}",
        from.label()
    );
    // Its reply buttons.
    for label in [
        t!("reading-reply-to-message"),
        t!("reading-forward-message"),
        t!("reading-message-actions"),
    ] {
        assert!(
            message
                .iter()
                .any(|n| n.role() == "Button" && n.label() == Some(&label)),
            "no {label} in the message:\n{}",
            tree.dump()
        );
    }
    // Its text, as the reader draws it.
    let text = text.expect("the message has text");
    let body = tree.expect("Group", &t!("reading-print-message"));
    assert!(
        tree.descendants(&body)
            .iter()
            .any(|n| n.role() == "Label" && n.value() == Some(text.as_str())),
        "the message's text {text:?} in its body:\n{}",
        tree.dump()
    );
}

#[test]
fn the_reading_toolbar_is_a_toolbar_of_named_buttons_with_their_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = reading(&mut app);
    let tree = A11yTree::of(cx);
    let toolbar = tree.expect("Toolbar", &t!("actions-menu-conversation-a11y"));
    let buttons: Vec<_> = tree
        .descendants(&toolbar)
        .into_iter()
        .filter(|n| n.role() == "Button")
        .collect();
    let named = |label: &str| {
        buttons
            .iter()
            .find(|n| n.label() == Some(label))
            .unwrap_or_else(|| panic!("no {label} in the toolbar:\n{}", tree.dump()))
            .clone()
    };
    let done = named(&t!("reading-mark-done"));
    assert_eq!(
        done.keyboard_shortcut(),
        Some(crate::shortcuts::shown(&crate::shortcuts::label("mark-done")).as_str())
    );
    assert!(done.actions().contains(&"Click"), "{:?}", done.actions());
    named(&t!("reading-move-to-trash"));
    named(&t!("reading-snooze"));
    named(&t!("reading-star"));
    assert_eq!(
        named(&t!("reading-move-to")).keyboard_shortcut(),
        Some(crate::shortcuts::shown(&crate::shortcuts::label("move-to")).as_str())
    );
    // One conversation: nothing before it or after it.
    assert!(named(&t!("reading-previous-thread")).disabled());
    assert!(named(&t!("reading-next-thread")).disabled());
    assert!(!done.disabled());
    let more = named(&t!("reading-more-actions"));
    assert_eq!(more.expanded(), Some(false));
    assert_eq!(
        more.element_id().as_deref(),
        Some("more"),
        "the More button keeps its id"
    );
}

/// Reply, Reply all and Forward say their keys, the ones the user chose, and only on the
/// latest message, the one those keys answer.
#[test]
fn the_answers_of_the_latest_message_say_their_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = reading(&mut app);
    let person = |name: &str| nimbra_core::mail::Person {
        name: name.into(),
        address: format!("{}@example.com", name.to_lowercase()),
    };
    nimbra.update(cx, |n, cx| {
        let i = n.selected;
        let mail = &mut n.mails[i];
        mail.header.cc = vec![person("Ana"), person("Ben")];
        mail.earlier = vec![nimbra_core::listing::Earlier {
            header: mail.header.clone(),
            expanded: true,
            ..Default::default()
        }]
        .into();
        cx.notify();
    });
    let keys = |cx: &mut gpui::VisualTestContext, label: &str| {
        redraw(cx);
        let tree = A11yTree::of(cx);
        let main = tree.expect("Main", &t!("settings-reading-pane"));
        let mut keys: Vec<Option<String>> = tree
            .descendants(&main)
            .iter()
            .filter(|n| n.role() == "Button" && n.label() == Some(label))
            .map(|n| n.keyboard_shortcut().map(str::to_string))
            .collect();
        keys.sort();
        keys
    };
    for (label, id) in [
        (t!("reading-reply-to-message"), "reply"),
        (t!("reading-reply-all-to-message"), "reply-all"),
        (t!("reading-forward-message"), "forward-message"),
    ] {
        let key = crate::shortcuts::shown(&crate::shortcuts::label(id));
        assert!(!key.is_empty());
        assert_eq!(keys(cx, &label), [None, Some(key)], "{id}");
    }

    let chosen = |keys: &[&str]| {
        let keys = keys.iter().map(|k| k.to_string()).collect();
        crate::shortcuts::set_current([("reply-all".to_string(), keys)].into());
    };
    chosen(&["y"]);
    let label = t!("reading-reply-all-to-message");
    assert_eq!(keys(cx, &label), [None, Some("Y".to_string())]);
    chosen(&[]);
    assert_eq!(keys(cx, &label), [None, None], "no key left to show");
}

#[test]
fn a_message_s_text_is_told_block_by_block_with_its_links() {
    let blocks = rich::from_html(
        "<h2>Plans</h2><p>See <a href=\"https://example.com/a\">the agenda</a> first.</p>\
         <ul><li>Coffee</li></ul><img src=\"https://example.com/x.png\" alt=\"Map\"><hr>",
    );
    let said: Vec<(gpui::Role, String, Option<usize>, Option<String>)> = spoken(&blocks)
        .into_iter()
        .map(|s| {
            (
                s.role,
                s.text.to_string(),
                s.level,
                s.url.map(|u| u.to_string()),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (gpui::Role::Heading, "Plans".into(), Some(3), None),
            (
                gpui::Role::Label,
                "See the agenda first.".into(),
                None,
                None
            ),
            (
                gpui::Role::Link,
                "the agenda".into(),
                None,
                Some("https://example.com/a".into())
            ),
            (gpui::Role::Label, "• Coffee".into(), None, None),
            (gpui::Role::Image, "Map".into(), None, None),
        ]
    );
}

#[test]
fn a_message_in_its_own_window_reads_as_the_reader_does() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = reading(&mut app);
    cx.simulate_keystrokes("o");
    cx.run_until_parked();
    let handle = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("the thread opens in a window of its own");
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &cx.cx);
    screen_reader_on(&mut window);
    let tree = A11yTree::of(&mut window);
    let subject = nimbra.read_with(cx, |n, _| {
        n.mails
            .iter()
            .find(|m| m.id.as_deref() == Some("t1"))
            .map(Mail::shown_subject)
            .unwrap_or_default()
    });
    let main = tree.expect("Main", &subject);
    let inside = tree.descendants(&main);
    assert!(
        inside
            .iter()
            .any(|n| n.role() == "Heading" && n.label() == Some(&subject)),
        "{}",
        tree.dump()
    );
    assert!(
        inside.iter().any(|n| n.role() == "Article"),
        "{}",
        tree.dump()
    );
    let toolbar = tree.expect("Toolbar", &t!("actions-menu-conversation-a11y"));
    let star = tree
        .descendants(&toolbar)
        .into_iter()
        .find(|n| n.label() == Some(&t!("reading-star")))
        .unwrap_or_else(|| panic!("no Star:\n{}", tree.dump()));
    assert_eq!(star.toggled(), Some("False"));
}

#[test]
fn an_earlier_message_folded_is_a_button_that_opens_it_and_open_is_an_article() {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    fake.add_message("t1", "m2", &["INBOX"], 2_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = crate::app::app_tests::launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    open_the_top(cx);
    redraw(cx);
    let said = |k: usize, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.message_said(&n.mails[n.selected], k))
    };
    let earlier = said(1, &nimbra, cx);
    let tree = A11yTree::of(cx);
    let folded = tree.expect("Button", &earlier);
    assert_eq!(folded.expanded(), Some(false));
    assert!(
        folded.actions().contains(&"Click"),
        "{:?}",
        folded.actions()
    );
    tree.expect("Article", &said(0, &nimbra, cx));

    // Opened, as a click on its line does: an article, open.
    nimbra.update(cx, |n, cx| {
        let target = n.thread_key(&n.mails[n.selected]);
        n.fold(&target, 0, false, cx)
    });
    cx.run_until_parked();
    redraw(cx);
    let tree = A11yTree::of(cx);
    let open = tree.expect("Article", &earlier);
    assert_eq!(open.expanded(), Some(true));
    assert!(tree.find("Button", &earlier).is_none(), "{}", tree.dump());
}

#[test]
fn a_reply_never_sent_is_said_to_be_a_draft_wherever_it_is_in_the_conversation() {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    // Saved by an assistant or another mail app: no composer here knows of these drafts.
    let first = crate::app::composer::now_ms() - 60_000;
    for (after, message, label) in [
        (0, "m1", "INBOX"),
        (1_000, "m2", "DRAFT"),
        (2_000, "m3", "SENT"),
        (3_000, "m4", "DRAFT"),
    ] {
        fake.add_message("t1", message, &[label], first + after);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = crate::app::app_tests::launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    open_the_top(cx);
    redraw(cx);
    let said = |k: usize, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.message_said(&n.mails[n.selected], k))
    };
    let whose = |sender: &str, draft: bool, said: &str| {
        let start = if draft {
            t!("reading-message-draft-a11y", sender = sender, when = "")
        } else {
            t!("reading-message-a11y", sender = sender, when = "")
        };
        assert!(
            said.starts_with(start.as_str()),
            "{said:?} is not {start:?}"
        );
    };
    let latest = said(0, &nimbra, cx);
    whose("Sender m4", true, &latest);
    whose("Sender m3", false, &said(1, &nimbra, cx));
    whose("Sender m2", true, &said(2, &nimbra, cx));
    whose("Sender m1", false, &said(3, &nimbra, cx));
    A11yTree::of(cx).expect("Article", &latest);
}

#[test]
fn a_screen_reader_pressing_star_stars_the_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = reading(&mut app);
    let starred = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.mails[n.selected].starred)
    };
    assert!(!starred(&nimbra, cx));
    let star = A11yTree::of(cx).expect("Button", &t!("reading-star"));
    press(cx, &star);
    cx.run_until_parked();
    assert!(starred(&nimbra, cx));
    redraw(cx);
    A11yTree::of(cx).expect("Button", &t!("reading-remove-star"));
}

#[test]
fn a_screen_reader_pressing_a_folded_message_opens_it() {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    fake.add_message("t1", "m2", &["INBOX"], 2_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = crate::app::app_tests::launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    open_the_top(cx);
    redraw(cx);
    let earlier = nimbra.read_with(cx, |n, _| n.message_said(&n.mails[n.selected], 1));
    let folded = A11yTree::of(cx).expect("Button", &earlier);
    press(cx, &folded);
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.mails[n.selected].earlier[0].expanded));
    redraw(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(tree.expect("Article", &earlier).expanded(), Some(true));
}

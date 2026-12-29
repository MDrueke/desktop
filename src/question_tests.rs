//! The question before a misleading link (`question.rs`, `reading::open_mail_link`), in
//! GPUI's test app.

use super::app_tests::signed_in;
use super::*;
use nimbra_core::testing::Fake;

const LINK: &str = "https://example.org/pay";

/// Clicks a link that shows another site than it opens, then presses `key`: whether the
/// question went, and what opened.
fn asked_then(key: &str) -> (bool, Option<String>) {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let behind = std::rc::Rc::new(std::cell::Cell::new(false));
    let heard = behind.clone();
    let _acted = cx.update(|_, cx| {
        cx.observe_keystrokes(move |event, _, _| {
            if event.action.is_some() {
                heard.set(true);
            }
        })
    });
    cx.update(|window, cx| {
        cx.set_prompt_builder(crate::question::ask);
        let check = super::scam_card::LinkCheck {
            allowed: Vec::new(),
            warned: true,
        };
        let shown = "northwind.studio/invoices";
        super::reading::open_mail_link(LINK, shown, Some(&check), "", window, cx);
        assert!(window.has_active_prompt());
    });
    cx.run_until_parked();
    cx.simulate_keystrokes(key);
    cx.run_until_parked();
    assert!(!behind.get(), "{key} acted on the window behind");
    let gone = cx.update(|window, _| !window.has_active_prompt());
    (gone, cx.opened_url())
}

#[test]
fn return_and_escape_do_not_open_a_misleading_link() {
    for key in ["enter", "escape"] {
        assert_eq!(asked_then(key), (true, None), "{key}");
    }
}

#[test]
fn the_keyboard_can_open_it_anyway() {
    for keys in ["tab enter", "right space", "shift-tab enter"] {
        assert_eq!(asked_then(keys), (true, Some(LINK.into())), "{keys}");
    }
    for keys in ["tab escape", "tab tab enter"] {
        assert_eq!(asked_then(keys), (true, None), "{keys}");
    }
}

#[test]
fn no_other_key_answers_or_reaches_the_window_behind() {
    assert_eq!(asked_then("e"), (false, None));
}

/// A message as opened, from `address`, whose page is `html`.
fn opened(address: &str, html: &str) -> Mail {
    let mut m = Mail::from(nimbra_core::listing::Row::from_summary(Fake::thread(
        "t1",
        &["INBOX"],
        1_000,
    )));
    m.loaded = true;
    m.header.from.address = address.into();
    m.sender_address = address.into();
    m.body = rich::from_html(html).into();
    m
}

#[test]
fn bold_letters_in_a_link_do_not_hide_what_it_shows() {
    let html = "<p><a href=\"https://evil.example/\">north<b>wind</b>.studio</a> or \
                <a href=\"https://evil.example/\">Pay now</a></p>";
    let m = opened("ana@example.org", html);
    let block = &m.body[0];
    let shown: Vec<String> = block
        .spans
        .iter()
        .filter(|span| span.link.is_some())
        .map(|span| scam_card::whole_link(block, &span.range))
        .collect();
    let whole = "northwind.studio";
    assert_eq!(shown, [whole, whole, whole, "Pay now"]);
    // Every link there, whichever comes first.
    let texts = scam_card::link_texts(&m, "https://evil.example");
    let texts: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(texts, [whole, whole, whole, "Pay now"]);
}

/// A message without a Message-ID, or with the user's own address in From, is checked like
/// any other.
#[test]
fn forged_mail_is_warned_about() {
    use nimbra_core::scam::Level;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let mut own = opened("me@example.com", "<p>I recorded you.</p>");
    own.header.message_id = "<a@b>".into();
    nimbra.read_with(cx, |n, _| assert!(n.scam_verdict(&own).is_none()));
    own.header.key = "forged".into();
    own.header.authenticity = mail::Authenticity::Fail;
    own.authenticity = mail::Authenticity::Fail;
    own.header.enforced = true;
    own.header.proof = mail::Proof::Nothing;
    let mut file = opened("ana@example.org", "<p>See the invoice.</p>");
    file.header.message_id = String::new();
    file.header.attachments = vec![mail::Attachment {
        message_id: "m1".into(),
        attachment_id: "a1".into(),
        name: "invoice.pdf.exe".into(),
        mime: "application/octet-stream".into(),
        size: 1,
        rfc_message_id: None,
    }];
    nimbra.read_with(cx, |n, _| {
        for m in [&own, &file] {
            let level = n.scam_verdict(m).map(|v| v.level);
            assert_eq!(level, Some(Level::Strong), "{}", m.sender_address);
        }
    });
}

#[test]
fn a_scam_in_spam_already_is_not_offered_to_go_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    let mut m = opened("ana@example.org", "<p>Hello</p>");
    nimbra.read_with(cx, |n, _| {
        assert!(n.scam_can_spam(&m));
        m.labels = vec!["SPAM".into()];
        assert!(!n.scam_can_spam(&m));
    });
}

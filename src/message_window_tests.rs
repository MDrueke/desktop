//! A conversation in a window of its own, as a user does it: `o` on a thread in the list,
//! then the same keys as in the main window, sent to that window.

use super::*;
use crate::app::app_tests::{
    asked_of, fake_provider, launched_with, open_the_top, rows, server_with, signed_in_to,
};
use gpui::{VisualTestContext, WindowHandle};
use nimbra_core::testing::Fake;

/// `o` in the app's window: the open thread (the top one, if none is yet) in a window of
/// its own.
fn open_in_window(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<MessageWindow> {
    if nimbra.read_with(cx, |nimbra, _| nimbra.reader_waits()) {
        open_the_top(cx);
    }
    cx.simulate_keystrokes("o");
    cx.run_until_parked();
    nimbra
        .read_with(cx, |nimbra, _| nimbra.message_windows.last().copied())
        .expect("the thread opens in a window of its own")
}

/// Keys pressed in the thread's window, which has the keyboard, as a window just opened does.
fn keys(window: WindowHandle<MessageWindow>, cx: &mut VisualTestContext, keys: &str) {
    cx.cx
        .update_window(window.into(), |_, window, _| window.activate_window())
        .expect("the window is open");
    cx.run_until_parked();
    cx.cx.simulate_keystrokes(window.into(), keys);
    cx.run_until_parked();
}

fn is_open(window: WindowHandle<MessageWindow>, cx: &mut VisualTestContext) -> bool {
    window.read_with(cx, |_, _| ()).is_ok()
}

#[test]
fn shift_v_toggles_only_the_message_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    open_the_top(cx);
    nimbra.update(cx, |n, _| {
        n.settings.original_view = true;
        n.original = false;
    });
    let window = open_in_window(&nimbra, cx);
    cx.cx
        .update_window(window.into(), |_, window, _| window.activate_window())
        .unwrap();
    cx.run_until_parked();
    // Check the shortcut before the next frame needs a native HTML view.
    cx.cx
        .update_window(window.into(), |_, window, cx| {
            let host = window.root::<MessageWindow>().flatten().unwrap();
            assert!(
                !host.read(cx).original,
                "the window inherits the reading pane's view"
            );
            nimbra.update(cx, |n, _| {
                n.mails[0].row.html = Some("<p>Hello</p>".into());
                n.mails[0].row.loaded = true;
            });
            let key = gpui::Keystroke::parse("shift-v").unwrap();
            assert!(window.dispatch_keystroke(key, cx));
            assert!(host.read(cx).original);
            assert!(!nimbra.read(cx).original);
            host.update(cx, |w, cx| w.toggle_original(cx));
            assert!(!host.read(cx).original);
        })
        .unwrap();
}

#[test]
fn o_opens_the_thread_in_a_window_and_again_brings_that_one_forward() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    assert_eq!(
        window
            .read_with(cx, |w, _| w.key().to_string())
            .ok()
            .as_deref(),
        Some("w1")
    );
    cx.update(|window, _| window.activate_window());
    open_in_window(&nimbra, cx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.message_windows.len()), 1);
}

#[test]
fn e_in_the_window_marks_the_thread_done_and_closes_it() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "e");
    assert_eq!(asked_of(&work, "w1"), ["Archive"]);
    assert!(rows(&nimbra, cx).is_empty());
    assert!(!is_open(window, cx));
}

#[test]
fn backspace_in_the_window_trashes_the_thread_and_closes_it() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "backspace");
    assert_eq!(asked_of(&work, "w1"), ["Trash"]);
    assert!(!is_open(window, cx));
}

#[test]
fn a_thread_no_longer_listed_is_still_marked_done_from_its_window() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    // The main window moves on to Starred, which has nothing.
    cx.update(|window, _| window.activate_window());
    cx.simulate_keystrokes("g s");
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty());
    keys(window, cx, "e");
    assert_eq!(asked_of(&work, "w1"), ["Archive"]);
    assert!(!is_open(window, cx));
}

#[test]
fn the_windows_star_button_stars_the_thread_and_the_window_stays() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    // What a click on its Star button does.
    window
        .update(cx, |w, window, cx| w.star(window, cx))
        .expect("the window is open");
    cx.run_until_parked();
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert_eq!(rows(&nimbra, cx), ["w1+"]);
    assert!(is_open(window, cx));
}

#[test]
fn the_windows_more_button_opens_its_menu_saying_what_the_window_shows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    // What a click on its ⋯ does, from inside the window's own update.
    window
        .update(cx, |w, window, cx| {
            w.original = true;
            w.on_thread(window, cx, |n, window, cx| {
                n.toggle_menu(menus::Menu::More, window, cx)
            })
        })
        .expect("the window is open");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.more_original), Some(true));
}

#[test]
fn s_in_the_window_stars_the_thread_and_the_window_stays() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "s");
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert_eq!(rows(&nimbra, cx), ["w1+"]);
    assert!(is_open(window, cx));
}

#[test]
fn u_in_the_window_marks_the_thread_unread_and_the_window_stays() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "u");
    assert_eq!(asked_of(&work, "w1"), ["MarkUnread"]);
    assert_eq!(rows(&nimbra, cx), ["w1*"]);
    assert!(is_open(window, cx));
}

#[test]
fn u_in_the_window_of_a_thread_no_longer_listed_marks_it_unread_by_its_id() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    // The main window moves on to Starred, which has nothing.
    cx.update(|window, _| window.activate_window());
    cx.simulate_keystrokes("g s");
    cx.run_until_parked();
    keys(window, cx, "u");
    assert_eq!(asked_of(&work, "w1"), ["MarkUnread"]);
    assert!(is_open(window, cx));
}

#[test]
fn r_in_the_window_writes_the_reply_there_not_in_the_main_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "r");
    let reply = nimbra.read_with(cx, |n, cx| {
        let composer = n.compose.as_ref()?;
        let outgoing = composer.outgoing(cx);
        Some((n.compose_host, outgoing.to, outgoing.subject))
    });
    assert_eq!(
        reply,
        Some((
            Some(window.into()),
            "w1@example.com".to_string(),
            "Re: Subject w1".to_string()
        ))
    );
    // The main window, with the keyboard back, has no composer of its own.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_none()));
}

#[test]
fn cmd_w_closes_the_window_and_the_thread_stays() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "secondary-w");
    assert!(!is_open(window, cx));
    assert!(asked_of(&work, "w1").is_empty());
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

#[test]
fn a_link_to_an_email_opens_its_conversation_in_a_window_of_its_own() {
    let mut app = gpui::TestAppContext::single();
    let fake = server_with("me@work.example", "w0");
    let mut linked = nimbra_core::testing::Fake::thread("w1", &["INBOX"], 2_000);
    linked.message_ids = vec!["<first@x.test>".into(), "<w1@x.test>".into()];
    fake.add(linked);
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    // From another app (a to-do, a note): its conversation, by any of its emails.
    nimbra.update(cx, |n, cx| {
        n.open_message_link("nimbra://message/%3Cfirst%40x.test%3E", cx)
    });
    cx.run_until_parked();
    let opened = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("the conversation opens in a window of its own");
    assert_eq!(
        opened.read_with(cx, |w, _| w.key().to_string()).unwrap(),
        "w1"
    );
    // In no account: said, and nothing opens. Nor does a link this version can't read.
    for (link, said) in [
        (
            "nimbra://message/%3Cnobody%40x.test%3E",
            t!("system-link-not-found"),
        ),
        ("nimbra://thread/w1", t!("system-link-not-understood")),
    ] {
        nimbra.update(cx, |n, cx| n.open_message_link(link, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.message_windows.len(), 1, "{link}");
            assert_eq!(n.notice.as_ref(), Some(&said), "{link}");
        });
    }
}

#[test]
fn an_answer_in_the_window_takes_the_place_of_its_reply_there_and_the_main_windows_stays() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    keys(window, cx, "r");
    cx.cx.simulate_input(window.into(), "About w1");
    cx.run_until_parked();
    // A new message written in the main window meanwhile.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.simulate_keystrokes("c");
    cx.simulate_input("mira@example.com");
    cx.run_until_parked();
    // Forward in the message window, its reply open there.
    cx.cx
        .update_window(window.into(), |_, window, _| window.activate_window())
        .expect("the window is open");
    cx.run_until_parked();
    window
        .update(cx, |w, window, cx| {
            w.reply(ComposeKind::Forward, window, cx)
        })
        .expect("the window is open");
    cx.run_until_parked();
    let mut written = |key: Option<gpui::AnyWindowHandle>| {
        nimbra.update(cx, |n, cx| {
            n.on_desk(key, cx, |n, cx| {
                n.compose.as_ref().map(|c| {
                    let out = c.outgoing(cx);
                    (out.to, out.subject)
                })
            })
        })
    };
    assert_eq!(
        written(Some(window.into())),
        Some((String::new(), "Fwd: Subject w1".to_string())),
        "the forward in the window"
    );
    assert_eq!(
        written(None),
        Some(("mira@example.com".to_string(), String::new())),
        "the main window's message as it was"
    );
}

#[test]
fn a_thread_is_known_by_its_key_without_making_one() {
    let row = |id: Option<&str>, subject: &str| {
        Mail::from(nimbra_core::listing::Row {
            id: id.map(str::to_string),
            subject: subject.into(),
            ..Default::default()
        })
    };
    for mail in [row(Some("t1"), "Lunch"), row(None, "Lunch")] {
        for key in ["t1", "Lunch", "t2"] {
            assert_eq!(has_key(&mail, key), key_of(&mail) == key, "{key}");
        }
    }
}

/// An attached message that does not open (here the fake server's `file`, which is no
/// email) says so over the window it was clicked in: the main window may be behind it.
#[test]
fn an_attached_message_that_does_not_open_says_so_over_its_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    let postacert = mail::Attachment {
        message_id: "w1".into(),
        attachment_id: "2".into(),
        name: "postacert.eml".into(),
        mime: "message/rfc822".into(),
        size: 4,
        rfc_message_id: None,
    };
    let over: gpui::AnyWindowHandle = window.into();
    nimbra.update(cx, |n, cx| {
        n.fetch_attachment(postacert, None, reading::Fetch::Open, Some(over), cx)
    });
    cx.run_until_parked();
    let said = t!("system-eml-unreadable", name = "postacert.eml");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.window_notice, Some((over, said.clone())));
        assert_eq!(n.notice, None, "not in the main window");
        assert!(n.attachment_busy.is_empty());
    });
    // Once that window is gone, a notice is the main window's again.
    nimbra.update(cx, |n, cx| {
        n.close_window_notice(cx);
        n.message_windows.clear();
        n.say_in(Some(over), said.clone());
    });
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.window_notice, None);
        assert_eq!(n.notice, Some(said));
    });
}

/// Signing out closes the windows of messages attached to that account's emails, whichever
/// account was shown as they opened, and leaves another account's and a file's.
#[test]
fn a_message_from_a_file_outlives_the_account_shown_as_it_opened() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    let keys = [
        crate::eml_files::key_for_path(std::path::Path::new("/tmp/Fattura.eml")),
        crate::eml_files::key_for_attached(&ids[0], "w1", "2"),
        crate::eml_files::key_for_attached(&ids[1], "h1", "2"),
    ];
    for key in &keys {
        let mail = crate::eml_files::mail_of(POSTACERT.as_bytes(), key).expect("an email");
        nimbra.update(cx, |n, cx| n.open_mail_window(mail, cx));
        cx.run_until_parked();
    }
    let windows = nimbra.read_with(cx, |n, _| n.message_windows.clone());
    let open = |cx: &mut gpui::VisualTestContext| {
        [0, 1, 2].map(|at| windows[at].read_with(cx, |_, _| ()).is_ok())
    };
    assert_eq!(open(cx), [true, true, true]);
    nimbra.update(cx, |n, cx| n.remove_account(ids[0].clone(), cx));
    cx.run_until_parked();
    assert_eq!(open(cx), [true, false, true]);
    nimbra.update(cx, |n, cx| n.remove_account(ids[1].clone(), cx));
    cx.run_until_parked();
    assert_eq!(open(cx), [true, false, false]);
}

/// A file is in no account: opened again with another account shown, its window comes forward.
#[test]
fn a_file_opened_again_from_another_account_keeps_its_window() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    let key = crate::eml_files::key_for_path(std::path::Path::new("/tmp/Fattura.eml"));
    for account in &ids {
        nimbra.update(cx, |n, cx| n.switch_account(account.clone(), cx));
        cx.run_until_parked();
        let mail = crate::eml_files::mail_of(POSTACERT.as_bytes(), &key).expect("an email");
        nimbra.update(cx, |n, cx| n.open_mail_window(mail, cx));
        cx.run_until_parked();
    }
    assert_eq!(nimbra.read_with(cx, |n, _| n.message_windows.len()), 1);
}

/// The certified message inside an Italian PEC envelope (`postacert.eml`): a signed
/// invoice (`.xml.p7m`) and two small files. As core's own PEC test has it.
const POSTACERT: &str = "Date: Mon, 21 Dec 2026 10:15:00 +0100\n\
     From: Mario Rossi <mario.rossi@pec.example.it>\n\
     To: anna.bianchi@pec.example.it\n\
     Subject: Fattura 42\n\
     Message-ID: <fattura-42@pec.example.it>\n\
     MIME-Version: 1.0\n\
     Content-Type: multipart/mixed; boundary=\"----=_Part_7_1.1700000000000\"\n\
     \n\
     ------=_Part_7_1.1700000000000\n\
     Content-Type: text/plain; charset=UTF-8\n\
     \n\
     In allegato la fattura.\n\
     ------=_Part_7_1.1700000000000\n\
     Content-Type: application/pkcs7-mime; name=\"IT01234567890_00042.xml.p7m\"\n\
     Content-Transfer-Encoding: base64\n\
     Content-Disposition: attachment; filename=\"IT01234567890_00042.xml.p7m\"\n\
     \n\
     MIIBAAYJKoZIhvcNAQcCoA==\n\
     ------=_Part_7_1.1700000000000\n\
     Content-Type: text/xml; name=\"metadati.xml\"\n\
     Content-Disposition: attachment; filename=\"metadati.xml\"\n\
     \n\
     <metadati/>\n\
     ------=_Part_7_1.1700000000000\n\
     Content-Type: text/plain; name=\"note.txt\"\n\
     Content-Disposition: attachment; filename=\"note.txt\"\n\
     \n\
     note\n\
     ------=_Part_7_1.1700000000000--\n";

/// A PEC envelope as Legalmail and other providers send it, with CRLFs: the provider's
/// detached signature (here not a real one) over a notice, the certified message
/// (`postacert.eml`) and its data (`daticert.xml`).
fn pec_envelope() -> Vec<u8> {
    let (outer, inner) = (
        "----1D2E221CB4D59BAF8A8200BA3CCA9E55",
        "----=_Part_1_1234.1700000000000",
    );
    format!(
        "From: \"Per conto di: mario.rossi@pec.example.it\" <posta-certificata@pec.example.it>\n\
         To: anna.bianchi@pec.example.it\n\
         Subject: POSTA CERTIFICATA: Fattura 42\n\
         Date: Mon, 21 Dec 2026 10:15:02 +0100\n\
         Message-ID: <opec-42@pec.example.it>\n\
         X-Trasporto: posta-certificata\n\
         MIME-Version: 1.0\n\
         Content-Type: multipart/signed; protocol=\"application/pkcs7-signature\"; \
         micalg=\"sha-256\"; boundary=\"{outer}\"\n\
         \n\
         This is an S/MIME signed message\n\
         \n\
         --{outer}\n\
         Content-Type: multipart/mixed; boundary=\"{inner}\"\n\
         \n\
         This is a multi-part message in MIME format.\n\
         --{inner}\n\
         Content-Type: multipart/alternative; boundary=\"{inner}-alt\"\n\
         \n\
         --{inner}-alt\n\
         Content-Type: text/plain; charset=iso-8859-1\n\
         \n\
         Messaggio di posta certificata\n\
         --{inner}-alt\n\
         Content-Type: text/html; charset=iso-8859-1\n\
         \n\
         <html><body>Messaggio di posta certificata</body></html>\n\
         --{inner}-alt--\n\
         --{inner}\n\
         Content-Type: message/rfc822; name=\"postacert.eml\"\n\
         Content-Disposition: inline; filename=\"postacert.eml\"\n\
         \n\
         {POSTACERT}\
         --{inner}\n\
         Content-Type: application/xml; name=\"daticert.xml\"\n\
         Content-Disposition: inline; filename=\"daticert.xml\"\n\
         \n\
         <postacert tipo=\"posta-certificata\"/>\n\
         --{inner}--\n\
         \n\
         --{outer}\n\
         Content-Type: application/pkcs7-signature; name=\"smime.p7s\"\n\
         Content-Transfer-Encoding: base64\n\
         Content-Disposition: attachment; filename=\"smime.p7s\"\n\
         \n\
         MIIBAAYJKoZIhvcNAQcCoA==\n\
         --{outer}--\n"
    )
    .replace('\n', "\r\n")
    .into_bytes()
}

/// `Fake` whose thread `pec` is the PEC envelope `self.1`, read and downloaded from as an
/// account does (`mime`).
struct Pec(Arc<Fake>, Vec<u8>);

impl mail::Provider for Pec {
    fake_provider!(but threads and downloads);

    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        if id != "pec" {
            return self.0.thread(id);
        }
        let keys = crate::smime::Keys::none();
        let message = nimbra_core::mime::message(&self.1, "pec-1", &mail::Receiver::Nobody, &keys)
            .ok_or_else(|| anyhow::anyhow!("not a message"))?;
        Ok(vec![message])
    }
    fn download(&self, _: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
        nimbra_core::mime::attachment(&self.1, attachment_id, &crate::smime::Keys::none())
            .ok_or_else(|| anyhow::anyhow!("no such file"))
    }
    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
}

/// Issue #1051: a PEC message opened from the list, and a click on its certified message
/// (`postacert.eml`), in the reading pane or in the PEC's own window (`in_window`): the
/// certified message opens in a window of its own, and shows.
fn certified_email_opened_from_a_pec(in_window: bool) {
    let me = "anna.bianchi@pec.example.it";
    let fake = Fake::new(me);
    fake.add(Fake::thread("pec", &["INBOX"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, me, Arc::new(Pec(fake, pec_envelope())));
    open_the_top(cx);
    let shown_in = in_window.then(|| gpui::AnyWindowHandle::from(open_in_window(&nimbra, cx)));
    let (files, account, before) = nimbra.read_with(cx, |n, _| {
        let m = &n.mails[n.selected];
        let files = m.header.attachments.clone();
        (files, m.account.clone(), n.message_windows.len())
    });
    let names: Vec<&str> = files.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["postacert.eml", "daticert.xml"]);
    // What a click on its card does. (The notice before it says the tests' web views can't
    // show the envelope's HTML.)
    nimbra.update(cx, |n, cx| {
        n.notice = None;
        n.fetch_attachment(
            files[0].clone(),
            account.as_deref(),
            reading::Fetch::Open,
            shown_in,
            cx,
        )
    });
    cx.run_until_parked();
    let opened = nimbra.read_with(cx, |n, _| {
        assert_eq!(n.notice, None);
        assert_eq!(n.window_notice, None);
        assert!(n.attachment_busy.is_empty());
        assert_eq!(n.message_windows.len(), before + 1);
        *n.message_windows.last().expect("a window of its own")
    });
    let (subject, seen) = opened
        .update(cx, |w, _, cx| {
            (
                w.mail(cx).shown_subject().to_string(),
                w.unseen_since.is_none(),
            )
        })
        .expect("the window is open");
    assert_eq!(subject, "Fattura 42");
    assert!(seen, "the window shows");
}

#[test]
fn a_pecs_certified_email_opens_from_the_reading_pane_in_a_window_of_its_own() {
    certified_email_opened_from_a_pec(false);
}

#[test]
fn a_pecs_certified_email_opens_from_the_pecs_window_in_a_window_of_its_own() {
    certified_email_opened_from_a_pec(true);
}

#[test]
fn an_assistant_is_told_the_window_used_last_is_where_the_email_is_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    let shown = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            let screen = n.on_screen(cx);
            (screen.open.map(|s| s.thread), screen.in_own_window)
        })
    };
    cx.cx
        .update_window(window.into(), |_, window, _| window.activate_window())
        .expect("the window is open");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), (Some("w1".to_string()), true));
    // Back in the main window: its reader's conversation (the same one here).
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), (Some("w1".to_string()), false));
    // The window used last, closed: the main window's again.
    cx.cx
        .update_window(window.into(), |_, window, _| window.activate_window())
        .expect("the window is open");
    cx.run_until_parked();
    keys(window, cx, "e");
    assert!(!is_open(window, cx));
    assert!(!shown(&nimbra, cx).1);
}

/// The source sheet over a message window closes with Esc, also once nothing in the window
/// has the keyboard: on Linux the email drawn under the sheet lets go of it as the sheet
/// hides it, and the window's own view takes it back.
#[test]
fn esc_closes_the_source_sheet_over_the_window_even_with_the_keyboard_let_go() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let window = open_in_window(&nimbra, cx);
    let here: gpui::AnyWindowHandle = window.into();
    for lose_keyboard in [false, true] {
        window
            .update(cx, |w, window, cx| {
                w.view_source(window, cx);
                if lose_keyboard {
                    window.blur(cx);
                }
            })
            .expect("the window is open");
        cx.run_until_parked();
        assert!(nimbra.read_with(cx, |n, _| n.raw_source_in(here)));
        keys(window, cx, "escape");
        assert!(
            !nimbra.read_with(cx, |n, _| n.raw_source_in(here)),
            "Esc closes the sheet (keyboard let go: {lose_keyboard})"
        );
        assert!(is_open(window, cx), "and only the sheet");
    }
}

/// N in the thread's window writes its note there, with the keyboard: the main window's
/// reader gets no field, ⌘Return keeps the note, and Esc lets a change go. After each, the
/// window's own keys work again.
#[test]
fn n_in_the_window_writes_the_note_there_not_in_the_main_window() {
    use super::super::selection::Place;
    let work = server_with("notes-window@work.example", "note-w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    crate::notes::load();
    let window = open_in_window(&nimbra, cx);
    let place = Place::Window("note-w1".into());
    let account = window
        .read_with(cx, |w, _| w.account().to_string())
        .expect("the window is open");
    let note = || crate::notes::get(&account, "note-w1").map(|n| n.text);
    let writing = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, cx| {
            assert!(
                n.note_edits
                    .iter()
                    .all(|e| matches!(e.place(), Place::Window(_))),
                "nothing in the main window"
            );
            n.note_field(&place, cx).is_some()
        })
    };

    keys(window, cx, "n");
    assert!(writing(cx));
    // Letters that are keys of the window are text in the field.
    keys(window, cx, "s e e secondary-enter");
    assert!(!writing(cx));
    assert_eq!(note().as_deref(), Some("see"));
    assert!(asked_of(&work, "note-w1").is_empty());

    keys(window, cx, "n");
    keys(window, cx, "x escape");
    assert!(!writing(cx));
    assert_eq!(note().as_deref(), Some("see"));

    keys(window, cx, "s");
    assert_eq!(asked_of(&work, "note-w1"), ["Star"]);

    // One being written goes with its window.
    keys(window, cx, "n");
    assert!(writing(cx));
    window
        .update(cx, |_, window, _| window.remove_window())
        .expect("the window is open");
    cx.run_until_parked();
    assert!(!writing(cx));
}

/// The quick actions button there is for its own conversation, not those picked in the list.
#[test]
fn a_quick_action_from_the_window_is_for_its_own_conversation() {
    use crate::quick_actions::{QuickAction, set_current};
    let mut app = gpui::TestAppContext::single();
    let work = server_with("me@work.example", "w1");
    let now = chrono::Utc::now().timestamp_millis();
    for id in ["p1", "p2"] {
        work.add(Fake::thread(id, &["INBOX"], now - 60_000));
    }
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    let own = window.read_with(cx, |w, _| w.key().to_string()).unwrap();
    set_current(vec![QuickAction {
        id: "quick-1".into(),
        name: "Star".into(),
        star: Some(true),
        ..Default::default()
    }]);
    nimbra.update(cx, |n, _| {
        let others = |m: &Mail| m.id.as_deref() != Some(own.as_str());
        n.picked = (0..n.mails.len())
            .filter(|i| others(&n.mails[*i]))
            .collect();
        assert!(n.picked.len() >= 2);
    });
    window
        .update(&mut cx.cx, |w, window, cx| {
            w.on_thread(window, cx, |n, _, cx| n.run_quick_action("quick-1", cx))
        })
        .expect("the window is open");
    cx.run_until_parked();
    let starred = |id: &str| work.labels_of(id).contains(&"STARRED".to_string());
    assert!(starred(&own));
    for id in ["w1", "p1", "p2"].into_iter().filter(|id| *id != own) {
        assert!(!starred(id), "{id}");
    }
    set_current(Vec::new());
}

/// A quick action's key in the window, for its own conversation; not while a reply is
/// written there, where the key is a letter.
#[test]
fn a_quick_actions_key_works_in_the_window_but_not_in_a_reply() {
    use crate::quick_actions::{QuickAction, set_current};
    let mut app = gpui::TestAppContext::single();
    let work = server_with("me@work.example", "w1");
    let now = chrono::Utc::now().timestamp_millis();
    work.add(Fake::thread("p1", &["INBOX"], now - 60_000));
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let window = open_in_window(&nimbra, cx);
    let own = window.read_with(cx, |w, _| w.key().to_string()).unwrap();
    let star = |on: bool| QuickAction {
        id: "quick-1".into(),
        name: "Star".into(),
        key: Some("q g".into()),
        star: Some(on),
        ..Default::default()
    };
    let starred = |id: &str| work.labels_of(id).contains(&"STARRED".to_string());
    set_current(vec![star(true)]);
    cx.update(|_, cx| crate::apply_shortcuts(cx));
    keys(window, cx, "q g");
    assert!(starred(&own));
    assert!(!starred(if own == "w1" { "p1" } else { "w1" }));
    set_current(vec![star(false)]);
    keys(window, cx, "r");
    keys(window, cx, "q g");
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_some()));
    assert!(starred(&own));
    set_current(Vec::new());
    cx.update(|_, cx| crate::apply_shortcuts(cx));
}

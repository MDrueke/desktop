//! A person's card, as a user opens it: from a sender's name in the reader, over a real kept
//! store with a server in memory (`app_tests`).

use super::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use super::app_tests::{
    OneApp, downloaded, fake_provider, launched_after, open_the_top, sign_in_anew, wait,
};
use super::*;
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

const ANA: &str = "ana@example.com";
const TOM: &str = "tom@example.com";
const ME: &str = "me@example.com";

fn someone(name: &str, address: &str) -> mail::Person {
    mail::Person {
        name: name.into(),
        address: address.into(),
    }
}

/// `Fake` where Tom wrote first in `now`, the user wrote `mine` to Ana, and Tom wrote `trio`
/// with Ana in copy: everything else is the fake's.
struct Letters(Arc<Fake>);

impl mail::Provider for Letters {
    fake_provider!(but threads and downloads);

    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.0.thread(id)?;
        match id {
            "now" => {
                let mut first = self.0.thread(id)?.remove(0);
                first.key = "now-0".into();
                first.message_id = "<now-0@example.com>".into();
                first.from = someone("Tom Weaver", TOM);
                first.address = TOM.into();
                first.sender = "Tom Weaver".into();
                first.timestamp_ms -= 60_000;
                messages.insert(0, first);
            }
            "mine" | "mine-2" | "mine-3" | "mine-4" => {
                messages[0].to = vec![someone("Ana Silva", ANA)]
            }
            "forged" => {
                messages[0].to = vec![someone("Ana Silva", ANA)];
                messages[0].authenticity = mail::Authenticity::Fail;
            }
            // In her name, by someone else.
            "posing" => messages[0].authenticity = mail::Authenticity::Fail,
            "trio" => messages[0].cc = vec![someone("Ana Silva", ANA)],
            _ => {}
        }
        Ok(messages)
    }
    fn download(&self, message: &str, attachment: &str) -> anyhow::Result<Vec<u8>> {
        self.0.download(message, attachment)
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

/// Ana's mail, the newest open: `now`. Then, with her, `plan` (with a file of hers), `mine`
/// (with one of the user's), `trio`, `old`, and `forged`, sent to her in the user's name by
/// someone else; without her, `near`, from an address that ends as hers, and `other`; and
/// `bin`, in Trash.
fn server() -> Arc<Fake> {
    let fake = Fake::new(ME);
    let now = chrono::Utc::now().timestamp_millis();
    for (minutes, id, name, address, label) in [
        (1, "now", "Ana Silva", ANA, "INBOX"),
        (5, "bin", "Ana Silva", ANA, "TRASH"),
        (7, "near", "Ana Other", "other.ana@example.com", "INBOX"),
        (10, "plan", "Ana Silva", ANA, "INBOX"),
        (20, "mine", "Me", ME, "SENT"),
        (30, "trio", "Tom Weaver", TOM, "INBOX"),
        (40, "old", "Ana Silva", ANA, "INBOX"),
        (45, "forged", "Me", ME, "INBOX"),
        (50, "other", "Tom Weaver", TOM, "INBOX"),
    ] {
        let mut thread = Fake::thread(id, &[label], now - minutes * 60_000);
        thread.sender = name.into();
        thread.sender_address = address.into();
        thread.senders = vec![address.into()];
        if matches!(id, "plan" | "mine" | "near" | "bin" | "forged") {
            with_file(&fake, &mut thread);
        }
        fake.add(thread);
    }
    fake
}

/// Gives a conversation of `fake` a file named after it.
fn with_file(fake: &Fake, thread: &mut mail::Summary) {
    let id = thread.id.clone();
    thread.has_attachments = Some(true);
    let file = mail::Attachment {
        message_id: format!("{id}-1"),
        attachment_id: "a".into(),
        name: format!("{id}.pdf"),
        mime: "application/pdf".into(),
        size: 2048,
        rfc_message_id: None,
    };
    fake.files.lock().unwrap().insert(id, vec![file]);
}

/// Adds a conversation with a file, from `address`, `seconds` old: newer than all of
/// `server`'s but the open one from 61 on.
fn add_with_file(fake: &Fake, id: &str, address: &str, labels: &[&str], seconds: i64) {
    let now = chrono::Utc::now().timestamp_millis();
    let mut thread = Fake::thread(id, labels, now - seconds * 1_000);
    thread.sender_address = address.into();
    thread.senders = vec![address.into()];
    with_file(fake, &mut thread);
    fake.add(thread);
}

/// The app with all that mail kept, `now` open, and a screen reader on.
fn launched(app: &mut gpui::TestAppContext) -> (OneApp, Entity<Nimbra>, &mut VisualTestContext) {
    let (one, _, nimbra, cx) = launched_with_others(app, &[]);
    (one, nimbra, cx)
}

/// The same with other accounts after it.
fn launched_with_others<'a>(
    app: &'a mut gpui::TestAppContext,
    others: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut VisualTestContext,
) {
    launched_on(app, server(), others)
}

/// The same on `fake`'s mail.
fn launched_on<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: Arc<Fake>,
    others: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut VisualTestContext,
) {
    let letters = Arc::new(Letters(fake.clone()));
    let mut servers = vec![fake];
    servers.extend(others.iter().cloned());
    let (one, ids, nimbra, cx) = launched_after(app, &servers, move |ids| {
        sign_in_anew(&ids[0], letters);
        let mut settings = crate::settings::load();
        settings.keep_mail = nimbra_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
    });
    for _ in 0..600 {
        if nimbra.read_with(cx, |n, _| {
            n.fills.len() == servers.len() && n.fills.values().all(|f| f.progress().done)
        }) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        wait(cx, Duration::from_secs(1));
    }
    downloaded(&nimbra, cx);
    open_the_top(cx);
    until(&nimbra, cx, "the conversation is read", |n| {
        n.open_mail().is_some_and(|m| m.earlier.len() == 1)
    });
    screen_reader_on(cx);
    (one, ids, nimbra, cx)
}

/// Waits for `done`: what the store answers comes from threads of its own.
fn until(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&Nimbra) -> bool,
) {
    for _ in 0..300 {
        if nimbra.read_with(cx, |n, _| done(n)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
        wait(cx, Duration::from_millis(50));
    }
    panic!("not so: {what}");
}

fn on_name(name: &str) -> String {
    t!("reading-person-menu", name = name).to_string()
}

/// Presses the name of `name`, and waits for all their card shows.
fn opened(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, name: &str) {
    redraw(cx);
    let button = A11yTree::of(cx).expect("Button", &on_name(name));
    press(cx, &button);
    filled(nimbra, cx);
}

fn filled(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    until(nimbra, cx, "the card is open, and full", |n| {
        n.menu_open() && n.person_card.as_ref().is_some_and(|c| c.is_full())
    });
    redraw(cx);
}

fn listed(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
    nimbra.read_with(cx, |n, _| n.person_card.as_ref().expect("a card").listed())
}

fn open_id(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |n, _| n.open_mail().and_then(|m| m.id.clone()))
}

#[test]
fn a_senders_name_opens_their_last_conversations_and_files_both_ways() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    assert!(
        !nimbra.read_with(cx, |n, _| n.menu_open()),
        "never by itself"
    );
    opened(&nimbra, cx, "Ana Silva");
    // Not the open one, nor what is in Trash, nor a fourth.
    let (talks, files) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
    assert_eq!(files, ["plan.pdf", "mine.pdf"]);

    let tree = A11yTree::of(cx);
    tree.expect("Heading", "Ana Silva");
    for name in ["Subject plan", "Subject mine", "plan.pdf", "mine.pdf"] {
        tree.expect("Button", name);
    }
    // Who wrote is said, but for the person themself.
    let line = |subject: &str| {
        let row = tree.expect("Button", subject);
        row.description().unwrap_or_default().to_string()
    };
    assert!(line("Subject plan").starts_with("Snippet plan"));
    let said = |name: &str, id: &str| {
        t!(
            "reading-person-said",
            name = name,
            text = format!("Snippet {id}")
        )
        .to_string()
    };
    assert!(line("Subject mine").starts_with(&said(&t!("files-you"), "mine")));
    assert!(line("Subject trio").starts_with(&said("Tom", "trio")));
}

#[test]
fn a_folded_messages_name_opens_its_own_senders_card() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Tom Weaver");
    assert_eq!(
        listed(&nimbra, cx).0,
        ["Subject trio", "Subject other"],
        "Tom's, with none Ana alone wrote"
    );
    A11yTree::of(cx).expect("Dialog", &on_name("Tom Weaver"));
    nimbra.read_with(cx, |n, _| {
        // The message is as folded as it was.
        let mail = n.open_mail().expect("the conversation");
        assert!(!mail.earlier[0].expanded);
    });
}

#[test]
fn escape_and_a_click_elsewhere_close_it_and_nothing_else_changes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.menu_open()));
    // A while later: a click as it closes is taken for the one that closed it.
    nimbra.update(cx, |n, _| n.menu_dismissed = None);
    opened(&nimbra, cx, "Ana Silva");
    let size = cx.update(|window, _| window.viewport_size());
    let elsewhere = gpui::point(size.width - px(20.), size.height - px(20.));
    cx.simulate_click(elsewhere, gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.menu_open()));
    assert_eq!(open_id(&nimbra, cx).as_deref(), Some("now"));
}

#[test]
fn the_keys_go_through_it_and_return_opens_a_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    // Show all, then the conversations: Tab goes on as ↓ does, and Shift-Tab back.
    cx.simulate_keystrokes("down tab down tab shift-tab");
    redraw(cx);
    let on = A11yTree::of(cx).focused().expect("the keys are on a row");
    assert_eq!(on.label(), Some("Subject mine"));
    cx.simulate_keystrokes("enter");
    until(&nimbra, cx, "it is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("mine")
    });
    nimbra.read_with(cx, |n, _| {
        assert!(!n.menu_open());
        // Among all mail with her: the next is a key away.
        assert!(n.mailbox.base() == View::Search);
        assert_eq!(n.query, format!("with:{ANA}"));
    });
}

#[test]
fn a_file_opens_at_its_message_and_show_all_goes_to_files() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let file = A11yTree::of(cx).expect("Button", "plan.pdf");
    press(cx, &file);
    until(&nimbra, cx, "its message is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("plan")
    });
    nimbra.read_with(cx, |n, _| {
        let (_, file) = n.person_file.as_ref().expect("the file looked for");
        assert_eq!(file.name, "plan.pdf");
    });

    opened(&nimbra, cx, "Ana Silva");
    let all = A11yTree::of(cx).expect("Button", &t!("files-show-all"));
    press(cx, &all);
    until(&nimbra, cx, "her files are listed", |n| {
        n.mailbox.base() == View::Files && n.files.shown.len() == 1
    });
}

#[test]
fn show_all_finds_all_the_mail_with_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let all = A11yTree::of(cx).expect("Button", &t!("reading-person-show-all"));
    let said = t!("actions-menu-find-with", address = ANA);
    assert_eq!(all.description(), Some(said.as_ref()));
    press(cx, &all);
    until(&nimbra, cx, "the search", |n| {
        n.mailbox.base() == View::Search && n.query == format!("with:{ANA}")
    });
}

#[test]
fn a_note_is_on_its_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    nimbra.read_with(cx, |n, _| {
        let plan = n.mails.iter().find(|m| m.id.as_deref() == Some("plan"));
        let plan = plan.expect("the conversation");
        let note = "Ask about the canal\nand the boat";
        let key = message_window::key_of(plan);
        crate::notes::set(n.account_of(plan), &key, note, "Subject plan");
    });
    opened(&nimbra, cx, "Ana Silva");
    let notes = nimbra.read_with(cx, |n, _| n.person_card.as_ref().unwrap().notes());
    assert_eq!(notes, [Some("Ask about the canal".into()), None, None]);
}

#[test]
fn ones_own_name_opens_nothing_and_the_palette_opens_the_other_persons() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let mine = A11yTree::of(cx).expect("Button", "Subject mine");
    press(cx, &mine);
    until(&nimbra, cx, "it is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("mine")
    });
    redraw(cx);
    assert!(A11yTree::of(cx).find("Button", &on_name("Me")).is_none());
    // The user wrote all of it: whom they wrote to.
    cx.dispatch_action(ShowPerson);
    filled(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.person_card.as_ref().unwrap().person.address, ANA)
    });
    assert!(!listed(&nimbra, cx).0.contains(&"Subject mine".to_string()));
}

#[test]
fn an_account_picked_in_search_and_left_there_is_not_the_cards() {
    let other = Fake::new("home@example.com");
    // Of the same id as one of the first account's.
    let mut plan = Fake::thread("plan", &["INBOX"], chrono::Utc::now().timestamp_millis());
    plan.subject = "Another account's".into();
    plan.sender_address = ANA.into();
    other.add(plan);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with_others(&mut app, &[other]);
    nimbra.update(cx, |n, _| {
        assert_eq!(n.account_id, ids[0]);
        n.finder_scope = Some(super::finder::Scope::Account(ids[1].clone()));
    });
    opened(&nimbra, cx, "Ana Silva");
    let (talks, _) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
    let plan = A11yTree::of(cx).expect("Button", "Subject plan");
    press(cx, &plan);
    until(&nimbra, cx, "it is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("plan")
    });
    nimbra.read_with(cx, |n, _| {
        let mail = n.open_mail().expect("the conversation");
        assert_eq!(n.account_of(&mail), ids[0]);
        assert_eq!(
            n.search_scope,
            super::finder::Scope::Account(ids[0].clone())
        );
    });

    // From the other account's mail found by a search, all files are that account's.
    nimbra.update(cx, |n, cx| {
        let from = nimbra_core::mailstore::FileFrom::Address(ANA.into());
        let scope = super::finder::Scope::Account(ids[1].clone());
        n.show_files_from(from, "Ana".into(), scope, cx)
    });
    until(&nimbra, cx, "the other account's files", |n| {
        n.account_id == ids[1] && n.mailbox == View::Files
    });
}

#[test]
fn a_card_asked_for_before_another_account_is_shown_does_not_open() {
    let other = Fake::new("home@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with_others(&mut app, &[other]);
    redraw(cx);
    let button = A11yTree::of(cx).expect("Button", &on_name("Ana Silva"));
    press(cx, &button);
    nimbra.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        wait(cx, Duration::from_millis(50));
    }
    assert!(!nimbra.read_with(cx, |n, _| n.menu_open()));
}

#[test]
fn mail_that_failed_the_checks_is_not_listed_as_theirs() {
    let fake = server();
    add_with_file(&fake, "posing", ANA, &["INBOX"], 120);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    let (talks, files) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
    assert_eq!(files, ["plan.pdf", "mine.pdf"]);
}

#[test]
fn all_files_are_theirs_when_the_newest_are_the_users_own() {
    let fake = server();
    for (at, id) in ["mine-2", "mine-3", "mine-4"].into_iter().enumerate() {
        add_with_file(&fake, id, ME, &["SENT"], 120 + at as i64);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    assert_eq!(
        listed(&nimbra, cx).1,
        ["mine-2.pdf", "mine-3.pdf", "mine-4.pdf"]
    );
    let all = A11yTree::of(cx).expect("Button", &t!("files-show-all"));
    press(cx, &all);
    until(&nimbra, cx, "her files alone are listed", |n| {
        n.mailbox.base() == View::Files
            && n.files.shown.len() == 1
            && n.files.shown[0].file.attachment.name == "plan.pdf"
    });
}

#[test]
fn all_files_of_someone_who_sent_none_are_the_mail_with_files() {
    let fake = server();
    fake.files.lock().unwrap().remove("plan");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    assert_eq!(listed(&nimbra, cx).1, ["mine.pdf"]);
    let all = A11yTree::of(cx).expect("Button", &t!("files-show-all"));
    press(cx, &all);
    until(&nimbra, cx, "the search", |n| {
        n.mailbox.base() == View::Search && n.query == format!("with:{ANA} has:attachment")
    });
}

#[test]
fn files_of_a_shared_mailbox_do_not_hide_the_accounts_own() {
    let fake = server();
    for at in 0..14 {
        let id = format!("shared-{at}");
        add_with_file(&fake, &id, ANA, &[mail::SHARED, "S1"], 120 + at);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    assert_eq!(listed(&nimbra, cx).1, ["plan.pdf", "mine.pdf"]);
}

#[test]
fn a_file_two_accounts_have_is_listed_once() {
    let other = Fake::new("home@example.com");
    add_with_file(&other, "plan", ANA, &["INBOX"], 600);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with_others(&mut app, &[other]);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Inbox), cx));
    until(&nimbra, cx, "every inbox is listed", |n| {
        n.mails.iter().any(|m| m.id.as_deref() == Some("now"))
    });
    open_row(&nimbra, cx, "now");
    opened(&nimbra, cx, "Ana Silva");
    nimbra.read_with(cx, |n, _| assert!(n.mailbox.is_every()));
    assert_eq!(listed(&nimbra, cx).1, ["plan.pdf", "mine.pdf"]);
}

/// Opens the conversation `id` in the list, and waits for its messages.
fn open_row(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str) {
    nimbra.update(cx, |n, cx| {
        let row = n.mails.iter().position(|m| m.id.as_deref() == Some(id));
        n.open(row.expect("it is listed"));
        n.open_selected(cx);
    });
    until(nimbra, cx, "it is read", |n| {
        n.open_mail()
            .is_some_and(|m| m.id.as_deref() == Some(id) && m.loaded)
    });
}

#[test]
fn the_file_opened_is_not_looked_for_in_another_search() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let file = A11yTree::of(cx).expect("Button", "plan.pdf");
    press(cx, &file);
    until(&nimbra, cx, "its message is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("plan")
    });
    let file = nimbra.read_with(cx, |n, _| {
        let (_, file) = n.person_file.clone().expect("the file looked for");
        assert!(n.file_target(&file));
        file
    });
    nimbra.update(cx, |n, cx| n.search_for("plan", None, cx));
    until(&nimbra, cx, "another search", |n| n.query == "plan");
    assert!(!nimbra.read_with(cx, |n, _| n.file_target(&file)));
}

#[test]
fn a_card_that_grows_stays_in_the_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_resize(gpui::size(px(1280.), px(480.)));
    opened(&nimbra, cx, "Ana Silva");
    // As it was while the mail was still read: short, near the window's end.
    nimbra.update(cx, |n, _| {
        let (_, bounds, _) = n.menu_inline.as_mut().expect("drawn in the window");
        (bounds.1, bounds.3) = (360., 100.);
    });
    wait(cx, Duration::from_millis(100));
    let (_, y, _, h) = nimbra.read_with(cx, |n, _| n.menu_inline.as_ref().expect("still open").1);
    let end = cx.update(|window, _| crate::ui::from_screen(window.viewport_size().height));
    assert!(h > 100. && y >= 8.);
    assert!(y + h <= end - 8. || y == 8., "{y} + {h} in {end}");
}

#[test]
fn a_window_of_a_conversation_no_longer_listed_opens_the_card_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_keystrokes("o");
    cx.run_until_parked();
    let handle = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("a window of its own");
    // The main window moves on to Starred, which has nothing.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    until(&nimbra, cx, "Starred is shown", |n| n.mails.is_empty());
    let mut own = VisualTestContext::from_window(handle.into(), &cx.cx);
    screen_reader_on(&mut own);
    opened(&nimbra, &mut own, "Ana Silva");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.notice, None);
        assert_eq!(
            n.menu_inline.as_ref().map(|m| m.2),
            Some(handle.into()),
            "in the window it was opened from"
        );
    });
    let (talks, _) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
}

#[test]
fn tab_reaches_the_name_before_whom_the_message_went_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched(&mut app);
    redraw(cx);
    let mut met = Vec::new();
    for _ in 0..12 {
        cx.simulate_keystrokes("tab");
        redraw(cx);
        let id = A11yTree::of(cx).focused().and_then(|n| n.element_id());
        met.push(id.unwrap_or_default());
    }
    let at = |what: &str| {
        met.iter()
            .position(|id| id.contains(what))
            .unwrap_or_else(|| panic!("no {what} in {met:?}"))
    };
    assert!(at("person-name") < at("recipients"), "{met:?}");
}

#[test]
fn its_parts_are_headings_and_what_it_says_in_their_place_is_a_status() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let tree = A11yTree::of(cx);
    tree.expect("Heading", &t!("app-list-a11y"));
    tree.expect("Heading", &t!("app-view-files"));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    // Someone with no other conversation, a while later (`menu_dismissed`).
    nimbra.update(cx, |n, _| n.menu_dismissed = None);
    open_row(&nimbra, cx, "near");
    opened(&nimbra, cx, "Ana Other");
    let none = A11yTree::of(cx).expect("Status", &t!("reading-person-none"));
    assert_eq!(none.live(), Some("Polite"));
}

/// Clicks the middle of what `selector` marks.
fn click_on(cx: &mut VisualTestContext, selector: &'static str) {
    redraw(cx);
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("no {selector}"));
    cx.simulate_click(bounds.center(), gpui::Modifiers::none());
}

#[test]
fn the_picture_and_the_line_under_the_name_open_the_card_as_the_name_does() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    // Besides the open one: `plan`, `mine`, `trio`, `old` and `forged`, which she was sent.
    let count = t!("reading-person-count", n = 5);
    // Counted while the mail was still coming: told by the next reading.
    nimbra.update(cx, |n, cx| {
        *n.person_counts.borrow_mut() = Default::default();
        cx.notify();
    });
    until(&nimbra, cx, "they are counted", |n| {
        n.person_counts
            .borrow()
            .known(ANA)
            .is_some_and(|known| known == person_line::Count::Exactly(5))
    });
    redraw(cx);
    let name = A11yTree::of(cx).expect("Button", &on_name("Ana Silva"));
    assert_eq!(name.description(), Some(count.as_ref()));
    for selector in ["message-face-0", "person-about-0"] {
        nimbra.update(cx, |n, _| n.menu_dismissed = None);
        click_on(cx, selector);
        filled(&nimbra, cx);
        redraw(cx);
        assert!(
            cx.debug_bounds("person-card-open").is_some(),
            "its arrow up"
        );
        let (talks, _) = listed(&nimbra, cx);
        assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.debug_bounds("person-card-open").is_none(), "and down");
    }
}

#[test]
fn the_address_is_beside_the_name_only_when_it_has_to_be_checked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    until(&nimbra, cx, "they are counted", |n| {
        n.person_counts.borrow().known(ANA).is_some()
    });
    redraw(cx);
    assert!(cx.debug_bounds("header-address").is_none());
    nimbra.read_with(cx, |n, _| {
        let known = Some(person_line::Count::Exactly(5));
        let mail = n.mails[n.selected].clone();
        let checks = |mail: &Mail, count| n.address_to_check(mail, 0, &mail.header, count);
        assert!(!checks(&mail, known) && !checks(&mail, None));
        assert!(checks(&mail, Some(person_line::Count::Exactly(0))), "new");
        let mut failed = mail.clone();
        failed.header.authenticity = mail::Authenticity::Fail;
        assert!(checks(&failed, known), "failed its checks");
        let mut named = mail.clone();
        named.header.from.name = "security@bank.example".into();
        assert!(checks(&named, known), "named as another address");
        named.header.from.name = ANA.into();
        assert!(!checks(&named, known), "its own is the name already");
        let mut spam = mail.clone();
        spam.labels.push("SPAM".into());
        assert!(checks(&spam, known), "in Spam");
        // The user's own answer is not what has to be checked.
        let mut own = failed.clone();
        own.header.own_copy = true;
        assert!(!checks(&own, known));
    });
    // Someone new, held by Gatekeeper.
    nimbra.update(cx, |n, cx| {
        n.mailbox = View::Screener;
        cx.notify();
    });
    redraw(cx);
    assert!(cx.debug_bounds("header-address").is_some());
}

#[test]
fn a_drag_over_the_name_and_address_copies_them() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let [x0, y0, x1, y1] = A11yTree::of(cx)
        .expect("Heading", "Ana Silva")
        .bounds()
        .expect("its place");
    let scale = f64::from(cx.update(|window, _| window.scale_factor()));
    let at = |x: f64, y: f64| point(px((x / scale) as f32), px((y / scale) as f32));
    let none = Modifiers::none();
    // The name's line and the address's, centred together.
    let (middle, line) = ((y0 + y1) / 2., 8. * scale);
    cx.simulate_mouse_down(at(x0 + 1., middle - line), MouseButton::Left, none);
    cx.simulate_mouse_move(at(x1 - 1., middle + line), MouseButton::Left, none);
    cx.simulate_mouse_up(at(x1 - 1., middle + line), MouseButton::Left, none);
    cx.simulate_keystrokes("ctrl-c");
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("Ana Silva\nana@example.com")
    );
    assert!(nimbra.read_with(cx, |n, _| n.menu_open()), "it stays open");
}

#[test]
fn a_lines_copy_button_copies_all_of_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    // The name's, then the address's.
    let copies: Vec<_> = A11yTree::of(cx)
        .with_role("Button")
        .into_iter()
        .filter(|b| b.label() == Some(&*t!("actions-menu-copy")))
        .collect();
    press(cx, copies.get(1).expect("the address's Copy"));
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(ANA)
    );
    assert!(nimbra.read_with(cx, |n, _| n.menu_open()), "it stays open");
}

#[test]
fn a_colour_picked_on_the_card_colours_their_initials() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let short = nimbra.read_with(cx, |n, _| n.person_card.as_ref().expect("a card").height());
    let face = A11yTree::of(cx).expect("Button", &t!("actions-menu-avatar-color"));
    press(cx, &face);
    redraw(cx);
    let card = nimbra.read_with(cx, |n, _| n.person_card.clone().expect("still open"));
    assert_eq!(
        card.height(),
        short,
        "over the name: the card keeps its size"
    );
    A11yTree::of(cx).expect("RadioGroup", &t!("actions-menu-avatar-color"));
    let (name, hex) = nimbra_core::label_colors::PALETTE[6];
    let blue = A11yTree::of(cx).expect("RadioButton", &super::space_menu::color_name(name));
    press(cx, &blue);
    redraw(cx);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.avatar_color(ANA), Some(hex));
        assert!(n.menu_open(), "it stays open for another");
    });
    assert_eq!(
        crate::data::tone_of(ANA, "Ana Silva").stops(),
        crate::data::picked_tone(ANA).expect("picked").stops()
    );
    // With the keys: their initials are last, and ← and → go through the colours.
    let colors = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        redraw(cx);
        nimbra.read_with(cx, |n, cx| {
            let (view, ..) = n.menu_inline.as_ref().expect("still open");
            view.read(cx).colors.is_some()
        })
    };
    cx.simulate_keystrokes("up enter");
    assert!(!colors(&nimbra, cx), "closed again");
    cx.simulate_keystrokes("enter right");
    assert!(colors(&nimbra, cx));
    let (_, next) = nimbra_core::label_colors::PALETTE[7];
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.avatar_color(ANA), Some(next));
    });
}

#[test]
fn always_show_in_picks_where_their_mail_goes_and_stays_open() {
    use nimbra_core::settings::CategoryStyle;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    nimbra.update(cx, |n, _| {
        let id = n.account_id.clone();
        n.settings
            .inbox_categories
            .insert(id, CategoryStyle::ImportantOther);
    });
    opened(&nimbra, cx, "Ana Silva");
    let tree = A11yTree::of(cx);
    tree.expect("RadioGroup", &t!("reading-person-show-in"));
    let automatic = tree.expect("RadioButton", &t!("actions-menu-category-automatic"));
    assert_eq!(automatic.selected(), Some(true), "none picked yet");
    let other = nimbra.read_with(cx, |n, _| n.title(View::Other));
    press(cx, &tree.expect("RadioButton", &other));
    cx.run_until_parked();
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.menu_open()), "it stays open");
    let now = A11yTree::of(cx).expect("RadioButton", &other);
    assert_eq!(now.selected(), Some(true));
}

#[test]
fn a_card_with_too_little_room_lists_fewer_and_stays_under_the_name() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_resize(gpui::size(px(1280.), px(560.)));
    redraw(cx);
    opened(&nimbra, cx, "Ana Silva");
    let (name_bottom, top, h, card) = nimbra.read_with(cx, |n, cx| {
        let key = (cx.windows()[0].window_id(), Menu::Person(0));
        let bottom = n.menu_anchors.borrow().get(&key).map(|a| a.1);
        let (_, (_, y, _, h), _) = n.menu_inline.as_ref().expect("drawn in the window");
        (bottom, *y, *h, n.person_card.clone().expect("open"))
    });
    let name_bottom = name_bottom.expect("the name's place");
    assert!(
        top > name_bottom,
        "under the name: {top} after {name_bottom}"
    );
    let end = cx.update(|window, _| crate::ui::from_screen(window.viewport_size().height));
    assert!(top + h <= end - 8. + 0.5, "{top} + {h} in {end}");
    assert!(card.presses().len() < 7, "fewer than all it found");
}

#[test]
fn asked_for_from_settings_it_opens_under_the_name_in_the_main_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    let main = cx.update(|window, _| window.window_handle());
    crate::MAIN_WINDOW.with(|m| m.set(Some(main)));
    nimbra.update(cx, |n, cx| {
        n.open_settings_on(Some(settings_window::Tab::Accounts), None, cx)
    });
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |n, _| n.settings_window)
        .expect("Settings opens");
    // As a change in Settings left it with the keyboard.
    cx.update_window(settings.into(), |_, window, cx| {
        nimbra.update(cx, |n, cx| n.open_person(0, window, cx))
    })
    .expect("Settings is open");
    filled(&nimbra, cx);
    let (host, top, name_bottom) = nimbra.read_with(cx, |n, _| {
        let (_, (_, y, _, _), host) = n.menu_inline.as_ref().expect("drawn in a window");
        let key = (main.window_id(), Menu::Person(0));
        (*host, *y, n.menu_anchors.borrow().get(&key).map(|a| a.1))
    });
    crate::MAIN_WINDOW.with(|m| m.set(None));
    assert_eq!(host, main, "in the window with the name");
    assert!(
        top > name_bottom.expect("the name's place"),
        "under the name"
    );
}

#[test]
fn a_pick_on_a_line_cut_short_reaches_the_end_of_all_of_it() {
    use super::person_card::in_whole;
    let whole = "bounce-1234-abcdef@news.example.com";
    let shown = "bounce-1234-ab…";
    assert_eq!(in_whole(whole, whole, 9), 9);
    assert_eq!(in_whole(whole, shown, 9), 9);
    // On the "…", or past it.
    assert_eq!(in_whole(whole, shown, 14), whole.len());
    assert_eq!(in_whole(whole, shown, shown.len()), whole.len());
    // Never inside a letter of several bytes.
    let name = "Zoë Ångström";
    assert_eq!(in_whole(name, "Zoë…", "Zoë…".len()), name.len());
}

#[test]
fn the_keys_stay_on_what_they_were_on_when_the_card_lists_fewer() {
    use super::person_card::Press;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let mut all = nimbra.read_with(cx, |n, _| n.person_card.clone().expect("a card"));
    all.room = None;
    let mut fewer = all.clone();
    fewer.room = Some(all.least());
    let at = |press| {
        all.presses()
            .iter()
            .position(|p| *p == press)
            .expect("listed")
    };
    let now = |press| fewer.press_now(&all, at(press)).map(|i| fewer.presses()[i]);
    assert_eq!(now(Press::Talk(0)), Some(Press::Talk(0)));
    assert_eq!(now(Press::Color), Some(Press::Color));
    assert_eq!(now(Press::Talk(2)), None);
    assert_eq!(now(Press::File(0)), None);
}

/// A card in a message's own window can be of another account than the open conversation's.
#[test]
fn always_show_in_offers_the_categories_of_the_accounts_own_inbox() {
    use nimbra_core::settings::CategoryStyle;
    let mut app = gpui::TestAppContext::single();
    let other = Fake::new("me@work.example");
    let (_one, ids, nimbra, cx) = launched_with_others(&mut app, &[other]);
    nimbra.update(cx, |n, _| {
        let open = n.account_id.clone();
        let other = ids.iter().find(|id| **id != open).expect("another").clone();
        let styles = &mut n.settings.inbox_categories;
        styles.insert(open.clone(), CategoryStyle::ImportantOther);
        styles.insert(other.clone(), CategoryStyle::Off);
        let client = n.client_for(Some(&open)).expect("signed in");
        let holds = |account: &str| {
            let (choices, _) = n.category_choices(ANA, account, &client);
            choices
                .iter()
                .flatten()
                .any(|(_, view)| *view == View::Other)
        };
        assert!(holds(&open));
        assert!(!holds(&other));
    });
}

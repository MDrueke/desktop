//! The Save attachments step of a quick action, on an account in memory whose messages have
//! files: what is saved, and that a mail whose files are not all there stays where it is.

use super::*;
use crate::app::app_tests::{asked_of, fake_provider, rows, signed_in_to};
use crate::quick_actions::{QuickAction, Then};
use nimbra_core::testing::Fake;
use std::path::PathBuf;

/// `Fake` whose conversations have these files, each in a message of its own: one called
/// `broken` can't be downloaded, one called `binned` is of a message in Trash.
struct WithFiles(Arc<Fake>, HashMap<String, Vec<&'static str>>);

impl mail::Provider for WithFiles {
    fake_provider!(but threads and downloads);

    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.0.thread(id)?;
        let files = self.1.get(id).cloned().unwrap_or_default();
        if files.contains(&"locked") {
            messages[0].security.encryption = crate::smime::Encryption::Locked;
        }
        for (n, name) in files.into_iter().enumerate() {
            let mut message = self.0.thread(id)?.remove(0);
            message.key = format!("{id}-{n}");
            message.bin = (name == "binned").then_some(mail::Bin::Trash);
            message.attachments = vec![mail::Attachment {
                message_id: message.key.clone(),
                attachment_id: name.into(),
                name: name.into(),
                mime: "application/pdf".into(),
                size: 4,
                rfc_message_id: None,
            }];
            messages.push(message);
        }
        Ok(messages)
    }
    fn download(&self, message_id: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
        anyhow::ensure!(
            attachment_id != "broken",
            "the server closed the connection"
        );
        Ok(format!("{message_id} {attachment_id}").into_bytes())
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

/// A folder of the test's own, gone with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("nimbra-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("a folder to save to");
        Folder(dir)
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0)
            .expect("the folder")
            .map(|file| file.unwrap().file_name().to_string_lossy().into())
            .collect();
        names.sort();
        names
    }

    /// Saves there and archives.
    fn action(&self) -> QuickAction {
        QuickAction {
            id: "quick-1".into(),
            name: "File".into(),
            save_to: Some(self.0.to_string_lossy().into()),
            then: Then::Archive,
            ..Default::default()
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// t1 and t2 in the inbox, with these files.
fn server(t1: &[&'static str], t2: &[&'static str]) -> (Arc<Fake>, Arc<WithFiles>) {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    let files = [("t1", t1), ("t2", t2)].map(|(id, files)| (id.to_string(), files.to_vec()));
    let with = Arc::new(WithFiles(fake.clone(), files.into_iter().collect()));
    (fake, with)
}

fn start(
    nimbra: &Entity<Nimbra>,
    on: &[usize],
    action: &QuickAction,
    cx: &mut gpui::VisualTestContext,
) {
    crate::quick_actions::set_current(vec![action.clone()]);
    nimbra.update(cx, |n, cx| {
        n.selected = on[0];
        n.reader_idle = false;
        n.picked = match on {
            [_] => Default::default(),
            rows => rows.iter().copied().collect(),
        };
        n.run_quick_action("quick-1", cx);
    });
}

fn notice(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    let said = |n: &Nimbra| n.notice.clone().or_else(|| n.notice_shown.clone());
    nimbra.read_with(cx, |n, _| said(n).unwrap_or_default().to_string())
}

#[test]
fn the_files_of_every_message_are_saved_before_the_mail_is_archived() {
    let folder = Folder::new("quick-save-all");
    // Two called alike are two files; one deleted is none of it.
    let (fake, with) = server(&["Plan.pdf", "Plan.pdf", "../Bill.pdf", "binned"], &[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    start(&nimbra, &[0], &folder.action(), cx);
    // Still there while its files are saved.
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    cx.run_until_parked();
    let files = folder.files();
    assert_eq!(files.len(), 3, "{files:?}");
    assert!(files.contains(&"Plan.pdf".to_string()) && files.contains(&"Plan 2.pdf".to_string()));
    assert_eq!(rows(&nimbra, cx), ["t2"]);
    assert_eq!(asked_of(&fake, "t1"), ["Archive"]);
    let name = crate::saving::folder_name(&folder.0);
    let said = t!("quick-saved", folder = name, n = 3);
    assert_eq!(notice(&nimbra, cx), said.to_string());

    // Undo brings the mail back and leaves the files; again, nothing is saved twice.
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    assert_eq!(folder.files(), files);
    start(&nimbra, &[0], &folder.action(), cx);
    cx.run_until_parked();
    assert_eq!(folder.files(), files);
    assert_eq!(rows(&nimbra, cx), ["t2"]);
}

#[test]
fn a_mail_with_a_file_that_is_not_saved_stays_and_the_file_is_named() {
    let folder = Folder::new("quick-save-broken");
    let (fake, with) = server(&["One.pdf", "broken"], &["Two.pdf"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    start(&nimbra, &[0, 1], &folder.action(), cx);
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(asked_of(&fake, "t2"), ["Archive"]);
    assert!(folder.files().contains(&"Two.pdf".to_string()));
    let said = notice(&nimbra, cx);
    assert!(
        said.contains("broken") && said.contains("closed the connection"),
        "{said}"
    );
}

#[test]
fn nothing_is_done_where_the_folder_is_not_there() {
    let folder = Folder::new("quick-save-gone");
    let (fake, with) = server(&["One.pdf"], &[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    let gone = folder.0.join("gone").to_string_lossy().to_string();
    // Neither one that is gone, nor one of another system, nor beside the app itself.
    for place in [gone.as_str(), "relative"] {
        let action = QuickAction {
            star: Some(true),
            save_to: Some(place.into()),
            ..folder.action()
        };
        start(&nimbra, &[0], &action, cx);
        cx.run_until_parked();
        assert!(asked_of(&fake, "t1").is_empty());
        assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
        let said = notice(&nimbra, cx);
        let why = t!("quick-no-save-folder", folder = place);
        assert!(said.contains(why.as_ref()), "{said}");
    }
}

#[test]
fn a_mail_that_cannot_be_decrypted_stays() {
    let folder = Folder::new("quick-save-locked");
    let (fake, with) = server(&["locked"], &[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    start(&nimbra, &[0], &folder.action(), cx);
    cx.run_until_parked();
    assert!(asked_of(&fake, "t1").is_empty());
    assert!(folder.files().is_empty());
    assert!(notice(&nimbra, cx).contains(t!("quick-locked").as_ref()));
}

/// A mail without files still gets the other steps, and an action of that step alone only
/// says what it saved.
#[test]
fn without_files_the_other_steps_are_done() {
    let folder = Folder::new("quick-save-none");
    let (_, with) = server(&[], &["One.pdf"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    let only = QuickAction {
        then: Then::Stay,
        ..folder.action()
    };
    start(&nimbra, &[1], &only, cx);
    cx.run_until_parked();
    let name = crate::saving::folder_name(&folder.0);
    assert_eq!(
        notice(&nimbra, cx),
        t!("quick-saved", folder = name, n = 1).to_string()
    );
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    start(&nimbra, &[0], &folder.action(), cx);
    cx.run_until_parked();
    assert_eq!(notice(&nimbra, cx), t!("quick-no-files").to_string());
    assert_eq!(rows(&nimbra, cx), ["t2"]);
}

/// Another mailbox opened while the files are saved: they are, and nothing else is done.
#[test]
fn with_another_mailbox_open_meanwhile_the_other_steps_are_left() {
    let folder = Folder::new("quick-save-away");
    let (fake, with) = server(&["One.pdf"], &[]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    start(&nimbra, &[0], &folder.action(), cx);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    assert_eq!(folder.files(), ["One.pdf"]);
    assert!(asked_of(&fake, "t1").is_empty());
    let said = notice(&nimbra, cx);
    assert!(said.contains(t!("quick-saved-only").as_ref()), "{said}");
}

/// One the first look left alone (its account was not connected, say) is not put away once
/// the others' files are saved, though it could be by then: its own are not.
#[test]
fn a_mail_left_alone_before_the_save_is_not_put_away_after_it() {
    let folder = Folder::new("quick-save-barred");
    let (fake, with) = server(&["One.pdf"], &["Two.pdf"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    nimbra.update(cx, |n, cx| {
        let kept = n.undo_key(0).expect("a conversation");
        let place = folder.0.to_string_lossy().to_string();
        let left = vec![(crate::quick_actions::Left::NotConnected, kept.1.clone())];
        let saved = quick_save::Saved::to(place, left, [kept].into_iter().collect());
        n.save_then_run(&folder.action(), saved, &[1], &[0, 1], &[], cx);
    });
    cx.run_until_parked();
    assert_eq!(folder.files(), ["Two.pdf"]);
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(asked_of(&fake, "t2"), ["Archive"]);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
}

/// A message that comes while the files are saved may have files too: its mail stays.
#[test]
fn a_mail_with_a_new_message_meanwhile_stays() {
    let folder = Folder::new("quick-save-newer");
    let (fake, with) = server(&["One.pdf"], &["Two.pdf"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    start(&nimbra, &[0, 1], &folder.action(), cx);
    nimbra.update(cx, |n, _| n.mails[0].timestamp_ms += 1_000);
    cx.run_until_parked();
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(asked_of(&fake, "t2"), ["Archive"]);
    let said = notice(&nimbra, cx);
    assert!(said.contains(t!("quick-saved-only").as_ref()), "{said}");
}

/// The list left meanwhile, a file that was not saved is still named.
#[test]
fn a_file_not_saved_is_named_with_another_mailbox_open() {
    let folder = Folder::new("quick-save-away-broken");
    let (_, with) = server(&["broken"], &["Two.pdf"]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@example.com", with);
    start(&nimbra, &[0, 1], &folder.action(), cx);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    let said = notice(&nimbra, cx);
    assert!(said.contains("broken"), "{said}");
    assert!(said.contains(t!("quick-saved-only").as_ref()), "{said}");
}

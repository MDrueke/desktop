//! Files over a real kept store (`MailStore::files`), in GPUI's test app with a server in
//! memory, as `app_tests`.

use super::app_tests::{downloaded, launched_after, wait};
use super::*;
use nimbra_core::mail::FileKind;
use nimbra_core::testing::Fake;

fn file(name: &str, mime: &str, key: &str) -> mail::Attachment {
    mail::Attachment {
        message_id: key.into(),
        attachment_id: format!("a-{name}"),
        name: name.into(),
        mime: mime.into(),
        size: 2048,
        rfc_message_id: None,
    }
}

/// A conversation with one file, sent by `sender`, `minutes` ago.
fn with_file(fake: &Fake, id: &str, labels: &[&str], minutes: i64, att: mail::Attachment) {
    let now = chrono::Utc::now().timestamp_millis();
    let mut thread = Fake::thread(id, labels, now - minutes * 60_000);
    thread.has_attachments = Some(true);
    fake.add(thread);
    fake.files.lock().unwrap().insert(id.into(), vec![att]);
}

/// The names of the files listed, in order.
fn names(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.files
            .shown
            .iter()
            .map(|f| f.file.attachment.name.clone())
            .collect()
    })
}

/// Waits for the files to be read (in the background, from the store).
fn listed(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, count: usize) {
    for _ in 0..200 {
        if names(nimbra, cx).len() == count {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
        wait(cx, Duration::from_millis(50));
    }
    panic!("{count} files listed, not {:?}", names(nimbra, cx));
}

#[test]
fn files_lists_the_kept_files_newest_first_filters_them_and_opens_one_at_its_message() {
    let fake = Fake::new("me@example.com");
    with_file(
        &fake,
        "t-plan",
        &["INBOX"],
        30,
        file("Plan.pdf", "application/pdf", "t-plan-1"),
    );
    with_file(
        &fake,
        "t-photo",
        &["INBOX"],
        10,
        file("photo.png", "image/png", "t-photo-1"),
    );
    with_file(
        &fake,
        "t-junk",
        &["TRASH"],
        5,
        file("junk.pdf", "application/pdf", "t-junk-1"),
    );
    with_file(
        &fake,
        "t-old",
        &["INBOX"],
        60,
        file("budget.xlsx", "", "t-old-1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_after(&mut app, std::slice::from_ref(&fake), |_| {
        let mut settings = crate::settings::load();
        settings.keep_mail = nimbra_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
    });
    // Everything kept, Trash too.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Trash, cx));
    for _ in 0..600 {
        if nimbra.read_with(cx, |n, _| n.fills[&n.account_id].progress().done) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Files, cx));
    // Newest first; what is in Trash is left out.
    listed(&nimbra, cx, 3);
    assert_eq!(names(&nimbra, cx), ["photo.png", "Plan.pdf", "budget.xlsx"]);
    nimbra.read_with(cx, |n, _| {
        // Each conversation once, for the reader and the toolbar.
        assert_eq!(n.mails.len(), 3);
        assert!(
            n.files
                .shown
                .iter()
                .all(|f| n.mails[f.row].id.as_deref() == Some(f.file.thread_id.as_str()))
        );
    });

    // PDFs only: the type menu lists every kind there is, with how many.
    nimbra.update(cx, |n, cx| {
        let t = n.theme();
        let (items, counts) = n.file_kind_items(&t);
        assert_eq!(
            items.len(),
            4,
            "All files, then Images, PDFs and Spreadsheets"
        );
        assert_eq!(counts[0].as_ref(), "3");
        let pdfs = n
            .files
            .kind_items
            .iter()
            .position(|k| *k == Some(FileKind::Pdf))
            .expect("PDFs listed");
        n.pick_file_filter(Menu::FileKinds, pdfs, cx)
    });
    listed(&nimbra, cx, 1);
    assert_eq!(names(&nimbra, cx), ["Plan.pdf"]);

    // From someone else: nothing, then everything again.
    nimbra.update(cx, |n, cx| {
        n.files.filter.from = Some(nimbra_core::mailstore::FileFrom::Address(
            "nobody@example.com".into(),
        ));
        n.load_files(cx)
    });
    listed(&nimbra, cx, 0);
    nimbra.update(cx, |n, cx| n.show_all_files(cx));
    listed(&nimbra, cx, 3);

    // By name, any case. Back no longer goes to a conversation of the longer list.
    nimbra.update(cx, |n, cx| {
        n.files_step(1, cx);
        n.files_step(1, cx);
        n.files_step(1, cx);
    });
    nimbra.update(cx, |n, cx| {
        n.files.filter.name = "PLAN".into();
        n.load_files(cx)
    });
    listed(&nimbra, cx, 1);
    nimbra.update(cx, |n, cx| {
        assert!(!n.can_go_back() && !n.can_go_forward());
        n.go_back(cx);
    });
    nimbra.update(cx, |n, cx| n.show_all_files(cx));
    listed(&nimbra, cx, 3);

    // K opens the first file's conversation, from the plan's (opened by going back above),
    // then J the next; its card is the one outlined.
    nimbra.update(cx, |n, cx| n.files_step(-1, cx));
    nimbra.update(cx, |n, cx| n.files_step(1, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("t-plan"));
        let plan = &n.files.shown[1].file.attachment;
        assert!(n.file_target(plan));
        assert!(!n.file_target(&n.files.shown[0].file.attachment));
    });

    // No split, nothing open: J lights the first file (the keys are on it).
    nimbra.update(cx, |n, cx| {
        n.look.no_split = true;
        n.reset_list();
        n.files.cursor = None;
        n.list_cursor = false;
        n.files_step(1, cx);
    });
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.file_at_cursor(&n.listed_files()), Some(0));
        assert!(n.list_fills() && n.file_lit(n.files.shown[0].row));
    });
    nimbra.update(cx, |n, _| n.look.no_split = false);

    // Shift with Down picks files, each ticked, not conversations; X takes one out.
    nimbra.update(cx, |n, cx| {
        n.files_step(-1, cx);
        n.pick_more(1, cx);
        n.pick_more(1, cx);
    });
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.files.picked.len(), 3);
        assert!(n.picked.is_empty());
    });
    nimbra.update(cx, |n, cx| {
        n.pick_more(-1, cx);
        n.pick_thread(cx);
    });
    nimbra.read_with(cx, |n, _| assert_eq!(n.files.picked.len(), 1));
    nimbra.update(cx, |n, cx| {
        n.files.picked.clear();
        cx.notify();
    });

    // No split: a click on a file opens its conversation in the list's place, as a row's
    // click does, not the reader's idle page.
    nimbra.update(cx, |n, cx| {
        n.look.no_split = true;
        n.reset_list();
        n.click_file(0, gpui::Modifiers::default(), cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.list_open && !n.reader_idle);
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("t-photo"));
        assert!(n.file_target(&n.files.shown[0].file.attachment));
    });

    // Space: with the conversation in the list's place it pages that, as anywhere else.
    nimbra.update(cx, |n, cx| assert!(!n.files_look(cx)));
    // With the list in view, it looks at the file the keys are on: Quick Look on the
    // Mac; elsewhere a PDF or picture opens in the system's viewer, anything else is shown
    // in its folder, never opened in its own app.
    nimbra.update(cx, |n, cx| {
        n.look.no_split = false;
        n.reset_list();
        n.files.cursor = None;
        assert!(n.files_look(cx));
        // None lit yet: the first.
        assert_eq!(n.file_at_cursor(&n.listed_files()), Some(0));
        let file = |k: usize| n.files.shown[k].file.attachment.clone();
        let (photo, plan, sheet) = (file(0), file(1), file(2));
        for att in [&photo, &plan, &sheet] {
            assert_eq!(super::files_view::space_fetch(att, true), Fetch::Preview);
        }
        assert_eq!(super::files_view::space_fetch(&photo, false), Fetch::Open);
        assert_eq!(super::files_view::space_fetch(&plan, false), Fetch::Open);
        assert_eq!(super::files_view::space_fetch(&sheet, false), Fetch::Show);
    });
}

#[test]
fn a_launch_left_on_files_lists_them_rather_than_waiting_on_the_loading_screen() {
    let fake = Fake::new("me@example.com");
    with_file(
        &fake,
        "t-plan",
        &["INBOX"],
        30,
        file("Plan.pdf", "application/pdf", "t-plan-1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_after(&mut app, std::slice::from_ref(&fake), |ids| {
        let mut settings = crate::settings::load();
        settings.keep_mail = nimbra_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
        let place = crate::place::Place::of(&ids[0], View::Files, None).expect("a place");
        crate::place::save(place);
    });
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::Files);
        assert!(n.status == Status::Ready);
        assert!(n.files.find.is_some(), "its Find field");
    });
    for _ in 0..600 {
        if nimbra.read_with(cx, |n, _| n.fills[&n.account_id].progress().done) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    nimbra.update(cx, |n, cx| n.refresh(cx));
    listed(&nimbra, cx, 1);
}

/// `servers` launched with everything they have kept here, Files not opened yet.
fn all_kept<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, ids, nimbra, cx) = launched_after(app, servers, |_| {
        let mut settings = crate::settings::load();
        settings.keep_mail = nimbra_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
    });
    let done = |n: &Nimbra| {
        let done = |id| n.fills.get(id).is_some_and(|fill| fill.progress().done);
        ids.iter().all(done)
    };
    for _ in 0..600 {
        if nimbra.read_with(cx, |n, _| done(n)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        wait(cx, Duration::from_secs(1));
    }
    assert!(nimbra.read_with(cx, |n, _| done(n)), "all kept");
    (one, ids, nimbra, cx)
}

/// A photo, a plan and a budget, newest first, in three conversations of the Inbox, and a
/// newer one with no file.
fn three_files() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    let mut note = Fake::thread("t-note", &["INBOX"], now - 60_000);
    note.has_attachments = Some(false);
    fake.add(note);
    for (id, minutes, name) in [
        ("t-photo", 10, "photo.png"),
        ("t-plan", 30, "Plan.pdf"),
        ("t-old", 60, "budget.xlsx"),
    ] {
        with_file(
            &fake,
            id,
            &["INBOX"],
            minutes,
            file(name, "", &format!("{id}-1")),
        );
    }
    fake
}

/// The threads archived, trashed or put back on the server, in order.
fn moved(fake: &Fake) -> Vec<(String, String)> {
    let mut asked = fake.asked();
    asked.retain(|(_, what)| !what.starts_with("Mark"));
    asked
}

fn did(thread: &str, what: &str) -> (String, String) {
    (thread.into(), what.into())
}

/// The conversation a key acts on, and the one of the file lit in the list.
fn on_and_lit(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> (Option<String>, Option<String>) {
    nimbra.read_with(cx, |n, _| {
        let id = |row: usize| n.mails[row].id.clone();
        let lit = n.file_at_cursor(&n.listed_files());
        let lit = lit.map(|k| n.files.shown[k].row).filter(|&r| n.file_lit(r));
        (
            (!n.aimless()).then(|| id(n.selected)).flatten(),
            lit.and_then(id),
        )
    })
}

#[test]
fn undo_in_files_takes_back_what_was_done_and_nothing_else() {
    let fake = three_files();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = all_kept(&mut app, std::slice::from_ref(&fake));
    // Archived in the Inbox, taken back from Files, which does not list it.
    nimbra.update(cx, |n, cx| {
        n.select_mailbox_now(View::Inbox, cx);
        n.selected = n.row_of("t-note", &n.account_id.clone()).expect("listed");
        n.open_selected(cx);
        n.mark_done(cx);
        n.select_mailbox(View::Files, cx);
    });
    listed(&nimbra, cx, 3);
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    let first = [did("t-note", "Archive"), did("t-note", "Unarchive")];
    assert_eq!(moved(&fake), first);
    listed(&nimbra, cx, 3);

    // Trashed in Files, which is read again before Undo: with other rows, and with none.
    nimbra.update(cx, |n, cx| {
        n.click_file(1, gpui::Modifiers::default(), cx);
        n.remove_selected(mail::Change::Trash, cx);
        n.files.filter.name = "budget".into();
        n.load_files(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        assert_eq!(n.listed_files().len(), 1);
        n.undo(cx);
        n.show_all_files(cx);
    });
    cx.run_until_parked();
    assert_eq!(
        moved(&fake)[2..],
        [did("t-plan", "Trash"), did("t-plan", "Untrash")]
    );
    nimbra.read_with(cx, |n, _| assert_eq!(n.listed_files().len(), 3));
}

#[test]
fn the_file_lit_is_of_the_conversation_a_key_acts_on() {
    let fake = three_files();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = all_kept(&mut app, std::slice::from_ref(&fake));
    let same = |id: &str| (Some(id.to_string()), Some(id.to_string()));
    nimbra.update(cx, |n, cx| {
        n.look.no_split = true;
        n.reset_list();
        n.select_mailbox(View::Files, cx);
    });
    listed(&nimbra, cx, 3);
    assert_eq!(on_and_lit(&nimbra, cx), (None, None));
    // No split: J lights the second, and it stays the one as the files are read again.
    nimbra.update(cx, |n, cx| {
        n.files_step(1, cx);
        n.files_step(1, cx);
    });
    assert_eq!(on_and_lit(&nimbra, cx), same("t-plan"));
    nimbra.update(cx, |n, cx| n.load_files(cx));
    cx.run_until_parked();
    assert_eq!(on_and_lit(&nimbra, cx), same("t-plan"));
    // Ctrl-click (⌘) moves the keys to the file it picks.
    let ctrl = gpui::Modifiers {
        control: true,
        ..Default::default()
    };
    nimbra.update(cx, |n, cx| n.click_file(2, ctrl, cx));
    assert_eq!(on_and_lit(&nimbra, cx), same("t-old"));
    // Space too, and Trash takes what is lit; the next is lit after. (Its file counts as on
    // its way already, so none is saved in this computer's Downloads and shown there.)
    nimbra.update(cx, |n, cx| {
        let key = super::reading::attachment_key(&n.files.shown[2].file.attachment);
        n.attachment_busy.insert(key, Fetch::Show);
        assert!(n.files_look(cx));
    });
    assert_eq!(on_and_lit(&nimbra, cx), same("t-old"));
    nimbra.update(cx, |n, cx| n.remove_selected(mail::Change::Trash, cx));
    cx.run_until_parked();
    assert_eq!(moved(&fake), [did("t-old", "Trash")]);
    assert_eq!(on_and_lit(&nimbra, cx), same("t-plan"));
}

#[test]
fn files_read_again_keep_the_open_conversation_and_leave_out_what_went() {
    let fake = three_files();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = all_kept(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Files, cx));
    listed(&nimbra, cx, 3);
    // Listed without their messages' text; the one opened reads its own.
    nimbra.read_with(cx, |n, _| assert!(n.mails.iter().all(|m| !m.loaded)));
    nimbra.update(cx, |n, cx| n.click_file(1, gpui::Modifiers::default(), cx));
    cx.run_until_parked();
    let open = |n: &Nimbra| (n.mails[n.selected].id.clone(), n.mails[n.selected].loaded);
    let plan = (Some("t-plan".to_string()), true);
    nimbra.read_with(cx, |n, _| assert_eq!(open(n), plan));
    // Trashed a moment ago elsewhere here, and not kept so yet: left out.
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.pending.remove(View::AllMail, &account, "t-photo");
        n.pending.remove(View::Files, &account, "t-photo");
        n.load_files(cx);
    });
    cx.run_until_parked();
    assert_eq!(names(&nimbra, cx), ["Plan.pdf", "budget.xlsx"]);
    // Still open, its messages here all along.
    nimbra.read_with(cx, |n, _| {
        assert_eq!(open(n), plan);
        assert!(!n.reader_idle);
    });
    // A filter without it: the reader waits, rather than show the conversation in its place.
    nimbra.update(cx, |n, cx| {
        n.files.filter.name = "budget".into();
        n.load_files(cx);
    });
    cx.run_until_parked();
    assert_eq!(names(&nimbra, cx), ["budget.xlsx"]);
    assert_eq!(on_and_lit(&nimbra, cx), (None, None));
    nimbra.read_with(cx, |n, _| assert!(n.reader_idle));
}

#[test]
fn new_mail_brings_its_files_while_files_is_open() {
    let fake = three_files();
    let other = Fake::new("home@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = all_kept(&mut app, &[fake.clone(), other]);
    for (view, id, name) in [
        (View::Files, "t-new", "new.pdf"),
        (View::every(View::Files), "t-newer", "newer.pdf"),
    ] {
        let had = match view {
            View::Files => 3,
            _ => 4,
        };
        nimbra.update(cx, |n, cx| n.select_mailbox(view, cx));
        listed(&nimbra, cx, had);
        downloaded(&nimbra, cx);
        with_file(&fake, id, &["INBOX"], 0, file(name, "", &format!("{id}-1")));
        *fake.changes.lock().unwrap() = mail::Changes {
            latest: id.into(),
            threads: vec![id.into()],
            ..Default::default()
        };
        // As the shown account's change feed says so.
        nimbra.update(cx, |n, cx| {
            n.sync_owed = true;
            n.keep_up(cx);
        });
        cx.run_until_parked();
        let now = names(&nimbra, cx);
        assert_eq!((now.len(), now[0].as_str()), (had + 1, name));
    }
}

#[test]
fn save_all_goes_on_past_a_file_that_fails_and_keeps_it_picked() {
    let fake = three_files();
    let other = Fake::new("home@example.com");
    // The newest, so the first asked for.
    with_file(
        &other,
        "t-lost",
        &["INBOX"],
        1,
        file("lost.pdf", "", "t-lost-1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = all_kept(&mut app, &[fake.clone(), other.clone()]);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Files), cx));
    listed(&nimbra, cx, 4);
    let folder = crate::folders::sandbox().join("cache").join("saved-files");
    std::fs::create_dir_all(&folder).expect("a folder to save in");
    other
        .offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    nimbra.update(cx, |n, cx| {
        n.save_to = crate::saving::SaveTo {
            folder: Some(folder.clone()),
            ask: false,
        };
        n.files.picked = n.files.shown.iter().map(|f| f.key()).collect();
        n.save_picked(cx);
    });
    cx.run_until_parked();
    let mut saved: Vec<String> = std::fs::read_dir(&folder)
        .expect("the folder")
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    saved.sort();
    assert_eq!(saved, ["Plan.pdf", "budget.xlsx", "photo.png"]);
    nimbra.read_with(cx, |n, _| {
        let left: Vec<_> = n.files.picked.iter().map(|k| k.2.as_str()).collect();
        assert_eq!(left, ["lost.pdf"]);
        let said = n.notice.clone().expect("said");
        assert!(said.contains('3') && said.contains("lost.pdf"), "{said}");
    });
}

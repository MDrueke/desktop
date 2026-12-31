//! Settings › Smart mailboxes, driven as a user does: one made, changed and deleted there,
//! and Apple Mail's brought over.

use super::super::Tab;
use super::*;
use crate::app::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use crate::app::app_tests::{OneApp, launched_with, server_with};
use crate::app::smart_mailbox_tests::{Smart, danas};
use crate::smart_mailboxes::{Condition, Field, How};
use gpui::{TestAppContext, VisualTestContext, WindowHandle};

/// The page, a screen reader connected to its window.
fn page(
    app: &mut TestAppContext,
) -> (
    OneApp,
    Entity<Nimbra>,
    WindowHandle<SettingsWindow>,
    VisualTestContext,
) {
    let (one, _, nimbra, cx) = launched_with(app, &[server_with("me@example.com", "a")]);
    cx.simulate_keystrokes("secondary-,");
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |n, _| n.settings_window)
        .expect("the Settings window opens");
    let mut cx = VisualTestContext::from_window(settings.into(), &cx.cx);
    screen_reader_on(&mut cx);
    settings
        .update(&mut cx, |s, _, cx| s.show(Tab::SmartMailboxes, None, cx))
        .expect("the Settings window is open");
    redraw(&mut cx);
    (one, nimbra, settings, cx)
}

fn click(cx: &mut VisualTestContext, words: &SharedString) {
    let button = A11yTree::of(cx).expect("Button", words);
    press(cx, &button);
    redraw(cx);
}

fn names() -> Vec<String> {
    let all = smart_mailboxes::all().into_iter();
    all.map(|mailbox| mailbox.name).collect()
}

/// The words the keyboard is on.
fn focused(cx: &mut VisualTestContext) -> String {
    let node = A11yTree::of(cx).focused().expect("the keys somewhere");
    node.label().unwrap_or_default().to_string()
}

#[test]
fn one_is_made_changed_and_deleted_without_leaving_settings() {
    let mut app = TestAppContext::single();
    let (_one, nimbra, _settings, mut cx) = page(&mut app);
    let cx = &mut cx;
    let _smart = Smart::new(Vec::new());
    redraw(cx);
    A11yTree::of(cx).expect("Label", &t!("settings-smart-none"));

    click(cx, &t!("smart-new"));
    A11yTree::of(cx).expect("Dialog", &t!("smart-title-new"));
    let over_main = nimbra.read_with(cx, |n, _| n.modal_open());
    assert!(!over_main, "the main window stays as it was");
    // The name, then four stops on, the first value.
    cx.simulate_input("Raj");
    cx.simulate_keystrokes("tab tab tab tab");
    cx.simulate_input("raj@example.com");
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert_eq!(names(), ["Raj"]);
    let tree = A11yTree::of(cx);
    assert!(tree.find("Dialog", &t!("smart-title-new")).is_none());
    assert_eq!(focused(cx), t!("smart-new").to_string());
    nimbra.read_with(cx, |n, _| {
        assert!(n.smart_shown().is_none(), "nothing opens behind Settings")
    });

    click(cx, &t!("settings-filter-edit-button"));
    cx.simulate_input("'s");
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert_eq!(names(), ["Raj's"]);
    assert_eq!(focused(cx), t!("settings-filter-edit-button").to_string());

    click(cx, &t!("settings-filter-delete"));
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert_eq!(names(), ["Raj's"], "Escape keeps it");
    click(cx, &t!("settings-filter-delete"));
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert!(names().is_empty());
}

#[test]
fn escape_and_the_window_closing_let_the_sheet_go() {
    let mut app = TestAppContext::single();
    let (_one, nimbra, settings, mut cx) = page(&mut app);
    let _smart = Smart::new(vec![danas()]);
    redraw(&mut cx);
    click(&mut cx, &t!("settings-filter-edit-button"));
    cx.simulate_input("x");
    cx.simulate_keystrokes("escape");
    redraw(&mut cx);
    assert!(nimbra.read_with(&cx, |n, _| n.smart_sheet.is_none()));
    assert_eq!(smart_mailboxes::all(), [danas()]);

    click(&mut cx, &t!("smart-new"));
    assert!(nimbra.read_with(&cx, |n, _| n.smart_sheet.is_some()));
    settings
        .update(&mut cx, |_, window, _| window.remove_window())
        .expect("it was open");
    cx.run_until_parked();
    assert!(nimbra.read_with(&cx.cx, |n, _| n.smart_sheet.is_none()));
}

#[test]
fn a_row_says_what_its_mailbox_takes() {
    let condition = |field, how, value: &str| Condition {
        field,
        how,
        value: value.into(),
    };
    let mut mailbox = danas();
    assert_eq!(conditions_line(&mailbox).as_ref(), "From begins with dana@");
    let build = condition(Field::Subject, How::Contains, "[build]");
    mailbox.conditions.push(build);
    let both = "From begins with dana@ · Subject contains [build]";
    assert_eq!(
        conditions_line(&mailbox),
        t!("settings-smart-any", conditions = both)
    );
    mailbox.any = false;
    assert_eq!(
        conditions_line(&mailbox),
        t!("settings-smart-all", conditions = both)
    );
}

/// Those found in Mail, the first of which the user has.
fn found() -> Found {
    let one = |name: &str| SmartMailbox {
        id: String::new(),
        name: name.into(),
        ..danas()
    };
    Found {
        mailboxes: vec![one("Dana's"), one("Raj"), one("Ana")],
        left_out: vec!["Today".into()],
    }
}

/// `found` brought over; what the row then says.
fn bring(
    settings: WindowHandle<SettingsWindow>,
    found: Found,
    copy: bool,
    cx: &mut VisualTestContext,
) -> SharedString {
    let said = settings
        .update(cx, |s, _, cx| {
            s.smart_found(found, copy, cx);
            s.smart_import_detail()
        })
        .expect("the Settings window is open");
    redraw(cx);
    said
}

#[cfg(target_os = "macos")]
#[test]
fn an_import_adds_what_is_not_here_yet_and_undo_takes_only_that_away() {
    let mut app = TestAppContext::single();
    let (_one, _, settings, mut cx) = page(&mut app);
    let _smart = Smart::new(vec![danas()]);
    redraw(&mut cx);
    A11yTree::of(&mut cx).expect("Button", &t!("smart-import"));
    let left_out = t!("smart-import-left-out", names = "Today");

    let said = bring(settings, found(), false, &mut cx);
    assert_eq!(names(), ["Dana's", "Raj", "Ana"]);
    let imported = t!("smart-imported", n = 2);
    assert_eq!(said.to_string(), format!("{imported} {left_out}"));

    click(&mut cx, &t!("actions-menu-undo"));
    assert_eq!(names(), ["Dana's"], "only what the import brought goes");
    assert_eq!(focused(&mut cx), t!("smart-import").to_string());

    bring(settings, found(), false, &mut cx);
    let said = bring(settings, found(), false, &mut cx);
    assert_eq!(names().len(), 3, "the second time adds none");
    let none = t!("smart-import-none");
    assert_eq!(said.to_string(), format!("{none} {left_out}"));

    settings
        .update(&mut cx, |s, _, cx| {
            s.smart_import_failed(t!("smart-import-unreadable"), cx);
            assert_eq!(s.smart_import_detail(), t!("smart-import-unreadable"));
        })
        .expect("the Settings window is open");
    redraw(&mut cx);
    assert_eq!(
        names().len(),
        3,
        "a file that is not Mail's changes nothing"
    );
    let undo = A11yTree::of(&mut cx).find("Button", &t!("actions-menu-undo"));
    assert!(undo.is_none(), "nothing to undo");
}

#[test]
fn mails_own_file_takes_the_place_of_what_icloud_s_copy_brought() {
    let mut app = TestAppContext::single();
    let (_one, _, settings, mut cx) = page(&mut app);
    let _smart = Smart::new(vec![danas()]);
    let offered = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| s.smart.imported.as_ref().unwrap().copy)
            .expect("the Settings window is open")
    };
    let said = bring(settings, found(), true, &mut cx);
    assert!(said.ends_with(t!("smart-import-copy").as_ref()));
    assert!(offered(&mut cx), "a file can be chosen instead");
    // Nothing new the second time: what the first brought is still what the file replaces.
    bring(settings, found(), true, &mut cx);
    assert_eq!(names(), ["Dana's", "Raj", "Ana"]);
    // One changed since is the user's own.
    smart_mailboxes::change(|list| list[1].name = "Raj's".into());

    // Mail has had another condition for Ana's since the copy was made.
    let mut newer = found();
    newer.mailboxes.remove(1);
    newer.mailboxes[1].conditions[0].value = "ana@".into();
    let said = bring(settings, newer, false, &mut cx);
    assert!(!said.contains(t!("smart-import-copy").as_ref()));
    assert!(!offered(&mut cx));
    assert_eq!(names(), ["Dana's", "Raj's", "Ana"], "Ana's only once");
    assert_eq!(smart_mailboxes::all()[2].conditions[0].value, "ana@");
}

#[test]
fn the_row_says_which_file_to_choose_while_its_window_is_open() {
    let mut app = TestAppContext::single();
    let (_one, _, settings, mut cx) = page(&mut app);
    let _smart = Smart::new(Vec::new());
    let detail = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| s.smart_import_detail())
            .expect("the Settings window is open")
    };
    let ask = |cx: &mut VisualTestContext| {
        settings
            .update(cx, |s, _, cx| s.import_smart(cx))
            .expect("the Settings window is open");
        cx.run_until_parked();
    };
    ask(&mut cx);
    assert_eq!(detail(&mut cx), t!("smart-import-which"));
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(detail(&mut cx), t!("smart-import-what"));

    ask(&mut cx);
    cx.simulate_path_prompt_response(|_| Some(vec!["/nowhere/at/all".into()]));
    cx.run_until_parked();
    assert_eq!(detail(&mut cx), t!("smart-import-unreadable"));
}

#[cfg(target_os = "macos")]
#[test]
fn choose_file_is_offered_after_icloud_s_copy_only() {
    let mut app = TestAppContext::single();
    let (_one, _, settings, mut cx) = page(&mut app);
    let _smart = Smart::new(Vec::new());
    let shown = |cx: &mut VisualTestContext| {
        let button = A11yTree::of(cx).find("Button", &t!("smart-import-file"));
        button.is_some()
    };
    redraw(&mut cx);
    assert!(!shown(&mut cx));
    bring(settings, found(), true, &mut cx);
    assert!(shown(&mut cx));
    bring(settings, found(), false, &mut cx);
    assert!(!shown(&mut cx));
    assert_eq!(focused(&mut cx), t!("smart-import").to_string());
}

/// Apple Mail is on a Mac only: elsewhere nothing says it can be imported from.
#[cfg(not(target_os = "macos"))]
#[test]
fn an_import_from_apple_mail_is_neither_drawn_nor_found_elsewhere() {
    let mut app = TestAppContext::single();
    let (_one, _, settings, mut cx) = page(&mut app);
    let tree = A11yTree::of(&mut cx);
    tree.expect("Button", &t!("smart-new"));
    assert!(tree.find("Button", &t!("smart-import")).is_none());

    let mut hits = |query: &str| {
        settings
            .update(&mut cx, |s, _, cx| {
                s.sidebar_search
                    .update(cx, |input, cx| input.set(query.into(), 0, cx));
                s.refresh_search(cx);
                let ids = s.available_hits(cx).into_iter().map(|hit| hit.id);
                ids.collect::<Vec<_>>()
            })
            .expect("the Settings window is open")
    };
    assert!(hits("smart mailbox").contains(&NEW), "search has the page");
    for query in ["Import from Apple Mail", "apple mail", "migrate"] {
        assert!(!hits(query).contains(&IMPORT), "found by {query}");
    }
}

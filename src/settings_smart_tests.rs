//! Settings › Smart mailboxes, driven as a user does: one made, changed and deleted there.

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

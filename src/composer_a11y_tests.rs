//! The composer as a screen reader finds it: a dialog named by its subject, its fields
//! named, the recipients as items with a button to take each off, and its buttons.

use super::{Field, Suggest};
use crate::app::a11y_tests::{A11yTree, launched_accessible, press, redraw};
use crate::app::app_tests::write_new;
use gpui::Focusable as _;

/// Opens a new message in the app's window, as `c` does.
fn compose(cx: &mut gpui::VisualTestContext) -> A11yTree {
    cx.simulate_keystrokes("c");
    redraw(cx);
    A11yTree::of(cx)
}

#[test]
fn a_new_message_is_a_dialog_with_its_fields_and_buttons_named() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let tree = compose(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_some()));

    let dialog = tree.expect("Dialog", &t!("compose-new-message"));
    let inside = tree.descendants(&dialog);
    let has = |role: &str, label: &str| {
        inside
            .iter()
            .find(|n| n.role() == role && n.label() == Some(label))
            .cloned()
            .unwrap_or_else(|| panic!("no {role} \"{label}\" in the composer:\n{}", tree.dump()))
    };

    // To has the keyboard, named To; Subject is named too.
    let to = has("TextInput", &t!("compose-to"));
    assert_eq!(tree.focused().map(|n| n.key), Some(to.key.clone()));
    assert_eq!(to.placeholder(), Some("name@example.com"));
    has("TextInput", &t!("compose-subject"));
    // To's row is a group holding its field.
    let row = has("Group", &t!("compose-to"));
    assert!(tree.descendants(&row).iter().any(|n| n.key == to.key));

    // The buttons, with their shortcuts where they have one.
    has("Button", &t!("compose-add-cc-bcc"));
    let send = has("Button", &t!("compose-send"));
    assert!(send.actions().contains(&"Click"), "{:?}", send.actions());
    assert!(send.keyboard_shortcut().is_some_and(|k| !k.is_empty()));
    has("Button", &t!("compose-send-later"));
    has("Button", &t!("compose-attach-files"));
    has("Button", &t!("compose-discard-draft"));
    let close = has("Button", &t!("compose-close"));
    assert!(close.actions().contains(&"Click"), "{:?}", close.actions());
    has("Button", &t!("compose-open-window"));

    // The rich body is one multiline input. The plain body groups its lines.
    if nimbra.read_with(cx, |n, _| n.compose.as_ref().unwrap().rich) {
        has("MultilineTextInput", &t!("compose-body-a11y"));
    } else {
        has("Group", &t!("compose-body-a11y"));
        has("TextInput", &t!("compose-body-a11y"));
    }
    assert!(
        inside.iter().any(|n| n.role() == "Status"),
        "the footer's status:\n{}",
        tree.dump()
    );
}

#[test]
fn the_composer_is_named_by_its_subject_and_its_recipients_can_be_taken_off() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched_accessible(&mut app);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    redraw(cx);
    let tree = A11yTree::of(cx);

    let dialog = tree.expect("Dialog", "Lunch");
    assert_eq!(
        dialog.description(),
        Some(t!("compose-new-message").as_ref())
    );
    let subject = tree.expect("TextInput", &t!("compose-subject"));
    assert_eq!(subject.value(), Some("Lunch"));

    // The address became a recipient: an item in To, with a button that takes it off.
    let to = tree.expect("Group", &t!("compose-to"));
    let pill = tree
        .descendants(&to)
        .into_iter()
        .find(|n| n.role() == "ListItem")
        .unwrap_or_else(|| panic!("no recipient in To:\n{}", tree.dump()));
    assert!(pill.label().is_some_and(|l| l.contains("mira@example.com")));
    assert_eq!(pill.position_in_set(), Some(1));
    assert_eq!(pill.size_of_set(), Some(1));
    let remove = tree
        .children(&pill)
        .into_iter()
        .find(|n| n.role() == "Button")
        .unwrap_or_else(|| panic!("no remove button:\n{}", tree.dump()));
    assert!(
        remove
            .label()
            .is_some_and(|l| l.contains("mira@example.com"))
    );
    assert!(remove.actions().contains(&"Click"));
}

#[test]
fn cc_and_bcc_open_as_named_fields() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    compose(cx);
    nimbra.update(cx, |n, cx| n.open_cc(cx));
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Group", &t!("compose-cc"));
    tree.expect("Group", &t!("compose-bcc"));
    tree.expect("TextInput", &t!("compose-cc"));
    tree.expect("TextInput", &t!("compose-bcc"));
    tree.expect("Button", &t!("compose-hide-cc-bcc"));
    assert!(tree.find("Button", &t!("compose-add-cc-bcc")).is_none());
}

#[test]
fn an_address_typed_in_to_becomes_a_recipient_as_cc_and_bcc_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    compose(cx);
    cx.simulate_input("mira@example.com");
    nimbra.update(cx, |n, cx| n.open_cc(cx));
    redraw(cx);
    nimbra.read_with(cx, |n, cx| {
        let composer = n.compose.as_ref().expect("open");
        assert_eq!(composer.chips[0], ["mira@example.com"]);
        assert_eq!(composer.to.read(cx).text(), "");
    });
}

#[test]
fn an_address_typed_in_to_becomes_a_recipient_as_another_field_is_clicked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    cx.update(|window, _| window.activate_window());
    compose(cx);
    cx.simulate_input("mira@example.com");
    redraw(cx);
    // Focus moves as a click in Subject moves it, with neither Tab nor Return.
    let subject = nimbra.read_with(cx, |n, _| n.compose.as_ref().expect("open").subject.clone());
    cx.update(|window, cx| {
        let focus = subject.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    });
    redraw(cx);
    nimbra.read_with(cx, |n, cx| {
        let composer = n.compose.as_ref().expect("open");
        assert_eq!(composer.chips[0], ["mira@example.com"]);
        assert_eq!(composer.to.read(cx).text(), "");
    });
}

#[test]
fn closing_what_was_written_asks_in_an_alert_dialog() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched_accessible(&mut app);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("escape");
    redraw(cx);
    let tree = A11yTree::of(cx);
    let ask = tree.expect("AlertDialog", &t!("compose-save-title"));
    assert_eq!(ask.description(), Some(t!("compose-save-detail").as_ref()));
    let buttons: Vec<_> = tree
        .descendants(&ask)
        .into_iter()
        .filter(|n| n.role() == "Button")
        .filter_map(|n| n.label().map(str::to_string))
        .collect();
    for label in [
        t!("compose-discard"),
        t!("compose-cancel"),
        t!("compose-save-draft"),
    ] {
        assert!(buttons.contains(&label.to_string()), "{buttons:?}");
    }
}

#[test]
fn the_formatting_toolbar_names_its_buttons_and_says_which_are_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    compose(cx);
    // The formatted editor (a web view) is not made in tests, and a composer without one
    // goes back to plain lines as it is drawn, unless the editor is covered: "Save this
    // draft?" over it keeps it formatted, its toolbar drawn with bold on at the cursor.
    nimbra.update(cx, |n, _| {
        n.compose_ask = true;
        if let Some(composer) = &mut n.compose {
            composer.rich = true;
            composer.format[0] = true;
        }
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.rich)));
    let toolbar = tree.expect("Toolbar", &t!("compose-toolbar-a11y"));
    let buttons = tree.descendants(&toolbar);
    let find = |label: &str| {
        buttons
            .iter()
            .find(|n| n.role() == "Button" && n.label() == Some(label))
            .cloned()
            .unwrap_or_else(|| panic!("no {label} in the toolbar:\n{}", tree.dump()))
    };
    let bold = find(&t!("compose-format-bold"));
    assert_eq!(bold.toggled(), Some("True"));
    assert!(bold.keyboard_shortcut().is_some_and(|k| !k.is_empty()));
    assert_eq!(find(&t!("compose-format-italic")).toggled(), Some("False"));
    // One that does something once has no on or off.
    assert_eq!(find(&t!("compose-format-link")).toggled(), None);
    find(&t!("compose-format-font"));
    let body = tree.expect("MultilineTextInput", &t!("compose-body-a11y"));
    assert!(body.actions().contains(&"Focus"), "{:?}", body.actions());
}

#[test]
fn a_screen_reader_takes_a_recipient_off_with_its_remove_button() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    redraw(cx);
    let tree = A11yTree::of(cx);
    let remove = tree.expect(
        "Button",
        &t!(
            "compose-remove-recipient-a11y",
            address = "mira@example.com"
        ),
    );
    press(cx, &remove);
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| c.chips[0].is_empty())
    }));
    let tree = A11yTree::of(cx);
    let to = tree.expect("Group", &t!("compose-to"));
    assert!(!tree.descendants(&to).iter().any(|n| n.role() == "ListItem"));
}

/// The remove button acts as the pointer presses it (`ui::OnPress`): once, though the
/// press's click follows it.
#[test]
fn a_recipient_is_taken_off_once_by_a_click_on_its_remove_button() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    write_new(
        cx,
        "mira@example.com, noor@example.com",
        "Lunch",
        "See you at noon",
    );
    redraw(cx);
    let chips = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.chips[0].clone()))
    };
    assert_eq!(chips(cx).map(|c| c.len()), Some(2));
    let tree = A11yTree::of(cx);
    let remove = tree.expect(
        "Button",
        &t!(
            "compose-remove-recipient-a11y",
            address = "mira@example.com"
        ),
    );
    let [x0, y0, x1, y1] = remove.bounds().expect("the button's bounds");
    let scale = f64::from(cx.update(|window, _| window.scale_factor()));
    let at = gpui::point(
        gpui::px(((x0 + x1) / 2. / scale) as f32),
        gpui::px(((y0 + y1) / 2. / scale) as f32),
    );
    cx.simulate_click(at, gpui::Modifiers::none());
    redraw(cx);
    assert_eq!(chips(cx), Some(vec!["noor@example.com".to_string()]));
}

#[test]
fn send_pressed_with_nothing_written_says_why_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let tree = compose(cx);
    let send = tree.expect("Button", &t!("compose-send"));
    assert!(!send.disabled());
    press(cx, &send);
    redraw(cx);
    let error = nimbra
        .read_with(cx, |n, _| n.compose.as_ref().and_then(|c| c.error.clone()))
        .expect("Send said why it can't send");
    let alert = A11yTree::of(cx).expect("Alert", &error);
    assert_eq!(alert.live(), Some("Assertive"));
}

#[test]
fn the_highlighted_suggestion_is_said_in_the_composer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    compose(cx);
    let person = |name: &str, address: &str| crate::mail::Person {
        name: name.into(),
        address: address.into(),
    };
    nimbra.update(cx, |n, cx| {
        if let Some(composer) = &mut n.compose {
            composer.suggest = Some(Suggest {
                field: Field::To,
                people: vec![
                    person("Ana", "ana@example.com"),
                    person("", "bo@example.com"),
                ],
                selected: 0,
            });
        }
        cx.notify();
    });
    redraw(cx);
    let said = t!(
        "compose-suggestion-a11y",
        name = "Ana",
        address = "ana@example.com",
        position = 1usize,
        count = 2usize
    );
    let tree = A11yTree::of(cx);
    let status = tree.expect("Status", &said);
    assert_eq!(status.live(), Some("Polite"));
    // To is a combo box, its suggestions open.
    let to = tree.expect("EditableComboBox", &t!("compose-to"));
    assert_eq!(to.expanded(), Some(true));

    // The next one, an address alone.
    nimbra.update(cx, |n, cx| {
        if let Some(s) = n.compose.as_mut().and_then(|c| c.suggest.as_mut()) {
            s.selected = 1;
        }
        cx.notify();
    });
    redraw(cx);
    let said = t!(
        "compose-suggestion-address-a11y",
        address = "bo@example.com",
        position = 2usize,
        count = 2usize
    );
    A11yTree::of(cx).expect("Status", &said);

    // The suggestions gone, To is a plain text field again.
    nimbra.update(cx, |n, cx| {
        if let Some(composer) = &mut n.compose {
            composer.suggest = None;
        }
        cx.notify();
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("TextInput", &t!("compose-to"));
    assert!(tree.find("EditableComboBox", &t!("compose-to")).is_none());
}

#[test]
fn a_folded_reply_exposes_its_recipients_row_and_fold_button() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    cx.run_until_parked();
    // Open the first thread and start a reply.
    cx.simulate_keystrokes("j");
    redraw(cx);
    cx.simulate_keystrokes("r");
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.folded)));

    let tree = A11yTree::of(cx);
    let to_text = nimbra.read_with(cx, |n, cx| {
        n.compose
            .as_ref()
            .expect("a composer")
            .recipients(Field::To, cx)
    });
    let expected_row = crate::a11y::spoken_sentences([crate::a11y::spoken_join([
        t!("compose-to").as_ref(),
        to_text.as_str(),
    ])]);
    let row = tree.expect("Button", &expected_row);
    assert_eq!(row.expanded(), Some(false));
    let fold = tree.expect("Button", &t!("compose-show-addresses"));
    assert_eq!(fold.expanded(), Some(false));

    // Pressing the fold button via a11y opens the address fields.
    press(cx, &fold);
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| !c.folded)));
    let tree = A11yTree::of(cx);
    let hide = tree.expect("Button", &t!("compose-hide-addresses"));
    assert_eq!(hide.expanded(), Some(true));

    // Pressing it again folds the fields back into one row.
    press(cx, &hide);
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.folded)));

    // Pressing the recipients row via a11y opens the fields too.
    let tree = A11yTree::of(cx);
    let row = tree.expect("Button", &expected_row);
    press(cx, &row);
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| !c.folded)));
}

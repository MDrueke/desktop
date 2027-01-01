//! The Settings window as a screen reader is handed it (`a11y_tests`): its sections as
//! tabs, each page's title and groups as headings, and every control named by its row with
//! its state (a switch on or off, the option picked, a list's value, the text size).

use super::*;
use crate::app::a11y_tests::{A11yTree, a11y_action, out_of_view, press, redraw, screen_reader_on};
use crate::app::app_tests::{launched_with, server_with};
use gpui::{VisualTestContext, WindowHandle};

/// ⌘, in the app's window: the Settings window, a screen reader connected to it.
fn open_settings(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> (WindowHandle<SettingsWindow>, VisualTestContext) {
    cx.simulate_keystrokes("secondary-,");
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    screen_reader_on(&mut scx);
    (settings, scx)
}

/// The section `tab` shown, and drawn again.
fn show(settings: WindowHandle<SettingsWindow>, scx: &mut VisualTestContext, tab: Tab) {
    settings
        .update(scx, |s, _, cx| s.show(tab, None, cx))
        .expect("the Settings window is open");
    redraw(scx);
}

#[test]
fn the_sections_are_tabs_and_each_page_has_its_title_as_a_heading() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    let list = tree.expect("TabList", &t!("settings-sections-a11y"));
    let tabs = tree.children(&list);
    assert_eq!(tabs.len(), Tab::DRAWN.len(), "{}", tree.dump());
    assert!(tabs.iter().all(|tab| tab.role() == "Tab"));
    let general = tree.expect("Tab", &Tab::General.label());
    assert_eq!(general.selected(), Some(true));
    assert_eq!(general.position_in_set(), Some(1));
    assert_eq!(general.size_of_set(), Some(Tab::DRAWN.len() as u64));
    assert_eq!(
        tree.expect("Tab", &Tab::Appearance.label()).selected(),
        Some(false)
    );
    // A tab is pressed as a click is.
    assert!(
        general.actions().contains(&"Click"),
        "{:?}",
        general.actions()
    );
    let title = tree.expect("Heading", &Tab::General.label());
    assert_eq!(title.level(), Some(1));
    tree.expect("TabPanel", &Tab::General.label());

    show(settings, &mut scx, Tab::Appearance);
    let tree = A11yTree::of(&mut scx);
    assert_eq!(
        tree.expect("Tab", &Tab::Appearance.label()).selected(),
        Some(true)
    );
    assert_eq!(
        tree.expect("Heading", &Tab::Appearance.label()).level(),
        Some(1)
    );
    // A group's title is a heading under it.
    assert_eq!(
        tree.expect("Heading", &t!("settings-theme")).level(),
        Some(2)
    );

    // About: the version is a status, said politely as it changes.
    show(settings, &mut scx, Tab::About);
    let tree = A11yTree::of(&mut scx);
    let version = tree
        .with_role("Status")
        .into_iter()
        .find(|n| n.element_id().as_deref() == Some("about-version"))
        .unwrap_or_else(|| panic!("no version status:\n{}", tree.dump()));
    assert_eq!(version.live(), Some("Polite"));
}

#[test]
fn a_switch_is_named_by_its_row_and_says_when_it_flips() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Appearance);
    let on = nimbra.read_with(cx, |n, _| n.settings.conversations);
    let state = |on: bool| if on { "True" } else { "False" };
    let tree = A11yTree::of(&mut scx);
    let switch = tree.expect("Switch", &t!("settings-conversations"));
    assert_eq!(switch.toggled(), Some(state(on)));
    assert_eq!(
        switch.description(),
        Some(t!("settings-conversations-detail").as_ref())
    );
    assert!(
        switch.actions().contains(&"Click"),
        "{:?}",
        switch.actions()
    );

    // A screen reader's press flips it, and says so.
    press(&mut scx, &switch);
    redraw(&mut scx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.settings.conversations), !on);
    let tree = A11yTree::of(&mut scx);
    assert_eq!(
        tree.expect("Switch", &t!("settings-conversations"))
            .toggled(),
        Some(state(!on))
    );
}

#[test]
fn the_layout_presets_say_which_is_used_and_what_was_changed_from_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Appearance);
    let tree = A11yTree::of(&mut scx);
    let group = tree.expect("RadioGroup", &t!("settings-presets"));
    assert_eq!(
        group.description(),
        Some(t!("settings-presets-detail").as_ref())
    );
    // The colors have a tile called Nimbra too: these are the group's own.
    let tiles: Vec<_> = tree
        .children(&group)
        .iter()
        .map(|tile| {
            (
                tile.label().unwrap_or_default().to_string(),
                tile.selected(),
            )
        })
        .collect();
    assert_eq!(
        tiles,
        [
            ("Nimbra", true),
            ("Gmail", false),
            ("Apple Mail", false),
            ("Outlook", false)
        ]
        .map(|(name, on)| (name.to_string(), Some(on)))
    );
    // Each choice and switch is named by its row.
    tree.expect("RadioGroup", &t!("settings-mark"));
    tree.expect("RadioGroup", &t!("settings-mailbox-names"));
    tree.expect("Switch", &t!("settings-worded-buttons"));
    let checkboxes = tree.expect("Switch", &t!("settings-checkboxes"));
    let changed = |tree: &A11yTree| {
        tree.by_element_id("layout-preset-changed")
            .map(|n| [n.label(), n.live()].map(|said| said.map(str::to_string)))
    };
    assert_eq!(changed(&tree), None);

    // One changed by hand: said politely, from wherever the focus is.
    press(&mut scx, &checkboxes);
    redraw(&mut scx);
    let said = t!("settings-presets-changed", n = 1, preset = "Nimbra").to_string();
    assert_eq!(
        changed(&A11yTree::of(&mut scx)),
        Some([Some(said), Some("Polite".to_string())])
    );
}

#[test]
fn greyed_controls_say_they_are_unavailable() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Notifications);
    let tree = A11yTree::of(&mut scx);
    assert!(!tree.expect("Switch", &t!("settings-sound")).disabled());
    // Notifications off: the sound belongs to a notification, so it is greyed.
    press(&mut scx, &tree.expect("Switch", &t!("settings-notify")));
    redraw(&mut scx);
    assert!(!nimbra.read_with(cx, |n, _| n.settings.notifications));
    let tree = A11yTree::of(&mut scx);
    assert!(tree.expect("Switch", &t!("settings-sound")).disabled());
    let about = tree.expect("RadioGroup", &t!("settings-notify-about"));
    assert!(about.disabled(), "{}", tree.dump());
}

#[test]
fn a_signature_picture_on_the_local_network_says_why_it_is_missing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Composing);
    let hint = |scx: &mut VisualTestContext, html: &str| {
        settings
            .update(scx, |s, _, cx| {
                s.new_signature(cx);
                let id = s.sig_editing(cx).expect("a signature").id;
                s.change_signature(&id, cx, |s| s.html = html.to_string());
                s.sig_mode = SigMode::Preview;
                cx.notify();
            })
            .expect("the Settings window is open");
        redraw(scx);
        // The download is refused in the background, then the Preview is drawn again.
        redraw(scx);
        let tree = A11yTree::of(scx);
        let hint = tree.by_element_id("sig-hint").expect("the hint is drawn");
        hint.label().expect("the hint has words").to_string()
    };
    assert_eq!(
        hint(&mut scx, "<p>Mira</p>"),
        t!("settings-signature-preview-hint").as_ref()
    );
    // Refused before anything is asked: this computer.
    let logo = r#"<p>Mira</p><p><img src="https://localhost/logo.png"></p>"#;
    assert_eq!(
        hint(&mut scx, logo),
        t!("settings-signature-image-private").as_ref()
    );
}

#[test]
fn choices_are_radio_groups_and_lists_say_what_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    // General › Language: a pop-up list, the language picked its value.
    let language = tree.expect("ComboBox", &t!("settings-language"));
    assert_eq!(
        language.value(),
        Some(t!("settings-language-system").as_ref())
    );
    assert_eq!(language.expanded(), Some(false));
    assert_eq!(
        language.description(),
        Some(t!("settings-language-detail").as_ref())
    );
    // Pressed, its list opens under it: expanded. Pressed again, it closes.
    press(&mut scx, &language);
    redraw(&mut scx);
    assert!(
        settings
            .read_with(&scx, |s, _| s.sig_picker.is_some())
            .unwrap()
    );
    let tree = A11yTree::of(&mut scx);
    let language = tree.expect("ComboBox", &t!("settings-language"));
    assert_eq!(language.expanded(), Some(true));
    press(&mut scx, &language);
    redraw(&mut scx);
    assert!(
        settings
            .read_with(&scx, |s, _| s.sig_picker.is_none())
            .unwrap()
    );

    // Appearance › Theme: pictures to pick from, one of them picked.
    show(settings, &mut scx, Tab::Appearance);
    let tree = A11yTree::of(&mut scx);
    let group = tree.expect("RadioGroup", &t!("settings-theme"));
    let options = tree.children(&group);
    assert!(
        options.iter().all(|o| o.role() == "RadioButton"),
        "{}",
        tree.dump()
    );
    let picked: Vec<_> = options
        .iter()
        .filter(|o| o.toggled() == Some("True"))
        .collect();
    assert_eq!(picked.len(), 1, "{}", tree.dump());
    assert_eq!(picked[0].selected(), Some(true));
    assert_eq!(picked[0].size_of_set(), Some(options.len() as u64));

    // Mail text size: a slider, by name and by step.
    let slider = tree.expect("Slider", &t!("settings-text-size"));
    let size = nimbra.read_with(cx, |n, _| n.settings.reader_text);
    assert_eq!(slider.numeric_value(), Some(size.index() as f64));
    assert_eq!(
        slider.value(),
        Some(super::super::text_size::size_name(size).as_ref())
    );
    let actions = slider.actions();
    assert!(
        actions.contains(&"Increment") && actions.contains(&"Decrement"),
        "{actions:?}"
    );
}

/// A screen reader presses a control wherever the page is scrolled: a switch and a key
/// button far down their pages, below the window, act as a click on them would.
#[test]
fn controls_scrolled_out_of_view_are_pressed_where_they_are() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);

    // Appearance › Show conversations.
    show(settings, &mut scx, Tab::Appearance);
    let on = nimbra.read_with(cx, |n, _| n.settings.conversations);
    let tree = A11yTree::of(&mut scx);
    let switch = tree.expect("Switch", &t!("settings-conversations"));
    assert!(out_of_view(&mut scx, &switch), "{:?}", switch.bounds());
    press(&mut scx, &switch);
    assert_eq!(nimbra.read_with(cx, |n, _| n.settings.conversations), !on);

    // Shortcuts: the last action's keys, pressed, wait for new ones.
    show(settings, &mut scx, Tab::Shortcuts);
    let tree = A11yTree::of(&mut scx);
    let keys = tree
        .with_role("Button")
        .into_iter()
        .filter(|n| n.element_id().is_some_and(|id| id.contains("sc-keys")))
        .max_by(|a, b| a.bounds().unwrap()[1].total_cmp(&b.bounds().unwrap()[1]))
        .unwrap_or_else(|| panic!("no key buttons:\n{}", tree.dump()));
    assert!(out_of_view(&mut scx, &keys), "{:?}", keys.bounds());
    let name = keys.label().expect("named by its action").to_string();
    press(&mut scx, &keys);
    let recording = settings
        .read_with(&scx, |s, _| s.record.as_ref().map(|r| r.id.clone()))
        .unwrap()
        .expect("recording a key");
    let shortcut = crate::shortcuts::find(&recording).expect("a shortcut");
    assert_eq!(shortcut.name().as_ref(), name);
}

/// Settings › Diagnostics on the sample report, a screen reader connected, the log and the
/// accounts shown.
fn open_diagnostics(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> (WindowHandle<SettingsWindow>, VisualTestContext) {
    let (settings, mut scx) = open_settings(nimbra, cx);
    settings
        .update(&mut scx, |s, _, cx| {
            s.diagnostics_sample = true;
            s.diagnostics_log = true;
            s.diagnostics_accounts = true;
            s.show(Tab::Diagnostics, None, cx);
        })
        .expect("the Settings window is open");
    redraw(&mut scx);
    (settings, scx)
}

/// The summary's facts are a list, each named by what it is with its value; each account
/// an item named by its kind, its state and what is kept said after; the log a log whose
/// lines are read as text.
#[test]
fn diagnostics_reads_its_facts_accounts_and_log() {
    use super::super::diagnostics::Facts;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (_settings, mut scx) = open_diagnostics(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    let sample = Facts::sample();

    let summary = tree
        .by_element_id("diagnostics-summary")
        .unwrap_or_else(|| panic!("no summary:\n{}", tree.dump()));
    assert_eq!(summary.role(), "List");
    let facts = tree.children(&summary);
    assert_eq!(facts.len(), 4, "{}", tree.dump());
    assert!(facts.iter().all(|f| f.role() == "ListItem"));
    let nimbra_fact = tree.expect("ListItem", "Nimbra");
    assert_eq!(nimbra_fact.description(), Some(sample.version.as_str()));
    assert_eq!(nimbra_fact.position_in_set(), Some(1));
    assert_eq!(nimbra_fact.size_of_set(), Some(4));
    tree.expect("ListItem", &t!("settings-diagnostics-made"));
    // The mailbox's state in words, not its dot's colour alone.
    let mailbox = tree.expect("ListItem", &t!("settings-diagnostics-mailbox"));
    assert_eq!(
        mailbox.description(),
        Some(t!("settings-diagnostics-state-loaded").as_ref())
    );

    let accounts = tree.expect("List", &t!("settings-tab-accounts"));
    let items = tree.children(&accounts);
    assert_eq!(items.len(), sample.accounts.len(), "{}", tree.dump());
    let gmail = &items[0];
    assert_eq!(gmail.role(), "ListItem");
    assert_eq!(gmail.label(), Some("Gmail"));
    assert_eq!(gmail.position_in_set(), Some(1));
    assert_eq!(gmail.size_of_set(), Some(sample.accounts.len() as u64));
    let said = gmail.description().unwrap_or_default();
    for part in [
        t!("settings-diagnostics-shown"),
        t!("settings-diagnostics-all-kept"),
    ] {
        assert!(said.contains(part.as_ref()), "{said:?} lacks {part:?}");
    }
    assert!(!said.contains('·'), "{said:?}");
    // Gmail over IMAP is said without its dot.
    assert_eq!(
        items.last().and_then(|a| a.label()),
        Some(crate::a11y::spoken_join(["Gmail", "IMAP"]).as_str())
    );
    // The JMAP account's warning is said after its state.
    let jmap = tree.expect("ListItem", "JMAP");
    let said = jmap.description().unwrap_or_default();
    assert!(
        said.contains(t!("settings-diagnostics-waiting").as_ref()),
        "{said:?}"
    );

    let log = tree.expect("Log", &t!("settings-diagnostics-log-title"));
    let lines = tree.children(&log);
    assert_eq!(lines.len(), 6, "{}", tree.dump());
    assert!(lines.iter().all(|l| l.role() == "Label"));
    assert_eq!(
        lines[0].label(),
        Some(crate::a11y::spoken_join(["09:40:58", "nimbra: started, version 1.6.2"]).as_str())
    );
}

/// The log's and the accounts' titles fold by a screen reader's Collapse and Expand, as a
/// click does, and say whether they are open.
#[test]
fn diagnostics_folds_by_expand_and_collapse() {
    use gpui::AccessibleAction::{Collapse, Expand};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_diagnostics(&nimbra, cx);
    let fold = |scx: &mut VisualTestContext, id: &str| {
        let tree = A11yTree::of(scx);
        tree.by_element_id(id)
            .unwrap_or_else(|| panic!("no {id}:\n{}", tree.dump()))
    };
    for (id, open) in [
        (
            "diagnostics-log-fold",
            (|s: &SettingsWindow| s.diagnostics_log) as fn(&SettingsWindow) -> bool,
        ),
        ("diagnostics-accounts-fold", |s: &SettingsWindow| {
            s.diagnostics_accounts
        }),
    ] {
        let node = fold(&mut scx, id);
        assert_eq!(node.role(), "Button");
        assert_eq!(node.expanded(), Some(true));
        assert!(node.actions().contains(&"Collapse"), "{:?}", node.actions());
        a11y_action(&mut scx, &node, Collapse);
        redraw(&mut scx);
        assert!(!settings.read_with(&scx, |s, _| open(s)).unwrap());
        let node = fold(&mut scx, id);
        assert_eq!(node.expanded(), Some(false));
        assert!(node.actions().contains(&"Expand"), "{:?}", node.actions());
        a11y_action(&mut scx, &node, Expand);
        redraw(&mut scx);
        assert!(settings.read_with(&scx, |s, _| open(s)).unwrap());
    }
    // Folded, the log's lines leave the tree with it.
    let node = fold(&mut scx, "diagnostics-log-fold");
    a11y_action(&mut scx, &node, Collapse);
    redraw(&mut scx);
    assert!(
        A11yTree::of(&mut scx)
            .find("Log", &t!("settings-diagnostics-log-title"))
            .is_none()
    );
}

/// Clear log asks first: an alert dialog with its question, Cancel and Clear as buttons;
/// Cancel leaves it.
#[test]
fn diagnostics_clear_log_asks_in_an_alert_dialog() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_diagnostics(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    press(
        &mut scx,
        &tree.expect("Button", &t!("settings-diagnostics-clear")),
    );
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    let dialog = tree.expect("AlertDialog", &t!("settings-diagnostics-clear-title"));
    assert_eq!(
        dialog.description(),
        Some(t!("settings-diagnostics-clear-detail").as_ref())
    );
    let buttons: Vec<_> = tree
        .descendants(&dialog)
        .into_iter()
        .filter(|n| n.role() == "Button")
        .filter_map(|n| n.label().map(str::to_string))
        .collect();
    assert_eq!(
        buttons,
        [
            t!("settings-cancel").to_string(),
            t!("settings-diagnostics-clear-confirm").to_string()
        ]
    );
    press(&mut scx, &tree.expect("Button", &t!("settings-cancel")));
    redraw(&mut scx);
    assert!(
        !settings
            .read_with(&scx, |s, _| s.confirm_clear_log)
            .unwrap()
    );
    assert!(
        A11yTree::of(&mut scx)
            .find("AlertDialog", &t!("settings-diagnostics-clear-title"))
            .is_none()
    );
}

/// Signing out of an account with mail still to send: the question is an alert dialog whose
/// description also says what would be lost; Cancel leaves the account.
#[test]
fn signing_out_says_in_its_alert_dialog_what_would_be_lost() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    let unsent = crate::app::unsent::Unsent {
        messages: 2,
        ..Default::default()
    };
    settings
        .update(&mut scx, |s, _, cx| {
            s.confirm_remove = Some(("w1".into(), "me@work.example".into()));
            s.unsent = unsent;
            cx.notify();
        })
        .unwrap();
    redraw(&mut scx);
    let title = t!("settings-sign-out-title", email = "me@work.example");
    let tree = A11yTree::of(&mut scx);
    let dialog = tree.expect("AlertDialog", &title);
    let said = format!(
        "{} {}",
        t!("settings-sign-out-detail"),
        t!("settings-sign-out-unsent", n = 2)
    );
    assert_eq!(dialog.description(), Some(said.as_str()));
    let buttons: Vec<_> = tree
        .descendants(&dialog)
        .into_iter()
        .filter(|n| n.role() == "Button")
        .filter_map(|n| n.label().map(str::to_string))
        .collect();
    assert_eq!(
        buttons,
        [
            t!("settings-cancel").to_string(),
            t!("settings-sign-out").to_string()
        ]
    );
    press(&mut scx, &tree.expect("Button", &t!("settings-cancel")));
    redraw(&mut scx);
    assert!(A11yTree::of(&mut scx).find("AlertDialog", &title).is_none());
}

#[test]
fn a_quick_action_is_read_and_changed_with_a_screen_reader() {
    use crate::quick_actions::{QuickAction, Then, set_current};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    set_current(vec![QuickAction {
        id: "quick-1".into(),
        name: "File it".into(),
        key: Some("q".into()),
        read: Some(true),
        add_tags: vec!["Gone".into()],
        then: Then::Move("Away".into()),
        ..Default::default()
    }]);
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Shortcuts);
    let tree = A11yTree::of(&mut scx);
    tree.expect("Button", &t!("quick-new"));
    let delete = tree.expect("Button", &t!("quick-delete"));
    press(&mut scx, &delete);
    redraw(&mut scx);
    A11yTree::of(&mut scx).expect(
        "AlertDialog",
        &t!("quick-delete-question", name = "File it"),
    );
    scx.simulate_keystrokes("escape");
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    let edit = tree.expect("Button", &t!("quick-edit"));
    press(&mut scx, &edit);
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    tree.expect("Heading", &t!("quick-title-edit"));
    tree.expect("TextInput", &t!("quick-name"));
    tree.expect("RadioGroup", &t!("quick-step-read"));
    tree.expect("RadioGroup", &t!("quick-step-star"));
    tree.expect("ComboBox", &t!("quick-step-add-tags"));
    tree.expect("ComboBox", &t!("quick-step-remind"));
    tree.expect("ComboBox", &t!("quick-folder"));
    tree.expect("Button", &t!("quick-tag-off", tag = "Gone"));
    let unread = tree.expect("RadioButton", &t!("quick-mark-unread"));
    assert_eq!(unread.selected(), Some(false));
    press(&mut scx, &unread);
    let read = settings
        .read_with(&scx, |s, _| s.quick.as_ref().map(|d| d.action.read))
        .unwrap();
    assert_eq!(read, Some(Some(false)));
}

#[test]
fn what_is_muted_is_a_named_group_whose_buttons_say_what_they_unmute() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let news = r#"{"id":"Label_news","name":"News"}"#;
    nimbra.update(cx, |n, _| {
        n.settings.notifications = true;
        n.settings.notify_about = nimbra_core::settings::NotifyAbout::Inbox;
        n.labels.push(serde_json::from_str(news).expect("a label"));
        let account = n.account_id.clone();
        n.settings.mute_label(&account, "Label_news", true);
    });
    let folder = nimbra.read_with(cx, |n, _| n.has_folders(&n.account_id));
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Notifications);

    let tree = A11yTree::of(&mut scx);
    let group = tree.expect("Group", &t!("settings-notify-except"));
    assert!(group.description().is_some());
    let inside = tree.descendants(&group);
    let unmute = tree.expect("Button", &t!("settings-notify-unmute", name = "News"));
    assert!(inside.iter().any(|n| n.key == unmute.key));
    assert!(!unmute.disabled());
    // A folder changes nothing with Notify about: Inbox, and its button says why.
    let idle = t!("settings-notify-except-idle", name = "News");
    assert_eq!(unmute.description(), folder.then_some(&*idle));
    let [x0, y0, x1, y1] = unmute.bounds().expect("drawn");
    let least = 24. * f64::from(scx.update(|window, _| window.scale_factor()));
    assert!(x1 - x0 >= least && y1 - y0 >= least, "{x0} {y0} {x1} {y1}");
    let add = tree.expect("Button", &t!("settings-notify-except-add"));
    assert!(inside.iter().any(|n| n.key == add.key));

    // With notifications off, both say they do nothing.
    nimbra.update(&mut scx, |n, cx| {
        n.settings.notifications = false;
        cx.notify();
    });
    settings.update(&mut scx, |_, _, cx| cx.notify()).unwrap();
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    for name in [
        t!("settings-notify-unmute", name = "News"),
        t!("settings-notify-except-add"),
    ] {
        assert!(tree.expect("Button", &name).disabled(), "{name}");
    }

    // The last one unmuted, the group goes and the keys stay on the page.
    nimbra.update(&mut scx, |n, cx| {
        n.settings.notifications = true;
        cx.notify();
    });
    settings.update(&mut scx, |_, _, cx| cx.notify()).unwrap();
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    let unmute = tree.expect("Button", &t!("settings-notify-unmute", name = "News"));
    press(&mut scx, &unmute);
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    assert!(
        tree.find("Group", &t!("settings-notify-except")).is_none(),
        "{}",
        tree.dump()
    );
    let focused = tree.focused().expect("a focused node");
    assert_ne!(focused.key, tree.root().key, "{}", tree.dump());
}

#[test]
fn template_recipients_fields_and_errors_are_accessible_by_keyboard_and_screen_reader() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    nimbra.update(cx, |n, _| {
        n.settings
            .save_template("Report", "Untitled", "", "<p>Hi</p>")
            .unwrap();
    });
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Composing);
    settings
        .update(&mut scx, |_, window, _| window.activate_window())
        .unwrap();
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    let edit = tree.expect("Button", &t!("settings-templates-edit"));
    press(&mut scx, &edit);
    redraw(&mut scx);

    // Every new recipient field is labelled in the accessibility tree.
    let tree = A11yTree::of(&mut scx);
    tree.expect("TextInput", &t!("compose-to"));
    tree.expect("TextInput", &t!("compose-cc"));
    tree.expect("TextInput", &t!("compose-bcc"));

    // Tab walks Name -> To -> Cc -> Bcc -> Subject; leaving a bad address in To raises an
    // assertive Alert node.
    settings
        .update(&mut scx, |s, window, cx| {
            window.focus(&s.template_name.read(cx).focus_handle(cx), cx);
        })
        .unwrap();
    redraw(&mut scx);
    scx.simulate_keystrokes("tab");
    redraw(&mut scx);
    assert_eq!(
        A11yTree::of(&mut scx)
            .focused()
            .and_then(|n| n.label().map(str::to_string)),
        Some(t!("compose-to").to_string())
    );
    scx.simulate_input("not-an-address");
    scx.simulate_keystrokes("tab");
    redraw(&mut scx);
    let tree = A11yTree::of(&mut scx);
    assert_eq!(
        tree.focused().and_then(|n| n.label().map(str::to_string)),
        Some(t!("compose-cc").to_string())
    );
    let alert = tree.expect(
        "Alert",
        &t!("sending-wrong-address", address = "not-an-address"),
    );
    assert_eq!(alert.live(), Some("Assertive"));
    scx.simulate_keystrokes("tab");
    redraw(&mut scx);
    assert_eq!(
        A11yTree::of(&mut scx)
            .focused()
            .and_then(|n| n.label().map(str::to_string)),
        Some(t!("compose-bcc").to_string())
    );
    scx.simulate_keystrokes("tab");
    redraw(&mut scx);
    assert_eq!(
        A11yTree::of(&mut scx)
            .focused()
            .and_then(|n| n.label().map(str::to_string)),
        Some(t!("compose-subject").to_string())
    );
}

#[test]
fn palette_shortcuts_are_opened_recorded_and_removed_with_a_screen_reader() {
    let mut app = gpui::TestAppContext::single();
    let server = server_with("me@work.example", "w1");
    server
        .labels
        .lock()
        .unwrap()
        .push(nimbra_core::mail::Label::new("L1", "Receipts"));
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server]);
    let id = format!("{}label:{}:L1", crate::shortcuts::ROW, ids[0]);
    crate::shortcuts::set_current([(id.clone(), vec!["g r".to_string()])].into());
    let (settings, mut scx) = open_settings(&nimbra, cx);
    show(settings, &mut scx, Tab::Shortcuts);

    let tree = A11yTree::of(&mut scx);
    let open = tree.expect("Button", &t!("settings-palette-keys-open"));
    let detail = format!(
        "{}\n{}",
        t!("settings-palette-keys"),
        t!("settings-palette-keys-detail")
    );
    assert_eq!(open.description(), Some(detail.as_str()));

    // Pressing the listed palette-row shortcut's key button starts recording, and Escape cancels.
    let key = tree.expect("Button", "Receipts");
    assert_eq!(key.value(), Some("G R"));
    press(&mut scx, &key);
    redraw(&mut scx);
    assert_eq!(
        settings
            .read_with(&scx, |s, _| s.record.as_ref().map(|r| r.id.clone()))
            .unwrap()
            .as_deref(),
        Some(id.as_str())
    );
    A11yTree::of(&mut scx).expect("Status", &t!("settings-shortcuts-type"));
    scx.simulate_keystrokes("escape");
    redraw(&mut scx);

    // Pressing its remove button clears the shortcut and removes its row.
    let tree = A11yTree::of(&mut scx);
    let remove = tree.expect("Button", &t!("palette-hint-remove"));
    assert_eq!(remove.description(), Some("Receipts"));
    press(&mut scx, &remove);
    redraw(&mut scx);
    assert!(crate::shortcuts::current().get(&id).is_none());
    let tree = A11yTree::of(&mut scx);
    assert!(tree.find("Button", "Receipts").is_none(), "{}", tree.dump());

    // Pressing the From the command palette button opens the palette in the main window.
    let open = tree.expect("Button", &t!("settings-palette-keys-open"));
    press(&mut scx, &open);
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.palette));
}

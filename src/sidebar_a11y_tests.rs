//! The sidebar as a screen reader has it (`tasks/desktop/accessibility.md`): its search,
//! a tree of its sections, mailboxes, labels and accounts (levels, what is open, what
//! folds, the unread), its buttons, and the sheets and menus it opens.

use super::super::a11y_tests::{
    A11yNode, A11yTree, a11y_action, launched_accessible, out_of_view, press, redraw,
    screen_reader_on,
};
use super::super::app_tests::{launched_with, server_with};
use super::super::spaces_tests::launched_in_spaces;
use super::*;

/// Past a fold's animation (timed on the clock, `Nimbra::fold_moving`), drawn again: its
/// rows have left.
fn past_the_fold(cx: &mut gpui::VisualTestContext) {
    std::thread::sleep(FOLD + Duration::from_millis(50));
    redraw(cx);
}

/// The tree's item named `label`: panics with the tree if there is none.
fn item(tree: &A11yTree, label: &str) -> A11yNode {
    tree.expect("TreeItem", label)
}

#[test]
fn the_sidebar_is_a_tree_of_its_sections_and_mailboxes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched_accessible(&mut app);
    let tree = A11yTree::of(cx);
    let sidebar = tree.expect("Navigation", &t!("settings-sidebar"));
    let rows = tree.expect("Tree", &t!("sidebar-tree-a11y"));
    assert_eq!(
        tree.parent(&rows).map(|p| p.key),
        Some(sidebar.key.clone()),
        "the tree is in the sidebar:\n{}",
        tree.dump()
    );

    // A section's title: at the top, open, its rows a level in.
    let mailbox = item(&tree, &t!("sidebar-section-mailbox"));
    assert_eq!(mailbox.level(), Some(1));
    assert_eq!(mailbox.expanded(), Some(true));
    assert!(
        mailbox.actions().contains(&"Collapse"),
        "{:?}",
        mailbox.actions()
    );
    let sent = item(&tree, &t!("app-view-sent"));
    assert_eq!(sent.level(), Some(2));
    assert_eq!(sent.selected(), Some(false));

    // The inbox is open, and says its unread.
    let inbox = item(&tree, &t!("app-view-inbox"));
    assert_eq!(inbox.selected(), Some(true));
    assert!(tree.descendants(&rows).iter().any(|n| n.key == inbox.key));

    // Search, above the tree; the buttons above and below.
    let search = tree.expect("Button", &t!("sidebar-search"));
    assert_eq!(search.element_id().as_deref(), Some("jump"));
    tree.expect("Button", &t!("sidebar-toggle"));
    assert_eq!(
        tree.expect("Button", &t!("sidebar-toggle")).expanded(),
        Some(true)
    );
    tree.expect("Button", &t!("sidebar-back"));
    tree.expect("Button", &t!("sidebar-forward"));
    let settings = tree.expect("Button", &t!("sidebar-settings"));
    assert_eq!(settings.description(), Some("me@example.com"));
}

#[test]
fn a_folded_section_says_so_and_its_rows_go() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_fold("mailbox", cx));
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    let mailbox = item(&tree, &t!("sidebar-section-mailbox"));
    assert_eq!(mailbox.expanded(), Some(false));
    assert!(
        mailbox.actions().contains(&"Expand"),
        "{:?}",
        mailbox.actions()
    );
    assert!(
        tree.find("TreeItem", &t!("app-view-sent")).is_none(),
        "{}",
        tree.dump()
    );
}

#[test]
fn nested_labels_are_a_level_in_and_fold_under_theirs() {
    let fake = server_with("me@example.com", "t1");
    mail::Client::create_label(&*fake, "Work").expect("a folder");
    mail::Client::create_label(&*fake, "Work/Taxes").expect("a folder");
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let work = item(&tree, "Work");
    let taxes = item(&tree, "Taxes");
    assert_eq!(work.level(), Some(2), "{}", tree.dump());
    assert_eq!(taxes.level(), Some(3));
    assert_eq!(work.expanded(), Some(true));
    assert_eq!(taxes.expanded(), None);
    // Its arrow is a button that says what it does, and whether they show.
    let arrow = tree.expect("Button", &t!("sidebar-hide-folders-inside"));
    assert_eq!(arrow.expanded(), Some(true));

    // Folded: Taxes goes, Work says so.
    let key = work_fold_key(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_label_fold(&key, cx));
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(item(&tree, "Work").expanded(), Some(false));
    assert!(tree.find("TreeItem", "Taxes").is_none(), "{}", tree.dump());
}

/// What is drawn, not only what `keyboard::Sidebar` lists: tags are split off for a section of
/// their own with one account shown, and All inboxes has none.
#[test]
fn under_all_inboxes_each_accounts_folders_and_tags_are_drawn() {
    let work = server_with("me@work.example", "t1");
    let tag = mail::Label::tag("urgent", "Urgent");
    let folder = mail::Label::new("receipts", "Receipts");
    work.labels.lock().unwrap().extend([folder, tag]);
    // Proton Mail Bridge's folders and labels.
    let home = server_with("me@home.example", "h1");
    let theirs = [
        ("Folders/Trips", keyboard::Proton::Folders),
        ("Labels/Family", keyboard::Proton::Labels),
    ];
    for (name, holder) in theirs {
        let mut label = mail::Label::new(name, name);
        label.proton = Some(holder);
        home.labels.lock().unwrap().push(label);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    screen_reader_on(cx);
    nimbra.update(cx, |nimbra, cx| {
        for section in ["mailbox", "accounts"] {
            nimbra.toggle_fold(section, cx);
        }
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    for _ in 0..5 {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    let rows = tree.expect("Tree", &t!("sidebar-tree-a11y"));
    let names = ["Receipts", "Urgent", "Trips", "Family"];
    let drawn: Vec<String> = (tree.descendants(&rows).iter())
        .filter(|node| node.role() == "TreeItem")
        .filter_map(|node| node.label().map(str::to_string))
        .filter(|label| names.contains(&label.as_str()))
        .collect();
    assert_eq!(drawn, names, "{}", tree.dump());

    // Each account's labels section has its own localized accessible name (distinct from its
    // ACCOUNTS row), level 1, and Collapse/Expand folds only its labels.
    let work_section = t!("sidebar-account-folders-a11y", account = "me@work.example");
    let home_section = t!("sidebar-account-folders-a11y", account = "me@home.example");
    let work_head = item(&tree, &work_section);
    let home_head = item(&tree, &home_section);
    assert_eq!(work_head.level(), Some(1));
    assert_eq!(home_head.level(), Some(1));
    assert_eq!(work_head.expanded(), Some(true));
    assert_eq!(item(&tree, "Receipts").level(), Some(2));
    assert_eq!(item(&tree, "Trips").level(), Some(2));

    // Each account's "+" button names that account and opens the new-folder sheet for it.
    let work_plus = tree.expect(
        "Button",
        &t!("sidebar-new-folder-in", account = "me@work.example"),
    );
    let home_plus = tree.expect(
        "Button",
        &t!("sidebar-new-folder-in", account = "me@home.example"),
    );
    a11y_action(cx, &work_head, gpui::AccessibleAction::Collapse);
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(item(&tree, &work_section).expanded(), Some(false));
    assert!(tree.find("TreeItem", "Receipts").is_none());
    item(&tree, "Trips");
    a11y_action(
        cx,
        &item(&tree, &work_section),
        gpui::AccessibleAction::Expand,
    );
    past_the_fold(cx);
    item(&A11yTree::of(cx), "Receipts");

    press(cx, &home_plus);
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.new_label.is_some()));
    let _ = work_plus;
}

#[test]
fn a_title_docked_in_view_is_in_the_tree_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |nimbra, _| {
        nimbra.labels = (0..80)
            .map(|i| mail::Label::new(format!("L{i}"), format!("Label {i:03}")))
            .collect();
    });
    redraw(cx);
    nimbra.update(cx, |nimbra, _| {
        let to = gpui::point(px(0.), px(-700.));
        nimbra.sidebar_scroll.set_offset(to);
    });
    redraw(cx);
    redraw(cx);
    assert!(cx.debug_bounds("docked-mailbox").is_some(), "it is docked");
    let tree = A11yTree::of(cx);
    let name = t!("sidebar-section-mailbox");
    let rows = tree.expect("Tree", &t!("sidebar-tree-a11y"));
    let titles = tree.descendants(&rows);
    let titles = titles.iter().filter(|n| n.label() == Some(&*name)).count();
    assert_eq!(titles, 1, "{}", tree.dump());
    // Its own, which folds the section, wherever it is scrolled to.
    assert_eq!(item(&tree, &name).expanded(), Some(true));
}

#[test]
fn labels_scrolled_out_of_view_are_in_the_tree_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let names: Vec<String> = (0..80).map(|i| format!("Label {i:03}")).collect();
    nimbra.update(cx, |nimbra, _| {
        nimbra.labels = names
            .iter()
            .enumerate()
            .map(|(i, name)| mail::Label::new(format!("L{i}"), name))
            .collect();
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let rows = tree.expect("Tree", &t!("sidebar-tree-a11y"));
    let read: Vec<String> = tree
        .descendants(&rows)
        .iter()
        .filter(|node| node.role() == "TreeItem")
        .filter_map(|node| node.label().map(str::to_string))
        .filter(|label| label.starts_with("Label "))
        .collect();
    assert_eq!(read, names, "in the tree, in the sidebar's order");
    let last = item(&tree, "Label 079");
    assert!(out_of_view(cx, &last));
    press(cx, &last);
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.mailbox),
        View::Label(79)
    );
}

/// The fold key of the label "Work" of the account shown.
fn work_fold_key(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    nimbra.read_with(cx, |nimbra, _| {
        nimbra
            .sidebar_now()
            .label_rows()
            .into_iter()
            .find(|row| row.label.name == "Work")
            .map(|row| row.label.fold_key)
            .expect("the label Work")
    })
}

#[test]
fn several_accounts_are_a_section_and_all_inboxes_is_at_the_top() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, _nimbra, cx, _work, _home) = launched_in_spaces(&mut app);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let all = item(&tree, &t!("sidebar-all-inboxes"));
    assert_eq!(all.level(), Some(1), "{}", tree.dump());
    assert_eq!(all.selected(), Some(true));
    let accounts = item(&tree, &t!("sidebar-section-accounts"));
    assert_eq!(accounts.level(), Some(1));
    for address in ["me@work.example", "team@work.example"] {
        let account = item(&tree, address);
        assert_eq!(account.level(), Some(2));
        // Under All inboxes, no account is the one shown.
        assert_eq!(account.selected(), Some(false));
    }
}

#[test]
fn the_keyboard_s_row_in_the_sidebar_is_what_a_screen_reader_has_in_focus() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |nimbra, cx| nimbra.focus_sidebar(cx));
    redraw(cx);
    let tree = A11yTree::of(cx);
    let focused = tree.focused().expect("a focused node");
    assert_eq!(focused.role(), "TreeItem", "{}", tree.dump());
    assert_eq!(focused.label(), Some(&*t!("app-view-inbox")));
}

/// A section's title is a stop for the keys too: on it, the title is in focus, and it stays
/// so as Return folds it.
#[test]
fn the_keyboard_on_a_section_title_has_it_in_focus() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.focus_sidebar(cx);
        let rows = nimbra.sidebar_now().rows();
        nimbra.sidebar_cursor = rows
            .iter()
            .position(|r| *r == SidebarRow::Section("mailbox"))
            .expect("Mailbox's title is a stop");
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let focused = tree.focused().expect("a focused node");
    assert_eq!(focused.role(), "TreeItem", "{}", tree.dump());
    assert_eq!(focused.label(), Some(&*t!("sidebar-section-mailbox")));
    assert_eq!(focused.expanded(), Some(true));
    nimbra.update(cx, |nimbra, cx| nimbra.open_sidebar_row(cx));
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    let focused = tree.focused().expect("a focused node");
    assert_eq!(focused.label(), Some(&*t!("sidebar-section-mailbox")));
    assert_eq!(focused.expanded(), Some(false));
}

#[test]
fn the_label_sheet_is_a_dialog_with_its_choices_named() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_label_sheet(LabelSheet::New { apply: false }, cx)
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let dialog = tree
        .with_role("Dialog")
        .into_iter()
        .find(|d| d.element_id().as_deref() == Some("new-label"))
        .unwrap_or_else(|| panic!("no label sheet:\n{}", tree.dump()));
    let inside = tree.descendants(&dialog);
    let nest = inside
        .iter()
        .find(|n| n.role() == "ComboBox")
        .expect("Nest under");
    assert_eq!(nest.label(), Some(&*t!("labels-nest-under")));
    assert_eq!(nest.expanded(), Some(false));
    assert!(
        inside
            .iter()
            .any(|n| n.role() == "Button" && n.label() == Some(&*t!("labels-cancel")))
    );
    assert!(inside.iter().any(|n| n.role() == "TextInput"));
}

#[test]
fn a_screen_reader_folds_a_section_and_opens_a_mailbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let tree = A11yTree::of(cx);
    // No conversation to go back or forward to yet: both say so.
    assert!(tree.expect("Button", &t!("sidebar-back")).disabled());
    assert!(tree.expect("Button", &t!("sidebar-forward")).disabled());

    // Pressed, a mailbox opens.
    press(cx, &item(&tree, &t!("app-view-sent")));
    redraw(cx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::Sent);
    let tree = A11yTree::of(cx);
    assert_eq!(item(&tree, &t!("app-view-sent")).selected(), Some(true));
    assert_eq!(item(&tree, &t!("app-view-inbox")).selected(), Some(false));

    // Collapse folds its section away; the open mailbox stays.
    let section = item(&tree, &t!("sidebar-section-mailbox"));
    a11y_action(cx, &section, gpui::AccessibleAction::Collapse);
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(
        item(&tree, &t!("sidebar-section-mailbox")).expanded(),
        Some(false)
    );
    assert!(
        tree.find("TreeItem", &t!("app-view-trash")).is_none(),
        "{}",
        tree.dump()
    );
    item(&tree, &t!("app-view-sent"));

    // Expand brings it back.
    let section = item(&tree, &t!("sidebar-section-mailbox"));
    a11y_action(cx, &section, gpui::AccessibleAction::Expand);
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(
        item(&tree, &t!("sidebar-section-mailbox")).expanded(),
        Some(true)
    );
    item(&tree, &t!("app-view-trash"));
}

#[test]
fn the_download_note_says_what_it_does_as_a_polite_status() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    // A download that stays under way: the account's own, of one message, can be over (and
    // its note gone) before the tree is read.
    nimbra.update(cx, |n, cx| {
        n.sample_fill = Some(nimbra_core::mailstore::Progress {
            running: true,
            ..Default::default()
        });
        cx.notify();
    });
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    let status = tree
        .by_element_id("downloading-status")
        .unwrap_or_else(|| panic!("no download status:\n{}", tree.dump()));
    assert_eq!(status.role(), "Status");
    assert_eq!(status.live(), Some("Polite"));
}

#[test]
fn a_muted_label_says_so_after_its_name() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let news = r#"{"id":"Label_news","name":"News"}"#;
    nimbra.update(cx, |nimbra, cx| {
        nimbra
            .labels
            .push(serde_json::from_str(news).expect("a label"));
        cx.notify();
    });
    redraw(cx);
    let muted = t!("settings-notify-muted");
    let says = |cx: &mut gpui::VisualTestContext| {
        let row = item(&A11yTree::of(cx), "News");
        row.description().is_some_and(|said| said.contains(&*muted))
    };
    assert!(!says(cx));
    nimbra.update(cx, |nimbra, cx| {
        let account = nimbra.account_id.clone();
        nimbra.settings.mute_label(&account, "Label_news", true);
        cx.notify();
    });
    redraw(cx);
    assert!(says(cx), "{}", A11yTree::of(cx).dump());
}

#[test]
fn inbox_categories_under_all_inboxes_are_accessible_tree_items() {
    use nimbra_core::settings::CategoryStyle;

    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, _home) = launched_in_spaces(&mut app);
    screen_reader_on(cx);
    // All accounts have categories off initially: no split section under All inboxes.
    redraw(cx);
    let tree = A11yTree::of(cx);
    assert!(
        tree.find("TreeItem", &t!("sidebar-section-split"))
            .is_none(),
        "{}",
        tree.dump()
    );

    // Enable Categories on one account in the Space while the other stays Off.
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[0], CategoryStyle::Categories, cx);
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let split = item(&tree, &t!("sidebar-section-split"));
    assert_eq!(split.level(), Some(1), "{}", tree.dump());
    assert_eq!(split.expanded(), Some(true));
    let people_name = t!("app-view-primary");
    let newsletters_name = t!("app-view-promotions");
    let people = item(&tree, &people_name);
    assert_eq!(people.level(), Some(2));
    assert_eq!(people.selected(), Some(false));

    // Pressing People opens the All-inboxes People view.
    press(cx, &people);
    redraw(cx);
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.mailbox),
        View::every(View::Primary)
    );
    let tree = A11yTree::of(cx);
    assert_eq!(item(&tree, &people_name).selected(), Some(true));

    // Collapse folds the section (keeping the open category), Expand restores the rest.
    let split = item(&tree, &t!("sidebar-section-split"));
    a11y_action(cx, &split, gpui::AccessibleAction::Collapse);
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(
        item(&tree, &t!("sidebar-section-split")).expanded(),
        Some(false)
    );
    assert!(
        tree.find("TreeItem", &newsletters_name).is_none(),
        "{}",
        tree.dump()
    );
    item(&tree, &people_name);

    let split = item(&tree, &t!("sidebar-section-split"));
    a11y_action(cx, &split, gpui::AccessibleAction::Expand);
    past_the_fold(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(
        item(&tree, &t!("sidebar-section-split")).expanded(),
        Some(true)
    );
    item(&tree, &newsletters_name);
}

//! What a screen reader is told about the list of conversations: a list named after the
//! mailbox, each row an option with its words, place and state, the one the keyboard is on
//! announced as focused, the header, and Actions.

use super::a11y_tests::{A11yNode, A11yTree, press, redraw, screen_reader_on};
use super::app_tests::{asked_of, launched_with, rows};
use super::*;
use nimbra_core::testing::Fake;

/// An inbox of two: t1 unread, starred, with files and three messages, newer than t2.
fn two_threads() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let mut t1 = Fake::thread("t1", &["INBOX", "UNREAD", "STARRED"], 2_000);
    t1.has_attachments = Some(true);
    t1.message_count = 3;
    fake.add(t1);
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    fake
}

/// The list's rows as the tree has them, in order.
fn options(tree: &A11yTree) -> Vec<A11yNode> {
    let list = tree
        .by_element_id("rows")
        .expect("the list of conversations");
    tree.descendants(&list)
        .into_iter()
        .filter(|n| n.role() == "ListBoxOption")
        .collect()
}

#[test]
fn the_list_is_a_list_of_its_conversations_named_after_the_mailbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let inbox = nimbra.read_with(cx, |nimbra, _| nimbra.inbox_name());

    // In the list's landmark, named after the mailbox.
    let list = tree.by_element_id("rows").expect("the rows");
    assert_eq!(list.role(), "ListBox");
    assert_eq!(list.label(), Some(inbox.as_ref()));
    let region = tree.expect("Region", &t!("app-list-a11y"));
    assert!(
        tree.descendants(&region).iter().any(|n| n.key == list.key),
        "the list is in its landmark:\n{}",
        tree.dump()
    );

    // Each row in words, newest first, with its place in the list.
    let rows = options(&tree);
    assert_eq!(rows.len(), 2, "{}", tree.dump());
    let first = rows[0].label().unwrap_or_default().to_string();
    for words in [
        "Sender t1",
        "Subject t1",
        "Snippet t1",
        &t!("list-row-unread-a11y"),
        &t!("list-row-starred-a11y"),
        &t!("list-row-attachments-a11y"),
        &t!("list-row-messages-a11y", n = 3),
    ] {
        assert!(first.contains(words), "{words:?} in {first:?}");
    }
    let second = rows[1].label().unwrap_or_default();
    assert!(
        second.contains("Sender t2") && second.contains("Subject t2"),
        "{second}"
    );
    assert!(!second.contains(&*t!("list-row-unread-a11y")), "{second}");
    assert_eq!(
        rows.iter()
            .map(|r| (r.position_in_set(), r.size_of_set()))
            .collect::<Vec<_>>(),
        vec![(Some(1), Some(2)), (Some(2), Some(2))]
    );
    // A date's heading above them.
    assert!(
        tree.descendants(&list)
            .iter()
            .any(|n| n.role() == "Heading"),
        "{}",
        tree.dump()
    );
}

#[test]
fn a_row_says_its_conversation_has_a_draft_but_not_in_drafts() {
    let fake = Fake::new("me@example.com");
    let now = super::composer::now_ms();
    // Saved by an assistant or another mail app: no composer here knows of it.
    fake.add_message("t1", "m1", &["INBOX"], now - 9_000);
    fake.add_message("t1", "m2", &["DRAFT"], now - 1_000);
    fake.add_message("t2", "m3", &["INBOX"], now - 8_000);
    fake.add_message("t2", "m4", &["SENT"], now - 2_000);
    // Answered since the draft was written.
    fake.add_message("t3", "m5", &["DRAFT"], now - 7_000);
    fake.add_message("t3", "m6", &["INBOX"], now - 3_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    let draft = t!("list-row-draft").to_string();
    let says = |cx: &mut gpui::VisualTestContext| -> Vec<bool> {
        options(&A11yTree::of(cx))
            .iter()
            .map(|row| {
                let words = row.label().unwrap_or_default();
                words.split(", ").any(|word| word == draft)
            })
            .collect()
    };
    assert_eq!(says(cx), [true, false, true]);
    // Every row there is one.
    nimbra.update(cx, |nimbra, cx| nimbra.go_to(View::Drafts, cx));
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(says(cx), [false, false]);
}

#[test]
fn the_row_the_keyboard_is_on_is_selected_and_announced_as_focused() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    // The keys move in the list, which has the window's focus; the second row is open.
    nimbra.update_in(cx, |nimbra, window, cx| {
        nimbra.pane = Pane::List;
        let second = nimbra.visible()[1];
        nimbra.selected = second;
        // Opened, as a click or Return does: the list aims at it.
        nimbra.reader_idle = false;
        nimbra.list_cursor = true;
        window.focus(&nimbra.focus, cx);
        cx.notify();
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let rows = options(&tree);
    assert_eq!(
        rows.iter().map(|r| r.selected()).collect::<Vec<_>>(),
        vec![Some(false), Some(true)],
        "{}",
        tree.dump()
    );
    assert_eq!(
        tree.focused().map(|n| n.key),
        Some(rows[1].key.clone()),
        "the open row is announced as focused:\n{}",
        tree.dump()
    );

    // Down to the first: it is the one announced now.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = nimbra.visible()[0];
        cx.notify();
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let rows = options(&tree);
    assert_eq!(rows[0].selected(), Some(true));
    assert_eq!(tree.focused().map(|n| n.key), Some(rows[0].key.clone()));

    // The sidebar has the keys: the list claims nothing.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.pane = Pane::Sidebar;
        cx.notify();
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let rows = options(&tree);
    assert!(
        rows.iter()
            .all(|r| tree.focused().map(|n| n.key) != Some(r.key.clone())),
        "{}",
        tree.dump()
    );
}

/// A row's buttons show only under the pointer; a screen reader names and presses them
/// without one: Mark done on a row marks it done, and does not open it.
#[test]
fn a_screen_reader_presses_a_row_s_mark_done_without_opening_the_row() {
    let fake = two_threads();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let second = options(&tree).into_iter().nth(1).expect("t2's row");
    let done = tree
        .descendants(&second)
        .into_iter()
        .find(|n| n.role() == "Button" && n.label() == Some(&*t!("list-mark-done")))
        .unwrap_or_else(|| panic!("t2's Mark done:\n{}", tree.dump()));
    assert!(done.actions().contains(&"Click"), "{:?}", done.actions());
    assert!(
        nimbra.read_with(cx, |n, _| n.reader_idle),
        "nothing is open yet"
    );

    press(cx, &done);
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1*+"], "t2 is done");
    assert!(
        nimbra.read_with(cx, |n, _| n.reader_idle),
        "pressing the button did not open a row"
    );
    assert!(asked_of(&fake, "t1").is_empty(), "t1 untouched");
}

#[test]
fn the_header_is_a_toolbar_with_its_filters_and_compose() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let inbox = nimbra.read_with(cx, |nimbra, _| nimbra.inbox_name());
    let header = tree.expect("Toolbar", &inbox);
    let inside = tree.descendants(&header);
    let filters = tree.expect("TabList", &t!("list-filters-a11y"));
    assert!(inside.iter().any(|n| n.key == filters.key));
    let all = tree.expect("Tab", &t!("list-filter-all"));
    let unread = tree.expect("Tab", &t!("list-filter-unread"));
    assert_eq!(all.selected(), Some(true));
    assert_eq!(unread.selected(), Some(false));
    assert_eq!(unread.value(), Some("1"), "how many are unread");
    assert!(!unread.disabled(), "something is unread: it can be picked");
    let compose = tree.expect("Button", &t!("list-new-message"));
    assert!(inside.iter().any(|n| n.key == compose.key));

    // Unread picked: its tab is the selected one.
    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(true, cx));
    redraw(cx);
    let tree = A11yTree::of(cx);
    assert_eq!(
        tree.expect("Tab", &t!("list-filter-unread")).selected(),
        Some(true)
    );
    assert_eq!(options(&tree).len(), 1, "{}", tree.dump());
}

/// Actions, alone in a window.
struct Card(super::queue::Rows);

impl Render for Card {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // As a window with a frame of its own does: its words are built while one listens.
        crate::a11y::note_listening(window);
        super::queue::queue_card(&Theme::dark(), &self.0, |_, _| {})
    }
}

#[test]
fn actions_list_what_is_going_out_with_their_buttons() {
    let mut app = gpui::TestAppContext::single();
    let jobs = super::queue::Jobs::sample(false);
    let rows = super::queue::Rows::of(&jobs, false, Vec::new(), 0);
    let count = rows.now.len() + rows.done.len();
    assert!(count > 0, "the sample has actions");
    let (_card, cx) = app.add_window_view(|_, _| Card(rows));
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let list = tree.expect("List", &t!("queue-title"));
    let items: Vec<_> = tree
        .children(&list)
        .into_iter()
        .filter(|n| n.role() == "ListItem")
        .collect();
    assert_eq!(items.len(), count, "{}", tree.dump());
    assert!(
        items
            .iter()
            .all(|i| i.label().is_some_and(|l| !l.is_empty()))
    );
    assert_eq!(items[0].position_in_set(), Some(1));
    assert_eq!(items[0].size_of_set(), Some(count as u64));
    tree.expect("Heading", &t!("queue-title"));
}

#[test]
fn an_empty_inbox_says_inbox_zero_and_an_empty_mailbox_says_so() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("s1", &["SENT"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Status", &t!("list-inbox-zero"));

    // Starred, with nothing starred: its empty mailbox, said as it comes.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    redraw(cx);
    let tree = A11yTree::of(cx);
    let title = t!("list-empty-title", mailbox = t!("app-view-starred"));
    let empty = tree.expect("Status", &title);
    assert_eq!(empty.description(), Some(&*t!("list-empty-line")));
}

/// The open row, aimed at by the keys in the list, which has the window's focus.
fn aim_at_first(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update_in(cx, |nimbra, window, cx| {
        nimbra.pane = Pane::List;
        nimbra.selected = nimbra.visible()[0];
        nimbra.reader_idle = false;
        nimbra.list_cursor = true;
        window.focus(&nimbra.focus, cx);
        cx.notify();
    });
    redraw(cx);
}

/// Whether the open row is the node a screen reader is told has the focus.
fn row_focused(cx: &mut gpui::VisualTestContext) -> bool {
    let tree = A11yTree::of(cx);
    let rows = options(&tree);
    let open = rows.iter().find(|r| r.selected() == Some(true));
    open.is_some_and(|row| tree.focused().map(|n| n.key) == Some(row.key.clone()))
}

/// A row's right-click menu over the list claims the announced focus for its own item:
/// the row gives it up (two claims in a frame panic in a debug build).
#[test]
fn a_row_menu_over_the_list_takes_the_announced_focus_from_the_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    aim_at_first(&nimbra, cx);
    assert!(row_focused(cx), "{}", A11yTree::of(cx).dump());
    nimbra.update_in(cx, |nimbra, window, cx| {
        let first = nimbra.visible()[0];
        nimbra.open_row_menu(first, gpui::point(px(40.), px(120.)), window, cx)
    });
    cx.run_until_parked();
    // Drawn in the window here (`menu_inline`), an item lit by the keys: it claims the
    // announced focus, the row does not, and the tree builds without a second claim.
    let shown = nimbra.read_with(cx, |n, _| {
        (n.menu_window.map(Into::into)).or(n.menu_inline.as_ref().map(|m| m.2))
    });
    let menu: gpui::AnyWindowHandle = shown.expect("the row's menu opens");
    cx.cx.simulate_keystrokes(menu, "down");
    cx.run_until_parked();
    redraw(cx);
    assert!(!row_focused(cx), "{}", A11yTree::of(cx).dump());
    let inline = nimbra.read_with(cx, |n, _| n.menu_inline.is_some());
    assert!(inline, "tests draw pop-up menus in the window");
    {
        let tree = A11yTree::of(cx);
        let lit = tree.focused().expect("the lit item is focused");
        assert_eq!(lit.role(), "MenuItem", "{}", tree.dump());
    }
}

/// The same with the palette open over the window.
#[test]
fn the_palette_over_the_list_takes_the_announced_focus_from_the_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    aim_at_first(&nimbra, cx);
    assert!(row_focused(cx), "{}", A11yTree::of(cx).dump());
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_palette(super::palette::PaletteMode::Commands, cx)
    });
    cx.run_until_parked();
    redraw(cx);
    assert!(!row_focused(cx), "{}", A11yTree::of(cx).dump());
}

/// A grouped sender's row: whose, that it is a group, how many conversations, unread.
#[test]
fn a_groups_row_is_an_option_said_as_a_group_of_conversations() {
    let mut app = gpui::TestAppContext::single();
    let fake = two_threads();
    let mut t3 = Fake::thread("t3", &["INBOX"], 500);
    t3.sender_address = "t1@example.com".into();
    fake.add(t3);
    // Each names who wrote it and to whom, as a server lists them.
    let person = |name: &str, address: &str| mail::Person {
        name: name.into(),
        address: address.into(),
    };
    for thread in fake.threads.lock().unwrap().iter_mut() {
        thread.people = vec![mail::Met {
            from: person(&thread.sender, &thread.sender_address),
            to: vec![person("", "me@example.com")],
            timestamp_ms: thread.timestamp_ms,
            ..Default::default()
        }];
    }
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    screen_reader_on(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.look.starred_first = false;
        nimbra.look.group_by_sender = true;
        cx.notify();
    });
    cx.run_until_parked();
    redraw(cx);
    let tree = A11yTree::of(cx);
    let rows = options(&tree);
    assert_eq!(rows.len(), 2, "{}", tree.dump());
    let said = rows[0].label().unwrap_or_default();
    for words in [
        "Sender t1",
        "Subject t1",
        &t!("list-row-unread-a11y"),
        &t!("list-row-group-a11y"),
        &t!("count-conversations", n = 2),
    ] {
        assert!(said.contains(words), "{words:?} in {said:?}");
    }
    assert_eq!(
        rows.iter()
            .map(|r| (r.position_in_set(), r.size_of_set()))
            .collect::<Vec<_>>(),
        [(Some(1), Some(2)), (Some(2), Some(2))]
    );
}

/// A row that stands for copies in several accounts says which others have it (its "+1" is
/// only a picture of that), and so does the open email.
#[test]
fn a_combined_row_and_its_email_say_which_other_accounts_have_a_copy() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    nimbra.update(cx, |n, cx| {
        let mut copy = n.mails[0].raw_primary();
        copy.id = Some("elsewhere".into());
        copy.account = Some("other@home.example".into());
        n.mails[0].duplicates = vec![copy];
        cx.notify();
    });
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let words = t!("list-duplicate-also-in", accounts = "other@home.example");
    let rows = options(&tree);
    let first = rows[0].label().unwrap_or_default();
    assert!(first.contains(&*words), "{words:?} in {first:?}");
    let second = rows[1].label().unwrap_or_default();
    assert!(!second.contains("other@home.example"), "{second}");

    super::app_tests::open_the_top(cx);
    redraw(cx);
    let said = t!("reading-also-in", accounts = "other@home.example");
    A11yTree::of(cx).expect("Label", &said);
}

/// With conversations picked, what can be done to all of them says its key, the one the user
/// chose, and nothing when it has none.
#[test]
fn the_actions_on_the_picked_conversations_say_their_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, cx| {
        n.picked = n.visible().into_iter().collect();
        cx.notify();
    });
    let key_of = |cx: &mut gpui::VisualTestContext, id: &str| {
        redraw(cx);
        let tree = A11yTree::of(cx);
        let pane = tree.expect("Main", &t!("settings-reading-pane"));
        let node = tree
            .descendants(&pane)
            .into_iter()
            .find(|n| n.role() == "Button" && n.label() == Some(id));
        node.unwrap_or_else(|| panic!("no button {id}"))
            .keyboard_shortcut()
            .map(str::to_string)
    };
    for (label, id) in [
        (t!("list-mark-done"), "mark-done"),
        (t!("list-read-or-unread"), "mark-unread"),
        (t!("list-star"), "toggle-star"),
        (t!("list-move-to"), "move-to"),
        (t!("list-snooze"), "snooze"),
        (t!("list-spam"), "report-spam"),
        (t!("list-trash"), "trash"),
    ] {
        let key = crate::shortcuts::shown(&crate::shortcuts::label(id));
        assert!(!key.is_empty());
        assert_eq!(key_of(cx, &label), Some(key), "{id}");
    }

    let chosen = |keys: &[&str]| {
        let keys = keys.iter().map(|k| k.to_string()).collect();
        crate::shortcuts::set_current([("snooze".to_string(), keys)].into());
    };
    chosen(&["y"]);
    assert_eq!(key_of(cx, &t!("list-snooze")), Some("Y".to_string()));
    chosen(&[]);
    assert_eq!(key_of(cx, &t!("list-snooze")), None);
}

/// A date heading holds a button whose expanded state follows pressing it.
#[test]
fn a_date_heading_button_folds_and_unfolds_on_press() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, _nimbra, cx) = launched_with(&mut app, &[two_threads()]);
    screen_reader_on(cx);
    let date_button = |cx: &mut gpui::VisualTestContext| {
        let tree = A11yTree::of(cx);
        let list = tree.by_element_id("rows").expect("the rows");
        let heading = tree
            .descendants(&list)
            .into_iter()
            .find(|n| n.role() == "Heading")
            .unwrap_or_else(|| panic!("no date heading:\n{}", tree.dump()));
        assert_eq!(heading.level(), Some(2));
        tree.children(&heading)
            .into_iter()
            .find(|n| n.role() == "Button")
            .unwrap_or_else(|| panic!("no button in heading:\n{}", tree.dump()))
    };

    let button = date_button(cx);
    assert!(button.label().is_some_and(|l| !l.is_empty()));
    assert!(
        button.actions().contains(&"Click"),
        "{:?}",
        button.actions()
    );
    assert_eq!(button.expanded(), Some(true));

    press(cx, &button);
    redraw(cx);
    let button = date_button(cx);
    assert_eq!(button.expanded(), Some(false));

    press(cx, &button);
    redraw(cx);
    assert_eq!(date_button(cx).expanded(), Some(true));
}

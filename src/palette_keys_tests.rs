//! Keys given to the palette's rows, as a user does it: ⌘K, words typed, ⌘↵, the key.

use super::*;
use crate::app::app_tests::{OneApp, asked_of, launched_with, open_the_top};
use crate::app::spaces_tests::launched_in_spaces;
use gpui::VisualTestContext;
use nimbra_core::settings::CategoryStyle;
use nimbra_core::testing::Fake;

/// Two accounts, both with categories and with a label by one name, on All inboxes.
fn two_accounts(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Vec<String>, Entity<Nimbra>, &mut VisualTestContext) {
    let receipts = [("L1", "Receipts"), ("L9", "receipts")];
    let mut theirs = receipts.into_iter();
    let servers = ["me@work.example", "me@home.example"].map(|email| {
        let fake = Fake::new(email);
        let (id, name) = theirs.next().expect("a label each");
        fake.labels.lock().unwrap().push(mail::Label::new(id, name));
        let labels = ["INBOX", "CATEGORY_PERSONAL"];
        fake.add(Fake::thread(&email[3..7], &labels, 2_000));
        fake
    });
    let (one, ids, nimbra, cx) = launched_with(app, &servers);
    nimbra.update(cx, |nimbra, cx| {
        for id in &ids {
            let on = CategoryStyle::Categories;
            nimbra.settings.inbox_categories.insert(id.clone(), on);
        }
        let [own, theirs] = receipts.map(|(id, name)| vec![mail::Label::new(id, name)]);
        nimbra.labels = own;
        nimbra.account_labels.insert(ids[1].clone(), theirs);
        nimbra.merge_every_labels();
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    (one, ids, nimbra, cx)
}

/// ⌘K, `words` typed, ⌘↵ on the first row.
fn change(cx: &mut VisualTestContext, words: &str) {
    cx.simulate_keystrokes("secondary-k");
    cx.simulate_input(words);
    cx.run_until_parked();
    press(cx, "secondary-enter");
}

/// Keys pressed, one after the other, with no wait after the last.
fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
}

/// The field of the palette clicked.
fn into_field(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update_in(cx, |nimbra, window, cx| {
        let field = nimbra.palette_input.read(cx).focus_handle(cx);
        window.focus(&field, cx);
    });
    cx.run_until_parked();
}

/// The moment after which a letter typed is the whole key.
fn wait(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
}

fn mailbox(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> View {
    nimbra.read_with(cx, |nimbra, _| nimbra.mailbox)
}

/// The key the lit row shows, whether one is being typed, and what was typed in the field.
fn lit(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> (String, bool, String) {
    nimbra.read_with(cx, |nimbra, cx| {
        (
            nimbra.palette_rows[nimbra.palette_sel].key.to_string(),
            nimbra.palette_record.is_some(),
            nimbra.palette_input.read(cx).text(),
        )
    })
}

fn lit_typing(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> bool {
    nimbra.read_with(cx, |nimbra, _| nimbra.palette_record.is_some())
}

/// What is said over the footer while a key is typed.
fn said(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> String {
    nimbra.read_with(cx, |nimbra, _| {
        let record = nimbra.palette_record.as_ref().expect("a key being typed");
        let question = record.ask.as_ref().map(|ask| ask.question.clone());
        question
            .or(record.refused.clone())
            .unwrap_or_default()
            .to_string()
    })
}

fn kept(id: &str) -> Option<Vec<String>> {
    shortcuts::current().get(id).cloned()
}

/// The keys given to the label with this id, whichever account has it.
fn label_key(label: &str) -> Option<Vec<String>> {
    let now = shortcuts::current();
    let mut ids = now.keys().filter(|id| id.starts_with("palette:label:"));
    let id = ids.find(|id| id.ends_with(&format!(":{label}")))?;
    now.get(id).cloned()
}

fn quick(id: &str, name: &str, key: &str) -> quick_actions::QuickAction {
    quick_actions::QuickAction {
        id: id.into(),
        name: name.into(),
        key: Some(key.into()),
        read: Some(true),
        ..Default::default()
    }
}

/// The keys the quick actions have, in their order.
fn quick_keys() -> Vec<Option<String>> {
    let all = quick_actions::current();
    all.into_iter().map(|action| action.key).collect()
}

#[test]
fn a_quick_actions_key_moves_to_a_row_only_once_that_is_answered() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    quick_actions::set_current(vec![quick("quick-1", "File it", "g p")]);
    cx.update(|_, cx| crate::apply_shortcuts(cx));
    change(cx, "receipts");
    press(cx, "g p");
    assert!(said(&nimbra, cx).contains("File it"));
    assert_eq!(label_key("L1"), None);
    assert_eq!(quick_keys(), [Some("g p".to_string())]);
    press(cx, "enter");
    assert_eq!(label_key("L1"), Some(vec!["g p".to_string()]));
    assert_eq!(quick_keys(), [None]);
    press(cx, "escape");
    press(cx, "g p");
    assert_eq!(mailbox(&nimbra, cx), View::every(View::Label(0)));
}

#[test]
fn a_quick_actions_row_changes_its_own_key() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    quick_actions::set_current(vec![
        quick("quick-1", "File it", "q f"),
        quick("quick-2", "Later on", "q l"),
    ]);
    let row = format!("palette:label:{}:L1", ids[0]);
    shortcuts::set_current([(row, vec!["g p".to_string()])].into());
    cx.update(|_, cx| crate::apply_shortcuts(cx));
    open_the_top(cx);
    change(cx, "file it");
    assert_eq!(lit(&nimbra, cx).0, "Q F");
    // Another quick action's, then a row's: each asked about.
    press(cx, "q l");
    assert!(said(&nimbra, cx).contains("Later on"));
    press(cx, "enter");
    assert_eq!(quick_keys(), [Some("q l".to_string()), None]);
    assert_eq!(
        lit(&nimbra, cx),
        ("Q L".to_string(), false, "file it".to_string())
    );
    press(cx, "secondary-enter");
    press(cx, "g p");
    assert!(said(&nimbra, cx).contains("Receipts"));
    press(cx, "enter");
    assert_eq!(quick_keys(), [Some("g p".to_string()), None]);
    assert_eq!(label_key("L1"), None);
    assert_eq!(lit(&nimbra, cx).0, "G P");
    // And taken away again.
    press(cx, "secondary-enter");
    press(cx, "backspace");
    assert_eq!(quick_keys(), [None, None]);
    assert_eq!(lit(&nimbra, cx).0, "");
}

#[test]
fn a_key_typed_for_a_category_opens_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    let inbox = |cx: &mut VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.go_to_row(SidebarRow::Account(ids[0].clone()), cx);
            nimbra.select_mailbox(View::Inbox, cx);
        });
        cx.run_until_parked();
    };
    inbox(cx);
    change(cx, "people");
    assert_eq!(
        lit(&nimbra, cx),
        (String::new(), true, "people".to_string())
    );
    press(cx, "g p");
    // The palette is as it was, the row with its key, and nothing was typed in the field.
    assert_eq!(
        lit(&nimbra, cx),
        ("G P".to_string(), false, "people".to_string())
    );
    assert_eq!(kept("palette:primary"), Some(vec!["g p".to_string()]));
    press(cx, "escape");
    press(cx, "g p");
    assert_eq!(mailbox(&nimbra, cx), View::Primary);
    // With All inboxes open it is every account's, and from an account with its own off too,
    // until none has it.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    press(cx, "g p");
    assert_eq!(mailbox(&nimbra, cx), View::every(View::Primary));
    for (off, opened) in [(0, View::every(View::Primary)), (1, View::Inbox)] {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.set_categories(&ids[off], CategoryStyle::Off, cx)
        });
        inbox(cx);
        press(cx, "g p");
        assert_eq!(mailbox(&nimbra, cx), opened);
    }
}

#[test]
fn a_key_typed_for_a_label_an_account_or_all_inboxes_opens_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    for (words, key) in [
        ("receipts", "g r"),
        ("me@home", "g h"),
        ("all inboxes", "y"),
    ] {
        change(cx, words);
        press(cx, key);
        wait(cx);
        press(cx, "escape");
    }
    press(cx, "g r");
    assert_eq!(mailbox(&nimbra, cx), View::every(View::Label(0)));
    press(cx, "g h");
    let shown = nimbra.read_with(cx, |nimbra, _| nimbra.account_id.clone());
    assert_eq!(
        (shown, mailbox(&nimbra, cx).is_every()),
        (ids[1].clone(), false)
    );
    press(cx, "y");
    wait(cx);
    assert_eq!(mailbox(&nimbra, cx), View::ALL_INBOXES);
}

#[test]
fn two_accounts_labels_by_one_name_have_a_key_each() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    for (label, key) in [(0, "g r"), (1, "g y")] {
        cx.simulate_keystrokes("secondary-k");
        cx.simulate_input("receipts");
        cx.run_until_parked();
        nimbra.update(cx, |nimbra, _| {
            let row = PaletteRun::Go(SidebarRow::Mailbox(View::every(View::Label(label))));
            let at = nimbra.palette_rows.iter().position(|r| r.run == row);
            nimbra.palette_sel = at.expect("the label's row");
        });
        press(cx, "secondary-enter");
        press(cx, key);
        press(cx, "escape");
    }
    // Each opens its own, from another account too, and is called after its account.
    for from in &ids {
        for (label, key) in [(0, "g r"), (1, "g y")] {
            nimbra.update(cx, |nimbra, cx| {
                nimbra.go_to_row(SidebarRow::Account(from.clone()), cx);
                nimbra.select_mailbox(View::Inbox, cx);
            });
            cx.run_until_parked();
            press(cx, key);
            let opened = nimbra.read_with(cx, |nimbra, _| match nimbra.mailbox {
                View::Label(index) => (nimbra.account_id.clone(), nimbra.labels[index].id.clone()),
                view => {
                    let View::Label(index) = view.base() else {
                        panic!("no label is open")
                    };
                    nimbra.every_labels[index].ids[0].clone()
                }
            });
            assert_eq!(
                opened,
                (ids[label].clone(), ["L1", "L9"][label].to_string())
            );
        }
    }
    let names: Vec<String> = nimbra.read_with(cx, |nimbra, _| {
        [(0, "L1"), (1, "L9")]
            .map(|(n, label)| format!("{ROW}label:{}:{label}", ids[n]))
            .map(|id| nimbra.shortcut_name(&id).to_string())
            .into()
    });
    assert_eq!(
        names,
        ["Receipts, me@work.example", "receipts, me@home.example"]
    );
}

#[test]
fn a_command_takes_the_key_typed_for_it() {
    let work = Fake::new("me@work.example");
    work.add(Fake::thread("w1", &["INBOX"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    open_the_top(cx);
    change(cx, "star");
    // Y waits a moment for a second key, then is the key: S no longer stars.
    press(cx, "y");
    assert!(lit(&nimbra, cx).1);
    wait(cx);
    assert_eq!(lit(&nimbra, cx).0, "Y");
    assert_eq!(kept("toggle-star"), Some(vec!["y".to_string()]));
    press(cx, "escape s");
    assert!(asked_of(&work, "w1").is_empty());
    press(cx, "y");
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
}

#[test]
fn another_language_ends_the_typing_of_a_key() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    assert!(nimbra.read_with(cx, |n, _| n.palette_record.is_some()));
    nimbra.update(cx, |n, cx| n.palette_language_changed(cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.palette_record.is_none()));
    press(cx, "g p");
    assert_eq!(label_key("L1"), None);
}

#[test]
fn files_is_named_as_the_one_with_a_key() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    shortcuts::set_current([("palette:files".into(), vec!["g p".into()])].into());
    cx.update(|_, cx| crate::apply_shortcuts(cx));
    change(cx, "receipts");
    press(cx, "g p");
    let title = nimbra.read_with(cx, |n, _| n.title(View::Files));
    assert!(said(&nimbra, cx).contains(title.as_ref()));
}

#[test]
fn a_key_in_use_is_asked_about_before_it_moves() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "e");
    wait(cx);
    assert_eq!(said(&nimbra, cx), "E is used by Mark done. Replace it?");
    // Esc leaves it where it was, and the palette open.
    press(cx, "escape");
    assert_eq!(
        (lit(&nimbra, cx).0, kept("mark-done")),
        (String::new(), None)
    );
    press(cx, "secondary-enter e");
    wait(cx);
    press(cx, "enter");
    assert_eq!(lit(&nimbra, cx).0, "E");
    assert_eq!(kept("mark-done"), Some(vec![]));
    press(cx, "escape");
    // The other way round, the row is named too, and left with no key.
    change(cx, "starred");
    press(cx, "e");
    wait(cx);
    assert_eq!(
        said(&nimbra, cx),
        "E is used by Receipts, me@work.example. Replace it?"
    );
    press(cx, "enter");
    assert_eq!(label_key("L1"), None);
    assert_eq!(kept("go-starred"), Some(vec!["e".to_string()]));
}

#[test]
fn a_key_that_stays_is_refused_and_another_can_be_typed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "secondary-1");
    let one = shortcuts::glyph(&shortcuts::normalize("secondary-1").unwrap());
    assert_eq!(
        said(&nimbra, cx),
        format!("{one} is Switch account, which can't be changed.")
    );
    assert_eq!(mailbox(&nimbra, cx), View::ALL_INBOXES);
    press(cx, "secondary-alt-9");
    assert!(!lit(&nimbra, cx).1);
    press(cx, "escape secondary-alt-9");
    assert_eq!(mailbox(&nimbra, cx), View::every(View::Label(0)));
}

#[test]
fn backspace_takes_a_rows_key_away() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "g p");
    press(cx, "secondary-enter backspace");
    assert_eq!(
        lit(&nimbra, cx),
        (String::new(), false, "receipts".to_string())
    );
    assert_eq!(label_key("L1"), None);
    press(cx, "escape g p");
    assert_eq!(mailbox(&nimbra, cx), View::ALL_INBOXES);
    // After the first letter of another too, as the footer still says.
    change(cx, "receipts");
    press(cx, "g p");
    press(cx, "secondary-enter g backspace");
    wait(cx);
    assert_eq!(label_key("L1"), None);
}

#[test]
fn the_keys_come_back_when_the_palette_goes_while_one_is_typed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    // Closed by a click outside it, and gone with what is on screen (`palette = false`).
    for closes in [true, false] {
        change(cx, "receipts");
        // A key nothing has: given when its moment is over, were the palette still there.
        press(cx, "y");
        nimbra.update(cx, |nimbra, cx| {
            if closes {
                nimbra.close_palette(cx);
            } else {
                nimbra.palette = false;
                nimbra.pending_focus = Some(nimbra.focus.clone());
                cx.notify();
            }
        });
        wait(cx);
        assert_eq!(label_key("L1"), None);
        press(cx, "g s");
        assert_eq!(mailbox(&nimbra, cx), View::every(View::Starred));
    }
}

#[test]
fn an_accounts_key_goes_to_it_in_any_space_and_nowhere_once_it_is_gone() {
    let mut app = gpui::TestAppContext::single();
    // Work has two accounts and is shown; Home, the first Space, has the third alone.
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let run = |cx: &mut VisualTestContext, account: &str| {
        let id = format!("{ROW}account:{account}");
        nimbra.update(cx, |nimbra, cx| nimbra.run_row_by_key(&id, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| (n.account_id.clone(), n.mailbox))
    };
    // One removed since: everything stays as it is.
    assert_eq!(run(cx, "0123456789ab"), (ids[0].clone(), View::ALL_INBOXES));
    assert_eq!(run(cx, &ids[2]), (ids[2].clone(), View::Inbox));
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), home));
    // Shown already, on another of its mailboxes, and with no row in the sidebar.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    assert_eq!(run(cx, &ids[2]), (ids[2].clone(), View::Inbox));
    assert_eq!(run(cx, &ids[1]), (ids[1].clone(), View::Inbox));
}

#[test]
fn important_opens_every_accounts_from_one_without_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    // The account shown has its own servers, and no Important; the other is Gmail's.
    nimbra.update(cx, |nimbra, cx| {
        let other = nimbra.settings.accounts.iter_mut().find(|a| a.id == ids[1]);
        other.expect("the account").servers = None;
        nimbra.select_mailbox(View::Inbox, cx);
    });
    cx.run_until_parked();
    let id = format!("{ROW}important");
    let run = nimbra.read_with(cx, |nimbra, _| nimbra.row_with_id(&id));
    let every = SidebarRow::Mailbox(View::every(View::Important));
    assert_eq!(run, Some(PaletteRun::Go(every)));
}

#[test]
fn move_to_picked_while_a_key_is_typed_takes_the_words_typed() {
    let work = Fake::new("me@work.example");
    work.add(Fake::thread("w1", &["INBOX"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    open_the_top(cx);
    change(cx, "reply");
    // What a click on another row does.
    nimbra.update(cx, |nimbra, cx| {
        let move_to = |row: &PaletteRow| row.run == PaletteRun::MoveMode;
        nimbra.palette_rows = nimbra.command_rows("");
        nimbra.palette_sel = nimbra.palette_rows.iter().position(move_to).unwrap();
        nimbra.run_palette(cx);
    });
    cx.run_until_parked();
    cx.simulate_input("wo");
    wait(cx);
    assert_eq!((lit_typing(&nimbra, cx), kept("reply")), (false, None));
    let typed = nimbra.read_with(cx, |nimbra, cx| nimbra.palette_input.read(cx).text());
    assert_eq!(typed, "wo");
}

#[test]
fn only_a_row_that_is_always_the_same_can_have_a_key() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    // Nothing is called so: the one row searches the mail for it.
    change(cx, "zzzz");
    assert!(!lit(&nimbra, cx).1);
    // A mailbox G opens already shows that key, and typing another changes that action's.
    press(cx, "escape");
    change(cx, "sent");
    assert_eq!(lit(&nimbra, cx).0, "G T");
    press(cx, "y");
    wait(cx);
    assert_eq!(kept("go-sent"), Some(vec!["y".to_string()]));
}

#[test]
fn a_key_that_moved_since_it_was_asked_about_is_asked_about_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "e");
    wait(cx);
    assert_eq!(said(&nimbra, cx), "E is used by Mark done. Replace it?");
    // In Settings, meanwhile.
    shortcuts::set_current(shortcuts::replace(&shortcuts::current(), "reply", "e"));
    press(cx, "enter");
    assert_eq!(said(&nimbra, cx), "E is used by Reply. Replace it?");
    assert_eq!(label_key("L1"), None);
    press(cx, "enter");
    assert_eq!(label_key("L1"), Some(vec!["e".to_string()]));
}

#[test]
fn a_label_that_moved_since_it_was_listed_gives_its_key_to_no_other() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    cx.simulate_keystrokes("secondary-k");
    cx.simulate_input("receipts");
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, _| {
        nimbra.labels.insert(0, mail::Label::new("L0", "Bills"));
        nimbra.merge_every_labels();
    });
    press(cx, "secondary-enter");
    press(cx, "g b");
    assert_eq!(label_key("L0"), None);
}

#[test]
fn a_spaces_key_stays_its_own() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, ..) = launched_in_spaces(&mut app);
    change(cx, "all inboxes");
    press(cx, super::spaces::space_keys()[1]);
    assert!(lit_typing(&nimbra, cx), "{:?}", lit(&nimbra, cx));
    assert!(said(&nimbra, cx).contains(t!("shortcuts-fixed-go-space").as_ref()));
    assert_eq!(shortcuts::rows(&shortcuts::current()).count(), 0);
}

#[test]
fn a_key_is_typed_for_commands_only_and_is_never_return() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    open_the_top(cx);
    // Move to: its places stay listed, and none is given a key.
    press(cx, "v");
    let places = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let labels = n.palette_rows.iter().map(|row| row.label.clone());
            (n.palette_mode, labels.collect::<Vec<_>>())
        })
    };
    let listed = places(cx);
    assert!(listed.0 == PaletteMode::Move && !listed.1.is_empty());
    press(cx, "secondary-enter");
    assert!(places(cx) == listed && !lit_typing(&nimbra, cx));
    press(cx, "escape");
    // ↵ held after ⌘↵ types nothing.
    change(cx, "receipts");
    press(cx, "enter enter enter");
    wait(cx);
    assert!(lit_typing(&nimbra, cx));
    assert_eq!(label_key("L1"), None);
}

#[test]
fn backspace_back_in_the_field_is_text_again_and_takes_no_key() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "g p");
    press(cx, "secondary-enter");
    assert!(lit_typing(&nimbra, cx));
    into_field(&nimbra, cx);
    press(cx, "backspace");
    let (_, typing, typed) = lit(&nimbra, cx);
    assert_eq!((typing, typed.as_str()), (false, "receipt"));
    assert_eq!(label_key("L1"), Some(vec!["g p".to_string()]));
}

#[test]
fn return_back_in_the_field_ends_the_question_and_runs_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "e");
    wait(cx);
    assert!(!said(&nimbra, cx).is_empty());
    into_field(&nimbra, cx);
    press(cx, "enter");
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.palette));
    assert!(!lit_typing(&nimbra, cx));
    assert_eq!(mailbox(&nimbra, cx), View::ALL_INBOXES);
    assert_eq!(label_key("L1"), None);
}

#[test]
fn return_held_from_the_answer_runs_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = two_accounts(&mut app);
    change(cx, "receipts");
    press(cx, "e");
    wait(cx);
    press(cx, "enter");
    assert_eq!(label_key("L1"), Some(vec!["e".to_string()]));
    press(cx, "enter enter");
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.palette));
    let keystroke = gpui::Keystroke::parse("enter").unwrap();
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    // Let go and pressed again, it opens the row.
    press(cx, "enter");
    assert_eq!(mailbox(&nimbra, cx), View::every(View::Label(0)));
}

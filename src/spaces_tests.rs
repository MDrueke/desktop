//! Spaces in the app (GPUI's test app, with servers in memory, as `app_tests`): what the
//! Space shown scopes (every account's mailboxes, From, ⌘1 to ⌘9) and what stays global
//! (connections, notifications, the badge), switching back to where a Space was left, and
//! deleting one.

use super::app_tests::{
    OneApp, downloaded, launched_after, left_on_all_inboxes, open_the_top, rows, server_with, wait,
};
use super::*;
use nimbra_core::testing::Fake;
use std::cell::RefCell;

/// Three accounts, `w1`, `w2` and `h1` in their inboxes: the first two in Work, the third
/// in Home (the first Space). Launched on the first, under All inboxes. Their ids and the
/// Spaces' (Work, Home).
pub(super) fn launched_in_spaces(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
    String,
    String,
) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("team@work.example", "w2"),
        server_with("me@home.example", "h1"),
    ];
    launched_in_spaces_on(app, &servers)
}

/// `launched_in_spaces` on these three servers (`w1`'s, `w2`'s, `h1`'s).
fn launched_in_spaces_on<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
    String,
    String,
) {
    let spaces = RefCell::new((String::new(), String::new()));
    let (one, ids, nimbra, cx) = launched_after(app, servers, |ids| {
        let mut settings = crate::settings::load();
        let work = settings.add_space("Home", "Work", None, None);
        let home = settings.spaces[0].id.clone();
        settings.set_account_space(&ids[0], &work);
        settings.set_account_space(&ids[1], &work);
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
        left_on_all_inboxes(&ids[0]);
        *spaces.borrow_mut() = (work, home);
    });
    let (work, home) = spaces.into_inner();
    (one, ids, nimbra, cx, work, home)
}

fn sorted(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let mut listed = rows(nimbra, cx);
    listed.sort();
    listed
}

pub(super) fn switch(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, space: &str) {
    nimbra.update(cx, |nimbra, cx| nimbra.switch_space(space, cx));
    cx.run_until_parked();
}

#[test]
fn all_inboxes_lists_only_the_accounts_of_the_space_shown() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), work);
        assert_eq!(n.mailbox, View::ALL_INBOXES);
    });
    assert_eq!(sorted(&nimbra, cx), ["w1", "w2"]);
    // Home has one account: its Inbox, nothing of Work's.
    switch(&nimbra, cx, &home);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.account_id, ids[2]);
        assert_eq!(n.mailbox, View::Inbox);
        assert!(!n.every_mode());
    });
    assert_eq!(rows(&nimbra, cx), ["h1"]);
    // Back in Work: its All inboxes, never Home's mail in it.
    switch(&nimbra, cx, &work);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::ALL_INBOXES);
        assert!(n.cache.values().flatten().all(|mail| {
            mail.account.as_deref() != Some(ids[2].as_str()) || !n.mailbox.is_every()
        }));
    });
    assert_eq!(sorted(&nimbra, cx), ["w1", "w2"]);
}

#[test]
fn new_mail_of_another_space_never_shows_in_the_space_shown() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("team@work.example", "w2"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces_on(&mut app, &servers);
    assert_eq!(sorted(&nimbra, cx), ["w1", "w2"]);
    // Home's account gets new mail while Work's All inboxes is on screen.
    let news = Fake::thread("h2", &["INBOX", "UNREAD"], 9_000);
    servers[2].add(news.clone());
    nimbra.update(cx, |n, cx| {
        n.arrived(&ids[2], vec![Mail::from_summary(news)], cx);
    });
    cx.run_until_parked();
    assert_eq!(sorted(&nimbra, cx), ["w1", "w2"]);
    // Nor once All inboxes is listed again, while the arrival is still pending.
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert_eq!(sorted(&nimbra, cx), ["w1", "w2"]);
    // Home shows it.
    switch(&nimbra, cx, &home);
    assert_eq!(sorted(&nimbra, cx), ["h1", "h2*"]);
}

#[test]
fn switching_keeps_every_account_connected_and_counted() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let connected = |n: &Nimbra| {
        let mut ids: Vec<String> = n.others.keys().cloned().collect();
        if n.connection.is_some() {
            ids.push(n.account_id.clone());
        }
        ids.sort();
        ids
    };
    let mut all = ids.clone();
    all.sort();
    assert_eq!(nimbra.read_with(cx, |n, _| connected(n)), all);
    switch(&nimbra, cx, &home);
    assert_eq!(nimbra.read_with(cx, |n, _| connected(n)), all);
    nimbra.update(cx, |n, _| {
        // Work's unread still makes the badge, and its new mail still notifies.
        n.account_unread.insert(ids[0].clone(), 4);
        n.settings.badge_count = crate::settings::BadgeCount::Inbox;
        assert!(n.badge_count() >= 4, "{}", n.badge_count());
        assert!(n.settings.notifies_account(&ids[0]));
    });
}

#[test]
fn a_muted_space_is_silent_and_the_others_are_not() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.toggle_space_muted(&work, cx);
        assert!(!n.settings.notifies_account(&ids[0]));
        assert!(!n.settings.notifies_account(&ids[1]));
        assert!(n.settings.notifies_account(&ids[2]));
    });
}

#[test]
fn a_space_opens_where_it_was_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    switch(&nimbra, cx, &home);
    switch(&nimbra, cx, &work);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.account_id, ids[1]);
        assert_eq!(n.mailbox, View::Sent);
    });
    // And kept for the next launch, beside the window's own place.
    nimbra.update(cx, |n, cx| n.save_place(cx));
    cx.run_until_parked();
    let saved = nimbra
        .read_with(cx, |n, _| n.place_saved.clone())
        .expect("a place");
    assert_eq!(saved.account, ids[1]);
    assert_eq!(saved.spaces[&home].account, ids[2]);
}

#[test]
fn from_offers_the_space_shown_and_new_mail_is_from_its_default() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        // The default account is Home's: under Work's All inboxes, new mail is from Work's.
        n.settings.default_account = Some(ids[2].clone());
        assert_eq!(n.new_message_account().as_deref(), Some(ids[0].as_str()));
        n.open_compose_from(ComposeKind::New, None, cx);
        assert!(n.can_change_from());
        n.close_compose(cx);
    });
    switch(&nimbra, cx, &home);
    nimbra.update(cx, |n, cx| {
        // One account in Home, with no other address: nothing to pick From.
        n.open_compose_from(ComposeKind::New, None, cx);
        assert!(!n.can_change_from());
        assert_eq!(n.compose_from().as_deref(), Some(ids[2].as_str()));
        n.close_compose(cx);
    });
}

#[test]
fn the_numbered_rows_are_the_space_shown_s() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    let numbered = nimbra.read_with(cx, |n, _| n.sidebar_now().numbered());
    assert_eq!(
        numbered,
        [
            SidebarRow::AllInboxes,
            SidebarRow::Account(ids[0].clone()),
            SidebarRow::Account(ids[1].clone()),
        ]
    );
    // ⌃1 is the first Space in the switcher's order (Home), ⌃2 Work.
    nimbra.update(cx, |n, cx| n.go_space(1, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert_eq!(n.account_id, ids[2]));
    nimbra.update(cx, |n, cx| n.step_space(1, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.space_of(&n.account_id), n.settings.spaces[1].id)
    });
}

#[test]
fn deleting_down_to_one_space_keeps_it_with_every_account() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        assert_eq!(n.space_heir(&work), "Home");
        n.delete_space(&work, cx)
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.spaces_shown());
        assert_eq!(n.settings.spaces.len(), 1);
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.settings.space_accounts().count(), 3);
        assert_eq!(n.account_id, ids[0]);
    });
    assert_eq!(sorted(&nimbra, cx), ["h1", "w1", "w2"]);
}

#[test]
fn moving_the_shown_account_takes_the_space_with_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.set_account_space(&ids[0], &home, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[0]);
    });
    // Home's All inboxes now: its two accounts.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    assert_eq!(sorted(&nimbra, cx), ["h1", "w1"]);
}

/// The key of the Space at place `n` (⌃n on a Mac, Alt+n elsewhere), as GPUI writes it.
fn space_key(n: usize) -> String {
    spaces::space_bindings()[n - 1].keystrokes()[0].unparse(crate::shortcuts::OS)
}

#[test]
fn a_space_key_another_binding_has_stays_that_binding_s() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    let starred = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        rows(nimbra, cx).iter().any(|row| row.ends_with('+'))
    };
    let fifth = nimbra.update(cx, |n, cx| {
        for k in 3..=5 {
            n.settings
                .add_space("Home", &format!("Space {k}"), None, None);
        }
        n.save_settings(cx);
        n.settings.spaces[4].id.clone()
    });
    cx.run_until_parked();
    // Unclaimed, the key is Space 5's (an empty Space: shown as one).
    let key = space_key(5);
    assert_eq!(
        spaces::space_key_label(4).to_string(),
        crate::shortcuts::glyph(&key)
    );
    cx.simulate_keystrokes(&key);
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), fifth));
    // Given to Star (as the Outlook preset gives ⌃5), the real keymap stars with it, and
    // Space 5 shows no key.
    let back = nimbra.read_with(cx, |n, _| n.settings.space_of(&n.account_id).to_string());
    switch(&nimbra, cx, &back);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    open_the_top(cx);
    cx.update(|_, cx| {
        let mut overrides = crate::shortcuts::Overrides::new();
        overrides.insert("toggle-star".into(), vec!["s".into(), key.clone()]);
        crate::shortcuts::set_current(overrides);
        crate::apply_shortcuts(cx);
    });
    let before = starred(&nimbra, cx);
    cx.simulate_keystrokes(&key);
    cx.run_until_parked();
    assert_ne!(starred(&nimbra, cx), before, "the key starred");
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), back));
    assert_eq!(spaces::space_key_label(4).to_string(), "");
    assert_ne!(spaces::space_key_label(0).to_string(), "");
}

#[test]
fn without_spaces_the_space_keys_are_not_bound() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    assert!(spaces::space_keys_on());
    nimbra.update(cx, |n, cx| {
        n.delete_space(&work, cx);
        n.delete_space(&home, cx);
    });
    cx.run_until_parked();
    assert!(!spaces::space_keys_on());
    assert_eq!(spaces::space_key_label(0).to_string(), "");
    // Never among the fixed keys a shortcut can't take.
    let key = space_key(1);
    assert!(!crate::fixed_keys().iter().any(|(k, _)| *k == key));
}

#[test]
fn the_footer_says_the_space_shown_and_its_own_accounts() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    // Work, under its All inboxes: its name and its two accounts (not every account's three).
    let line = nimbra.read_with(cx, |n, _| n.footer_line(n.every_mode(), "me@work.example"));
    assert_eq!(
        line,
        t!("sidebar-space-accounts", space = "Work", n = 2).to_string()
    );
    assert!(line.starts_with("Work"), "{line}");
    // Home, its one account shown: its address.
    switch(&nimbra, cx, &home);
    let line = nimbra.read_with(cx, |n, _| n.footer_line(n.every_mode(), "me@home.example"));
    assert_eq!(line, "me@home.example");
}

#[test]
fn an_empty_space_is_shown_empty_until_accounts_move_in() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    let empty = nimbra.update(cx, |n, cx| {
        let id = n.settings.add_space("Home", "Family", None, None);
        n.save_settings(cx);
        id
    });
    switch(&nimbra, cx, &empty);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), empty);
        assert!(n.in_empty_space());
        // Nothing reconnected or signed out: the account shown is kept, out of sight.
        assert_eq!(n.account_id, ids[0]);
        assert!(!n.every_mode());
        let line = n.footer_line(false, "");
        assert!(line.starts_with("Family"), "{line}");
    });
    // An account moved in: the Space opens on it.
    nimbra.update(cx, |n, cx| n.set_account_space(&ids[2], &empty, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), empty);
        assert!(!n.in_empty_space());
        assert_eq!(n.account_id, ids[2]);
    });
    assert_eq!(rows(&nimbra, cx), ["h1"]);
}

#[test]
fn a_new_space_is_made_from_the_keyboard_alone() {
    use super::space_sheet::Stop;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.open_space_sheet(None, cx));
    cx.run_until_parked();
    let on = |cx: &mut gpui::VisualTestContext, stop: Stop| {
        frames(cx, 1);
        cx.update(|window, cx| {
            let sheet = nimbra.read(cx).space_sheet.as_ref().expect("the sheet");
            sheet.stop(stop, cx).is_focused(window)
        })
    };
    // Without a name there is no Create to go to: back from the name is Cancel.
    cx.simulate_keystrokes("shift-tab");
    assert!(on(cx, Stop::Cancel));
    cx.simulate_keystrokes("tab");
    assert!(on(cx, Stop::Name));
    cx.simulate_input("Family");
    // The icons: the arrows pick, → along the row and ↓ to the one below.
    cx.simulate_keystrokes("tab");
    assert!(on(cx, Stop::Icon));
    cx.simulate_keystrokes("right");
    assert!(on(cx, Stop::Icon), "the focus follows the picked icon");
    cx.simulate_keystrokes("down");
    assert!(on(cx, Stop::Icon));
    // The colours: ← to none, then → to the first.
    cx.simulate_keystrokes("tab");
    assert!(on(cx, Stop::Color));
    for _ in 0..nimbra_core::label_colors::PALETTE.len() + 1 {
        cx.simulate_keystrokes("left");
    }
    cx.simulate_keystrokes("right");
    assert!(on(cx, Stop::Color));
    // The accounts: ↓ goes to the last, Space ticks it, and Return creates.
    cx.simulate_keystrokes("tab");
    assert!(on(cx, Stop::Account(0)));
    cx.simulate_keystrokes("down down down");
    assert!(on(cx, Stop::Account(2)));
    cx.simulate_keystrokes("space");
    cx.update(|window, cx| {
        let up = gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").expect("a key"),
        };
        window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
    });
    cx.simulate_keystrokes("tab tab");
    assert!(on(cx, Stop::Create), "Create, now that it has a name");
    cx.simulate_keystrokes("shift-tab shift-tab");
    assert!(on(cx, Stop::Account(2)));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.space_sheet.is_none());
        let made = n.settings.spaces.last().expect("a Space");
        assert_eq!(made.name, "Family");
        // One along the first row, then one row of eight down.
        assert_eq!(made.icon.as_deref(), Some(super::spaces::ICONS[8]));
        assert_eq!(
            made.color.as_deref(),
            Some(nimbra_core::label_colors::PALETTE[0].1)
        );
        assert_eq!(n.settings.space_of(&ids[2]), made.id);
        assert_ne!(n.settings.space_of(&ids[0]), made.id);
    });
}

/// The focus ring is the keyboard's: a click in the sheet, which covers the window, puts it
/// away until a key moves the focus again.
#[test]
fn a_click_in_the_new_space_sheet_shows_no_focus_ring() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.open_space_sheet(None, cx));
    frames(cx, 2);
    cx.simulate_keystrokes("tab");
    frames(cx, 1);
    assert!(crate::ui::keyboard_focus());
    let row = cx.debug_bounds("space-sheet-account-0").expect("a row");
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    frames(cx, 1);
    assert!(!crate::ui::keyboard_focus());
    nimbra.read_with(cx, |n, _| {
        let sheet = n.space_sheet.as_ref().expect("the sheet");
        assert_eq!(sheet.accounts, [ids[0].clone()], "the click ticked it");
    });
    cx.simulate_keystrokes("down");
    assert!(crate::ui::keyboard_focus());
}

#[test]
fn new_space_takes_the_keyboard_and_creates_with_the_accounts_ticked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.open_space_sheet(None, cx));
    cx.run_until_parked();
    let focused = nimbra.update_in(cx, |n, window, cx| {
        let sheet = n.space_sheet.as_ref().expect("the sheet");
        sheet.name.read(cx).focus_handle(cx).is_focused(window)
    });
    assert!(focused, "the name field has the keyboard");
    cx.simulate_input("Family");
    nimbra.update(cx, |n, cx| {
        if let Some(sheet) = &mut n.space_sheet {
            sheet.accounts.push(ids[2].clone());
        }
        n.submit_space_sheet(cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.space_sheet.is_none());
        let made = n.settings.spaces.last().expect("a Space");
        assert_eq!(made.name, "Family");
        assert_eq!(n.settings.space_of(&ids[2]), made.id);
        assert_eq!(n.settings.active_space_id(), made.id);
        assert_eq!(n.account_id, ids[2]);
    });
}

#[test]
fn an_account_turned_off_leaves_every_space_s_saved_lists() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    // Work's All inboxes put away with both its accounts' rows.
    switch(&nimbra, cx, &home);
    let has = |n: &Nimbra, account: &str| {
        n.space_lists[&work]
            .lists
            .iter()
            .any(|(_, mails)| mails.iter().any(|m| m.account.as_deref() == Some(account)))
    };
    nimbra.read_with(cx, |n, _| assert!(has(n, &ids[0])));
    nimbra.update(cx, |n, cx| n.turn_account_off(ids[0].clone(), cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!has(n, &ids[0]));
        assert!(has(n, &ids[1]));
    });
}

#[test]
fn an_empty_every_view_on_screen_is_never_kept_as_the_next_space_s() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        // Work's All inboxes, empty on screen; Home has a list of its own put away.
        let kept: Vec<Mail> = n.mails.clone();
        assert!(!kept.is_empty());
        n.mails.clear();
        n.done.clear();
        n.space_lists.insert(
            home.clone(),
            spaces::SpaceLists {
                lists: vec![(View::ALL_INBOXES, kept.clone())],
                ..Default::default()
            },
        );
        n.enter_space(&home, cx);
        n.remember_mailbox();
        assert_eq!(
            n.cache.get(&View::ALL_INBOXES).map(Vec::len),
            Some(kept.len())
        );
    });
}

#[test]
fn a_notification_from_another_space_opens_there_on_the_connection_it_has() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        let had = n.others.get(&ids[2]).cloned().expect("connected");
        n.open_thread(format!("acct:{}:h1", ids[2]), cx);
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[2]);
        // At once, on the client it already had: no keychain read, no reconnect.
        let now = n.connection.clone().expect("connected at once");
        assert!(Arc::ptr_eq(&now, &had));
    });
    cx.run_until_parked();
    let open = nimbra.read_with(cx, |n, _| {
        n.opened.as_ref()?;
        n.mails.get(n.selected)?.id.clone()
    });
    assert_eq!(open.as_deref(), Some("h1"));
}

#[test]
fn moving_the_shown_account_switches_space_the_way_a_click_does() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.search_scope = Scope::Account(ids[1].clone());
        n.set_account_space(&ids[0], &home, cx);
        assert_eq!(n.settings.active_space_id(), home);
        // Work's place was kept, and the search of another Space's account let go.
        assert!(n.space_places.contains_key(&work));
        assert_eq!(n.search_scope, Scope::All);
    });
}

#[test]
fn next_space_goes_to_an_empty_one_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let empty = nimbra.update(cx, |n, cx| {
        let id = n.settings.add_space("Home", "Family", None, None);
        n.save_settings(cx);
        id
    });
    // Home, Work, Family: from Work, next is Family (empty), then Home.
    nimbra.update(cx, |n, cx| n.step_space(1, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), empty);
        assert!(n.in_empty_space());
        assert!(n.settings_window.is_none());
    });
    nimbra.update(cx, |n, cx| n.step_space(1, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), home));
}

/// Fingers across the sidebar: `steps` moves of `dx` points, 8 ms apart, then lifted.
fn swipe(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, dx: f32, steps: u32) {
    use crate::swipe::Phase;
    nimbra.update(cx, |n, cx| {
        let start = std::time::Instant::now();
        n.space_step(Phase::Started, 0., 0., start, cx);
        for i in 1..=steps {
            let at = start + std::time::Duration::from_millis(8 * u64::from(i));
            n.space_step(Phase::Moved, dx, 0., at, cx);
        }
        let end = start + std::time::Duration::from_millis(8 * u64::from(steps + 1));
        n.space_step(Phase::Ended, 0., 0., end, cx);
    });
    cx.run_until_parked();
}

#[test]
fn a_swipe_across_the_sidebar_switches_space_as_the_fingers_lift() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    // Home is first, Work (shown) second: fingers to the right bring Home in.
    nimbra.update(cx, |n, cx| {
        let start = std::time::Instant::now();
        n.space_step(crate::swipe::Phase::Started, 0., 0., start, cx);
        // The Space beside is made ready as the fingers touch, before it can show.
        assert!(n.space_pages.contains_key(&home));
        let mut later = start;
        for _ in 0..3 {
            later += std::time::Duration::from_millis(8);
            n.space_step(crate::swipe::Phase::Moved, 50., 0., later, cx);
        }
        assert!(n.space_pager.moving());
        // Still Work's until the fingers lift; the pages followed the fingers.
        assert_eq!(n.settings.active_space_id(), work);
        let at = n.space_pager.position_at(later);
        let width = n.side_w();
        assert!((at - (1.0 - 150. / width)).abs() < 1e-3, "{at}");
        let end = later + std::time::Duration::from_millis(8);
        n.space_step(crate::swipe::Phase::Ended, 0., 0., end, cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[2]);
        // The pages settle on it after.
        let rest = std::time::Instant::now() + std::time::Duration::from_secs(1);
        assert!(!n.space_pager.tick(rest));
        assert_eq!(n.space_pager.position_at(rest), 0.0);
    });
    // Past the first Space there is nothing: it stretches and comes back.
    swipe(&nimbra, cx, 30., 20);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), home));
    // A slow, short swipe back the other way springs back too.
    swipe(&nimbra, cx, -1., 10);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), home));
    swipe(&nimbra, cx, -20., 12);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), work));
}

#[test]
fn a_gesture_mostly_up_and_down_scrolls_the_sidebar_and_never_pages() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        use crate::swipe::Phase;
        let now = std::time::Instant::now();
        assert!(
            n.space_step(Phase::Started, 1., 2., now, cx),
            "held until clear"
        );
        assert!(
            n.space_step(Phase::Moved, 1., 20., now, cx),
            "the held scroll given back"
        );
        assert!(
            !n.space_step(Phase::Moved, 30., 0., now, cx),
            "the sidebar's now"
        );
        n.space_step(Phase::Ended, 0., 0., now, cx);
        assert!(!n.space_pager.moving());
        assert_eq!(n.settings.active_space_id(), work);
    });
}

#[test]
fn the_page_beside_is_the_space_as_switching_to_it_shows_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, _| {
        n.warm_space_pages();
        let shown = (n.account_id.clone(), n.mailbox);
        let mut page = n.space_pages.remove(&home).expect("Home's page");
        n.swap_scope(&mut page);
        // Drawn with Home's scope: its one account, on its Inbox.
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[2]);
        assert_eq!(n.mailbox, View::Inbox);
        assert!(n.sidebar_preview);
        assert_eq!(n.sidebar_now().accounts, [ids[2].clone()]);
        n.swap_scope(&mut page);
        // And back, as it was.
        assert_eq!(n.settings.active_space_id(), work);
        assert_eq!((n.account_id.clone(), n.mailbox), shown);
        assert!(!n.sidebar_preview);
        n.space_pages.insert(home.clone(), page);
    });
}

#[test]
fn a_clicks_switch_blends_the_tint_as_it_slides_and_a_swipe_as_it_moves() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    let blue = nimbra_core::label_colors::PALETTE[6].1;
    let mint = nimbra_core::label_colors::PALETTE[4].1;
    nimbra.update(cx, |n, cx| {
        n.settings
            .update_space(&work, None, None, Some(Some(blue.into())));
        n.settings
            .update_space(&home, None, None, Some(Some(mint.into())));
        let t = n.theme();
        let (work_tint, home_tint) = (t.space_sidebar(Some(blue)), t.space_sidebar(Some(mint)));
        let now = std::time::Instant::now();
        assert_eq!(n.space_sidebar_at(&t, now), work_tint);
        n.switch_space(&home, cx);
        // It starts on Work's tint, blends by how far Home's rows came in, and ends on Home's.
        assert_eq!(n.space_sidebar_at(&t, now), work_tint);
        let mid = now + std::time::Duration::from_millis(30);
        let slid = n.space_pager.slid_at(mid).expect("sliding");
        assert_eq!(
            n.space_sidebar_at(&t, mid),
            crate::theme::mixed(work_tint, home_tint, slid.fraction())
        );
        assert!(slid.fraction() > 0.0 && slid.fraction() < 1.0);
        let done = now + std::time::Duration::from_secs(1);
        n.space_pager.tick(done);
        assert_eq!(n.space_sidebar_at(&t, done), home_tint);
        // Mid-swipe: half of each.
        n.space_pager.hold(0.5, 0);
        assert_eq!(
            n.space_sidebar_at(&t, now),
            crate::theme::mixed(home_tint, work_tint, 0.5)
        );
        // Mono, or a Space without a colour: the plain sidebar.
        let mono = Theme { mono: true, ..t };
        assert_eq!(mono.space_sidebar(Some(blue)), mono.sidebar);
        assert_eq!(t.space_sidebar(None), t.sidebar);
    });
}

#[test]
fn a_switch_slides_the_rows_from_the_space_left_to_the_one_shown() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    // Home, Work, Family, Travel: Work shown.
    let (family, travel) = nimbra.update(cx, |n, cx| {
        let family = n.settings.add_space("Home", "Family", None, None);
        let travel = n.settings.add_space("Home", "Travel", None, None);
        n.save_settings(cx);
        (family, travel)
    });
    nimbra.update(cx, |n, cx| {
        let now = std::time::Instant::now();
        // To Home, before Work: Work's rows fill the sidebar, Home's wait on the left.
        n.switch_space(&home, cx);
        assert_eq!(n.settings.active_space_id(), home, "switched at once");
        let at = n.space_pager.slid_at(now).expect("sliding");
        assert_eq!((at.from, at.shown, at.left), (1, -1.0, 0.0));
        // The page going out is made already, for the first frame.
        assert!(n.space_pages.contains_key(&work));
        let frame = n.pager_frame(&n.theme(), cx).expect("pages");
        assert_eq!(frame.others_at(), vec![frame.shown_at() + 1.0]);
        // At rest on Home.
        let done = now + std::time::Duration::from_secs(1);
        assert!(!n.space_pager.tick(done));
        assert_eq!(n.space_pager.position_at(done), 0.0);
        // From Home to Travel, three on: the two pages side by side, Travel on the right.
        let now = std::time::Instant::now();
        n.switch_space(&travel, cx);
        let at = n.space_pager.slid_at(now).expect("sliding");
        assert_eq!((at.from, at.shown, at.left), (0, 1.0, 0.0));
        let frame = n.pager_frame(&n.theme(), cx).expect("pages");
        assert_eq!(frame.others_at().len(), 1, "nothing between them drawn");
        // Mid-slide, on to Family instead (back one): from where the pages are.
        let mid = now + std::time::Duration::from_millis(40);
        n.space_pager.tick(mid);
        let before = n.space_pager.slid_at(mid).expect("sliding");
        n.switch_space(&family, cx);
        assert_eq!(n.settings.active_space_id(), family);
        let after = n.space_pager.slid_at(mid).expect("sliding");
        let in_view = |s: &crate::space_pager::Slid| s.shown.abs().min(s.left.abs());
        assert!(
            (in_view(&after) - in_view(&before)).abs() < 0.05,
            "no jump: {before:?} {after:?}"
        );
        let done = mid + std::time::Duration::from_secs(1);
        assert!(!n.space_pager.tick(done));
        assert_eq!(n.space_pager.position_at(done), 2.0);
    });
}

#[test]
fn the_keyboard_reaches_the_switcher_and_switches_with_return() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.focus_sidebar(cx);
        assert_eq!(n.space_band_cursor(), None);
        // ↓ to the end: the switcher, before Settings.
        let rows = n.sidebar_now().rows();
        let band = rows
            .iter()
            .position(|r| *r == SidebarRow::Spaces)
            .expect("a stop");
        assert_eq!(rows.get(band + 1), Some(&SidebarRow::Settings));
        while n.sidebar_now().rows()[n.sidebar_cursor] != SidebarRow::Spaces {
            n.step(1, cx);
        }
        // On the Space shown (Work, second).
        assert_eq!(n.space_band_cursor(), Some(1));
        // → to +, and no further; ← back to Home.
        n.step_band(1, cx);
        assert_eq!(n.space_band_cursor(), Some(2));
        n.step_band(1, cx);
        assert_eq!(n.space_band_cursor(), Some(2));
        n.step_band(-1, cx);
        n.step_band(-1, cx);
        assert_eq!(n.space_band_cursor(), Some(0));
        // ← at the first stays (it is not the sidebar's ←, which would do nothing more).
        n.focus_sidebar(cx);
        assert_eq!(n.space_band_cursor(), Some(0));
        assert_eq!(n.settings.active_space_id(), work);
        n.open_sidebar_row(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[2]);
        // Back in the sidebar, ↓ from the switcher goes on to Settings and out of it.
        n.focus_sidebar(cx);
        while n.sidebar_now().rows()[n.sidebar_cursor] != SidebarRow::Spaces {
            n.step(1, cx);
        }
        n.step(1, cx);
        assert_eq!(n.space_band_cursor(), None);
        assert_eq!(
            n.sidebar_now().rows()[n.sidebar_cursor],
            SidebarRow::Settings
        );
        // Return on + opens New Space.
        n.step(-1, cx);
        n.step_band(1, cx);
        n.step_band(1, cx);
        n.open_sidebar_row(cx);
        assert!(n.space_sheet.is_some());
    });
}

#[test]
fn without_spaces_the_keyboard_has_no_switcher_stop() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.delete_space(&work, cx);
        n.delete_space(&home, cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.sidebar_now().rows().contains(&SidebarRow::Spaces));
    });
}

#[test]
fn the_space_menu_takes_the_arrows_return_and_escape() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let key = |k: &'static str| gpui::Keystroke::parse(k).expect("a key");
    nimbra.update(cx, |n, cx| {
        n.open_space_menu(home.clone(), (40., 600.), cx);
        // ↓ ↓ → the Icon submenu; → a cell; Return picks it.
        for k in ["down", "down", "right", "right"] {
            assert!(n.space_menu_key(&key(k), cx), "{k}");
        }
        assert!(n.space_menu_key(&key("enter"), cx));
        assert!(n.space_menu.is_none());
        let icon = n
            .settings
            .spaces
            .iter()
            .find(|s| s.id == home)
            .unwrap()
            .icon
            .clone();
        assert_eq!(icon.as_deref(), Some(spaces::ICONS[0]));
        // ↑ from nothing is the last row (Delete); ↑ again Hide from badge; Return keeps it
        // off the badge and closes.
        n.open_space_menu(home.clone(), (40., 600.), cx);
        n.space_menu_key(&key("up"), cx);
        n.space_menu_key(&key("up"), cx);
        n.space_menu_key(&key("enter"), cx);
        assert!(n.settings.unbadged_spaces.contains(&home));
        assert!(n.space_menu.is_none());
        // ↑ once more is Mute; Return mutes.
        n.open_space_menu(home.clone(), (40., 600.), cx);
        for k in ["up", "up", "up"] {
            n.space_menu_key(&key(k), cx);
        }
        n.space_menu_key(&key("enter"), cx);
        assert!(n.settings.muted_spaces.contains(&home));
        assert!(n.space_menu.is_none());
        // On Color, ← and → change the colour at once.
        n.open_space_menu(home.clone(), (40., 600.), cx);
        for k in ["down", "down", "down"] {
            n.space_menu_key(&key(k), cx);
        }
        n.space_menu_key(&key("right"), cx);
        let color = n
            .settings
            .spaces
            .iter()
            .find(|s| s.id == home)
            .unwrap()
            .color
            .clone();
        assert_eq!(
            color.as_deref(),
            Some(nimbra_core::label_colors::PALETTE[0].1)
        );
        // A letter is not the menu's; Esc closes it.
        assert!(!n.space_menu_key(&key("a"), cx));
        assert!(n.space_menu_key(&key("escape"), cx));
        assert!(n.space_menu.is_none());
    });
}

/// Over a message, the editor stops each key first: the menu still hears it, and once.
#[test]
fn a_spaces_menu_hears_a_key_the_editor_stopped() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let _editor = cx.update(|_, cx| cx.intercept_keystrokes(|_, _, cx| cx.stop_propagation()));
    nimbra.update(cx, |n, cx| n.open_space_menu(home, (40., 600.), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    // Rename, the first row: not heard, the menu stays; heard twice, it would be Icon.
    nimbra.read_with(cx, |n, _| assert!(n.space_sheet_here()));
}

/// In the normal mail view, J and K reach Space's and Home's menus instead of moving the list.
#[test]
fn j_and_k_move_in_space_and_home_menus_without_moving_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    // Space's menu: j (Rename) -> j (Icon) -> k (Rename) -> enter opens Rename, list stays at 0.
    nimbra.update(cx, |n, cx| n.open_space_menu(home, (40., 600.), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("j j k enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.space_sheet_here());
        assert_eq!(n.selected, 0);
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    // Home's menu: j highlights the row and enter hides the Space switcher; list still at 0.
    nimbra.update(cx, |n, cx| n.open_home_menu((40., 80.), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-n enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.home_menu.is_none());
        assert!(!n.sidebar_prefs.show_space_switcher);
        assert!(n.compose.is_none());
        assert_eq!(n.selected, 0);
    });
}

/// Its menu stays set, with nothing drawn: a message being written has the keys again.
#[cfg(target_os = "linux")]
#[test]
fn a_space_deleted_under_its_menu_gives_the_keys_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, _) = launched_in_spaces(&mut app);
    let has_keys = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| nimbra.read(cx).menu_has_keys(window, cx))
    };
    nimbra.update(cx, |n, cx| n.open_space_menu(work.clone(), (40., 600.), cx));
    assert!(has_keys(cx));
    nimbra.update(cx, |n, cx| n.delete_space(&work, cx));
    assert!(!has_keys(cx));
}

/// Every account checked once more, the shown one's feed and the others' alike.
fn checked(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    let every = nimbra.read_with(cx, |n, _| {
        nimbra_core::watching::check_interval(n.settings.check_every)
    });
    wait(cx, every + Duration::from_secs(1));
}

/// Three servers as `launched_in_spaces`'s, Home's (`h1`) unread from before launch.
fn spaces_servers() -> [Arc<Fake>; 3] {
    let home = Fake::new("me@home.example");
    home.add(Fake::thread("h1", &["INBOX", "UNREAD"], 1_000));
    [
        server_with("me@work.example", "w1"),
        server_with("team@work.example", "w2"),
        home,
    ]
}

pub(super) fn unread_of(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    space: &str,
) -> u32 {
    nimbra.read_with(cx, |n, _| n.space_unread(space))
}

#[test]
fn unread_from_before_launch_lights_another_spaces_dot() {
    let mut app = gpui::TestAppContext::single();
    let servers = spaces_servers();
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces_on(&mut app, &servers);
    checked(&nimbra, cx);
    assert_eq!(unread_of(&nimbra, cx, &home), 1);
    assert_eq!(unread_of(&nimbra, cx, &work), 0, "never the Space shown");
    assert_eq!(
        t!("spaces-item-unread", name = "Home", n = 1).to_string(),
        "Home, 1 unread"
    );
}

/// The dot `space`'s switcher item shows, in the dark theme: its colour and label.
fn dot_of(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    space: &str,
) -> Option<(gpui::Hsla, String)> {
    nimbra.read_with(cx, |n, _| {
        let space = n.settings.spaces.iter().find(|s| s.id == space).unwrap();
        n.space_dot(&Theme::of(true), space)
            .map(|(c, label)| (c, label.to_string()))
    })
}

#[test]
fn a_muted_spaces_unread_shows_as_a_grey_dot() {
    let mut app = gpui::TestAppContext::single();
    let servers = spaces_servers();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces_on(&mut app, &servers);
    checked(&nimbra, cx);
    let t = Theme::of(true);
    assert_eq!(
        dot_of(&nimbra, cx, &home),
        Some((t.violet, "Home, 1 unread".to_string()))
    );
    // Muted: quiet, not hidden. The same count, in grey, and said to be muted.
    nimbra.update(cx, |n, cx| n.toggle_space_muted(&home, cx));
    assert_eq!(unread_of(&nimbra, cx, &home), 1);
    assert_eq!(
        dot_of(&nimbra, cx, &home),
        Some((t.text3, "Home, 1 unread, muted".to_string()))
    );
    assert_ne!(t.text3, t.violet);
    // The Space shown never has a dot, muted or not.
    nimbra.update(cx, |n, cx| {
        n.account_unread.insert(ids[1].clone(), 3);
        n.toggle_space_muted(&work, cx);
    });
    assert_eq!(dot_of(&nimbra, cx, &work), None);
    nimbra.update(cx, |n, cx| n.toggle_space_muted(&work, cx));
    assert_eq!(dot_of(&nimbra, cx, &work), None);
    // Muted with nothing unread: no dot.
    nimbra.update(cx, |n, _| {
        n.account_unread.insert(ids[2].clone(), 0);
    });
    assert_eq!(dot_of(&nimbra, cx, &home), None);
    // Unmuted with unread again: violet.
    nimbra.update(cx, |n, cx| {
        n.account_unread.insert(ids[2].clone(), 2);
        n.toggle_space_muted(&home, cx);
    });
    assert_eq!(
        dot_of(&nimbra, cx, &home),
        Some((t.violet, "Home, 2 unread".to_string()))
    );
    // Light too.
    let light = Theme::of(false);
    nimbra.update(cx, |n, cx| n.toggle_space_muted(&home, cx));
    let dot = nimbra.read_with(cx, |n, _| {
        let space = n.settings.spaces.iter().find(|s| s.id == home).unwrap();
        n.space_dot(&light, space).map(|(c, _)| c)
    });
    assert_eq!(dot, Some(light.text3));
}

#[test]
fn the_badge_leaves_out_muted_accounts_and_spaces() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.settings.notifications = true;
        n.settings.badge_count = crate::settings::BadgeCount::Inbox;
        n.account_unread.insert(ids[1].clone(), 3);
        n.account_unread.insert(ids[2].clone(), 5);
        let all = n.badge_count();
        assert!(all >= 8, "{all}");
        // A muted Space's accounts: not on the badge, still in the app.
        n.toggle_space_muted(&home, cx);
        assert_eq!(n.badge_count(), all - 5);
        assert_eq!(n.inbox_unread_of(&ids[2]), 5);
        n.toggle_space_muted(&home, cx);
        assert_eq!(n.badge_count(), all);
        // An account muted on its own (Settings › Notifications).
        n.settings.muted_accounts.insert(ids[1].clone());
        assert_eq!(n.badge_count(), all - 3);
        n.settings.muted_accounts.remove(&ids[1]);
        assert_eq!(n.badge_count(), all);
        // The Space shown muted: the account shown is left out too.
        n.toggle_space_muted(&work, cx);
        assert_eq!(n.badge_count(), 5);
        n.toggle_space_muted(&work, cx);
        // Notifications off app-wide, nothing muted: the badge counts everything.
        n.settings.notifications = false;
        assert!(!n.settings.notifies_account(&ids[2]));
        assert_eq!(n.badge_count(), all);
        // Every folder: a muted account's own folders are left out as well.
        n.settings.badge_count = crate::settings::BadgeCount::AllFolders;
        n.unread_elsewhere.insert(ids[2].clone(), 7);
        let every = n.badge_count();
        n.settings.muted_accounts.insert(ids[2].clone());
        assert_eq!(n.badge_count(), every - 5 - 7);
    });
}

#[cfg(target_os = "windows")]
#[test]
fn the_tray_icon_counts_what_the_taskbar_button_does() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.settings.badge_count = crate::settings::BadgeCount::Inbox;
        n.settings.dock_badge = true;
        n.account_unread.insert(ids[2].clone(), 5);
        n.badge_changed(cx);
        let all = n.badge_count();
        assert!(all >= 5, "{all}");
        assert_eq!(crate::tray::count(), all);
        // A Space kept off the badge is off the tray icon too.
        n.toggle_space_badge(&home, cx);
        n.badge_changed(cx);
        assert_eq!(crate::tray::count(), all - 5);
        n.toggle_space_badge(&home, cx);
        // Badge app icon turned off: neither shows a number.
        n.settings.dock_badge = false;
        n.badge_changed(cx);
        assert_eq!(crate::tray::count(), 0);
    });
}

#[test]
fn a_space_kept_off_the_badge_still_notifies() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.settings.notifications = true;
        n.settings.badge_count = crate::settings::BadgeCount::Inbox;
        n.account_unread.insert(ids[1].clone(), 3);
        n.account_unread.insert(ids[2].clone(), 5);
        let all = n.badge_count();
        // Off the badge: its unread is left out, its new mail still told about.
        n.toggle_space_badge(&home, cx);
        assert!(n.settings.unbadged_spaces.contains(&home));
        assert_eq!(n.badge_count(), all - 5);
        assert!(n.settings.notifies_account(&ids[2]));
        assert_eq!(n.inbox_unread_of(&ids[2]), 5);
        // Muted as well, then unmuted: still off the badge until shown on it again.
        n.toggle_space_muted(&home, cx);
        assert_eq!(n.badge_count(), all - 5);
        n.toggle_space_muted(&home, cx);
        assert_eq!(n.badge_count(), all - 5);
        n.toggle_space_badge(&home, cx);
        assert_eq!(n.badge_count(), all);
        // The Space shown off the badge: the account shown is left out too.
        n.toggle_space_badge(&work, cx);
        assert_eq!(n.badge_count(), 5);
        // Deleting it lets it go.
        n.delete_space(&work, cx);
        assert!(n.settings.unbadged_spaces.is_empty());
    });
}

#[test]
fn reading_a_spaces_unread_anywhere_puts_its_dot_out() {
    let mut app = gpui::TestAppContext::single();
    let servers = spaces_servers();
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces_on(&mut app, &servers);
    checked(&nimbra, cx);
    assert_eq!(unread_of(&nimbra, cx, &home), 1);
    // Read on another device.
    downloaded(&nimbra, cx);
    servers[2].add(Fake::thread("h1", &["INBOX"], 1_000));
    servers[2].changes.lock().unwrap().threads = vec!["h1".to_string()];
    checked(&nimbra, cx);
    assert_eq!(unread_of(&nimbra, cx, &home), 0);
    // Unread again, then read in the Space itself.
    downloaded(&nimbra, cx);
    servers[2].add(Fake::thread("h1", &["INBOX", "UNREAD"], 1_000));
    servers[2].changes.lock().unwrap().threads = vec!["h1".to_string()];
    checked(&nimbra, cx);
    assert_eq!(unread_of(&nimbra, cx, &home), 1);
    switch(&nimbra, cx, &home);
    open_the_top(cx);
    cx.run_until_parked();
    switch(&nimbra, cx, &work);
    assert_eq!(unread_of(&nimbra, cx, &home), 0);
}

#[test]
fn the_space_shown_never_shows_the_dot_and_a_muted_one_keeps_its_count() {
    let mut app = gpui::TestAppContext::single();
    let servers = spaces_servers();
    servers[0].add(Fake::thread("w3", &["INBOX", "UNREAD"], 2_000));
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces_on(&mut app, &servers);
    checked(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.toggle_space_muted(&home, cx));
    assert_eq!(unread_of(&nimbra, cx, &home), 1, "muted: quiet, not hidden");
    assert_eq!(unread_of(&nimbra, cx, &work), 0, "shown");
    // Unmuted, Home's dot is the same; Work, left with unread, shows one too.
    nimbra.update(cx, |n, cx| n.toggle_space_muted(&home, cx));
    assert_eq!(unread_of(&nimbra, cx, &home), 1);
    switch(&nimbra, cx, &home);
    assert_eq!(unread_of(&nimbra, cx, &home), 0, "shown");
    assert!(unread_of(&nimbra, cx, &work) > 0);
}

#[test]
fn a_one_account_spaces_dot_counts_its_inbox_row_alone() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, _| {
        // Home has one account, so no account row: only its Inbox row's number shows, never
        // the unread in its own folders that an account's row adds.
        n.settings.dock_badge = true;
        n.settings.badge_count = crate::settings::BadgeCount::AllFolders;
        n.account_unread.insert(ids[2].clone(), 0);
        n.unread_elsewhere.insert(ids[2].clone(), 5);
        assert_eq!(n.space_unread(&home), 0);
        n.account_unread.insert(ids[2].clone(), 2);
        assert_eq!(n.space_unread(&home), 2);
    });
}

#[test]
fn an_empty_space_searches_nothing_not_even_the_space_lefts_account() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    let finds = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            n.finder_open = true;
            n.finder
                .update(cx, |input, cx| input.set("Subject".into(), usize::MAX, cx));
            n.finder_changed(cx);
        });
        wait(cx, Duration::from_secs(2));
        let mut found: Vec<String> = nimbra.read_with(cx, |n, _| {
            n.finder_hits
                .iter()
                .filter_map(|hit| hit.mail.id.clone())
                .collect()
        });
        found.sort();
        nimbra.update(cx, |n, cx| n.close_finder(cx));
        found
    };
    // In Work, its accounts' mail.
    assert_eq!(finds(&nimbra, cx), ["w1", "w2"]);
    let family = nimbra.update(cx, |n, cx| {
        let id = n.settings.add_space("Home", "Family", None, None);
        n.save_settings(cx);
        id
    });
    switch(&nimbra, cx, &family);
    nimbra.read_with(cx, |n, _| assert!(n.in_empty_space()));
    // No search field there, and / opens none.
    cx.simulate_keystrokes("/");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.finder_open));
    // Nothing found either way, though Work's account is still the one connected.
    assert!(finds(&nimbra, cx).is_empty());
}

/// Done on every row listed, one by one, as `E` on each does.
pub(super) fn clear_every_row(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    for _ in 0..50 {
        let more = nimbra.update(cx, |n, cx| {
            let Some(first) = n.visible().first().copied() else {
                return false;
            };
            n.picked.clear();
            n.selected = first;
            n.mark_done(cx);
            true
        });
        cx.run_until_parked();
        if !more {
            return;
        }
    }
    panic!("rows left after 50 Dones");
}

/// What the list shows: Inbox zero's sky, or else the rows.
pub(super) fn zero_or_rows(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> (bool, Vec<String>) {
    let listed = sorted(nimbra, cx);
    let zero = nimbra.read_with(cx, |n, _| !n.any_visible() && n.is_zero());
    (zero, listed)
}

#[test]
fn all_inboxes_of_a_space_cleared_is_inbox_zero_and_the_next_space_keeps_its_rows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    assert_eq!(
        zero_or_rows(&nimbra, cx),
        (false, vec!["w1".into(), "w2".into()])
    );
    clear_every_row(&nimbra, cx);
    assert_eq!(zero_or_rows(&nimbra, cx), (true, vec![]));
    // Home's Inbox, with its row.
    switch(&nimbra, cx, &home);
    assert_eq!(zero_or_rows(&nimbra, cx), (false, vec!["h1".into()]));
    // Back in Work: still Inbox zero, not its rows from before.
    switch(&nimbra, cx, &work);
    nimbra.read_with(cx, |n, _| assert_eq!(n.mailbox, View::ALL_INBOXES));
    assert_eq!(zero_or_rows(&nimbra, cx), (true, vec![]));
}

#[test]
fn clearing_one_spaces_all_inboxes_leaves_the_other_spaces_all_inboxes_listed() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("team@work.example", "w2"),
        server_with("me@home.example", "h1"),
        server_with("us@home.example", "h2"),
    ];
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces_on(&mut app, &servers);
    // Home's All inboxes seen once, then left for Work's.
    switch(&nimbra, cx, &home);
    assert_eq!(
        zero_or_rows(&nimbra, cx),
        (false, vec!["h1".into(), "h2".into()])
    );
    switch(&nimbra, cx, &work);
    clear_every_row(&nimbra, cx);
    assert_eq!(zero_or_rows(&nimbra, cx), (true, vec![]));
    switch(&nimbra, cx, &home);
    nimbra.read_with(cx, |n, _| assert_eq!(n.mailbox, View::ALL_INBOXES));
    assert_eq!(
        zero_or_rows(&nimbra, cx),
        (false, vec!["h1".into(), "h2".into()])
    );
    switch(&nimbra, cx, &work);
    assert_eq!(zero_or_rows(&nimbra, cx), (true, vec![]));
}

/// The sidebar's numbers for the Space shown: All inboxes' (`all_unread`), each account
/// row's, and every account's Inbox summed (`every_sum`).
pub(super) fn space_counts(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> (u32, Vec<u32>, u32) {
    nimbra.read_with(cx, |n, _| {
        let ids: Vec<String> = n.settings.space_accounts().map(|a| a.id.clone()).collect();
        let all = ids.iter().map(|id| n.inbox_unread_of(id)).sum();
        let rows = ids.iter().map(|id| n.account_row_unread(id)).collect();
        let every = n.every_sum(View::ALL_INBOXES).map_or(0, |(sum, _)| sum);
        (all, rows, every)
    })
}

#[test]
fn clearing_all_inboxes_takes_its_counts_to_nothing_at_once() {
    let mut app = gpui::TestAppContext::single();
    let unread = |email: &str, ids: &[&str]| {
        let fake = Fake::new(email);
        for (i, id) in ids.iter().enumerate() {
            fake.add(Fake::thread(id, &["INBOX", "UNREAD"], 1_000 + i as i64));
        }
        fake
    };
    let servers = [
        unread("me@work.example", &["w1", "w3"]),
        unread("team@work.example", &["w2"]),
        server_with("me@home.example", "h1"),
    ];
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces_on(&mut app, &servers);
    nimbra.read_with(cx, |n, _| assert_eq!(n.mailbox, View::ALL_INBOXES));
    assert_eq!(space_counts(&nimbra, cx), (3, vec![2, 1], 3));
    // Every row picked and Done at once, counted before anything else runs.
    nimbra.update(cx, |n, cx| {
        n.picked = n.visible().into_iter().collect();
        n.mark_done(cx);
    });
    assert_eq!(space_counts(&nimbra, cx), (0, vec![0, 0], 0));
    cx.run_until_parked();
    assert_eq!(space_counts(&nimbra, cx), (0, vec![0, 0], 0));
}

/// The band's scroll: where it is (0 down to −max) and how far it can go, in points.
fn band(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (f32, f32) {
    nimbra.read_with(cx, |n, _| {
        let scroll = &n.space_band_scroll.scroll;
        (
            f32::from(scroll.offset().x),
            f32::from(scroll.max_offset().x),
        )
    })
}

/// Whether the switcher's item `i` is all in view in the band, clear of its fades.
fn item_in_view(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, i: usize) -> bool {
    nimbra.read_with(cx, |n, _| {
        let scroll = &n.space_band_scroll.scroll;
        let (view, at) = (scroll.bounds(), scroll.offset().x);
        let item = scroll.bounds_for_item(i).expect("the item laid out");
        let (left, right) = super::spaces::band_look(gpui::Hsla::default()).fades();
        let (left, right) = (crate::ui::to_screen(left), crate::ui::to_screen(right));
        let left_ok = item.left() + at >= view.left() + left || at == gpui::px(0.);
        let right_ok = item.right() + at <= view.right() - right
            || at <= -scroll.max_offset().x + gpui::px(0.5);
        left_ok && right_ok && item.left() + at >= view.left() && item.right() + at <= view.right()
    })
}

/// `n` more Spaces after Home and Work, empty, then drawn.
fn with_more_spaces(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, n: usize) {
    nimbra.update(cx, |nimbra, cx| {
        for i in 0..n {
            nimbra
                .settings
                .add_space("Home", &format!("More {i}"), Some("star".into()), None);
        }
        cx.notify();
    });
    cx.run_until_parked();
}

#[test]
fn many_spaces_scroll_in_the_switcher_and_the_one_shown_is_kept_in_view() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    // Two Spaces fit: nothing to scroll.
    assert_eq!(band(&nimbra, cx), (0., 0.));
    with_more_spaces(&nimbra, cx, 10);
    let (at, max) = band(&nimbra, cx);
    assert_eq!(at, 0.);
    assert!(max > 0., "twelve Spaces overflow the band");
    // The last one shown, by its key or a click alike: scrolled to, never past the end.
    let last = nimbra.read_with(cx, |n, _| n.settings.spaces.last().unwrap().id.clone());
    switch(&nimbra, cx, &last);
    cx.run_until_parked();
    let (at, max) = band(&nimbra, cx);
    assert!(at < 0. && at >= -max, "{at} {max}");
    assert!(item_in_view(&nimbra, cx, 11));
    // Back to the first: the band scrolls back to its start.
    switch(&nimbra, cx, &home);
    cx.run_until_parked();
    assert_eq!(band(&nimbra, cx).0, 0.);
    assert!(item_in_view(&nimbra, cx, 0));
    // The keyboard's cursor along the band keeps its item in view too.
    switch(&nimbra, cx, &work);
    nimbra.update(cx, |n, cx| {
        n.focus_sidebar(cx);
        let rows = n.sidebar_now().rows();
        n.sidebar_cursor = rows.iter().position(|r| *r == SidebarRow::Spaces).unwrap();
        n.space_cursor = n.space_index();
    });
    for _ in 0..9 {
        nimbra.update(cx, |n, cx| n.step_band(1, cx));
        cx.run_until_parked();
    }
    let cursor = nimbra.read_with(cx, |n, _| n.space_cursor);
    assert_eq!(cursor, 10);
    assert!(item_in_view(&nimbra, cx, 10));
}

#[test]
fn sideways_over_an_overflowing_band_scrolls_it_and_never_pages() {
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, TouchPhase, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, work, _) = launched_in_spaces(&mut app);
    with_more_spaces(&nimbra, cx, 10);
    let over = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.bounds().center());
    let wheel = |delta: ScrollDelta, phase| ScrollEvent {
        position: over,
        delta,
        modifiers: Modifiers::none(),
        touch_phase: phase,
        source: Default::default(),
    };
    // Two fingers sideways, as a swipe across the rows would be.
    cx.simulate_event(wheel(
        ScrollDelta::Pixels(point(px(0.), px(0.))),
        TouchPhase::Started,
    ));
    for _ in 0..6 {
        cx.simulate_event(wheel(
            ScrollDelta::Pixels(point(px(-30.), px(0.))),
            TouchPhase::Moved,
        ));
    }
    cx.simulate_event(wheel(
        ScrollDelta::Pixels(point(px(0.), px(0.))),
        TouchPhase::Ended,
    ));
    cx.run_until_parked();
    let (at, max) = band(&nimbra, cx);
    assert!(at < 0. && at >= -max, "{at} {max}");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), work);
        assert!(!n.space_pager.moving());
    });
    // A mouse's wheel, up and down, scrolls it sideways too; never past its start.
    for _ in 0..20 {
        cx.simulate_event(wheel(ScrollDelta::Lines(point(0., 3.)), TouchPhase::Moved));
    }
    cx.run_until_parked();
    assert_eq!(band(&nimbra, cx).0, 0.);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), work));
}

#[test]
fn the_menus_swatches_scroll_and_keep_the_colour_chosen_in_view() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let key = |k: &'static str| gpui::Keystroke::parse(k).expect("a key");
    nimbra.update(cx, |n, cx| {
        n.open_space_menu(home.clone(), (40., 600.), cx);
        for k in ["down", "down", "down"] {
            n.space_menu_key(&key(k), cx);
        }
    });
    cx.run_until_parked();
    let swatches = nimbra.read_with(cx, |n, _| {
        n.space_menu.as_ref().unwrap().swatches.scroll.clone()
    });
    let at = |s: &gpui::ScrollHandle| (f32::from(s.offset().x), f32::from(s.max_offset().x));
    let (offset, max) = at(&swatches);
    assert!(max > 0., "eleven swatches are wider than the menu");
    // At the start: only the right end fades.
    assert_eq!(crate::side_scroll::fades(offset, max), (false, true));
    // → to the last colour: in view, at the end, and the left end fades instead.
    for _ in 0..nimbra_core::label_colors::PALETTE.len() {
        nimbra.update(cx, |n, cx| {
            n.space_menu_key(&key("right"), cx);
        });
        cx.run_until_parked();
    }
    let (offset, max) = at(&swatches);
    assert_eq!(offset, -max);
    assert_eq!(crate::side_scroll::fades(offset, max), (true, false));
    // ← back to None: the start again.
    for _ in 0..=nimbra_core::label_colors::PALETTE.len() {
        nimbra.update(cx, |n, cx| {
            n.space_menu_key(&key("left"), cx);
        });
        cx.run_until_parked();
    }
    assert_eq!(at(&swatches).0, 0.);
}

#[test]
fn the_menu_opens_with_its_spaces_colour_in_view() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    let last = nimbra_core::label_colors::PALETTE.last().unwrap().1;
    nimbra.update(cx, |n, cx| {
        n.set_space_color(&home, Some(last.to_string()), cx);
        n.open_space_menu(home.clone(), (40., 600.), cx);
    });
    // Brought into view once the row is laid out: at its end, so only the left end fades.
    cx.run_until_parked();
    let swatches = nimbra.read_with(cx, |n, _| {
        n.space_menu.as_ref().unwrap().swatches.scroll.clone()
    });
    let (offset, max) = (
        f32::from(swatches.offset().x),
        f32::from(swatches.max_offset().x),
    );
    assert!(max > 0.);
    assert_eq!(offset, -max);
    assert_eq!(crate::side_scroll::fades(offset, max), (true, false));
}

/// A Space as the tests compare them: name, icon, colour, muted, its accounts' addresses.
type SpaceSet = (String, Option<String>, Option<String>, bool, Vec<String>);

/// A backup file of `settings` with this app's part empty, read back as an import reads it.
fn backup_of(settings: &crate::settings::Settings) -> nimbra_core::backup::Backup {
    let bytes = nimbra_core::backup::export(settings, Default::default()).expect("exported");
    nimbra_core::backup::Backup::read(&bytes).expect("a backup")
}

/// The Spaces as Settings has them: name, icon, colour, muted, and their accounts'
/// addresses, in order; and the name of the Space shown.
fn spaces_set(n: &Nimbra) -> (Vec<SpaceSet>, String) {
    let s = &n.settings;
    let spaces = s
        .spaces
        .iter()
        .map(|space| {
            let mut emails: Vec<String> = s
                .accounts
                .iter()
                .filter(|a| s.space_of(&a.id) == space.id)
                .map(|a| a.email.clone())
                .collect();
            emails.sort();
            (
                space.name.clone(),
                space.icon.clone(),
                space.color.clone(),
                s.muted_spaces.contains(&space.id),
                emails,
            )
        })
        .collect();
    let shown = s
        .spaces
        .iter()
        .find(|sp| sp.id == s.active_space_id())
        .map(|sp| sp.name.clone())
        .unwrap_or_default();
    (spaces, shown)
}

#[test]
fn importing_a_backup_brings_its_spaces_and_the_switcher_and_keys_follow_at_once() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (_one, _, nimbra, cx) = super::app_tests::launched_with(&mut app, &servers);
    // This computer has no Spaces.
    nimbra.read_with(cx, |n, _| assert!(!n.spaces_shown()));
    // Another one's: three, in its own order, the work account in Work, Side muted.
    let (file, wanted) = nimbra.read_with(cx, |n, _| {
        let mut other = n.settings.clone();
        let work = other.add_space(
            "Home",
            "Work",
            Some("briefcase".into()),
            Some("#4f7cff".into()),
        );
        let side = other.add_space("Home", "Side", Some("rocket".into()), None);
        let home = other.spaces[0].id.clone();
        other.update_space(
            &home,
            None,
            Some(Some("house".into())),
            Some(Some("#2fb67c".into())),
        );
        let w = other
            .accounts
            .iter()
            .find(|a| a.email == "me@work.example")
            .unwrap()
            .id
            .clone();
        other.set_account_space(&w, &work);
        other.muted_spaces.insert(side.clone());
        other.move_space(&side, 0);
        other.switch_space(&side);
        let wanted: Vec<_> = other
            .spaces
            .iter()
            .map(|space| {
                let mut emails: Vec<String> = other
                    .accounts
                    .iter()
                    .filter(|a| other.space_of(&a.id) == space.id)
                    .map(|a| a.email.clone())
                    .collect();
                emails.sort();
                (
                    space.name.clone(),
                    space.icon.clone(),
                    space.color.clone(),
                    other.muted_spaces.contains(&space.id),
                    emails,
                )
            })
            .collect();
        (backup_of(&other), wanted)
    });
    assert_eq!(file.spaces.len(), 3);
    nimbra.update(cx, |n, cx| n.import_backup(&file, cx));
    cx.run_until_parked();
    let (spaces, shown) = nimbra.read_with(cx, |n, _| spaces_set(n));
    // Names, order, icons, colours, mutes and who is in each, as the file had them; the
    // Space shown is the shown account's.
    assert_eq!(spaces, wanted);
    let shown_account_space = nimbra.read_with(cx, |n, _| {
        let id = n.settings.space_of(&n.account_id).to_string();
        n.settings
            .spaces
            .iter()
            .find(|s| s.id == id)
            .unwrap()
            .name
            .clone()
    });
    assert_eq!(shown, shown_account_space);
    // The switcher and the keys, without a restart.
    nimbra.read_with(cx, |n, _| assert!(n.spaces_shown()));
    assert!(spaces::space_keys_on());
    let first = nimbra.read_with(cx, |n, _| n.settings.spaces[0].id.clone());
    cx.simulate_keystrokes(&space_key(1));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), first));
}

#[test]
fn a_backup_without_spaces_leaves_these_and_one_with_others_forgets_what_was_kept_of_these() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    // Home seen, so each Space has something kept.
    switch(&nimbra, cx, &home);
    switch(&nimbra, cx, &work);
    let before = nimbra.read_with(cx, |n, _| spaces_set(n));
    // A file with no Spaces: these stay.
    let plain = nimbra.read_with(cx, |n, _| {
        let mut other = n.settings.clone();
        other.spaces.clear();
        other.muted_spaces.clear();
        for a in &mut other.accounts {
            a.space = None;
        }
        backup_of(&other)
    });
    assert!(plain.spaces.is_empty());
    nimbra.update(cx, |n, cx| n.import_backup(&plain, cx));
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| spaces_set(n)), before);
    assert!(spaces::space_keys_on());
    // A file with other Spaces: nothing kept for these that went.
    let other = nimbra.read_with(cx, |n, _| {
        let mut other = n.settings.clone();
        other.spaces.clear();
        for a in &mut other.accounts {
            a.space = None;
        }
        let fresh = other.add_space("Mail", "Clients", None, None);
        let id = other.accounts[0].id.clone();
        other.set_account_space(&id, &fresh);
        backup_of(&other)
    });
    nimbra.update(cx, |n, cx| n.import_backup(&other, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let names: Vec<&str> = n.settings.spaces.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Mail", "Clients"]);
        let ids: Vec<&String> = n.settings.spaces.iter().map(|s| &s.id).collect();
        assert!(n.space_places.keys().all(|id| ids.contains(&id)));
        assert!(n.space_lists.keys().all(|id| ids.contains(&id)));
        // The shown account's Space is the one shown.
        assert_eq!(
            n.settings.space_of(&n.account_id),
            n.settings.active_space_id()
        );
    });
}

/// `n` frames drawn, a little apart, as while something animates.
fn frames(cx: &mut gpui::VisualTestContext, n: usize) {
    for _ in 0..n {
        std::thread::sleep(std::time::Duration::from_millis(4));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

/// Item `i` of a sideways row where it is drawn now (scrolled), in screen points.
fn drawn(scroll: &gpui::ScrollHandle, i: usize) -> gpui::Bounds<gpui::Pixels> {
    let mut item = scroll.bounds_for_item(i).expect("the item laid out");
    item.origin.x += scroll.offset().x;
    item
}

#[test]
fn the_band_lines_up_with_the_search_field_docked_and_floating() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    with_more_spaces(&nimbra, cx, 10);
    let inset = crate::ui::to_screen(SIDEBAR_INSET);
    let near = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    for floating in [false, true] {
        for width in [SIDEBAR_MIN, 300., SIDEBAR_MAX] {
            nimbra.update(cx, |n, cx| {
                n.settings.sidebar_width = width;
                if floating {
                    n.sidebar_open = false;
                    n.peek.show_now();
                }
                cx.notify();
            });
            frames(cx, 2);
            assert_eq!(
                nimbra.read_with(cx, |n, _| n.sidebar_floats()),
                floating,
                "{width}"
            );
            let search = cx.debug_bounds("sidebar-search").expect("the search field");
            let add = cx.debug_bounds("space-new").expect("the + item");
            let scroll = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.clone());
            let view = scroll.bounds();
            let first = drawn(&scroll, 0);
            let at = format!("floating {floating}, {width} pt");
            // The sidebar's own edge, as the float puts it.
            let edge = search.left() - inset;
            let float = crate::ui::to_screen(if floating { FLOAT_INSET } else { 0. });
            assert!(near(edge, float), "{at}: {edge:?}");
            // The first Space and the + on the search field's edges.
            assert!(
                near(first.left(), search.left()),
                "{at}: {first:?} {search:?}"
            );
            assert!(
                near(add.right(), search.right()),
                "{at}: {add:?} {search:?}"
            );
            // The scroll runs from the sidebar's edge to the +, its inset inside it.
            assert!(near(view.left(), edge), "{at}: {view:?}");
            assert!(near(first.left() - view.left(), inset), "{at}");
            assert!(near(view.right(), add.left()), "{at}: {view:?} {add:?}");
            // At its end, the last Space rests a gap before the +.
            let gap = crate::ui::to_screen(super::spaces::band_look(gpui::Hsla::default()).inset.1);
            scroll.set_offset(gpui::point(-scroll.max_offset().x, px(0.)));
            assert!(near(drawn(&scroll, 11).right() + gap, add.left()), "{at}");
            // Scrolled, an item reaches the very edge.
            scroll.set_offset(gpui::point(-inset, px(0.)));
            assert!(near(drawn(&scroll, 0).left(), edge), "{at}");
            scroll.set_offset(gpui::point(px(0.), px(0.)));
        }
    }
}

#[test]
fn a_press_between_the_bands_items_pans_it_and_switches_nothing() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, work, _) = launched_in_spaces(&mut app);
    with_more_spaces(&nimbra, cx, 10);
    let none = Modifiers::none();
    let scroll = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.clone());
    let y = scroll.bounds().center().y;
    // Between the third and fourth items.
    let gap = point(
        (drawn(&scroll, 2).right() + drawn(&scroll, 3).left()) / 2.,
        y,
    );
    cx.simulate_mouse_down(gap, MouseButton::Left, none);
    // A jiggle under the threshold: nothing moves.
    let jiggle = crate::ui::to_screen(crate::side_scroll::PAN_THRESHOLD) - px(1.);
    cx.simulate_mouse_move(gap - point(jiggle, px(0.)), MouseButton::Left, none);
    assert_eq!(band(&nimbra, cx).0, 0.);
    // Past it, the row follows the pointer.
    cx.simulate_mouse_move(gap - point(px(60.), px(0.)), MouseButton::Left, none);
    cx.simulate_mouse_up(gap - point(px(60.), px(0.)), MouseButton::Left, none);
    cx.run_until_parked();
    assert_eq!(band(&nimbra, cx).0, -60.);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), work));
    assert!(!cx.update(|_, cx| cx.has_active_drag()), "no item dragged");
    // Back the other way, and no further than the start.
    let from = gap - point(px(60.), px(0.));
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(from + point(px(200.), px(0.)), MouseButton::Left, none);
    cx.simulate_mouse_up(from + point(px(200.), px(0.)), MouseButton::Left, none);
    cx.run_until_parked();
    assert_eq!(band(&nimbra, cx).0, 0.);
    // A click on an item without moving switches to it.
    let fifth = nimbra.read_with(cx, |n, _| n.settings.spaces[4].id.clone());
    cx.simulate_click(drawn(&scroll, 4).center(), none);
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.active_space_id(), fifth));
}

#[test]
fn a_press_on_the_colour_row_pans_it_and_a_still_click_picks() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.open_space_menu(home.clone(), (40., 400.), cx));
    cx.run_until_parked();
    let none = Modifiers::none();
    let scroll = nimbra.read_with(cx, |n, _| {
        n.space_menu.as_ref().unwrap().swatches.scroll.clone()
    });
    let colour = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.settings
                .spaces
                .iter()
                .find(|s| s.id == home)
                .and_then(|s| s.color.clone())
        })
    };
    let before = colour(cx);
    // The row runs to the menu's edges, its first swatch resting at the heading's inset.
    let view = scroll.bounds();
    let inset = drawn(&scroll, 0).left() - view.left();
    assert_eq!(
        f32::from(inset),
        f32::from(crate::ui::to_screen(6. + 10.)),
        "{view:?}"
    );
    // Pressed on a swatch and dragged: the row pans, and no colour is picked.
    let on = drawn(&scroll, 3).center();
    cx.simulate_mouse_down(on, MouseButton::Left, none);
    cx.simulate_mouse_move(on - point(px(50.), px(0.)), MouseButton::Left, none);
    cx.simulate_mouse_up(on - point(px(50.), px(0.)), MouseButton::Left, none);
    cx.run_until_parked();
    assert!(f32::from(scroll.offset().x) < 0., "it panned");
    assert_eq!(colour(cx), before, "no colour picked");
    // A click that doesn't move picks the colour under it.
    let at = drawn(&scroll, 5).center();
    cx.simulate_click(at, none);
    cx.run_until_parked();
    let picked = nimbra_core::label_colors::PALETTE[4].1;
    assert_eq!(colour(cx).as_deref(), Some(picked));
}

#[test]
fn a_space_dragged_to_the_bands_end_scrolls_it_and_lands_there() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    with_more_spaces(&nimbra, cx, 10);
    let none = Modifiers::none();
    let scroll = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.clone());
    let view = scroll.bounds();
    let dragged = nimbra.read_with(cx, |n, _| n.settings.spaces[1].id.clone());
    let from = drawn(&scroll, 1).center();
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(from + point(px(6.), px(0.)), MouseButton::Left, none);
    assert!(cx.update(|_, cx| cx.has_active_drag()), "the Space drags");
    // In the middle the row holds still.
    cx.simulate_mouse_move(view.center(), MouseButton::Left, none);
    frames(cx, 4);
    assert_eq!(band(&nimbra, cx).0, 0.);
    // Held near the right end it scrolls on, faster the closer, to the end and no further.
    let y = view.center().y;
    cx.simulate_mouse_move(point(view.right() - px(20.), y), MouseButton::Left, none);
    frames(cx, 4);
    let some = band(&nimbra, cx).0;
    assert!(some < 0., "it scrolls");
    frames(cx, 4);
    assert!(band(&nimbra, cx).0 < some, "and on, with the pointer still");
    for _ in 0..200 {
        frames(cx, 1);
    }
    let (at, max) = band(&nimbra, cx);
    assert_eq!(at, -max);
    // Let go on the last Space: it goes there.
    let last = drawn(&scroll, 11).center();
    cx.simulate_mouse_move(last, MouseButton::Left, none);
    cx.simulate_mouse_up(last, MouseButton::Left, none);
    cx.run_until_parked();
    let order: Vec<String> = nimbra.read_with(cx, |n, _| {
        n.settings.spaces.iter().map(|s| s.id.clone()).collect()
    });
    assert_eq!(order.last(), Some(&dragged), "{order:?}");
    // And shows there, in its new place.
    settled(cx);
}

/// A fourth Space, Family, with no account, shown.
fn in_an_empty_space(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    let empty = nimbra.update(cx, |n, cx| {
        let id = n
            .settings
            .add_space("Home", "Family", Some("heart".into()), None);
        n.save_settings(cx);
        id
    });
    switch(nimbra, cx, &empty);
    // Past the switch's slide, and the pages beside it put away.
    std::thread::sleep(std::time::Duration::from_millis(600));
    frames(cx, 3);
    empty
}

#[test]
fn an_empty_space_shows_its_hero_and_both_columns_and_its_header_on_the_inset() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    in_an_empty_space(&nimbra, cx);
    let pane = cx.debug_bounds("empty-space-pane").expect("the pane");
    // One pane over the list and the reader: from the sidebar to the window's edge.
    let side = crate::ui::to_screen(nimbra.read_with(cx, |n, _| n.side_w()));
    let window = cx.update(|window, _| window.viewport_size());
    assert!((f32::from(pane.left() - side)).abs() < 1.5, "{pane:?}");
    assert!(
        (f32::from(pane.right() - window.width)).abs() < 1.5,
        "{pane:?}"
    );
    // Move one here: the other Spaces' three accounts.
    for n in 0..3 {
        let what: &'static str = Box::leak(format!("empty-space-move-{n}").into_boxed_str());
        assert!(cx.debug_bounds(what).is_some(), "{what}");
    }
    assert!(cx.debug_bounds("empty-space-move-3").is_none());
    // Add an account: Add account's cards.
    nimbra.read_with(cx, |n, _| {
        assert!(n.account_sheet.as_ref().is_some_and(|s| s.on_welcome));
    });
    // The sidebar: no search field (nothing to search), the header in its place on the
    // sidebar's inset.
    assert!(
        cx.debug_bounds("sidebar-search").is_none(),
        "no search field"
    );
    // Its edges are the search field's elsewhere: the sidebar's inset on the left, and on
    // the right the switcher's + (which sits on the search field's right edge).
    // Measured once the sidebar has stopped moving: a few more frames, until the header
    // and the + are where they were the frame before.
    let measure = |cx: &mut gpui::VisualTestContext| {
        (
            cx.debug_bounds("empty-space-header").expect("the header"),
            cx.debug_bounds("space-new").expect("the switcher's +"),
        )
    };
    let mut was = measure(cx);
    for _ in 0..30 {
        frames(cx, 1);
        let now = measure(cx);
        if now == was {
            break;
        }
        was = now;
    }
    let (header, add) = was;
    let inset = f32::from(crate::ui::to_screen(super::sidebar::SIDEBAR_INSET));
    assert!((f32::from(header.left()) - inset).abs() < 0.5, "{header:?}");
    // Within a point: on a Mac the switcher's + can land a point short of the header's
    // edge (223 against 224), from how the two rows' widths round there.
    assert!(
        (f32::from(header.right() - add.right())).abs() <= 1.0,
        "{header:?} {add:?}"
    );
}

/// The thread left open in the Space left stays selected, but its emails (web views, drawn
/// over the app) never show over the empty Space's page.
#[test]
fn an_empty_space_hides_the_emails_of_the_space_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.open(0);
        n.open_selected(cx);
    });
    frames(cx, 3);
    nimbra.read_with(cx, |n, _| assert!(n.original_shown()));
    in_an_empty_space(&nimbra, cx);
    nimbra.read_with(cx, |n, _| assert!(!n.original_shown()));
}

/// New Space opens over the email: it stays where the app draws it (Linux), and goes where a
/// native web view would sit over the sheet.
#[test]
fn the_email_stays_behind_the_new_space_sheet_where_it_can() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        n.open(0);
        n.open_selected(cx);
    });
    frames(cx, 3);
    nimbra.read_with(cx, |n, _| assert!(n.original_shown()));
    nimbra.update(cx, |n, cx| n.open_space_sheet(None, cx));
    frames(cx, 3);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.original_shown(), !crate::webview::OVER_THE_APP);
    });
    nimbra.update(cx, |n, cx| n.close_space_sheet(cx));
    frames(cx, 3);
    nimbra.read_with(cx, |n, _| assert!(n.original_shown()));
}

#[test]
fn move_here_moves_the_account_in_and_the_space_opens_on_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    let empty = in_an_empty_space(&nimbra, cx);
    // The first row: Home's account (Home is the first Space).
    let row = cx.debug_bounds("empty-space-move-0").expect("a row");
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.space_of(&ids[2]), empty);
        assert!(!n.in_empty_space());
        assert_eq!(n.settings.active_space_id(), empty);
        assert_eq!(n.account_id, ids[2]);
    });
    frames(cx, 2);
    assert!(cx.debug_bounds("empty-space-pane").is_none());
}

#[test]
fn an_empty_space_fits_every_width_down_to_the_narrowest() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    in_an_empty_space(&nimbra, cx);
    // Window widths: the smallest the app asks for, then as a tiling window manager
    // leaves it (the sidebar no longer docked there).
    for width in [1300., crate::ui::MIN_WINDOW.0, 640., 480., 360.] {
        cx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(800.)));
        frames(cx, 3);
        let pane = cx.debug_bounds("empty-space-pane").expect("the pane");
        let shown = crate::ui::from_screen(pane.size.width);
        let layout = super::empty_space::Layout::at(shown);
        assert_eq!(
            layout.wide,
            shown >= super::empty_space::WIDE - 0.5,
            "{width}"
        );
        // Nothing past the pane's sides: every move row inside it.
        for n in 0..3 {
            let what: &'static str = Box::leak(format!("empty-space-move-{n}").into_boxed_str());
            let row = cx.debug_bounds(what).expect("a row");
            assert!(
                row.left() >= pane.left() - px(0.5) && row.right() <= pane.right() + px(0.5),
                "{width}: {row:?} in {pane:?}"
            );
        }
    }
}

#[test]
fn the_space_menu_and_popover_stay_inside_a_narrow_window() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    for width in [crate::ui::MIN_WINDOW.0, 480., 360., 300.] {
        cx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(800.)));
        frames(cx, 2);
        let window = cx.update(|window, _| window.viewport_size());
        let inside = |b: gpui::Bounds<gpui::Pixels>| {
            b.left() >= px(-0.5) && b.right() <= window.width + px(0.5)
        };
        nimbra.update(cx, |n, cx| n.open_space_sheet(None, cx));
        frames(cx, 2);
        let sheet = cx.debug_bounds("space-sheet").expect("the popover");
        assert!(inside(sheet), "{width}: {sheet:?}");
        nimbra.update(cx, |n, cx| {
            n.close_space_sheet(cx);
            n.open_space_menu(home.clone(), (width - 10., 500.), cx);
            n.space_menu_icons(true, cx);
        });
        frames(cx, 2);
        let menu = cx.debug_bounds("space-menu").expect("the menu");
        assert!(inside(menu), "{width}: {menu:?}");
        nimbra.update(cx, |n, cx| n.close_space_menu(cx));
        frames(cx, 1);
    }
}

#[test]
fn the_rows_right_end_fades_as_wide_as_the_left_with_more_past_it() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, home) = launched_in_spaces(&mut app);
    with_more_spaces(&nimbra, cx, 10);
    frames(cx, 2);
    let near = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    // The band at rest, more Spaces past its right end: that end fades, over the inset and
    // an item, ending at the scroll's own edge just before the +.
    let scroll = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.clone());
    let (view, offset, max) = (
        scroll.bounds(),
        f32::from(scroll.offset().x),
        f32::from(scroll.max_offset().x),
    );
    assert_eq!(crate::side_scroll::fades(offset, max), (false, true));
    let wide = crate::ui::to_screen(SIDEBAR_INSET + 24.);
    let right = cx
        .debug_bounds("space-band-fade-right")
        .expect("the right fade");
    let add = cx.debug_bounds("space-new").expect("the +");
    assert!(near(right.right(), view.right()), "{right:?} {view:?}");
    assert!(right.right() <= add.left() + px(0.5), "{right:?} {add:?}");
    assert!(near(right.size.width, wide), "{right:?}");
    // The same as the left's.
    let left = cx
        .debug_bounds("space-band-fade-left")
        .expect("the left fade");
    assert!(near(left.left(), view.left()) && near(left.size.width, right.size.width));
    // The menu's colour row: its right end fades just the same, to the menu's edge.
    nimbra.update(cx, |n, cx| n.open_space_menu(home.clone(), (40., 400.), cx));
    frames(cx, 2);
    let swatches = nimbra.read_with(cx, |n, _| {
        n.space_menu.as_ref().unwrap().swatches.scroll.clone()
    });
    let (offset, max) = (
        f32::from(swatches.offset().x),
        f32::from(swatches.max_offset().x),
    );
    assert_eq!(crate::side_scroll::fades(offset, max), (false, true));
    let right = cx
        .debug_bounds("space-menu-swatches-fade-right")
        .expect("the colour row's right fade");
    assert!(near(right.right(), swatches.bounds().right()), "{right:?}");
    assert!(
        near(right.size.width, crate::ui::to_screen(16. + 18.)),
        "{right:?}"
    );
}

#[test]
fn an_item_cut_by_either_end_of_the_switcher_is_always_under_a_whole_fade() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    // Eight Spaces drawn as letters (no icon), as the owner had them: the row overflows by
    // a little more than an item.
    nimbra.update(cx, |nimbra, cx| {
        for name in ["Side project", "Test", "Personal", "dfdf", "dfdsdg", "fdfg"] {
            nimbra.settings.add_space("Home", name, None, None);
        }
        cx.notify();
    });
    cx.run_until_parked();
    frames(cx, 2);
    let scroll = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.clone());
    let max = f32::from(scroll.max_offset().x);
    assert!(max > 0., "the row overflows");
    let look = super::spaces::band_look(gpui::Hsla::default());
    let view = scroll.bounds();
    let (mut cut_left, mut cut_right) = (0, 0);
    // Every offset, a screen point apart, from rest to the far end.
    let steps = max.ceil() as usize;
    for step in 0..=steps {
        let offset = -(step as f32).min(max);
        scroll.set_offset(point(px(offset), px(0.)));
        frames(cx, 1);
        let (left, right) = crate::side_scroll::strengths(&look, offset, max);
        for ix in (0..).map_while(|ix| scroll.bounds_for_item(ix)) {
            let (from, to) = (ix.left() + px(offset), ix.right() + px(offset));
            // Cut by the right edge (the owner's F, its dot half gone): never left bright.
            if to > view.right() + px(0.5) && from < view.right() {
                cut_right += 1;
                assert_eq!(right, 1., "offset {offset}: {ix:?} cut in {view:?}");
            }
            if from < view.left() - px(0.5) && to > view.left() {
                cut_left += 1;
                assert_eq!(left, 1., "offset {offset}: {ix:?} cut in {view:?}");
            }
        }
    }
    assert!(cut_left > 0 && cut_right > 0, "{cut_left} {cut_right}");
}

/// The Spaces' names in the switcher's order.
fn names(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.settings.spaces.iter().map(|s| s.name.clone()).collect()
    })
}

/// Frames drawn until the switcher's dragged item is back on show and no card is on its
/// way, as soon as it is: no longer than a settle may take (`glide::SETTLE_MAX`, 900 ms),
/// with time to spare. Fails if the item stays hidden.
fn settled(cx: &mut gpui::VisualTestContext) {
    let began = std::time::Instant::now();
    while crate::glide::hidden_in("space-switcher").is_some() || crate::glide::ghosts_left() > 0 {
        assert!(
            began.elapsed() < std::time::Duration::from_millis(1500),
            "the dropped Space is still hidden: {:?}, cards {}",
            crate::glide::hidden_in("space-switcher"),
            crate::glide::ghosts_left()
        );
        frames(cx, 1);
    }
}

/// Item `from` of the switcher pressed and dragged to `to` (a few frames drawn on the way),
/// still held there.
fn drag_item(
    scroll: &gpui::ScrollHandle,
    cx: &mut gpui::VisualTestContext,
    from: usize,
    to: gpui::Point<gpui::Pixels>,
) {
    use gpui::{Modifiers, MouseButton, point, px};
    let at = drawn(scroll, from).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        at + point(px(6.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    assert!(cx.update(|_, cx| cx.has_active_drag()), "the Space drags");
    frames(cx, 2);
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    frames(cx, 2);
}

/// Five Spaces (Home, Work, More 0 to 2) in the switcher, its scroll.
fn five_spaces(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
    gpui::ScrollHandle,
) {
    let (one, _, nimbra, cx, _, _) = launched_in_spaces(app);
    with_more_spaces(&nimbra, cx, 3);
    let scroll = nimbra.read_with(cx, |n, _| n.space_band_scroll.scroll.clone());
    (one, nimbra, cx, scroll)
}

#[test]
fn a_space_dropped_on_the_band_or_a_little_off_it_lands_in_its_new_place() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx, scroll) = five_spaces(&mut app);
    let item = drawn(&scroll, 0).size.height;
    // On the item, then a little above it, then a little below (most of an item's height
    // off the thin row): each time Work takes the place of the Space after it.
    for (dy, order) in [
        (0., ["Home", "More 0", "Work", "More 1", "More 2"]),
        (-0.8, ["Home", "More 0", "More 1", "Work", "More 2"]),
        (0.8, ["Home", "More 0", "More 1", "More 2", "Work"]),
    ] {
        let from = names(&nimbra, cx)
            .iter()
            .position(|n| n == "Work")
            .expect("Work");
        let to = drawn(&scroll, from + 1).center() + point(px(0.), item * dy);
        drag_item(&scroll, cx, from, to);
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            names(&nimbra, cx),
            order,
            "dropped {dy} of an item off the row"
        );
        settled(cx);
    }
}

#[test]
fn a_space_let_go_far_off_the_band_or_with_escape_flies_back_and_the_order_stays() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx, scroll) = five_spaces(&mut app);
    let before = names(&nimbra, cx);
    let item = drawn(&scroll, 0).size.height;
    // Well above and well below the row, over another item's place.
    for dy in [-3., 3.] {
        let to = drawn(&scroll, 3).center() + point(px(0.), item * dy);
        drag_item(&scroll, cx, 1, to);
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(names(&nimbra, cx), before);
        assert_eq!(crate::glide::ghost_targets().len(), 1, "a card flies back");
        assert!(!crate::glide::ghost_targets()[0].1, "not dropped");
        settled(cx);
    }
    // Esc over another item's place.
    drag_item(&scroll, cx, 1, drawn(&scroll, 3).center());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| cx.has_active_drag()));
    let to = drawn(&scroll, 3).center();
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(names(&nimbra, cx), before);
    settled(cx);
}

#[test]
fn a_dragged_space_follows_along_the_row_and_lifts_only_a_little_off_it() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx, scroll) = five_spaces(&mut app);
    let row = drawn(&scroll, 1);
    for dy in [-80., 80.] {
        let to = drawn(&scroll, 3).center() + point(px(0.), px(dy));
        drag_item(&scroll, cx, 1, to);
        let (card, _) = crate::glide::card_at().expect("the card drawn");
        // Along the row with the pointer, a few points off it at most.
        let off = (card.y - row.top()).abs();
        assert!(off <= crate::ui::to_screen(3.), "{dy}: {off:?} off the row");
        assert!(
            (card.x + row.size.width / 2. - to.x).abs() < px(8.),
            "{dy}: {card:?} under {to:?}"
        );
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.simulate_mouse_up(to, gpui::MouseButton::Left, gpui::Modifiers::none());
        settled(cx);
    }
}

#[test]
fn a_space_dropped_while_another_window_draws_lands_in_the_switcher() {
    use gpui::{Modifiers, MouseButton};
    struct Other;
    impl gpui::Render for Other {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div().size_full()
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx, scroll) = five_spaces(&mut app);
    let main = cx.update(|window, _| window.window_handle().window_id());
    let other = cx.update(|_, cx| {
        cx.open_window_sync(gpui::WindowOptions::default(), |_, cx| cx.new(|_| Other))
            .expect("a second window")
    });
    let to = drawn(&scroll, 2).center();
    drag_item(&scroll, cx, 1, to);
    // Settings (or any window of the app) drawing while the Space is dragged: GPUI draws
    // the dragged view there too.
    cx.update(|_, cx| {
        cx.update_window(other.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .expect("the second window");
    });
    let (_, drawn_in) = crate::glide::card_at().expect("the card");
    assert_eq!(drawn_in, main, "the card stays the main window's");
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(crate::glide::ghost_windows(), [main]);
    assert_eq!(names(&nimbra, cx)[2], "Work");
    settled(cx);
}

#[test]
fn a_space_let_go_before_its_card_is_drawn_shows_at_once() {
    use gpui::{Modifiers, MouseButton, MouseMoveEvent, MouseUpEvent, PlatformInput, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx, scroll) = five_spaces(&mut app);
    let at = drawn(&scroll, 1).center();
    let to = drawn(&scroll, 2).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    // A flick: the drag starts and ends between two frames.
    cx.update(|window, cx| {
        for position in [at + point(px(6.), px(0.)), to] {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::none(),
                }),
                cx,
            );
        }
        assert!(cx.has_active_drag(), "the Space drags");
        assert!(crate::glide::card_at().is_none(), "its card not drawn yet");
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: to,
                modifiers: Modifiers::none(),
                click_count: 1,
            }),
            cx,
        );
    });
    cx.run_until_parked();
    frames(cx, 2);
    assert!(crate::glide::live_lists().is_empty());
    settled(cx);
}

#[test]
fn spaces_dragged_one_after_another_all_land_and_show() {
    use gpui::{Modifiers, MouseButton};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx, scroll) = five_spaces(&mut app);
    // Work onto More 0, then at once (its card still settling) More 1 onto Home, then
    // More 0 to the end.
    for (from, to) in [(1, 2), (3, 0), (2, 4)] {
        let at = drawn(&scroll, to).center();
        drag_item(&scroll, cx, from, at);
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    }
    assert_eq!(
        names(&nimbra, cx),
        ["More 1", "Home", "Work", "More 2", "More 0"]
    );
    settled(cx);
}

/// Two accounts and no Spaces, launched on the first.
fn launched_without_spaces(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    super::app_tests::launched_with(app, &servers)
}

#[test]
fn with_no_spaces_the_switcher_shows_home_and_plus_and_nothing_else_changes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_without_spaces(&mut app);
    frames(cx, 2);
    nimbra.read_with(cx, |n, _| {
        assert!(n.settings.spaces.is_empty());
        assert!(!n.spaces_shown());
        assert!(n.home_band_shown() && n.band_shown());
        // No tint: the sidebar's own colour.
        let t = n.theme();
        assert_eq!(n.space_theme(t).sidebar, t.sidebar);
        // Every account in the sidebar, and no keyboard stop on the band.
        assert_eq!(n.settings.space_accounts().count(), ids.len());
        assert!(!n.sidebar_now().rows().contains(&SidebarRow::Spaces));
        assert_eq!(n.space_band_cursor(), None);
    });
    assert!(cx.debug_bounds("space-home").is_some(), "Home");
    assert!(cx.debug_bounds("space-new").is_some(), "+");
    // No Space keys: ⌃1 (Alt+1) does nothing, and no item has a key to show.
    assert!(!spaces::space_keys_on());
    assert_eq!(spaces::space_key_label(0).to_string(), "");
    assert!(!nimbra.update(cx, |n, cx| n.go_space(1, cx)));
    // Home sits on the inset, the + on the search field's right edge.
    let search = cx.debug_bounds("sidebar-search").expect("the search field");
    let home = cx.debug_bounds("space-home").expect("Home");
    let add = cx.debug_bounds("space-new").expect("+");
    let near = |a: gpui::Pixels, b: gpui::Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    assert!(near(home.left(), search.left()), "{home:?} {search:?}");
    assert!(near(add.right(), search.right()), "{add:?} {search:?}");
    // A click on Home does nothing: no Space is made, none shown.
    cx.simulate_click(home.center(), gpui::Modifiers::none());
    nimbra.read_with(cx, |n, _| {
        assert!(n.settings.spaces.is_empty());
        assert!(n.space_sheet.is_none() && n.home_menu.is_none());
    });
}

#[test]
fn the_setting_off_hides_the_band_without_spaces_but_never_with_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_without_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.set_space_switcher(false, cx));
    frames(cx, 2);
    nimbra.read_with(cx, |n, _| assert!(!n.band_shown()));
    assert!(cx.debug_bounds("space-home").is_none());
    assert!(cx.debug_bounds("space-new").is_none());
    drop(_one);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.set_space_switcher(false, cx));
    frames(cx, 2);
    nimbra.read_with(cx, |n, _| assert!(n.band_shown() && n.spaces_shown()));
    assert!(cx.debug_bounds("space-new").is_some());
    assert!(cx.debug_bounds("space-home").is_none());
}

#[test]
fn homes_menu_hides_the_switcher() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_without_spaces(&mut app);
    frames(cx, 2);
    let home = cx.debug_bounds("space-home").expect("Home");
    cx.simulate_event(gpui::MouseDownEvent {
        position: home.center(),
        button: gpui::MouseButton::Right,
        modifiers: gpui::Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    frames(cx, 1);
    nimbra.read_with(cx, |n, _| assert!(n.home_menu.is_some()));
    // Its one row, upward from the pointer.
    let row = cx.debug_bounds("home-menu-hide").expect("the row");
    assert!(row.bottom() <= home.center().y, "{row:?} {home:?}");
    assert!(row.left() >= home.left(), "{row:?} {home:?}");
    // Esc closes it, and nothing changes.
    let key = |k: &'static str| gpui::Keystroke::parse(k).expect("a key");
    assert!(nimbra.update(cx, |n, cx| n.home_menu_key(&key("escape"), cx)));
    nimbra.read_with(cx, |n, _| {
        assert!(n.home_menu.is_none() && n.sidebar_prefs.show_space_switcher)
    });
    // ↓ then Return chooses it.
    nimbra.update(cx, |n, cx| n.open_home_menu((40., 600.), cx));
    nimbra.update(cx, |n, cx| {
        assert!(n.home_menu_key(&key("down"), cx));
        assert!(n.home_menu_key(&key("enter"), cx));
    });
    frames(cx, 1);
    nimbra.read_with(cx, |n, _| {
        assert!(n.home_menu.is_none());
        assert!(!n.sidebar_prefs.show_space_switcher && !n.band_shown());
    });
    assert!(cx.debug_bounds("space-home").is_none());
    // A click on the row does the same.
    nimbra.update(cx, |n, cx| n.set_space_switcher(true, cx));
    nimbra.update(cx, |n, cx| n.open_home_menu((40., 600.), cx));
    frames(cx, 1);
    let row = cx.debug_bounds("home-menu-hide").expect("the row");
    cx.simulate_click(row.center(), gpui::Modifiers::none());
    nimbra.read_with(cx, |n, _| assert!(!n.sidebar_prefs.show_space_switcher));
}

#[test]
fn plus_with_no_spaces_makes_the_first_space_and_the_new_one_and_the_switcher_takes_over() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_without_spaces(&mut app);
    frames(cx, 2);
    let add = cx.debug_bounds("space-new").expect("+");
    cx.simulate_click(add.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(n.space_sheet_here()));
    cx.simulate_input("Work");
    nimbra.update(cx, |n, cx| {
        if let Some(sheet) = &mut n.space_sheet {
            sheet.accounts.push(ids[0].clone());
        }
        n.submit_space_sheet(cx);
    });
    frames(cx, 2);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.spaces.len(), 2);
        // The first holds every other account, by the first Space's name.
        assert_eq!(
            n.settings.spaces[0].name,
            t!("spaces-first-name").to_string()
        );
        assert_eq!(n.settings.space_of(&ids[1]), n.settings.spaces[0].id);
        // It is the Home that was there: the same icon.
        assert_eq!(n.settings.spaces[0].icon.as_deref(), Some("house"));
        let made = &n.settings.spaces[1];
        assert_eq!(made.name, "Work");
        assert_eq!(n.settings.active_space_id(), made.id);
        assert!(n.spaces_shown() && !n.home_band_shown());
    });
    assert!(spaces::space_keys_on());
    assert!(cx.debug_bounds("space-home").is_none());
    assert!(cx.debug_bounds("space-new").is_some());
    // Deleting the first keeps the one made, with every account.
    let (first, made) = nimbra.read_with(cx, |n, _| {
        let spaces = &n.settings.spaces;
        (spaces[0].id.clone(), spaces[1].id.clone())
    });
    nimbra.update(cx, |n, cx| n.delete_space(&first, cx));
    frames(cx, 2);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.spaces.len(), 1);
        assert_eq!(n.settings.active_space_id(), made);
        assert_eq!(n.settings.space_accounts().count(), ids.len());
        assert!(n.spaces_shown() && !n.home_band_shown());
    });
    // Deleting the last: back to Home and +.
    nimbra.update(cx, |n, cx| n.delete_space(&made, cx));
    frames(cx, 2);
    assert!(cx.debug_bounds("space-home").is_some());
    assert!(!spaces::space_keys_on());
}

#[test]
fn a_first_space_with_every_account_is_the_only_one_made() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_without_spaces(&mut app);
    nimbra.update(cx, |n, cx| n.open_space_sheet(None, cx));
    frames(cx, 2);
    cx.simulate_input("Work");
    nimbra.update(cx, |n, cx| {
        if let Some(sheet) = &mut n.space_sheet {
            sheet.accounts = ids.clone();
        }
        n.submit_space_sheet(cx);
    });
    frames(cx, 2);
    nimbra.read_with(cx, |n, _| {
        let names: Vec<&str> = n.settings.spaces.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Work"]);
        assert_eq!(n.settings.space_accounts().count(), ids.len());
        assert!(n.spaces_shown());
        assert_eq!(n.space_heir(&n.settings.spaces[0].id), t!("spaces-home"));
    });
    assert!(spaces::space_keys_on());
}

#[test]
fn the_space_keys_are_always_written_out_even_unbound() {
    for (i, n) in [(0, 1), (1, 2), (8, 9)] {
        let text = spaces::space_key_text(i).to_string();
        assert!(!text.is_empty());
        assert_eq!(
            text,
            spaces::space_key_text_on(cfg!(target_os = "macos"), n)
        );
    }
    assert_eq!(spaces::space_key_text_on(true, 1), "⌃1");
    assert_eq!(spaces::space_key_text_on(false, 9), "Alt+9");
    assert_eq!(spaces::space_key_text(9).to_string(), "");
}

#[test]
fn the_space_shown_and_where_each_space_was_left_survive_a_quit_and_relaunch() {
    let mut app = gpui::TestAppContext::single();
    let (one, ids, nimbra, cx, work, home) = launched_in_spaces(&mut app);
    // Work (the second Space) on its second account's Sent; Home (the first) on Starred.
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.spaces[1].id, work);
        assert_eq!(n.settings.active_space_id(), work);
    });
    switch(&nimbra, cx, &home);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    switch(&nimbra, cx, &work);
    nimbra.update(cx, |n, cx| {
        n.switch_account(ids[1].clone(), cx);
        n.select_mailbox(View::Sent, cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(
            (
                n.settings.active_space_id(),
                n.account_id.as_str(),
                n.mailbox
            ),
            (work.as_str(), ids[1].as_str(), View::Sent)
        );
    });
    // Quit: what quitting waits for is written down.
    nimbra.update(cx, |n, cx| n.finish_before_quit(cx));
    cx.run_until_parked();
    let place = crate::place::load().expect("where the window was");
    assert_eq!(place.account, ids[1]);
    assert_eq!(place.plain_view(), Some(View::Sent));
    assert_eq!(
        place.spaces.get(&home).and_then(|p| p.plain_view()),
        Some(View::Starred),
        "{place:?}"
    );
    drop(nimbra);

    // A fresh launch on the same data.
    let mut again = gpui::TestAppContext::single();
    let (nimbra, cx) = super::app_tests::window(&mut again);
    wait(cx, std::time::Duration::from_millis(500));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), work);
        assert_eq!(n.account_id, ids[1]);
        assert_eq!(n.mailbox, View::Sent);
    });
    // Home opens where it was left.
    switch(&nimbra, cx, &home);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[2]);
        assert_eq!(n.mailbox, View::Starred);
    });
    drop(one);
}

#[test]
fn the_key_hint_rests_at_the_bottom_and_never_over_the_content() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    in_an_empty_space(&nimbra, cx);
    let gap = crate::ui::to_screen(super::empty_space::KEYS_GAP);
    // Wide and short (the owner's case: the hint sat over Another address), then tall.
    for height in [560., 620., 1300.] {
        cx.simulate_resize(gpui::size(crate::ui::to_screen(1300.), px(height)));
        frames(cx, 3);
        let pane = cx.debug_bounds("empty-space-pane").expect("the pane");
        let content = cx.debug_bounds("empty-space-content").expect("the content");
        let keys = cx.debug_bounds("empty-space-keys").expect("the key hint");
        // The hint's box starts at or after the content's end, and its first `gap` is its
        // own padding: the keys are drawn at least that far under the last card.
        assert!(
            keys.top() >= content.bottom() - px(0.5),
            "{height}: {keys:?} over {content:?}"
        );
        assert!(keys.size.height > gap, "{height}: {keys:?}");
        if content.bottom() + keys.size.height < pane.bottom() - px(0.5) {
            // Room for both: the hint at the pane's bottom.
            assert!(
                (keys.bottom() - pane.bottom()).abs() < px(0.5),
                "{height}: {keys:?} not at the bottom of {pane:?}"
            );
        }
    }
}

/// Four accounts in two Spaces, each with a label on its server: Work's `w1` (shown, under
/// All inboxes) with Blocked and `w2` with Later, and Home's `h1` with Flights and `h2` with
/// Travel. The others' labels are in their stores, as an earlier run left them. Unless
/// `signed_in`, only the account shown signs in at launch (the others' sign-ins come late,
/// as the keychain answers). Their ids, and the Spaces' (Work, Home).
fn launched_with_kept_labels(
    app: &mut gpui::TestAppContext,
    signed_in: bool,
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
    String,
    String,
) {
    let named = [
        ("me@work.example", "w1", "Blocked"),
        ("team@work.example", "w2", "Later"),
        ("me@home.example", "h1", "Flights"),
        ("team@home.example", "h2", "Travel"),
    ];
    let mut servers = Vec::new();
    let mut labels = Vec::new();
    for (email, thread, label) in named {
        let server = server_with(email, thread);
        labels.push(mail::Client::create_label(&*server, label).expect("a label"));
        servers.push(server);
    }
    let spaces = RefCell::new((String::new(), String::new()));
    let (one, ids, nimbra, cx) = launched_after(app, &servers, |ids| {
        let mut settings = crate::settings::load();
        let work = settings.add_space("Home", "Work", None, None);
        let home = settings.spaces[0].id.clone();
        settings.set_account_space(&ids[0], &work);
        settings.set_account_space(&ids[1], &work);
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
        left_on_all_inboxes(&ids[0]);
        for (id, (label, (email, ..))) in ids.iter().zip(labels.iter().zip(named)).skip(1) {
            let store = crate::store::Store::open(id).expect("its store");
            let meta = nimbra_core::listing::Meta {
                account: email.to_string(),
                labels: vec![label.clone()],
                ..Default::default()
            };
            store.save("meta", &meta).expect("its meta");
        }
        if !signed_in {
            super::app_tests::forget_sign_ins_but(&ids[0]);
        }
        *spaces.borrow_mut() = (work, home);
    });
    let (work, home) = spaces.into_inner();
    (one, ids, nimbra, cx, work, home)
}

/// The labels the sidebar lists now.
fn sidebar_labels(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| n.sidebar_now().label_names)
}

#[test]
fn every_spaces_labels_are_known_from_launch_before_its_accounts_sign_in() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _, _) = launched_with_kept_labels(&mut app, false);
    nimbra.read_with(cx, |n, _| {
        assert!(n.others.is_empty(), "only the account shown signed in");
        let names =
            |id: &str| -> Vec<String> { n.labels_of(id).iter().map(|l| l.name.clone()).collect() };
        assert_eq!(names(&ids[1]), ["Later"]);
        assert_eq!(names(&ids[2]), ["Flights"]);
        assert_eq!(names(&ids[3]), ["Travel"]);
    });
    assert_eq!(sidebar_labels(&nimbra, cx), ["Blocked", "Later"]);
}

#[test]
fn a_space_shown_the_first_time_lists_all_its_labels_at_once_and_stays_put() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = launched_with_kept_labels(&mut app, true);
    // Short enough for the sidebar to scroll.
    cx.simulate_resize(gpui::size(px(1200.), px(420.)));
    frames(cx, 2);
    assert_eq!(sidebar_labels(&nimbra, cx), ["Blocked", "Later"]);
    let scroll = nimbra.read_with(cx, |n, _| n.sidebar_scroll.clone());
    assert!(scroll.max_offset().y > px(40.), "more rows than fit");
    scroll.set_offset(point(px(0.), px(-40.)));
    frames(cx, 1);
    // Home has never been shown, nor its accounts: its first frame is its All inboxes, with
    // both their labels.
    let first = nimbra.update(cx, |n, cx| {
        n.switch_space(&home, cx);
        assert!(n.every_mode(), "All inboxes from the first frame");
        n.sidebar_now().label_names
    });
    assert_eq!(nimbra.read_with(cx, |n, _| n.account_id.clone()), ids[2]);
    assert_eq!(first, ["Flights", "Travel"]);
    let home_scroll = nimbra.read_with(cx, |n, _| n.sidebar_scroll.clone());
    let at = home_scroll.offset();
    // Its store read, its labels listed and the slide over: nothing comes in, nothing moves.
    frames(cx, 30);
    assert_eq!(sidebar_labels(&nimbra, cx), first);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::ALL_INBOXES);
        for label in &n.every_labels {
            let key = crate::app::sidebar::every_label_key(label);
            assert_eq!(
                n.label_arriving(&key),
                None,
                "{} does not grow in",
                label.name
            );
        }
    });
    assert_eq!(home_scroll.offset(), at, "the sidebar stays put");
    // Back in Work: where its sidebar was scrolled to.
    switch(&nimbra, cx, &work);
    frames(cx, 30);
    assert_eq!(sidebar_labels(&nimbra, cx), ["Blocked", "Later"]);
    let scroll = nimbra.read_with(cx, |n, _| n.sidebar_scroll.clone());
    assert_eq!(scroll.offset().y, px(-40.));
}

#[test]
fn a_label_made_on_the_server_later_grows_into_the_sidebar() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("team@work.example", "w2"),
        server_with("me@home.example", "h1"),
    ];
    let work = servers[0].clone();
    mail::Client::create_label(&*work, "Blocked").expect("a label");
    let (_one, ids, nimbra, cx, ..) = launched_in_spaces_on(&mut app, &servers);
    // Its account, and its id there.
    let key = |name: &str| {
        let labels = mail::Client::labels(&*work).expect("its labels");
        let label = labels.into_iter().find(|l| l.name == name).expect(name);
        format!("{}\n{}", ids[0], label.id)
    };
    frames(cx, 2);
    assert_eq!(sidebar_labels(&nimbra, cx), ["Blocked"]);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(
            n.label_arriving(&key("Blocked")),
            None,
            "the first list is just there"
        );
    });
    // Made elsewhere, and listed at the next look.
    mail::Client::create_label(&*work, "Receipts").expect("a label");
    nimbra.update(cx, |n, cx| n.refresh_labels(true, cx));
    cx.run_until_parked();
    frames(cx, 1);
    assert_eq!(sidebar_labels(&nimbra, cx), ["Blocked", "Receipts"]);
    nimbra.read_with(cx, |n, _| {
        assert!(n.label_arriving(&key("Receipts")).is_some(), "it grows in");
        assert_eq!(n.label_arriving(&key("Blocked")), None);
    });
}

#[test]
fn the_keys_keep_the_sidebars_row_clear_of_its_fades_and_rest_it_at_its_ends() {
    use crate::ui::to_screen;
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, ..) = launched_with_kept_labels(&mut app, true);
    // As the owner's window: tall, with more labels than fit, the Space switcher under the
    // rows and the account's footer under it.
    nimbra.update(cx, |n, cx| {
        for i in 0..40 {
            n.every_labels.push(nimbra_core::listing::NamedLabel {
                name: format!("Label {i:02}"),
                ids: vec![(ids[0].clone(), format!("label-{i}"))],
            });
        }
        cx.notify();
    });
    cx.simulate_resize(gpui::size(px(994.), px(688.)));
    cx.simulate_scale_factor_change(1.6);
    // Past the new labels growing into their places.
    frames(cx, 2);
    std::thread::sleep(std::time::Duration::from_millis(800));
    frames(cx, 2);
    let scroll = nimbra.read_with(cx, |n, _| n.sidebar_scroll.clone());
    assert!(scroll.max_offset().y > px(200.), "more rows than fit");
    assert!(
        nimbra.read_with(cx, |n, _| n.band_shown()),
        "the switcher under the rows"
    );
    let near = px(0.5);
    // Where the search field rests with the sidebar at its top.
    assert_eq!(scroll.offset().y, px(0.));
    let first = cx.debug_bounds("sidebar-search").expect("the search field");
    nimbra.update(cx, |n, cx| n.focus_sidebar(cx));
    frames(cx, 1);
    let row = |n: &Nimbra| n.sidebar_now().rows()[n.sidebar_cursor].clone();
    let in_rows = |r: &SidebarRow| !matches!(r, SidebarRow::Settings | SidebarRow::Spaces);
    let ring = |cx: &mut gpui::VisualTestContext| {
        cx.debug_bounds("sidebar-cursor")
            .expect("the cursor's ring")
    };
    // After each step: the row whole, ring and all, clear of the fade at each end that
    // shows (anything past it), and never a sliver less than a fade deep past an end.
    let fade = px(SIDEBAR_FADE);
    let clear = |on: &SidebarRow, ring: gpui::Bounds<gpui::Pixels>| {
        let (view, at, max) = (scroll.bounds(), scroll.offset().y, scroll.max_offset().y);
        assert!(
            ring.top() >= view.top() && ring.bottom() <= view.bottom(),
            "{on:?} in view: {ring:?} in {view:?}"
        );
        if at < -near {
            assert!(-at >= fade - near, "{on:?}: a sliver past the top, {at:?}");
            assert!(
                ring.top() >= view.top() + fade - near,
                "{on:?} clear of the top fade: {ring:?} in {view:?} at {at:?}"
            );
        }
        if at > -max + near {
            assert!(
                max + at >= fade - near,
                "{on:?}: a sliver past the end, {at:?} of {max:?}"
            );
            assert!(
                ring.bottom() <= view.bottom() - fade + near,
                "{on:?} clear of the fade over the switcher: {ring:?} in {view:?} at {at:?}"
            );
        }
    };
    // ↓ to the last row, and on to the Space switcher.
    let mut last = None;
    loop {
        nimbra.update(cx, |n, cx| n.step(1, cx));
        frames(cx, 1);
        let on = nimbra.read_with(cx, |n, _| row(n));
        if !in_rows(&on) {
            // The switcher, under the rows: ringed as they are.
            assert_eq!(on, SidebarRow::Spaces);
            let ring = ring(cx);
            assert!(
                ring.top() >= scroll.bounds().bottom(),
                "on the switcher: {ring:?}"
            );
            break;
        }
        let at = ring(cx);
        clear(&on, at);
        last = Some((on, at));
    }
    // The last row: the sidebar at its end, the row where the last rests.
    let (on, at) = last.expect("rows to step through");
    let end = -scroll.max_offset().y;
    assert!(
        (scroll.offset().y - end).abs() < near,
        "at the end on {on:?}: {:?} of {end:?}",
        scroll.offset().y
    );
    let rest = scroll.bounds().bottom() - to_screen(SIDEBAR_END);
    assert!((at.bottom() - rest).abs() < near, "{on:?} at rest: {at:?}");
    // ↑ to the search field.
    let mut scrolled = 0;
    loop {
        let was = scroll.offset().y;
        nimbra.update(cx, |n, cx| n.step(-1, cx));
        frames(cx, 1);
        let on = nimbra.read_with(cx, |n, _| row(n));
        if on == SidebarRow::Search {
            break;
        }
        if !in_rows(&on) {
            continue;
        }
        clear(&on, ring(cx));
        if was != scroll.offset().y {
            scrolled += 1;
        }
    }
    assert!(scrolled > 5, "going up scrolls");
    assert_eq!(
        scroll.offset().y,
        px(0.),
        "all the way up on the search field"
    );
    let field = cx.debug_bounds("sidebar-search").expect("the search field");
    assert_eq!(field, first, "the field where it rests");
}

/// Rows in a scroll, the keys' cursor on one, revealed as the sidebar reveals its rows.
struct Revealing {
    scroll: gpui::ScrollHandle,
    armed: std::rc::Rc<std::cell::Cell<bool>>,
    cursor: usize,
}

impl gpui::Render for Revealing {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui::px;
        let rows = (0..40).map(|i| {
            let row = div().flex_none().h(px(30.));
            if i != self.cursor {
                return row;
            }
            row.relative()
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .debug_selector(|| "revealed".into()),
                )
                .child(super::sidebar::reveal(
                    self.scroll.clone(),
                    self.armed.clone(),
                    (SIDEBAR_FADE, SIDEBAR_FADE),
                ))
        });
        div().flex().flex_col().h(px(300.)).child(
            div()
                .id("rows")
                .track_scroll(&self.scroll)
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .children(rows),
        )
    }
}

#[test]
fn a_row_the_keys_reveal_is_drawn_where_it_is_scrolled_to_with_no_other_frame() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let scroll = gpui::ScrollHandle::new();
    let armed = std::rc::Rc::new(std::cell::Cell::new(false));
    let (view, cx) = app.add_window_view(|_, _| Revealing {
        scroll: scroll.clone(),
        armed: armed.clone(),
        cursor: 0,
    });
    cx.run_until_parked();
    let fade = px(SIDEBAR_FADE);
    for cursor in (1..40).chain((0..39).rev()) {
        view.update(cx, |v, cx| {
            v.cursor = cursor;
            v.armed.set(true);
            cx.notify();
        });
        // Only the frames the window asks for, as on a screen with nothing else moving.
        for _ in 0..10 {
            cx.run_until_parked();
            if cx.update(|window, cx| window.simulate_next_frame(cx)) == 0 {
                break;
            }
        }
        let ring = cx.debug_bounds("revealed").expect("the row");
        let (view, at, max) = (scroll.bounds(), scroll.offset().y, scroll.max_offset().y);
        assert!(
            ring.top() >= view.top() + if at < px(0.) { fade } else { px(0.) },
            "row {cursor} drawn clear of the top: {ring:?} in {view:?} at {at:?}"
        );
        assert!(
            ring.bottom() <= view.bottom() - if at > -max { fade } else { px(0.) },
            "row {cursor} drawn clear of the bottom: {ring:?} in {view:?} at {at:?}"
        );
    }
}

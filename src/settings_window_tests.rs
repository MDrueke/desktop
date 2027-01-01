//! The Settings window, driven as a user does from the keyboard (`settings_keys`): opened
//! with ⌘, from the app, its sections stepped through, its controls focused and pressed.

use super::*;
use crate::app::app_tests::{launched_with, sent, server_with, undo_time, wait, write_new};
use gpui::{VisualTestContext, WindowHandle};

/// ⌘, in the app's window: the Settings window.
fn open_settings(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<SettingsWindow> {
    cx.simulate_keystrokes("secondary-,");
    cx.run_until_parked();
    nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens")
}

/// Keys pressed in the Settings window.
fn keys(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, keys: &str) {
    cx.cx.simulate_keystrokes(settings.into(), keys);
    cx.run_until_parked();
}

/// The section shown.
fn section(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> SharedString {
    settings
        .read_with(cx, |settings, _| settings.tab.label())
        .expect("the Settings window is open")
}

/// The control `id` focused, as Tab would leave it, then `key` pressed and let go. GPUI
/// presses a focused control as Return or Space comes back up, and test keystrokes only
/// go down.
fn press(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    id: impl Into<gpui::ElementId>,
    key: &'static str,
) {
    settings
        .update(cx, |settings, window, cx| {
            let focus = settings.stops.handle(id, cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, key);
    release(settings, cx, key);
}

fn release(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, key: &'static str) {
    let up = gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// `key` repeating as it is held down (a key-down the system sends again and again).
fn hold(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, key: &'static str) {
    let down = gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
        is_held: true,
        prefer_character_input: false,
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyDown(down), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// ⌘F or Ctrl+F, then `query` typed in the search field.
fn search_for(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, query: &str) {
    keys(settings, cx, "secondary-f");
    cx.cx.simulate_input(settings.into(), query);
    cx.run_until_parked();
}

/// Whether the search field has the keyboard.
fn in_search(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> bool {
    settings
        .update(cx, |s, window, cx| {
            s.sidebar_search
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        })
        .expect("the Settings window is open")
}

/// Whether the sections have the keyboard.
fn in_sections(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> bool {
    settings
        .update(cx, |s, window, _| s.sidebar_focus.is_focused(window))
        .expect("the Settings window is open")
}

/// The settings saved on disk.
fn saved() -> crate::settings::Settings {
    crate::settings::flush();
    crate::settings::load()
}

#[test]
fn settings_open_on_the_sections_and_the_search_key_reaches_the_field() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // As before search: the sections have the keyboard, and ↓ and ↑ step through them.
    assert!(in_sections(settings, cx));
    keys(settings, cx, "down");
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    keys(settings, cx, "up");
    assert_eq!(section(settings, cx), Tab::General.label());
    search_for(settings, cx, "undo");
    assert!(in_search(settings, cx));
    settings
        .read_with(cx, |settings, cx| {
            assert_eq!(settings.sidebar_search.read(cx).text(), "undo");
        })
        .unwrap();
    // Escape clears the query and gives the sections the keyboard again.
    keys(settings, cx, "escape");
    assert!(in_sections(settings, cx));
    assert!(
        settings
            .read_with(cx, |s, cx| s.sidebar_search.read(cx).text().is_empty())
            .unwrap()
    );
    keys(settings, cx, "down");
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    // Shift-Tab from the sections reaches the field, Tab from it the sections.
    keys(settings, cx, "shift-tab");
    assert!(in_search(settings, cx));
    keys(settings, cx, "tab");
    assert!(in_sections(settings, cx));
    // From a control on the page too, the section staying.
    keys(settings, cx, "tab");
    assert!(!in_sections(settings, cx) && !in_search(settings, cx));
    keys(settings, cx, "secondary-f");
    assert!(in_search(settings, cx));
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    // Again in the field: its query selected, so typing replaces it.
    cx.cx.simulate_input(settings.into(), "zzz");
    search_for(settings, cx, "undo");
    settings
        .read_with(cx, |settings, cx| {
            assert_eq!(settings.sidebar_search.read(cx).text(), "undo");
        })
        .unwrap();
}

#[test]
fn the_search_key_waits_while_a_dialog_is_open_or_a_key_is_typed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, window, cx| {
            s.show(Tab::Shortcuts, None, cx);
            s.start_record("next", window, cx);
        })
        .unwrap();
    cx.run_until_parked();
    keys(settings, cx, "secondary-f");
    assert!(!in_search(settings, cx));
    settings
        .update(cx, |s, _, cx| {
            s.end_record(cx);
            s.confirm_reset_shortcuts = true;
            cx.notify();
        })
        .unwrap();
    cx.run_until_parked();
    keys(settings, cx, "secondary-f");
    assert!(!in_search(settings, cx));
}

#[test]
fn down_in_the_empty_field_goes_to_the_first_section() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "down down");
    assert_eq!(section(settings, cx), Tab::DRAWN[2].label());
    keys(settings, cx, "secondary-f down");
    assert!(in_sections(settings, cx));
    assert_eq!(section(settings, cx), Tab::General.label());
    // The arrows go on through the sections from there.
    keys(settings, cx, "down");
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    // And ↑ from the first section goes back up to the field, the section left as it is.
    keys(settings, cx, "up");
    assert_eq!(section(settings, cx), Tab::General.label());
    assert!(in_sections(settings, cx));
    keys(settings, cx, "up");
    assert!(in_search(settings, cx));
    assert_eq!(section(settings, cx), Tab::General.label());
}

#[test]
fn down_and_up_move_between_the_field_and_the_results() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let at = |cx: &mut VisualTestContext| settings.read_with(cx, |s, _| s.search_at).unwrap();
    search_for(settings, cx, "appearance");
    assert_eq!(at(cx), None);
    keys(settings, cx, "down");
    assert_eq!(at(cx), Some(0));
    keys(settings, cx, "down");
    assert_eq!(at(cx), Some(1));
    keys(settings, cx, "up up");
    assert_eq!(at(cx), None);
    // Still typing in the field, on its query.
    assert!(in_search(settings, cx));
    keys(settings, cx, "up");
    assert_eq!(at(cx), None);
    let count = settings
        .read_with(cx, |s, cx| s.available_hits(cx).len())
        .unwrap();
    for _ in 0..count + 2 {
        keys(settings, cx, "down");
    }
    assert_eq!(at(cx), Some(count - 1));
}

#[test]
fn sidebar_search_reveals_the_selected_control_without_changing_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let before = nimbra.read_with(cx, |n, _| n.settings.conversations);
    search_for(settings, cx, "appearance");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-result-conversations").is_some());
    assert_eq!(section(settings, cx), Tab::General.label());
    // Narrow the results to a control well below the top of the page.
    scx.simulate_input(" threads");
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    settle(&mut scx, 3);
    assert_eq!(section(settings, cx), Tab::Appearance.label());
    let row = scx.debug_bounds("conversations").unwrap();
    settings
        .update(cx, |s, window, cx| {
            assert!(s.sidebar_search.read(cx).text().is_empty());
            assert!(s.stops.handle("conversations", cx).is_focused(window));
            let view = s.stops.scroll.bounds();
            assert!(
                row.top() >= view.top() && row.bottom() <= view.bottom(),
                "{row:?} outside {view:?}"
            );
        })
        .unwrap();
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.settings.conversations),
        before
    );
}

#[test]
fn return_held_on_a_result_never_flips_the_switch_it_lands_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let before = nimbra.read_with(cx, |n, _| n.settings.conversations);
    search_for(settings, cx, "appearance threads");
    keys(settings, cx, "enter");
    settle(&mut scx, 2);
    // The key stays down: the system repeats it on the switch now focused, then lets go.
    for _ in 0..4 {
        hold(settings, cx, "enter");
    }
    release(settings, cx, "enter");
    settle(&mut scx, 2);
    settings
        .update(cx, |s, window, cx| {
            assert!(s.stops.handle("conversations", cx).is_focused(window));
        })
        .unwrap();
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.settings.conversations),
        before
    );
    // A fresh press is the person's own, and flips it.
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.settings.conversations),
        !before
    );
}

#[test]
fn the_search_clear_button_is_a_keyboard_stop() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    search_for(settings, cx, "dark");
    keys(settings, cx, "tab");
    settings
        .update(cx, |s, window, cx| {
            assert!(
                s.stops
                    .handle("settings-search-clear", cx)
                    .is_focused(window)
            );
        })
        .unwrap();
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert!(in_search(settings, cx));
    assert!(
        settings
            .read_with(cx, |s, cx| s.sidebar_search.read(cx).text().is_empty())
            .unwrap()
    );
}

#[test]
fn sidebar_search_clicks_clear_and_reveal_disabled_sound() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let sound = nimbra.update(cx, |n, _| {
        n.settings.notifications = false;
        n.settings.notify_sound
    });
    search_for(settings, cx, "zzzzzzz");
    keys(settings, cx, "enter");
    assert!(scx.debug_bounds("settings-search-empty").is_some());
    keys(settings, cx, "escape");
    assert_eq!(section(settings, cx), Tab::General.label());
    assert!(scx.debug_bounds("settings-search-empty").is_none());
    search_for(settings, cx, "threads");
    let clear = scx.debug_bounds("settings-search-clear").unwrap();
    scx.simulate_click(clear.center(), gpui::Modifiers::none());
    scx.simulate_input("audio");
    settle(&mut scx, 2);
    let result = scx.debug_bounds("settings-result-sound").unwrap();
    scx.simulate_click(result.center(), gpui::Modifiers::none());
    settle(&mut scx, 2);
    assert_eq!(section(settings, cx), Tab::Notifications.label());
    settings
        .update(cx, |s, window, cx| {
            assert!(s.stops.handle("sound", cx).is_focused(window));
        })
        .unwrap();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.settings.notifications);
        assert_eq!(n.settings.notify_sound, sound);
    });
}

#[test]
fn sidebar_search_reveals_the_preview_parent_even_when_the_switch_is_hidden() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    for (density, own_line) in [
        (Density::Compact, false),
        (Density::Default, false),
        (Density::Default, true),
    ] {
        nimbra.update(cx, |n, cx| {
            n.look.density = density;
            n.settings.subject_own_line = own_line;
            cx.notify();
        });
        let field = scx.debug_bounds("settings-search").unwrap();
        scx.simulate_click(field.center(), gpui::Modifiers::none());
        scx.simulate_input("preview");
        keys(settings, cx, "enter");
        settle(&mut scx, 2);
        settings
            .update(cx, |s, window, cx| {
                assert!(s.stops.handle(("density", 0usize), cx).is_focused(window));
            })
            .unwrap();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.look.density, density);
            assert_eq!(n.settings.subject_own_line, own_line);
        });
    }
}

#[test]
fn sidebar_search_omits_unavailable_settings_before_opening_their_section() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    search_for(settings, cx, "appearance");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-result-account-colors").is_none());
    assert!(
        scx.debug_bounds("settings-result-unread-stand-out")
            .is_some()
    );
    keys(settings, cx, "escape");
    search_for(settings, cx, "remote images");
    keys(settings, cx, "enter");
    settle(&mut scx, 2);
    assert_eq!(section(settings, cx), Tab::Reading.label());
    settings
        .update(cx, |s, window, cx| {
            assert!(s.stops.handle("images", cx).is_focused(window));
        })
        .unwrap();
}

#[test]
fn sidebar_search_tracks_sender_name_and_signature_availability() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    search_for(settings, cx, "composing");
    let mut check = |name: bool, signatures: bool| {
        settle(&mut scx, 2);
        assert_eq!(
            scx.debug_bounds("settings-result-sender-name").is_some(),
            name
        );
        assert_eq!(
            scx.debug_bounds("settings-result-signatures-by-address")
                .is_some(),
            signatures
        );
    };
    check(true, false);
    // Keep the same query as the account changes from IMAP to Gmail.
    nimbra.update(cx, |n, cx| {
        let account = &mut n.settings.accounts[0];
        account.servers = None;
        account.own.gmail_signature = "Best wishes".into();
        cx.notify();
    });
    check(false, true);
    nimbra.update(cx, |n, cx| {
        n.settings
            .import_gmail_signature(&ids[0], "me@work.example", "Best wishes")
            .unwrap();
        cx.notify();
    });
    check(false, false);
    nimbra.update(cx, |n, cx| {
        n.settings.accounts[0].aliases.push(crate::settings::Alias {
            address: "alias@work.example".into(),
            ..Default::default()
        });
        cx.notify();
    });
    check(false, true);
}

#[test]
fn sidebar_search_reaches_shortcuts_hidden_by_a_previous_filter() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    settings
        .update(cx, |s, _, cx| {
            s.sc_search
                .update(cx, |input, cx| input.set("unmatched".into(), 0, cx));
        })
        .unwrap();
    search_for(settings, cx, "next conversation");
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    settle(&mut scx, 2);
    settings
        .update(cx, |s, window, cx| {
            assert!(s.tab == Tab::Shortcuts);
            assert!(s.sc_search.read(cx).text().is_empty());
            assert!(s.stops.handle(keys_stop("next"), cx).is_focused(window));
            assert!(s.stops.revealed());
            assert!(s.record.is_none());
        })
        .unwrap();
}

#[test]
fn sidebar_search_leaves_an_account_page_and_skips_disabled_accounts() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(
        &mut app,
        &[
            server_with("me@work.example", "w1"),
            server_with("me@home.example", "h1"),
        ],
    );
    nimbra.update(cx, |n, _| {
        n.settings.off_accounts.insert(ids[0].clone());
    });
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    settings
        .update(cx, |s, _, cx| {
            s.show(Tab::Accounts, None, cx);
            s.open_account_page(Some(ids[1].clone()));
        })
        .unwrap();
    settle(&mut scx, 2);
    for (query, target) in [
        ("nickname", "edit-account"),
        ("choose a picture", "account-photo"),
    ] {
        let field = scx.debug_bounds("settings-search").unwrap();
        scx.simulate_click(field.center(), gpui::Modifiers::none());
        scx.simulate_input(query);
        keys(settings, cx, "enter");
        settle(&mut scx, 2);
        settings
            .update(cx, |s, window, cx| {
                assert!(s.editing_account.is_none());
                assert!(
                    s.stops.handle((target, 1usize), cx).is_focused(window),
                    "{query}"
                );
                assert!(s.stops.revealed());
            })
            .unwrap();
    }
}

/// A Settings with much to show: three accounts in two Spaces (the one shown Microsoft,
/// one with an alias, one Gmail), notifications and the badge on. Its accounts' ids.
fn rich_settings(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let (one, ids, nimbra, cx, _, _) = crate::app::spaces_tests::launched_in_spaces(app);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        n.settings.notifications = true;
        n.settings.dock_badge = true;
        let account = |n: &mut Nimbra, id: &String| {
            n.settings
                .accounts
                .iter()
                .position(|a| &a.id == id)
                .unwrap()
        };
        let alias = account(n, &ids[1]);
        n.settings.accounts[alias]
            .aliases
            .push(crate::settings::Alias {
                address: "alias@work.example".into(),
                ..Default::default()
            });
        // Signed in with Google: no servers of its own.
        let gmail = account(n, &ids[2]);
        n.settings.accounts[gmail].servers = None;
        // A muted label, under Notify about.
        n.labels.push(muted_label());
        let shown = n.account_id.clone();
        n.settings.mute_label(&shown, "Label_news", true);
        cx.notify();
    });
    cx.run_until_parked();
    (one, ids, nimbra, cx)
}

fn muted_label() -> nimbra_core::mail::Label {
    serde_json::from_str(r#"{"id":"Label_news","name":"News"}"#).expect("a label")
}

/// Every search entry available now chosen in turn: its page shown, its control focused
/// and drawn there. The ids of the entries that weren't available.
fn sweep_search_destinations(
    settings: WindowHandle<SettingsWindow>,
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> std::collections::BTreeSet<&'static str> {
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let mut skipped = std::collections::BTreeSet::new();
    for tab in Tab::DRAWN {
        for entry in settings_metadata::all().filter(|s| s.tab == tab) {
            if !nimbra.read_with(cx, |n, _| entry.is_available(n)) {
                skipped.insert(entry.id);
                continue;
            }
            settings
                .update(cx, |s, _, cx| s.choose_result(entry, false, cx))
                .unwrap();
            settle(&mut scx, 2);
            settings
                .update(cx, |s, window, cx| {
                    assert!(s.tab == tab, "wrong page for {}", entry.id);
                    assert!(
                        s.stops
                            .handle(entry.target(s.owner.read(cx)), cx)
                            .is_focused(window),
                        "no focus for {}",
                        entry.id
                    );
                    // A focus handle can exist even when no control was drawn for it.
                    assert!(s.stops.revealed(), "missing search target for {}", entry.id);
                })
                .unwrap();
        }
    }
    skipped
}

#[test]
fn every_available_search_destination_has_a_control_on_its_page() {
    let plain = {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(
            &mut app,
            &[
                server_with("me@work.example", "w1"),
                server_with("me@home.example", "h1"),
            ],
        );
        let settings = open_settings(&nimbra, cx);
        sweep_search_destinations(settings, &nimbra, cx)
    };
    // Gmail-only, alias, Microsoft and Spaces entries too.
    let rich = {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = rich_settings(&mut app);
        let settings = open_settings(&nimbra, cx);
        sweep_search_destinations(settings, &nimbra, cx)
    };
    let never: Vec<_> = plain.intersection(&rich).collect();
    // Entries that need a state neither fixture has (another system, an assistant
    // connected, a key typed): listed, so a change to them shows in the test's output.
    eprintln!("search entries no fixture reaches: {never:?}");
    for id in [
        "mailbox-trash",
        "mailbox-archive",
        "badge-spaces",
        "mute-spaces",
    ] {
        assert!(!rich.contains(id), "{id} is reached in the rich fixture");
    }
}

#[test]
fn every_titled_row_drawn_is_in_search() {
    use crate::i18n::{self, Os};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = rich_settings(&mut app);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    settle(&mut scx, 2);
    let mut drawn = std::collections::BTreeSet::new();
    let mut look =
        |scx: &mut VisualTestContext,
         go: &dyn Fn(&mut SettingsWindow, &mut Context<SettingsWindow>)| {
            settings
                .update(scx, |s, _, cx| {
                    go(s, cx);
                    cx.notify();
                })
                .unwrap();
            settle(scx, 3);
            drawn.extend(take_drawn_titles());
        };
    // Every section, every account's page, and the pages under a section.
    for tab in Tab::DRAWN {
        look(&mut scx, &|s, cx| s.show(tab, None, cx));
    }
    for id in &ids {
        look(&mut scx, &|s, cx| {
            s.show(Tab::Accounts, None, cx);
            s.open_account_page(Some(id.clone()));
        });
    }
    look(&mut scx, &|s, cx| {
        s.show(Tab::Privacy, None, cx);
        s.blocked_page = true;
    });
    look(&mut scx, &|s, cx| {
        s.show(Tab::Appearance, None, cx);
        s.open_color_rules(cx);
    });
    look(&mut scx, &|s, cx| {
        s.show(Tab::Assistants, None, cx);
        s.activity_page = true;
    });
    look(&mut scx, &|s, cx| {
        s.show(Tab::Shortcuts, None, cx);
        s.open_quick(None, cx);
    });
    // Titles drawn that are no setting of their own.
    const NOT_SEARCHABLE: &[&str] = &[
        // Gmail's one mailbox behavior: found by the plural, which starts with it.
        "settings-mailbox-behavior",
        // Groups whose every row is in search, by the group's own word too.
        "settings-backup",
        "settings-smime",
        "settings-openpgp",
        // Privacy's Contacts (on a Mac only): its one row, Apple Contacts, has its word.
        "settings-contacts",
        // The account's own address in Addresses and Signatures: an item of their lists.
        "settings-addresses-account",
        // Files on this computer's one row, drawn once the assistants' settings are read:
        // found through its group, whose words are its words too.
        "settings-assistants-files-label",
        // Clear activity is on Assistants' activity page, which search doesn't open; the
        // page's link is found.
        "settings-assistants-clear",
        // Explanations beside the controls, no setting of their own.
        "settings-ai-facts",
        "settings-assistants-facts",
        // Sizes of the mail kept here, shown beside Keep mail.
        "settings-mail-here",
        "settings-account-storage-here",
        // What an empty list says in place of its items.
        "settings-assistants-loading",
        "settings-assistants-no-activity",
        "settings-blocked-none",
        "settings-filters-none",
        "settings-smart-none",
        "settings-images-from-none",
        "settings-signature-none",
        // The same words as list items drawn as titles: Gmail's All Mail among an
        // account's folders, "Done" among the swipe actions and the views, and "Reading"
        // among Shortcuts' groups (each section is found by its name anyway).
        "settings-mailbox-all-mail",
        "settings-custom-done",
        "settings-tab-reading",
    ];
    let language = i18n::language();
    let text = |key: &str| i18n::lookup_in(language, key).map(|text| text.to_string());
    let registered: std::collections::BTreeSet<String> = settings_metadata::all()
        .filter_map(|setting| text(setting.label))
        .collect();
    let allowed: std::collections::BTreeSet<String> = NOT_SEARCHABLE
        .iter()
        .map(|key| text(key).unwrap_or_else(|| panic!("no message {key}")))
        .collect();
    let mut missing = Vec::new();
    for (key, variables) in i18n::tests::entries(language, Os::CURRENT) {
        // Settings' own messages: other ones drawn as a title are a list's items (the
        // views, the swipe actions). A title with a name or a count in it is no fixed text.
        if !key.starts_with("settings-") || variables.iter().any(|v| v != "os") {
            continue;
        }
        if let Some(title) = text(&key)
            && drawn.contains(&title)
            && !registered.contains(&title)
            && !allowed.contains(&title)
        {
            missing.push(key);
        }
    }
    assert!(
        missing.is_empty(),
        "drawn as a title but not in search (declare them with setting!): {missing:#?}"
    );
    // The check sees the pages: plain titles from an account's page were drawn (an IMAP
    // account's mailbox behaviors, Gmail's one).
    for key in [
        "settings-mailbox-trash",
        "settings-mailbox-behavior",
        "settings-account-avatar-color",
    ] {
        assert!(drawn.contains(&text(key).unwrap()), "{key} was not drawn");
    }
}

#[test]
fn narrowing_settings_focuses_the_account_pages_back_link() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(crate::ui::to_screen(480.), gpui::px(620.)));
    settle(&mut scx, 2);
    settings
        .update(cx, |s, window, cx| {
            assert!(s.editing_account.is_some());
            assert!(s.stops.handle("settings-back", cx).is_focused(window));
            assert!(s.stops.revealed());
        })
        .unwrap();
    // The first Return goes back to Accounts, the next to the section list.
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert!(
        settings
            .read_with(cx, |s, _| s.editing_account.is_none())
            .unwrap()
    );
    assert!(scx.debug_bounds("settings-search").is_none());
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert!(scx.debug_bounds("settings-search").is_some());
}

#[test]
fn narrowing_settings_with_focus_in_the_page_never_returns_to_hidden_search() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    search_for(settings, cx, "dark");
    // Past the field's clear button, into the page.
    keys(settings, cx, "tab tab");
    scx.simulate_resize(gpui::size(crate::ui::to_screen(480.), gpui::px(620.)));
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-search").is_none());
    keys(settings, cx, "escape");
    assert!(scx.debug_bounds("settings-search").is_some());
    assert!(scx.debug_bounds("settings-result-dark-emails").is_none());
}

#[test]
fn narrowing_settings_keeps_the_active_search_visible() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "tab");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let field = scx.debug_bounds("settings-search").unwrap();
    // Click the padding beside the icon, outside the text itself.
    scx.simulate_click(
        gpui::point(field.left() + gpui::px(8.), field.center().y),
        gpui::Modifiers::none(),
    );
    scx.simulate_input("da");
    scx.simulate_resize(gpui::size(crate::ui::to_screen(480.), gpui::px(620.)));
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-search").is_some());
    scx.simulate_input("rk");
    keys(settings, cx, "enter");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-search").is_none());
    assert!(scx.debug_bounds("dark-emails").is_some());
    keys(settings, cx, "escape");
    assert!(scx.debug_bounds("settings-search").is_some());
}

#[test]
fn every_section_opens_in_turn() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut seen = vec![section(settings, cx)];
    // The next page's key on each system (`settings_keys.rs`).
    let next = if cfg!(target_os = "macos") {
        "cmd-]"
    } else {
        "ctrl-tab"
    };
    for _ in 1..Tab::DRAWN.len() {
        keys(settings, cx, next);
        seen.push(section(settings, cx));
    }
    // In the order they are drawn: Spaces after Accounts.
    let drawn: Vec<SharedString> = Tab::DRAWN.iter().map(|tab| tab.label()).collect();
    assert_eq!(seen, drawn);
    // Every section drawn once, and ⌘1 to ⌘9 keep the sections they had (Spaces is 11th).
    let mut sorted_drawn: Vec<_> = Tab::DRAWN.iter().map(|tab| tab.label()).collect();
    let mut sorted_all: Vec<_> = Tab::ALL.iter().map(|tab| tab.label()).collect();
    sorted_drawn.sort();
    sorted_all.sort();
    assert_eq!(sorted_drawn, sorted_all);
    assert_eq!(Tab::ALL.iter().position(|t| *t == Tab::Spaces), Some(10));
}

#[test]
fn registered_appearance_switches_keep_their_actions() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-3");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let (dark, conversations, preview) = nimbra.read_with(cx, |n, _| {
        (
            n.settings.dark_emails,
            n.settings.conversations,
            n.look.two_line_preview,
        )
    });
    for (density, own_line, visible) in [
        (Density::Compact, true, false),
        (Density::Default, false, false),
        (Density::Default, true, true),
    ] {
        nimbra.update(cx, |n, cx| {
            n.look.density = density;
            n.settings.subject_own_line = own_line;
            cx.notify();
        });
        settle(&mut scx, 2);
        assert_eq!(scx.debug_bounds("two-line-preview").is_some(), visible);
    }
    for id in ["dark-emails", "two-line-preview", "conversations"] {
        assert!(scx.debug_bounds(id).is_some(), "{id}");
        press(settings, cx, id, "space");
    }
    let stored = saved();
    assert_eq!(stored.dark_emails, !dark);
    assert_eq!(stored.conversations, !conversations);
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.look.two_line_preview),
        !preview
    );
}

#[test]
fn sound_row_stays_visible_but_inert_with_notifications_off() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-6");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let sound = nimbra.read_with(cx, |n, _| n.settings.notify_sound);
    for enabled in [true, false] {
        nimbra.update(cx, |n, cx| {
            n.settings.notifications = enabled;
            cx.notify();
        });
        settle(&mut scx, 2);
        assert!(scx.debug_bounds("sound").is_some());
        press(settings, cx, "sound", "space");
        assert_eq!(nimbra.read_with(cx, |n, _| n.settings.notify_sound), !sound);
    }
}

#[test]
fn a_choice_moved_with_the_arrow_keys_is_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let every = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.check_every);
    assert_eq!(every(cx), 30);
    let settings = open_settings(&nimbra, cx);
    // General › Check for new mail every: from 30 seconds to the next option, a minute.
    press(settings, cx, "every", "right");
    assert_eq!((every(cx), saved().check_every), (60, 60));
}

#[test]
fn a_note_colour_is_picked_with_the_arrow_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Appearance;
            cx.notify();
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let color = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.look.note_color);
    assert_eq!(color(cx), None, "yellow");
    press(settings, cx, "note-color", "right");
    let next = color(cx);
    assert!(next.is_some());
    press(settings, cx, "note-color", "left");
    assert_eq!(color(cx), None);
}

#[test]
fn with_the_attachment_reminder_off_a_message_that_mentions_one_is_sent() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let settings = open_settings(&nimbra, cx);
    // Composing › Remind me of attachments: off, with Space.
    keys(settings, cx, "secondary-5");
    assert_eq!(section(settings, cx), Tab::Composing.label());
    press(settings, cx, "attachment-reminder", "space");
    let on = nimbra.read_with(cx, |nimbra, _| nimbra.settings.attachment_reminder);
    assert_eq!((on, saved().attachment_reminder), (false, false));
    // Back in the app's window, a message that says it has a file, without one.
    cx.update(|window, _| window.activate_window());
    write_new(cx, "mira@example.com", "Lunch", "The menu is attached");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(
        sent(&work),
        [(
            "mira@example.com".to_string(),
            "Lunch".to_string(),
            "The menu is attached".to_string()
        )]
    );
}

/// What Settings › General › Backup says under its buttons.
fn backup_note(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> Option<String> {
    settings
        .read_with(cx, |settings, _| {
            settings.backup_note.as_ref().map(|n| n.to_string())
        })
        .expect("the Settings window is open")
}

#[test]
fn a_backup_exported_and_imported_brings_the_settings_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let every = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.check_every);
    let settings = open_settings(&nimbra, cx);
    let file = crate::folders::data()
        .expect("the tests' folder")
        .join(nimbra_core::backup::FILE_NAME);
    // Export…, saved where the Save dialog says.
    press(settings, cx, "backup-export", "space");
    let saved_to = file.clone();
    cx.simulate_new_path_selection(move |_| Some(saved_to));
    cx.run_until_parked();
    assert!(file.exists());
    assert_eq!(
        backup_note(settings, cx),
        Some(
            t!(
                "settings-backup-saved",
                name = nimbra_core::backup::FILE_NAME
            )
            .to_string()
        )
    );
    // Settings changed since, the tray's among them (#890).
    press(settings, cx, "every", "right");
    assert_eq!(every(cx), 60);
    crate::tray::set_kept_in_tray(false);
    // Import…, the file picked in the Open dialog, and Return in "Replace your settings?".
    press(settings, cx, "backup-import", "space");
    let picked = file.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    let asked = settings
        .read_with(cx, |settings, _| settings.confirm_import.is_some())
        .expect("the Settings window is open");
    assert!(asked, "the import asks first");
    keys(settings, cx, "enter");
    assert_eq!((every(cx), saved().check_every), (30, 30));
    assert!(crate::tray::kept_in_tray(), "the tray's setting comes back");
    assert!(
        backup_note(settings, cx).is_some(),
        "it says what was imported"
    );
}

#[test]
fn a_key_typed_for_a_shortcut_works_in_the_app() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // Shortcuts › Mark done: its keys pressed, then Y typed, which waits a moment for a
    // second key (G then I is one key) before it is taken.
    keys(settings, cx, "secondary-9");
    assert_eq!(section(settings, cx), Tab::Shortcuts.label());
    press(settings, cx, "sc-keys-mark-done", "space");
    keys(settings, cx, "y");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(
        crate::shortcuts::current().get("mark-done").cloned(),
        Some(vec!["y".to_string()])
    );
    // In the app's window, Y marks the open thread done, and E no longer does.
    cx.update(|window, _| window.activate_window());
    crate::app::app_tests::open_the_top(cx);
    let rows = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.visible().len());
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(cx), 1);
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(rows(cx), 0);
}

#[test]
fn leaving_settings_while_a_key_is_being_typed_gives_the_app_its_keys_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // In front, as it is once opened.
    cx.cx
        .update_window(settings.into(), |_, window, _| window.activate_window())
        .expect("the Settings window is open");
    cx.run_until_parked();
    // Shortcuts › Mark done: its keys pressed, waiting for a key to be typed.
    keys(settings, cx, "secondary-9");
    press(settings, cx, "sc-keys-mark-done", "space");
    let typing = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |settings, _| settings.record.is_some())
            .expect("the Settings window is open")
    };
    assert!(typing(cx));
    // The app's window clicked instead: no key is typed, and E marks the open thread done.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(
        !typing(cx),
        "typing a key ended as Settings went to the back"
    );
    crate::app::app_tests::open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.visible().len()), 0);
}

/// Composing, with a new signature for the account holding `html`.
fn a_signature(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    html: &str,
) -> String {
    keys(settings, cx, "secondary-5");
    let html = html.to_string();
    settings
        .update(cx, |settings, _, cx| {
            settings.new_signature(cx);
            let id = settings.sig_editing(cx).expect("a signature").id;
            settings.change_signature(&id, cx, |s| s.html = html);
            id
        })
        .expect("the Settings window is open")
}

/// Signature `id` as saved.
fn signature_html(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str) -> String {
    nimbra.read_with(cx, |n, _| {
        n.settings
            .signature(id)
            .expect("the signature")
            .html
            .clone()
    })
}

#[test]
fn a_picture_added_to_a_table_signature_goes_into_it_and_no_other() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let table = "<table><tbody><tr><td>Mira</td><td>riangle.com</td></tr></tbody></table>";
    let id = a_signature(settings, cx, table);
    let logo = crate::folders::cache().expect("a folder").join("logo.png");
    std::fs::create_dir_all(logo.parent().expect("a folder")).expect("the folder is made");
    image::RgbaImage::from_pixel(60, 40, image::Rgba([120, 80, 230, 255]))
        .save(&logo)
        .expect("the logo is written");
    settings
        .update(cx, |settings, _, cx| {
            settings.sig_mode = SigMode::Html;
            let sources = vec![settings_signature_picture::Source::File(logo)];
            settings.add_signature_pictures(id.clone(), sources, None, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let html = signature_html(&nimbra, cx, &id);
    assert_eq!(crate::signature::pictures(&html).len(), 1, "{html}");
    assert!(html.ends_with(table), "{html}");
    let (mode, waiting) = settings
        .read_with(cx, |s, _| (s.sig_mode, s.sig_pending_pictures.len()))
        .expect("the Settings window is open");
    assert_eq!((mode, waiting), (SigMode::Html, 0));
}

#[test]
fn a_signature_from_writing_help_takes_the_old_ones_place_and_undo_brings_it_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let old = "<div><b>Mira</b></div>";
    let id = a_signature(settings, cx, old);
    // What the model wrote, as `prompt::signature_html` leaves it: a table, which the Text
    // editor can't hold, so it shows in the Preview.
    let made = "<table><tbody><tr><td>Mira Kovač</td><td>riangle.com</td></tr></tbody></table>";
    settings
        .update(cx, |settings, _, cx| {
            let signature = settings.sig_editing(cx).expect("a signature");
            settings.open_sig_ai(signature, cx);
            settings.sig_ai_apply(&id, made.to_string(), "two columns".to_string(), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert_eq!(signature_html(&nimbra, cx, &id), made);
    let (open, mode, undo) = settings
        .read_with(cx, |s, _| {
            (s.sig_ai.is_some(), s.sig_mode, s.sig_ai_can_undo(&id))
        })
        .expect("the Settings window is open");
    assert_eq!((open, mode, undo), (false, SigMode::Preview, true));
    // Undo, from the keyboard: the one before, back in the Text editor.
    press(settings, cx, "sig-ai-undo", "space");
    assert_eq!(signature_html(&nimbra, cx, &id), old);
    let (mode, undo) = settings
        .read_with(cx, |s, _| (s.sig_mode, s.sig_ai_can_undo(&id)))
        .expect("the Settings window is open");
    assert_eq!((mode, undo), (SigMode::Text, false));
}

#[test]
fn a_signature_edited_by_hand_after_writing_help_keeps_the_edit() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let id = a_signature(settings, cx, "<div>Mira</div>");
    settings
        .update(cx, |settings, _, cx| {
            settings.sig_ai_apply(
                &id,
                "<div>Mira Kovač</div>".to_string(),
                "full name".to_string(),
                cx,
            );
            // Then changed in the HTML editor: Undo would lose that, so it goes.
            settings.sig_ai_edited(&id);
        })
        .expect("the Settings window is open");
    let undo = settings
        .read_with(cx, |s, _| s.sig_ai_can_undo(&id))
        .expect("the Settings window is open");
    assert!(!undo);
}

#[test]
fn escape_closes_writing_help_and_stops_what_it_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    a_signature(settings, cx, "<div>Mira</div>");
    let cancel = crate::ai::model::Cancel::new();
    let asked = cancel.clone();
    settings
        .update(cx, move |settings, _, cx| {
            let signature = settings.sig_editing(cx).expect("a signature");
            settings.open_sig_ai(signature, cx);
            // As if asked: the request on its way.
            if let Some(chat) = &mut settings.sig_ai {
                chat.state =
                    settings_signature_ai::SigAiState::Running(crate::ai::StopOnDrop(asked));
            }
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "escape");
    let open = settings
        .read_with(cx, |s, _| s.sig_ai.is_some())
        .expect("the Settings window is open");
    assert!(!open, "Escape closes the chat, not the window");
    assert!(cancel.is_cancelled());
    assert!(nimbra.read_with(cx, |n, _| n.settings_window.is_some()));
}

#[test]
fn return_with_nothing_asked_asks_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    a_signature(settings, cx, "<div>Mira</div>");
    settings
        .update(cx, |settings, _, cx| {
            let signature = settings.sig_editing(cx).expect("a signature");
            settings.open_sig_ai(signature, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "space space enter");
    let asking = settings
        .read_with(cx, |s, _| {
            s.sig_ai
                .as_ref()
                .is_some_and(|chat| matches!(chat.state, settings_signature_ai::SigAiState::Asking))
        })
        .expect("the Settings window is open");
    assert!(asking);
}

#[test]
fn a_signature_asked_for_streams_in_cleaned_and_takes_the_old_ones_place() {
    // The model's answer, with what no signature keeps: a script and an onclick.
    let answer = "Here it is:\n```html\n<table role=\"presentation\"><tr><td><b>Mira Kovač</b><script>alert(1)</script></td><td><a href=\"https://riangle.com\" onclick=\"steal()\">riangle.com</a></td></tr></table>\n```";
    let server = crate::ai::loopback::Loopback::start(move |_| {
        crate::ai::loopback::Answer::Stream(
            answer.split_inclusive(' ').map(str::to_string).collect(),
        )
    });
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let _ai = crate::ai::loopback::LocalAi::on(&server);
    let settings = open_settings(&nimbra, cx);
    let old = "<div><b>Mira</b></div>";
    let id = a_signature(settings, cx, old);
    // The toolbar's sparkles, from the keyboard, then what the user wants and Return.
    press(settings, cx, "sig-ai-open", "space");
    keys(settings, cx, "t w o space c o l u m n s enter");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while signature_html(&nimbra, cx, &id) == old {
        assert!(
            std::time::Instant::now() < deadline,
            "the signature never came"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.run_until_parked();
    }
    let html = signature_html(&nimbra, cx, &id);
    assert!(
        html.contains("Mira Kovač") && html.contains("https://riangle.com"),
        "{html}"
    );
    assert!(
        !html.contains("script") && !html.contains("onclick") && !html.contains("```"),
        "{html}"
    );
    let asked = &server.asked()[0].body;
    assert!(
        asked.contains("two columns") && asked.contains("<b>Mira</b>"),
        "{asked}"
    );
    // The chat closed on the new signature, and remembers the ask for the next one.
    let (open, undo) = settings
        .read_with(cx, |s, _| (s.sig_ai.is_some(), s.sig_ai_can_undo(&id)))
        .expect("the Settings window is open");
    assert_eq!((open, undo), (false, true));
}

/// Settings › Accounts on the page of the account shown, drawn.
fn account_page(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<SettingsWindow> {
    let id = nimbra.read_with(cx, |n, _| n.account_id.clone());
    nimbra.update(cx, |n, cx| n.open_account_page(id, cx));
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens");
    settings
        .update(cx, |_, _, cx| cx.notify())
        .expect("the Settings window is open");
    cx.run_until_parked();
    settings
}

/// A company site for `use_site_icon`: its icon, none, or no answer; and what was asked.
struct Site {
    icon: std::sync::Mutex<Result<Option<Vec<u8>>, ()>>,
    asked: std::sync::Mutex<Vec<(Vec<nimbra_core::avatars::Source>, String)>>,
}

impl crate::app::pictures::Lookup for Site {
    fn stored(
        &self,
        _: &[nimbra_core::avatars::Source],
        _: &nimbra_core::avatars::AvatarRequest,
    ) -> Option<nimbra_core::avatars::Picture> {
        None
    }

    fn fetch(
        &self,
        sources: &[nimbra_core::avatars::Source],
        request: &nimbra_core::avatars::AvatarRequest,
    ) -> anyhow::Result<Option<nimbra_core::avatars::Picture>> {
        let asked = (sources.to_vec(), request.address.clone());
        self.asked.lock().unwrap().push(asked);
        let icon = self.icon.lock().unwrap().clone();
        let icon = icon.map_err(|()| anyhow::anyhow!("offline"))?;
        Ok(icon.map(|bytes| nimbra_core::avatars::Picture {
            bytes,
            kind: nimbra_core::rich::ImageKind::Png,
            source: nimbra_core::avatars::Source::Website,
        }))
    }

    fn clear(&self) {}
}

/// A picture of one color, as a PNG file.
fn png(color: [u8; 4]) -> Vec<u8> {
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(64, 64, image::Rgba(color)))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}

#[test]
fn an_account_takes_its_company_sites_icon_only_once_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@mail.shop.com", "w1")]);
    let site = std::sync::Arc::new(Site {
        icon: std::sync::Mutex::new(Err(())),
        asked: Default::default(),
    });
    let id = nimbra.update(cx, |n, _| {
        n.pictures = crate::app::pictures::Pictures::new(site.clone(), None);
        n.account_id.clone()
    });
    let settings = account_page(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let press = |scx: &mut VisualTestContext| {
        settings
            .update(scx, |s, window, cx| {
                s.stops.handle("account-site-icon", cx).focus(window, cx);
            })
            .unwrap();
        settle(scx, 1);
        keys(settings, scx, "enter");
        release(settings, scx, "enter");
        settle(scx, 3);
    };
    settle(&mut scx, 2);
    let asked = || {
        let asked = site.asked.lock().unwrap().clone();
        let website = nimbra_core::avatars::Source::Website;
        asked.iter().filter(|(from, _)| *from == [website]).count()
    };
    assert_eq!(asked(), 0, "opening the page asks nothing");

    // No answer, then no icon: each is said, naming the site, and the button works again.
    press(&mut scx);
    let said = |scx: &mut VisualTestContext| {
        nimbra.read_with(scx, |n, _| {
            assert!(!n.asks_site_icon(&id));
            assert!(!n.chosen_photos.contains(&id));
            n.picture_error.clone().expect("said").1.to_string()
        })
    };
    assert_eq!(
        said(&mut scx),
        t!("accounts-site-not-reached", site = "shop.com")
    );
    *site.icon.lock().unwrap() = Ok(None);
    press(&mut scx);
    assert_eq!(
        said(&mut scx),
        t!("accounts-site-no-icon", site = "shop.com")
    );

    // A see-through icon: kept as the account's own picture, laid onto white.
    *site.icon.lock().unwrap() = Ok(Some(png([0; 4])));
    press(&mut scx);
    assert_eq!(asked(), 3);
    let store = nimbra.read_with(&scx, |n, _| {
        assert!(n.picture_error.is_none());
        assert!(n.chosen_photos.contains(&id) && n.photos.contains_key(&id));
        n.store_of(&id).expect("a store")
    });
    let (_, kept) = nimbra_core::accounts::chosen_photo(&store).expect("kept");
    let kept = image::load_from_memory(&kept).unwrap().to_rgba8();
    assert_eq!(kept.get_pixel(5, 5).0, [255; 4]);
}

#[test]
fn a_newer_choice_of_picture_outlives_a_slow_sites_icon() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@shop.com", "w1")]);
    let site = std::sync::Arc::new(Site {
        icon: std::sync::Mutex::new(Ok(Some(png([0, 0, 255, 255])))),
        asked: Default::default(),
    });
    let (id, store) = nimbra.update(cx, |n, _| {
        n.pictures = crate::app::pictures::Pictures::new(site, None);
        let id = n.account_id.clone();
        let store = n.store_of(&id).expect("a store");
        (id, store)
    });
    let kept = || nimbra_core::accounts::chosen_photo(&store).map(|(_, bytes)| bytes);
    // More than once: the order what is asked and what is kept run in is the scheduler's.
    for _ in 0..8 {
        // Removed while the site is asked.
        nimbra.update(cx, |n, cx| {
            n.use_site_icon(id.clone(), cx);
            assert!(n.asks_site_icon(&id));
            n.remove_account_picture(id.clone(), cx);
            assert!(!n.asks_site_icon(&id), "it can be asked again at once");
        });
        cx.run_until_parked();
        assert!(kept().is_none());
        nimbra.read_with(cx, |n, _| assert!(!n.chosen_photos.contains(&id)));
    }
    let file = crate::folders::data()
        .expect("the tests' folder")
        .join("face.png");
    let face = png([255, 0, 0, 255]);
    std::fs::write(&file, &face).expect("a file in the tests' folder");
    for _ in 0..8 {
        // A file picked while the site is asked.
        nimbra.update(cx, |n, cx| {
            n.use_site_icon(id.clone(), cx);
            n.choose_account_picture(id.clone(), cx);
        });
        let picked = file.clone();
        cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
        cx.run_until_parked();
        assert!(kept().as_ref() == Some(&face), "the file stays");
    }
    // Asked, removed, and asked again: the second answer is kept, and the asking ends.
    nimbra.update(cx, |n, cx| {
        n.use_site_icon(id.clone(), cx);
        n.remove_account_picture(id.clone(), cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.use_site_icon(id.clone(), cx));
    cx.run_until_parked();
    assert!(kept().is_some_and(|icon| icon != face));
    nimbra.read_with(cx, |n, _| {
        assert!(n.chosen_photos.contains(&id) && !n.asks_site_icon(&id));
    });
}

#[test]
fn only_an_address_at_a_companys_domain_has_a_site() {
    use crate::app::accounts::site_of;
    assert_eq!(site_of("me@shop.com").as_deref(), Some("shop.com"));
    assert_eq!(
        site_of(" Me@Mail.Shop.co.uk ").as_deref(),
        Some("shop.co.uk")
    );
    for none in [
        "me@gmail.com",
        "me@hotmail.fr",
        "me@icloud.com",
        "me",
        "me@localhost",
    ] {
        assert_eq!(site_of(none), None, "{none}");
    }
}

/// `address` typed in Shared mailboxes, and Return.
fn add_shared(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, address: &str) {
    let address = address.to_string();
    settings
        .update(cx, |settings, window, cx| {
            settings
                .shared_address
                .update(cx, |input, cx| input.set(address, usize::MAX, cx));
            let focus = settings.shared_address.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "enter");
}

/// The shared mailboxes of the account shown, in the app and as saved.
fn shared(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
    let id = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let addresses = |account: Option<&crate::settings::AccountRef>| -> Vec<String> {
        account
            .map(|a| {
                a.shared_mailboxes
                    .iter()
                    .map(|m| m.address.clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    let shown = nimbra.read_with(cx, |n, _| {
        addresses(n.settings.accounts.iter().find(|a| a.id == id))
    });
    let saved = saved();
    (shown, addresses(saved.accounts.iter().find(|a| a.id == id)))
}

/// Why the last shared mailbox typed was not added, as the page says.
fn shared_error(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> Option<String> {
    settings
        .read_with(cx, |s, _| s.shared_error.as_ref().map(|e| e.to_string()))
        .expect("the Settings window is open")
}

#[test]
fn only_a_microsoft_accounts_page_has_shared_mailboxes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let shown_for = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| s.shared_for.clone())
            .expect("the Settings window is open")
    };
    // An IMAP account's page has none.
    assert_eq!(shown_for(cx), None);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    settings
        .update(cx, |_, _, cx| cx.notify())
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert_eq!(shown_for(cx), Some(ids[0].clone()));
}

#[test]
fn a_shared_mailbox_is_checked_then_added_and_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    let settings = account_page(&nimbra, cx);
    // Refused before Microsoft is asked, in the page's words.
    for (address, why) in [
        ("support", t!("errors-shared-mailbox-not-an-address")),
        ("ME@work.example", t!("errors-shared-mailbox-own-address")),
    ] {
        add_shared(settings, cx, address);
        assert_eq!(
            shared_error(settings, cx),
            Some(why.to_string()),
            "{address}"
        );
        assert_eq!(shared(&nimbra, cx), (vec![], vec![]));
    }
    // Microsoft doesn't let the user in: said under the field, and nothing is added.
    add_shared(settings, cx, "noaccess@work.example");
    let why = shared_error(settings, cx).expect("why it was not added");
    assert!(
        why.contains("noaccess@work.example") && why.contains("Full Access"),
        "{why}"
    );
    assert_eq!(shared(&nimbra, cx), (vec![], vec![]));
    // Typing again clears it.
    add_shared(settings, cx, "support@work.example");
    assert_eq!(shared_error(settings, cx), None);
    let added = vec!["support@work.example".to_string()];
    assert_eq!(shared(&nimbra, cx), (added.clone(), added.clone()));
    let (busy, left) = settings
        .read_with(cx, |s, cx| {
            (
                s.shared_checking.clone(),
                s.shared_address.read(cx).text().to_string(),
            )
        })
        .expect("the Settings window is open");
    assert_eq!((busy, left.as_str()), (None, ""), "ready for another");
    // Twice: already there.
    add_shared(settings, cx, "Support@work.example");
    assert_eq!(
        shared_error(settings, cx),
        Some(t!("errors-shared-mailbox-already-there").to_string())
    );
    assert_eq!(shared(&nimbra, cx), (added.clone(), added));
}

#[test]
fn a_shared_mailbox_removed_is_saved_without_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    let settings = account_page(&nimbra, cx);
    add_shared(settings, cx, "support@work.example");
    add_shared(settings, cx, "billing@work.example");
    // The first one's Remove, from the keyboard.
    settings
        .update(cx, |settings, window, cx| {
            let focus = settings.stops.handle(("shared-remove", 0usize), cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "space");
    let up = gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").expect("a key"),
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let left = vec!["billing@work.example".to_string()];
    assert_eq!(shared(&nimbra, cx), (left.clone(), left));
}

/// Assistants turned on, what they may do kept in memory (`mcp::access` in tests), for
/// one test at a time: the MCP tests share both. Turned off again however the test ends.
struct AssistantsOn(#[allow(dead_code)] tokio::sync::MutexGuard<'static, ()>);

impl AssistantsOn {
    fn with(access: crate::mcp::access::Access) -> Self {
        let serial = futures::executor::block_on(crate::mcp::tests_serial());
        crate::mcp::access::set_loaded(access);
        crate::mcp::access::TEST_ON.store(true, std::sync::atomic::Ordering::SeqCst);
        AssistantsOn(serial)
    }
}

impl Drop for AssistantsOn {
    fn drop(&mut self) {
        crate::mcp::access::TEST_ON.store(false, std::sync::atomic::Ordering::SeqCst);
        crate::mcp::access::set_loaded(Default::default());
    }
}

/// What assistants may do, as the MCP server reads it.
fn access_now() -> crate::mcp::access::Access {
    crate::mcp::access::loaded().expect("the record, set by the test")
}

#[test]
fn an_accounts_level_for_assistants_is_what_they_are_allowed() {
    use crate::mcp::access::Level;
    let _on = AssistantsOn::with(Default::default());
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let id = nimbra.read_with(cx, |n, _| n.settings.accounts[0].id.clone());
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-8");
    assert_eq!(section(settings, cx), Tab::Assistants.label());
    assert_eq!(access_now().level(&id), Level::Off);
    // The account's level: from Off to Read, then Triage.
    press(settings, cx, "mcp-level-0", "right");
    assert_eq!(access_now().level(&id), Level::Read);
    press(settings, cx, "mcp-level-0", "right");
    assert_eq!(access_now().level(&id), Level::Triage);
    // Back to Off: the account is gone from the record, not kept at Off.
    press(settings, cx, "mcp-level-0", "left");
    press(settings, cx, "mcp-level-0", "left");
    assert!(
        !access_now().levels.contains_key(&id),
        "{:?}",
        access_now().levels
    );
}

#[test]
fn files_for_assistants_are_none_a_folder_picked_or_any() {
    use crate::mcp::local::Files;
    let _on = AssistantsOn::with(Default::default());
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-8");
    assert_eq!(access_now().files, Files::Off);
    let folder = crate::folders::data().expect("the tests' folder");
    let file = folder.join("not-a-folder.txt");
    std::fs::write(&file, "x").expect("a file in the tests' folder");
    // A folder: the picker cancelled keeps none, a file picked is no folder.
    press(settings, cx, "mcp-files", "right");
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Off);
    press(settings, cx, "mcp-files", "right");
    cx.simulate_path_prompt_response(move |_| Some(vec![file]));
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Off);
    // The folder picked is the one assistants may attach from.
    press(settings, cx, "mcp-files", "right");
    let picked = folder.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Folder(folder.clone()));
    // Any file; back to a folder, the picker cancelled keeps any file; then none.
    press(settings, cx, "mcp-files", "right");
    assert_eq!(access_now().files, Files::Any);
    press(settings, cx, "mcp-files", "left");
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Any);
    press(settings, cx, "mcp-files", "left");
    let picked = folder.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    press(settings, cx, "mcp-files", "left");
    assert_eq!(access_now().files, Files::Off);
}

#[test]
fn an_assistant_answered_for_is_forgotten_from_the_keyboard() {
    let mut access = crate::mcp::access::Access::default();
    access.clients.push(crate::mcp::access::Client {
        name: "Claude".into(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    let _on = AssistantsOn::with(access);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-8");
    // Its Forget, with Space: asked again the next time it connects.
    press(settings, cx, ("mcp-forget", 0usize), "space");
    assert!(
        access_now().clients.is_empty(),
        "{:?}",
        access_now().clients
    );
}

/// Settings › Spaces open on the app launched in Spaces (`spaces_tests`): Home (`h1`) then
/// Work (`w1`, `w2`). The Settings window's own test context, for the pointer.
fn spaces_page(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> (WindowHandle<SettingsWindow>, VisualTestContext) {
    let settings = open_settings(nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Spaces;
            cx.notify();
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    (settings, scx)
}

/// `n` frames of the Settings window, a little apart.
fn settle(scx: &mut VisualTestContext, n: usize) {
    for _ in 0..n {
        std::thread::sleep(std::time::Duration::from_millis(4));
        scx.update(|window, cx| window.simulate_next_frame(cx));
        scx.run_until_parked();
    }
}

fn bounds_of(scx: &mut VisualTestContext, what: String) -> gpui::Bounds<gpui::Pixels> {
    let what: &'static str = Box::leak(what.into_boxed_str());
    scx.debug_bounds(what)
        .unwrap_or_else(|| panic!("{what} drawn"))
}

#[test]
fn an_account_dragged_to_another_space_opens_its_place_there_and_settles_into_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work's first account, onto Home's card.
    let row = bounds_of(&mut scx, "space-account-1-0".into());
    let target = bounds_of(&mut scx, "space-card-0".into());
    let work_card = bounds_of(&mut scx, "space-card-1".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(
        scx.update(|_, cx| cx.has_active_drag()),
        "the account drags"
    );
    let key = crate::glide::key_of(&ids[0]);
    assert!(crate::glide::flying(key));
    // Its card stands in for it at its own size, picked up where it was.
    let from = crate::glide::picked_from().expect("a drag");
    // (with the line above it, which it takes along)
    assert_eq!(from, row.origin - point(px(0.), px(1.)));
    let over = point(target.center().x, target.bottom() - px(4.));
    scx.simulate_mouse_move(over, MouseButton::Left, none);
    settle(&mut scx, 2);
    // Past the slot's opening (animations run on the test's clock).
    scx.executor()
        .advance_clock(std::time::Duration::from_millis(250));
    settle(&mut scx, 2);
    let dropping = settings
        .read_with(&scx, |s, _| s.space_drop.clone())
        .expect("open");
    assert_eq!(dropping, Some((home.clone(), ids[0].clone())));
    // Home's card grew a place as tall as the row, and the row's own place closed.
    let grown = bounds_of(&mut scx, "space-card-0".into());
    let tall = f32::from(grown.size.height - target.size.height);
    // (with the line between rows the account brings)
    assert!(
        (tall - f32::from(row.size.height) - 1.).abs() < 0.5,
        "{tall} {row:?}"
    );
    let work = nimbra.read_with(cx, |n, _| n.settings.space_of(&ids[0]).to_string());
    assert_eq!(
        super::settings_spaces::part_height(&work, &format!("row/{}", ids[0])),
        Some(0.),
        "its place closes"
    );
    let source = bounds_of(&mut scx, "space-card-1".into());
    let shrunk = f32::from(work_card.size.height - source.size.height);
    // (its line going with it)
    assert!(
        (shrunk - f32::from(row.size.height) - 1.).abs() < 0.5,
        "{shrunk} {source:?}"
    );
    // Dropped: it settles into that place (not where it was let go), in Home.
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    scx.run_until_parked();
    let landing = crate::glide::ghost_targets();
    let (to, landed) = *landing.last().expect("its card settles");
    assert!(landed);
    assert_ne!(to, from);
    assert!(grown.contains(&to), "{to:?} in {grown:?}");
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[0]), home));
    settle(&mut scx, 80);
    assert!(!crate::glide::flying(key));
}

#[test]
fn esc_lets_go_of_a_dragged_account_and_it_flies_back() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, _home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    let row = bounds_of(&mut scx, "space-account-1-1".into());
    let target = bounds_of(&mut scx, "space-card-0".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    scx.simulate_mouse_move(target.center(), MouseButton::Left, none);
    settle(&mut scx, 4);
    let from = crate::glide::picked_from().expect("a drag");
    scx.simulate_keystrokes("escape");
    scx.run_until_parked();
    assert!(!scx.update(|_, cx| cx.has_active_drag()), "let go");
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(!landed);
    assert_eq!(to, from, "back where it was");
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[1]), work));
    // The button coming up later drops nothing.
    scx.simulate_mouse_up(target.center(), MouseButton::Left, none);
    settle(&mut scx, 80);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[1]), work));
}

#[test]
fn a_space_card_lifts_whole_and_lands_in_the_place_it_opened() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, _home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    let (first, second) = (
        bounds_of(&mut scx, "space-card-0".into()),
        bounds_of(&mut scx, "space-card-1".into()),
    );
    // Picked up by its header, Work's card lifts whole: its size, picked up where it was.
    let grab = point(second.center().x, second.top() + px(20.));
    scx.simulate_mouse_down(grab, MouseButton::Left, none);
    scx.simulate_mouse_move(grab + point(px(0.), px(6.)), MouseButton::Left, none);
    assert!(scx.update(|_, cx| cx.has_active_drag()), "the card drags");
    let key = crate::glide::key_of(&work);
    let size = crate::glide::size_of(super::settings_spaces::CARDS, key).expect("measured");
    assert_eq!(size, second.size);
    assert_eq!(crate::glide::picked_from(), Some(second.origin));
    // Over Home's: Home slides down by Work's place, and Work lands where Home was.
    let over = point(first.center().x, first.top() + px(10.));
    scx.simulate_mouse_move(over, MouseButton::Left, none);
    settle(&mut scx, 60);
    let slid = bounds_of(&mut scx, "space-card-0".into());
    let _ = slid;
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    scx.run_until_parked();
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(landed);
    assert_eq!(to, first.origin);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.spaces[0].id, work));
}

/// One frame of the Settings window `ms` later on the test's clock (the cards' heights ease
/// on it).
fn frame(scx: &mut VisualTestContext, ms: u64) {
    scx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    scx.update(|window, cx| window.simulate_next_frame(cx));
    scx.run_until_parked();
}

fn height(b: gpui::Bounds<gpui::Pixels>) -> f32 {
    f32::from(b.size.height)
}

/// Spaces Work (`w1`, `w2`), Empty (no accounts) and Home (`h1`), in that order, on
/// Settings › Spaces: the empty Space's id.
fn with_an_empty_space(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, home: &str) -> String {
    let empty = nimbra.update(cx, |n, cx| {
        let id = n.settings.add_space("Home", "Empty", None, None);
        n.settings.move_space(home, 2);
        cx.notify();
        id
    });
    cx.run_until_parked();
    empty
}

#[test]
fn an_account_reorders_within_its_space_and_leaves_the_others_in_place() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    // Home's account between Work's two, among them all.
    nimbra.update(cx, |n, _| {
        n.settings.move_account(&ids[2], 1);
    });
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work's second account dragged onto its first: the first slides down to open the gap.
    let (first, second) = (
        bounds_of(&mut scx, "space-account-1-0".into()),
        bounds_of(&mut scx, "space-account-1-1".into()),
    );
    scx.simulate_mouse_down(second.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        second.center() - point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(
        scx.update(|_, cx| cx.has_active_drag()),
        "the account drags"
    );
    let over = point(first.center().x, first.top() + px(6.));
    scx.simulate_mouse_move(over, MouseButton::Left, none);
    settle(&mut scx, 60);
    let slid = bounds_of(&mut scx, "space-account-1-0".into());
    assert!(
        (f32::from(slid.top() - first.top()) - f32::from(second.top() - first.top())).abs() < 0.5,
        "the first slid down by a place: {slid:?} {first:?}"
    );
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    scx.run_until_parked();
    // It lands in the gap, where the first was.
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(landed);
    assert_eq!(to, first.origin - point(px(0.), px(1.)));
    settle(&mut scx, 80);
    let order = |n: &Nimbra, space: &str| -> Vec<String> {
        n.settings
            .accounts_in_space(space)
            .map(|a| a.id.clone())
            .collect()
    };
    nimbra.read_with(cx, |n, _| {
        assert_eq!(order(n, &work), [ids[1].clone(), ids[0].clone()]);
        assert_eq!(order(n, &home), [ids[2].clone()]);
        // Work is shown: the sidebar's and All inboxes' order is the new one.
        let shown: Vec<String> = n.settings.space_accounts().map(|a| a.id.clone()).collect();
        assert_eq!(shown, [ids[1].clone(), ids[0].clone()]);
        // Home's account is still after Work's first one.
        let at = |id: &str| n.settings.accounts.iter().position(|a| a.id == id);
        assert!(at(&ids[1]) < at(&ids[2]), "{:?}", n.settings.accounts);
    });
    crate::settings::flush();
    let saved: Vec<String> = crate::settings::load()
        .accounts
        .iter()
        .map(|a| a.id.clone())
        .collect();
    let kept: Vec<String> = nimbra.read_with(cx, |n, _| {
        n.settings.accounts.iter().map(|a| a.id.clone()).collect()
    });
    assert_eq!(saved, kept, "kept");
}

#[test]
fn dropped_on_its_own_place_an_account_keeps_its_order() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, _home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    let row = bounds_of(&mut scx, "space-account-1-0".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    settle(&mut scx, 10);
    scx.simulate_mouse_up(row.center(), MouseButton::Left, none);
    scx.run_until_parked();
    settle(&mut scx, 80);
    nimbra.read_with(cx, |n, _| {
        let order: Vec<&str> = n
            .settings
            .accounts_in_space(&work)
            .map(|a| a.id.as_str())
            .collect();
        assert_eq!(order, [ids[0].as_str(), ids[1].as_str()]);
    });
}

/// Drags `row` onto the middle of the card `card`, a frame at a time: the heights of the
/// cards `watch` at each frame (`ms` apart, `frames` of them).
fn heights_while(
    scx: &mut VisualTestContext,
    watch: &[&str],
    frames: usize,
    ms: u64,
) -> Vec<Vec<gpui::Bounds<gpui::Pixels>>> {
    (0..frames)
        .map(|_| {
            frame(scx, ms);
            watch
                .iter()
                .map(|w| bounds_of(scx, (*w).to_string()))
                .collect()
        })
        .collect()
}

fn monotonic(values: &[f32], up: bool) -> bool {
    values.windows(2).all(|w| {
        if up {
            w[1] >= w[0] - 0.01
        } else {
            w[1] <= w[0] + 0.01
        }
    })
}

#[test]
fn an_empty_space_turns_its_line_into_the_slot_in_one_height_and_the_drop_settles_in_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let empty = with_an_empty_space(&nimbra, cx, &home);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work, Empty, Home: Home's only account into Empty, above it.
    let (target, next, row) = (
        bounds_of(&mut scx, "space-card-1".into()),
        bounds_of(&mut scx, "space-card-2".into()),
        bounds_of(&mut scx, "space-account-2-0".into()),
    );
    let line = bounds_of(&mut scx, "space-place-1".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() - point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    scx.simulate_mouse_move(target.center(), MouseButton::Left, none);
    let seen = heights_while(&mut scx, &["space-card-1", "space-card-2"], 16, 16);
    let grown: Vec<f32> = seen.iter().map(|b| height(b[0])).collect();
    // The empty card grows in one go, never past its end: its line's place becomes the
    // row's (no line and slot one under the other).
    let growth = f32::from(row.size.height) + 1. - height(line);
    assert!(monotonic(&grown, true), "{grown:?}");
    let end = *grown.last().expect("frames");
    assert!(
        (end - height(target) - growth).abs() < 0.5,
        "{end} {target:?} {growth}"
    );
    assert!(
        grown.windows(2).all(|w| w[1] - w[0] < growth * 0.5),
        "no jump: {grown:?}"
    );
    // The card under it moves by what it grew and no more (its own account's place,
    // below, closes after it: it doesn't take the card up).
    for b in &seen {
        let moved = f32::from(b[1].top() - next.top());
        let grew = height(b[0]) - height(target);
        assert!((moved - grew).abs() < 0.5, "{moved} {grew}");
        // Never over it.
        assert!(b[1].top() >= b[0].bottom(), "{b:?}");
    }
    // The card it left turned into the empty state: shorter by its row, taller by the line.
    let source: Vec<f32> = seen.iter().map(|b| height(b[1])).collect();
    assert!(monotonic(&source, false), "{source:?}");
    assert!(
        (height(next) - source.last().copied().unwrap_or_default() - growth).abs() < 0.5,
        "{next:?} {source:?}"
    );
    let place = bounds_of(&mut scx, "space-place-1".into());
    assert!((height(place) - f32::from(row.size.height) - 1.).abs() < 0.5);
    // Dropped: its card settles into the slot, and the card keeps its height throughout.
    let before = bounds_of(&mut scx, "space-card-1".into());
    scx.simulate_mouse_up(target.center(), MouseButton::Left, none);
    scx.run_until_parked();
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(landed);
    assert!(place.contains(&to), "{to:?} in {place:?}");
    assert_eq!(to.y, place.top());
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[2]), empty));
    for _ in 0..40 {
        frame(&mut scx, 16);
        let now = bounds_of(&mut scx, "space-card-1".into());
        assert!(
            (height(now) - height(before)).abs() < 0.5,
            "{now:?} {before:?}"
        );
    }
    // The line and slot are gone: the card is its header and the account.
    assert!(scx.debug_bounds("space-place-1").is_none(), "no place left");
    let landed = bounds_of(&mut scx, "space-account-1-0".into());
    assert_eq!(landed.origin, to + point(px(0.), px(1.)));
    // Home is the empty one now: its line, at the line's height.
    let home_place = bounds_of(&mut scx, "space-place-2".into());
    assert!((height(home_place) - height(line)).abs() < 0.5);
}

#[test]
fn off_the_empty_space_the_slot_turns_back_into_its_line() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let _empty = with_an_empty_space(&nimbra, cx, &home);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work's first account over Empty (below it), halfway, then off every card.
    let (target, row) = (
        bounds_of(&mut scx, "space-card-1".into()),
        bounds_of(&mut scx, "space-account-0-0".into()),
    );
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    scx.simulate_mouse_move(target.center(), MouseButton::Left, none);
    let opening = heights_while(&mut scx, &["space-card-1"], 6, 16);
    let half = height(opening.last().expect("frames")[0]);
    assert!(half > height(target) + 0.5, "it began to open: {half}");
    let away = point(target.left() - px(200.), target.center().y);
    scx.simulate_mouse_move(away, MouseButton::Left, none);
    let closing = heights_while(&mut scx, &["space-card-1"], 20, 16);
    let heights: Vec<f32> = closing.iter().map(|b| height(b[0])).collect();
    // From where it was, back down, with no jump up first.
    assert!(heights[0] <= half + 0.01, "{half} {heights:?}");
    assert!(monotonic(&heights, false), "{heights:?}");
    let end = *heights.last().expect("frames");
    assert!((end - height(target)).abs() < 0.5, "{end} {target:?}");
    // Its line is there again, whole.
    assert_eq!(
        super::settings_spaces::part_height(&_empty, "empty"),
        Some(1.)
    );
    scx.simulate_mouse_up(away, MouseButton::Left, none);
    settle(&mut scx, 80);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[0]), work));
}

/// Settings › Spaces with no Spaces (two accounts), `width` wide.
fn no_spaces_page(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Entity<Nimbra>,
    WindowHandle<SettingsWindow>,
    VisualTestContext,
) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (one, _, nimbra, cx) = launched_with(app, &servers);
    let (settings, scx) = spaces_page(&nimbra, cx);
    (one, nimbra, settings, scx)
}

#[test]
fn spaces_page_without_spaces_draws_the_illustration_points_button_and_switch() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, settings, mut scx) = no_spaces_page(&mut app);
    settle(&mut scx, 2);
    for what in [
        "spaces-illustration",
        "spaces-points",
        "spaces-actions",
        "settings-space-new",
        "spaces-switcher-setting",
    ] {
        assert!(scx.debug_bounds(what).is_some(), "{what}");
    }
    assert!(scx.debug_bounds("spaces-intro-switcher").is_none());
    // Top to bottom: illustration, points, New Space, the setting.
    let order = [
        "spaces-illustration",
        "spaces-points",
        "spaces-actions",
        "spaces-switcher-setting",
    ]
    .map(|w| bounds_of(&mut scx, w.into()));
    for pair in order.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top(), "{pair:?}");
    }
    // The switch flips the setting, and the main window's band follows.
    press(settings, &mut scx, "space-switcher-shown", "space");
    nimbra.read_with(&scx, |n, _| {
        assert!(!n.sidebar_prefs.show_space_switcher && !n.band_shown())
    });
    press(settings, &mut scx, "space-switcher-shown", "space");
    nimbra.read_with(&scx, |n, _| assert!(n.band_shown()));
}

#[test]
fn spaces_page_with_spaces_has_the_compact_intro_and_the_switch() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("spaces-intro-switcher").is_some());
    assert!(scx.debug_bounds("spaces-illustration").is_none());
    assert!(scx.debug_bounds("spaces-points").is_none());
    assert!(scx.debug_bounds("space-card-0").is_some());
    let card = bounds_of(&mut scx, "space-card-1".into());
    let setting = bounds_of(&mut scx, "spaces-switcher-setting".into());
    assert!(card.bottom() <= setting.top());
    // A click on Home's item in the capsule switches to it.
    let capsule = bounds_of(&mut scx, "spaces-intro-switcher".into());
    let _ = work;
    scx.simulate_click(
        gpui::point(capsule.left() + gpui::px(18.), capsule.center().y),
        gpui::Modifiers::none(),
    );
    scx.run_until_parked();
    nimbra.read_with(&scx, |n, _| assert_eq!(n.settings.active_space_id(), home));
}

#[test]
fn spaces_page_without_spaces_fits_down_to_the_narrowest_window() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, _settings, mut scx) = no_spaces_page(&mut app);
    for width in [860., 640., 560., 480., 420.] {
        scx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(900.)));
        settle(&mut scx, 2);
        let window = crate::ui::to_screen(width);
        let stage = bounds_of(&mut scx, "spaces-illustration".into());
        let points = bounds_of(&mut scx, "spaces-points".into());
        let actions = bounds_of(&mut scx, "spaces-actions".into());
        let setting = bounds_of(&mut scx, "spaces-switcher-setting".into());
        for (what, b) in [
            ("stage", stage),
            ("points", points),
            ("actions", actions),
            ("setting", setting),
        ] {
            assert!(
                b.right() <= window + px(0.5) && b.left() >= px(-0.5),
                "{width}: {what} {b:?}"
            );
            assert!(
                b.right() <= stage.right() + px(0.5),
                "{width}: {what} {b:?} past {stage:?}"
            );
        }
        let content = crate::ui::from_screen(stage.size.width);
        let layout = super::settings_spaces_intro::IntroLayout::at(content);
        // Narrow, the points stack: taller than one column of three.
        let tall = crate::ui::from_screen(points.size.height);
        if layout.wide {
            assert!(tall < 140., "{width}: {tall}");
        } else {
            assert!(tall > 120., "{width}: {tall}");
        }
    }
}

#[test]
fn privacy_and_security_keeps_its_rows_while_the_window_comes_forward() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@example.com", "t1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |settings, _, cx| settings.show(Tab::Privacy, None, cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    let shown = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |settings, _| {
                (settings.blocked.is_some(), settings.usage.is_some())
            })
            .expect("the Settings window is open")
    };
    assert_eq!(
        shown(cx),
        (true, true),
        "the blocked senders and the mail measured"
    );
    // The pointer passing over the window brings it forward on Linux.
    settings
        .update(cx, |settings, _, cx| settings.came_forward(cx))
        .expect("the Settings window is open");
    assert_eq!(
        shown(cx),
        (true, true),
        "nothing blinks out while read again"
    );
    cx.run_until_parked();
    assert_eq!(shown(cx), (true, true));
}

#[test]
fn a_mailbox_picked_on_the_account_page_is_saved() {
    use nimbra_core::mail::Role;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let _settings = account_page(&nimbra, cx);
    let id = ids[0].clone();
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Archive, Some("f4f6c64".into()), cx);
        // One folder does one job.
        n.set_mailbox(&id, Role::Trash, Some("f4f6c64".into()), cx);
    });
    cx.run_until_parked();
    let saved = saved();
    let chosen = &saved
        .accounts
        .iter()
        .find(|a| a.id == id)
        .unwrap()
        .mailboxes;
    assert_eq!(
        (chosen.get(Role::Archive), chosen.get(Role::Trash)),
        (None, Some("f4f6c64"))
    );
}

/// The folder chosen for `role` by `account`, as saved on disk.
fn saved_mailbox(account: &str, role: nimbra_core::mail::Role) -> Option<String> {
    saved()
        .accounts
        .iter()
        .find(|a| a.id == account)
        .and_then(|a| a.mailboxes.get(role).map(str::to_string))
}

/// `label` picked for `role` in its list on the account page of `account`.
fn pick_mailbox(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    account: &str,
    role: nimbra_core::mail::Role,
    label: Option<&str>,
) {
    let pick = MailboxPick {
        account: account.to_string(),
        role,
        label: label.map(str::to_string),
        name: label.unwrap_or_default().to_string(),
        stop: "mailbox-trash",
    };
    settings
        .update(cx, |settings, _, cx| settings.pick_mailbox(pick, cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// Whether the dialog asking before a folder becomes Trash or Spam is open.
fn mailbox_asked(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> bool {
    settings
        .read_with(cx, |settings, _| settings.confirm_mailbox.is_some())
        .expect("the Settings window is open")
}

#[test]
fn archive_says_it_shows_as_done_also_to_a_screen_reader() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    crate::app::a11y_tests::screen_reader_on(&mut scx);
    let archive = crate::app::a11y_tests::A11yTree::of(&mut scx)
        .expect("ComboBox", &t!("settings-mailbox-archive"));
    let detail = t!("settings-mailbox-archive-detail");
    assert_eq!(archive.description(), Some(detail.as_ref()));
}

#[test]
fn a_folder_picked_for_trash_asks_first_and_cancel_keeps_the_one_before() {
    use nimbra_core::mail::Role;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let id = ids[0].clone();
    // Trash asks first, and nothing changes until it is answered.
    pick_mailbox(settings, cx, &id, Role::Trash, Some("Old mail"));
    assert!(mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash), None);
    // Cancel: the server's own Trash still.
    settings
        .update(cx, |settings, _, cx| settings.cancel_mailbox(cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash), None);
    // Asked again, and confirmed: saved.
    pick_mailbox(settings, cx, &id, Role::Trash, Some("Old mail"));
    settings
        .update(cx, |settings, _, cx| settings.confirm_mailbox(cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash).as_deref(), Some("Old mail"));
    // Spam asks too, and Cancel keeps the Trash picked before as it was.
    pick_mailbox(settings, cx, &id, Role::Spam, Some("Old mail"));
    assert!(mailbox_asked(settings, cx));
    settings
        .update(cx, |settings, _, cx| settings.cancel_mailbox(cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert_eq!(saved_mailbox(&id, Role::Spam), None);
    assert_eq!(saved_mailbox(&id, Role::Trash).as_deref(), Some("Old mail"));
    // Back to the server's own Trash, and a folder for Archive: neither asks.
    pick_mailbox(settings, cx, &id, Role::Trash, None);
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash), None);
    pick_mailbox(settings, cx, &id, Role::Archive, Some("Old mail"));
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(
        saved_mailbox(&id, Role::Archive).as_deref(),
        Some("Old mail")
    );
}

#[test]
fn tags_and_folders_with_a_job_of_the_servers_are_not_offered() {
    use nimbra_core::mail::Role;
    let labels = vec![
        mail::Label::new("work", "Work"),
        mail::Label::tag("urgent", "Urgent"),
        // The server's own Trash, a label while another folder does its job.
        mail::Label::new("deleted", "Deleted Items"),
        mail::Label::new("archive-2024", "Archive 2024"),
    ];
    let doing = vec![
        (Role::Trash, mail::Label::new("bin", "Bin")),
        (Role::Sent, mail::Label::new("sent", "Sent Items")),
    ];
    let mut chosen = nimbra_core::settings::Mailboxes::default();
    chosen.set(Role::Trash, Some("bin"));
    let server = vec!["deleted".to_string(), "sent".to_string()];
    let offered = |role| -> Vec<String> {
        offered_folders(&labels, &doing, &server, &chosen, role)
            .into_iter()
            .map(|l| l.id)
            .collect()
    };
    // Not the tag, nor the server's Trash or Sent; the one picked for Trash only there.
    assert_eq!(offered(Role::Archive), ["archive-2024", "work"]);
    assert_eq!(offered(Role::Trash), ["archive-2024", "bin", "work"]);
    assert_eq!(offered(Role::Spam), ["archive-2024", "work"]);
}

#[test]
fn a_choice_for_an_account_not_shown_builds_its_connection_again() {
    use nimbra_core::mail::Role;
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home.clone()]);
    let connected = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.others
                .get(&ids[1])
                .map(|c| Arc::as_ptr(c) as *const () as usize)
        })
    };
    for _ in 0..50 {
        if connected(cx).is_some() {
            break;
        }
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    }
    let was = Arc::as_ptr(&home) as *const () as usize;
    assert_eq!(connected(cx), Some(was));
    // Its saved sign-in now reads a connection of its own, to tell the two apart.
    let again = server_with("me@home.example", "h1");
    let now = Arc::as_ptr(&again) as *const () as usize;
    crate::app::app_tests::sign_in_anew(&ids[1], again);
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&ids[1], Role::Archive, Some("Old mail".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(connected(cx), Some(now));
    // The account shown kept its own.
    let shown = nimbra.read_with(cx, |n, _| n.account_id.clone());
    assert_eq!(shown, ids[0]);
    assert_eq!(
        saved_mailbox(&ids[1], Role::Archive).as_deref(),
        Some("Old mail")
    );
}

#[test]
fn a_folder_picked_comes_back_with_a_backup_and_a_launch() {
    use nimbra_core::mail::Role;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let id = ids[0].clone();
    let chosen = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.settings
                .accounts
                .iter()
                .find(|a| a.id == id)
                .and_then(|a| a.mailboxes.get(Role::Archive).map(str::to_string))
        })
    };
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Archive, Some("Old mail".into()), cx)
    });
    cx.run_until_parked();
    // Saved, as the next launch reads it.
    assert_eq!(
        saved_mailbox(&id, Role::Archive).as_deref(),
        Some("Old mail")
    );
    // Exported, then the server's own picked again, then imported: back.
    let settings = open_settings(&nimbra, cx);
    let file = crate::folders::data()
        .expect("the tests' folder")
        .join(nimbra_core::backup::FILE_NAME);
    press(settings, cx, "backup-export", "space");
    let saved_to = file.clone();
    cx.simulate_new_path_selection(move |_| Some(saved_to));
    cx.run_until_parked();
    assert!(file.exists());
    nimbra.update(cx, |n, cx| n.set_mailbox(&id, Role::Archive, None, cx));
    cx.run_until_parked();
    assert_eq!(chosen(cx), None);
    press(settings, cx, "backup-import", "space");
    let picked = file.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    keys(settings, cx, "enter");
    assert_eq!(chosen(cx).as_deref(), Some("Old mail"));
    assert_eq!(
        saved_mailbox(&id, Role::Archive).as_deref(),
        Some("Old mail")
    );
}

#[test]
fn notifications_mutes_a_space_and_keeps_one_off_the_badge() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    nimbra.update(cx, |n, _| n.settings.dock_badge = true);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Notifications;
            cx.notify();
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    settle(&mut scx, 2);
    let click = |scx: &mut VisualTestContext, what: &str| {
        let at = bounds_of(scx, what.to_string()).center();
        scx.simulate_click(at, gpui::Modifiers::none());
        settle(scx, 1);
    };
    // Spaces in their order: Home, then Work. Work off the badge, Home muted.
    click(&mut scx, "badge-space-1");
    click(&mut scx, "mute-space-0");
    nimbra.read_with(&scx, |n, _| {
        assert!(n.settings.unbadged_spaces.contains(&work));
        assert!(!n.settings.muted_spaces.contains(&work));
        assert!(n.settings.muted_spaces.contains(&home));
        assert!(!n.settings.unbadged_spaces.contains(&home));
    });
    // Muted, Home's badge switch is inert: a click changes nothing.
    click(&mut scx, "badge-space-0");
    nimbra.read_with(&scx, |n, _| {
        assert!(!n.settings.unbadged_spaces.contains(&home))
    });
    // And back.
    click(&mut scx, "badge-space-1");
    click(&mut scx, "mute-space-0");
    nimbra.read_with(&scx, |n, _| {
        assert!(n.settings.unbadged_spaces.is_empty());
        assert!(n.settings.muted_spaces.is_empty());
    });
}

#[test]
fn notifications_lists_muted_labels_under_notify_about_and_unmutes_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = rich_settings(&mut app);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Notifications;
            cx.notify();
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    settle(&mut scx, 2);
    let at = bounds_of(&mut scx, "mute-label-0".to_string()).center();
    scx.simulate_click(at, gpui::Modifiers::none());
    settle(&mut scx, 2);
    nimbra.read_with(&scx, |n, _| assert!(n.settings.muted_labels.is_empty()));
    assert!(scx.debug_bounds("mute-label-0").is_none());
}

#[test]
fn the_add_chips_picker_offers_each_label_once_and_not_one_muted_already() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = rich_settings(&mut app);
    let settings = open_settings(&nimbra, cx);
    let (options, tree, ids) = settings
        .update(cx, |s, _, cx| s.mute_choices(cx))
        .expect("the Settings window is open");
    assert_eq!((options.len(), tree.len()), (ids.len(), ids.len()));
    let news = options
        .iter()
        .position(|o| o == "News")
        .expect("News offered");
    assert!(ids[news].is_none(), "muted already: picks nothing");
    assert!(tree[news].own.ends_with(&*t!("settings-notify-muted")));
    assert!(tree[news].heading, "and is said to be unavailable");
    // With several accounts, each heads its own: a heading picks nothing.
    let heading = tree
        .iter()
        .position(|row| row.heading)
        .expect("an account heading");
    assert!(ids[heading].is_none() && tree[news].above.contains(&heading));
}

#[test]
fn notifications_lists_no_spaces_without_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, settings, mut scx) = no_spaces_page(&mut app);
    settings
        .update(&mut scx, |s, _, cx| {
            s.tab = Tab::Notifications;
            cx.notify();
        })
        .expect("the Settings window is open");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("mute-space-0").is_none());
    assert!(scx.debug_bounds("badge-space-0").is_none());
}

#[test]
fn the_results_keep_their_gap_above_the_first_and_below_the_last_while_scrolling() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    // Short, so the results scroll.
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(420.)));
    search_for(settings, cx, "a");
    settle(&mut scx, 2);
    let ids: Vec<&str> = settings
        .read_with(cx, |s, cx| {
            s.available_hits(cx).iter().map(|h| h.id).collect()
        })
        .unwrap();
    assert!(ids.len() > 10, "enough results to scroll");
    let bounds = |scx: &mut VisualTestContext, id: &str| {
        // The selector a result is drawn with; a test may leak its few names.
        let name: &'static str = Box::leak(format!("settings-result-{id}").into_boxed_str());
        scx.debug_bounds(name).unwrap()
    };
    let list = scx.debug_bounds("settings-results").unwrap();
    let (top, bottom) = (crate::ui::to_screen(5.), crate::ui::to_screen(12.));
    let near = gpui::px(1.);
    // Down to the last: its gap below is the list's padding, as at the end of the list.
    for _ in 0..ids.len() {
        keys(settings, cx, "down");
        settle(&mut scx, 1);
    }
    let last = bounds(&mut scx, ids[ids.len() - 1]);
    assert!(
        (list.bottom() - last.bottom() - bottom).abs() <= near,
        "below the last: {:?}",
        list.bottom() - last.bottom()
    );
    // And back up to the first: the gap above it is as before any scrolling.
    for _ in 1..ids.len() {
        keys(settings, cx, "up");
        settle(&mut scx, 1);
    }
    let first = bounds(&mut scx, ids[0]);
    assert!(
        (first.top() - list.top() - top).abs() <= near,
        "above the first: {:?}",
        first.top() - list.top()
    );
}

/// Settings › Diagnostics on the sample report (an account in each state, the log shown)
/// at widths from a wide window down to past the narrowest page, which zoomed in is the
/// same as a wider window at a larger interface size: nothing reaches past its card or
/// its row, nothing overlaps, and each account's logo, words and pill share one middle.
#[test]
fn diagnostics_fits_and_lines_up_at_every_width() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.diagnostics_sample = true;
            s.diagnostics_log = true;
            s.diagnostics_accounts = true;
            s.show(Tab::Diagnostics, None, cx);
        })
        .unwrap();
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let accounts = super::super::diagnostics::Facts::sample().accounts.len();
    let half = px(0.5);
    for (width, wrap) in [860., 720., 560., 420., PAGE_FLOOR, 300.]
        .into_iter()
        .flat_map(|width| [(width, false), (width, true)])
    {
        settings
            .update(&mut scx, |s, _, cx| {
                s.diagnostics_wrap = wrap;
                cx.notify();
            })
            .unwrap();
        scx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(3000.)));
        settle(&mut scx, 3);
        let card = bounds_of(&mut scx, "diagnostics-summary".into());
        // Narrower than the page's floor, the page scrolls sideways instead.
        if width >= PAGE_FLOOR {
            assert!(
                card.right() <= crate::ui::to_screen(width) + half,
                "{width}: {card:?}"
            );
        }
        let within = |what: &str, b: gpui::Bounds<gpui::Pixels>, of: gpui::Bounds<gpui::Pixels>| {
            assert!(
                b.left() >= of.left() - half && b.right() <= of.right() + half,
                "{width}: {what} {b:?} outside {of:?}"
            );
        };
        let mut inside = vec![
            "diagnostics-accounts".to_string(),
            "diagnostics-accounts-header".into(),
            "diagnostics-log-header".into(),
            "diagnostics-log-lines".into(),
            "diagnostics-file".into(),
            "diagnostics-refresh".into(),
            "diagnostics-clear".into(),
            "diagnostics-wrap".into(),
            "diagnostics-actions".into(),
            "diagnostics-email".into(),
            "diagnostics-copy".into(),
        ];
        inside.extend((0..4).map(|i| format!("diagnostics-fact-{i}")));
        for what in inside {
            let b = bounds_of(&mut scx, what.clone());
            within(&what, b, card);
        }
        for i in 0..accounts {
            let row = bounds_of(&mut scx, format!("diagnostics-account-{i}"));
            let logo = bounds_of(&mut scx, format!("diagnostics-account-logo-{i}"));
            let kind = bounds_of(&mut scx, format!("diagnostics-account-kind-{i}"));
            let state = bounds_of(&mut scx, format!("diagnostics-account-state-{i}"));
            within("row", row, card);
            for (what, b) in [("logo", logo), ("kind", kind), ("state", state)] {
                within(what, b, row);
            }
            assert!(
                logo.right() <= kind.left() && kind.right() <= state.left() + half,
                "{width}: account {i} overlaps: {logo:?} {kind:?} {state:?}"
            );
            assert!(
                (logo.center().y - state.center().y).abs() <= px(1.),
                "{width}: account {i}'s pill is off the logo's middle"
            );
        }
        // Unwrapped, the lines may be wider than their block, which scrolls sideways
        // inside the card; wrapped, they keep to it.
        let block = bounds_of(&mut scx, "diagnostics-log-lines".into());
        let text = bounds_of(&mut scx, "diagnostics-log-text".into());
        assert!(
            text.left() >= block.left() - half,
            "{width}: {text:?} {block:?}"
        );
        if wrap {
            assert!(
                text.right() <= block.right() + half,
                "{width}: {text:?} {block:?}"
            );
        } else if width <= 420. {
            assert!(
                text.right() > block.right(),
                "{width}: unwrapped lines kept in"
            );
        }
        // The log's buttons on its title's line.
        let header = bounds_of(&mut scx, "diagnostics-log-header".into());
        for what in [
            "diagnostics-wrap",
            "diagnostics-file",
            "diagnostics-refresh",
            "diagnostics-clear",
        ] {
            let b = bounds_of(&mut scx, what.into());
            assert!(
                (b.center().y - header.center().y).abs() <= px(1.),
                "{width}: {what} off the log's title"
            );
        }
        // In order: the summary, the log, the accounts, the buttons.
        let order = [
            "diagnostics-summary",
            "diagnostics-log-header",
            "diagnostics-log-lines",
            "diagnostics-accounts-header",
            "diagnostics-accounts",
            "diagnostics-actions",
        ]
        .map(|what| bounds_of(&mut scx, what.into()));
        for pair in order.windows(2) {
            assert!(
                pair[0].bottom() <= pair[1].top(),
                "{width}: out of order {pair:?}"
            );
        }
        // The account with nothing kept yet has its kind alone: in the logo's middle.
        let last = accounts - 1;
        let logo = bounds_of(&mut scx, format!("diagnostics-account-logo-{last}"));
        let kind = bounds_of(&mut scx, format!("diagnostics-account-kind-{last}"));
        assert!(
            (logo.center().y - kind.center().y).abs() <= px(1.),
            "{width}: the kind {kind:?} is off the logo's middle {logo:?}"
        );
    }
    // Both folded: only their titles, each in line with its row and in the card.
    settings
        .update(&mut scx, |s, _, cx| {
            s.diagnostics_log = false;
            s.diagnostics_accounts = false;
            cx.notify();
        })
        .unwrap();
    for width in [860., PAGE_FLOOR] {
        scx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(3000.)));
        settle(&mut scx, 3);
        assert!(scx.debug_bounds("diagnostics-log-lines").is_none());
        assert!(scx.debug_bounds("diagnostics-accounts").is_none());
        let card = bounds_of(&mut scx, "diagnostics-summary".into());
        let log = bounds_of(&mut scx, "diagnostics-log-header".into());
        let accounts = bounds_of(&mut scx, "diagnostics-accounts-header".into());
        assert!(card.bottom() <= log.top() && log.bottom() <= accounts.top());
        for (fold, row) in [
            ("diagnostics-log-fold", log),
            ("diagnostics-accounts-fold", accounts),
        ] {
            let b = bounds_of(&mut scx, fold.into());
            assert!(
                b.left() >= card.left() - half && row.right() <= card.right() + half,
                "{width}: {fold} {b:?} outside {card:?}"
            );
            assert!(
                (b.center().y - row.center().y).abs() <= px(1.),
                "{width}: {fold} off its row"
            );
        }
        // Folded or not, the log's buttons stay on its title's line.
        let clear = bounds_of(&mut scx, "diagnostics-clear".into());
        assert!((clear.center().y - log.center().y).abs() <= px(1.));
    }
}

/// Diagnostics › Log on a real log's length (hundreds of lines, some wider than the block):
/// shown at its newest lines; the wheel over the block scrolls the block, up and down and,
/// unwrapped, sideways, with the page staying where it is, and the page only once the block
/// is at its end; in a wide window and in the narrow one that scrolls both ways.
#[test]
fn diagnostics_log_scrolls_inside_its_block() {
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.diagnostics_sample = true;
            s.diagnostics_log = true;
            s.show(Tab::Diagnostics, None, cx);
        })
        .unwrap();
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    settle(&mut scx, 3);
    let lines: Vec<String> = (0..200)
        .map(|i| {
            let long = if i % 9 == 0 {
                "and on ".repeat(30)
            } else {
                String::new()
            };
            format!("09:{:02}:{:02} nimbra: line {i} {long}", i / 60, i % 60)
        })
        .collect();
    let wheel = |scx: &mut VisualTestContext, x: f32, y: f32| {
        let at = bounds_of(scx, "diagnostics-log-lines".into()).center();
        scx.simulate_mouse_move(at, None, Modifiers::none());
        scx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(x), px(y))),
            ..Default::default()
        });
        settle(scx, 2);
    };
    let text = |scx: &mut VisualTestContext| bounds_of(scx, "diagnostics-log-text".into());
    let page = |scx: &mut VisualTestContext| bounds_of(scx, "diagnostics-summary".into()).origin;
    // Its last line at the block's foot, in its padding (10, inside its border of 1; GPUI
    // scrolls a block as far as its padding, leaving the border out).
    let at_end = |scx: &mut VisualTestContext| {
        let block = bounds_of(scx, "diagnostics-log-lines".into());
        let foot = block.bottom() - text(scx).bottom();
        foot >= crate::ui::to_screen(1.) && foot <= crate::ui::to_screen(11.) + px(0.5)
    };
    for (n, (width, wrap)) in [(860., false), (860., true), (420., false), (420., true)]
        .into_iter()
        .enumerate()
    {
        settings
            .update(&mut scx, |s, _, cx| {
                let (_, report) = s.diagnostics.as_mut().expect("the report is made");
                report.log = super::super::diagnostics::Log::Lines(lines.clone());
                s.diagnostics_wrap = wrap;
                // As a log read anew is shown.
                s.diagnostics_log_scroll.scroll_to_bottom();
                s.stops.scroll.set_offset(point(px(0.), px(0.)));
                cx.notify();
            })
            .unwrap();
        scx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(720.)));
        settle(&mut scx, 3);
        if n == 0 {
            // Folded at the top and shown again: at the newest lines.
            settings
                .update(&mut scx, |s, _, _| {
                    s.diagnostics_log_scroll.set_offset(point(px(0.), px(0.)))
                })
                .unwrap();
            for _ in 0..2 {
                let fold = bounds_of(&mut scx, "diagnostics-log-fold".into()).center();
                scx.simulate_click(fold, Modifiers::none());
                settle(&mut scx, 2);
            }
        }
        let block = bounds_of(&mut scx, "diagnostics-log-lines".into());
        let start = text(&mut scx);
        let top = page(&mut scx);
        assert!(
            at_end(&mut scx),
            "{width} {wrap}: not at the newest lines: {start:?} in {block:?}"
        );
        // The page could scroll too: it is the log that takes the wheel, not a page with
        // nowhere to go.
        let room = settings
            .read_with(&scx, |s, _| s.stops.scroll.max_offset())
            .unwrap();
        assert!(
            room.y > px(0.),
            "{width} {wrap}: the page has no room to scroll"
        );
        assert!(
            block.size.height < start.size.height,
            "{width} {wrap}: the block {block:?} holds all of {start:?}"
        );
        // Up: the lines move down under the wheel, the page does not.
        wheel(&mut scx, 0., 120.);
        let up = text(&mut scx);
        assert!(
            up.top() >= start.top() + px(100.),
            "{width} {wrap}: the log did not scroll up: {start:?} then {up:?}"
        );
        assert_eq!(
            page(&mut scx),
            top,
            "{width} {wrap}: the page scrolled with the log"
        );
        // And down to its end again, still without the page.
        wheel(&mut scx, 0., -120.);
        assert!(at_end(&mut scx), "{width} {wrap}: not back at the end");
        assert_eq!(
            page(&mut scx),
            top,
            "{width} {wrap}: the page scrolled with the log"
        );
        // Unwrapped, sideways (a touchpad, or Shift with the wheel, which the platform
        // turns into a sideways scroll): the long lines come into view, the page stays.
        // Wrapped, a sideways swipe does not move the lines up or down in their block.
        let within = |scx: &mut VisualTestContext| {
            text(scx).origin - bounds_of(scx, "diagnostics-log-lines".into()).origin
        };
        let (before, held) = (text(&mut scx), within(&mut scx));
        wheel(&mut scx, -80., 0.);
        let side = text(&mut scx);
        if wrap {
            assert_eq!(within(&mut scx), held, "{width}: wrapped lines moved");
            // Whatever the page made of the swipe, the rest starts from the top again.
            settings
                .update(&mut scx, |s, _, cx| {
                    s.stops.scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                })
                .unwrap();
            settle(&mut scx, 2);
        } else {
            assert!(
                before.right() > block.right(),
                "{width}: lines wider than the block"
            );
            assert!(
                side.left() <= before.left() - px(60.),
                "{width}: the log did not scroll sideways: {before:?} then {side:?}"
            );
            assert_eq!(page(&mut scx), top, "{width}: the page scrolled sideways");
        }
        // At its end, the wheel goes on to the page.
        wheel(&mut scx, 0., -120.);
        assert!(
            page(&mut scx).y < top.y,
            "{width} {wrap}: the page did not scroll past the log's end"
        );
    }
}

/// Diagnostics is laid out as it will be from its first frame: the cards from the app's
/// state at once, the log's place held while it is read, and with a log that fills its
/// block nothing on the page moves when it comes. Refresh keeps everything shown while the
/// new report is made.
#[test]
fn diagnostics_opens_without_a_jump_and_refreshes_in_place() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(crate::ui::to_screen(860.), px(3000.)));
    settle(&mut scx, 2);
    let parts = [
        "diagnostics-summary",
        "diagnostics-log-header",
        "diagnostics-log-lines",
        "diagnostics-accounts-header",
        "diagnostics-accounts",
        "diagnostics-actions",
        "diagnostics-email",
        "diagnostics-copy",
    ];
    // One frame drawn, nothing else run: the log is not read yet.
    let frame = |scx: &mut VisualTestContext| {
        scx.update(|window, cx| window.simulate_next_frame(cx));
    };
    let reading = |scx: &mut VisualTestContext| {
        settings
            .read_with(scx, |s, _| s.diagnostics_reading)
            .unwrap()
    };
    settings
        .update(&mut scx, |s, _, cx| {
            s.diagnostics_sample = true;
            s.diagnostics_log = true;
            s.diagnostics_accounts = true;
            s.show(Tab::Diagnostics, None, cx);
        })
        .unwrap();
    frame(&mut scx);
    assert!(
        settings
            .read_with(&scx, |s, _| s.diagnostics.is_none())
            .unwrap(),
        "the first frame is drawn before the log is read"
    );
    let loading = bounds_of(&mut scx, "diagnostics-log-loading".into());
    let first: Vec<_> = parts
        .iter()
        .map(|part| {
            let what = if *part == "diagnostics-log-lines" {
                "diagnostics-log-loading"
            } else {
                part
            };
            bounds_of(&mut scx, what.into())
        })
        .collect();
    assert_eq!(first[2], loading);
    // The log comes, as long as a real one (a few hundred lines).
    settle(&mut scx, 3);
    assert!(!reading(&mut scx));
    assert!(scx.debug_bounds("diagnostics-log-loading").is_none());
    let lines: Vec<String> = (0..200)
        .map(|i| format!("09:{:02}:{:02} nimbra: line {i}", i / 60, i % 60))
        .collect();
    settings
        .update(&mut scx, |s, _, cx| {
            let (_, report) = s.diagnostics.as_mut().unwrap();
            report.log = super::super::diagnostics::Log::Lines(lines);
            s.diagnostics_log_scroll.scroll_to_bottom();
            cx.notify();
        })
        .unwrap();
    settle(&mut scx, 2);
    let after: Vec<_> = parts
        .iter()
        .map(|part| bounds_of(&mut scx, part.to_string()))
        .collect();
    for ((part, was), now) in parts.iter().zip(&first).zip(&after) {
        assert_eq!(was, now, "{part} moved when the log came");
    }
    // Refresh: everything stays, the same, while the new report is made.
    settings
        .update(&mut scx, |s, _, cx| s.read_diagnostics(cx))
        .unwrap();
    frame(&mut scx);
    assert!(reading(&mut scx), "the new report is still being made");
    assert!(scx.debug_bounds("diagnostics-log-loading").is_none());
    for (part, was) in parts.iter().zip(&after) {
        assert_eq!(
            &bounds_of(&mut scx, part.to_string()),
            was,
            "{part} changed on Refresh"
        );
    }
    settle(&mut scx, 3);
    assert!(!reading(&mut scx));
}

/// A search result on Diagnostics opens the fold its control is in.
#[test]
fn a_search_result_opens_its_fold_on_diagnostics() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.show(Tab::Diagnostics, None, cx);
            s.diagnostics_log = false;
            s.diagnostics_accounts = false;
            s.focus_setting("diagnostics-accounts-fold", cx);
            assert!(s.diagnostics_accounts && !s.diagnostics_log);
            s.focus_setting("diagnostics-wrap", cx);
            assert!(s.diagnostics_log);
        })
        .unwrap();
}

/// Clear log asks first: Cancel leaves the log and the one before it as they were, Clear
/// empties both, and the page shows the log empty after.
#[test]
fn clear_log_asks_first_and_empties_both_logs() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    // The tests' own folder (`folders::sandbox`), never the app's.
    let path = crate::logging::file().expect("a log file");
    let old = path.with_extension("old.log");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "09:41:07 nimbra: listed Inbox\n").unwrap();
    std::fs::write(&old, "09:00:00 nimbra: started\n").unwrap();
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.diagnostics_log = true;
            s.show(Tab::Diagnostics, None, cx);
        })
        .unwrap();
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    settle(&mut scx, 3);
    let click = |scx: &mut VisualTestContext, what: &str| {
        let at = bounds_of(scx, what.to_string()).center();
        scx.simulate_click(at, gpui::Modifiers::none());
        settle(scx, 3);
    };
    let asking =
        |scx: &mut VisualTestContext| settings.read_with(scx, |s, _| s.confirm_clear_log).unwrap();
    click(&mut scx, "diagnostics-clear");
    assert!(asking(&mut scx));
    click(&mut scx, "cancel-clear-log");
    assert!(!asking(&mut scx));
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "09:41:07 nimbra: listed Inbox\n"
    );
    assert_eq!(
        std::fs::read_to_string(&old).unwrap(),
        "09:00:00 nimbra: started\n"
    );
    click(&mut scx, "diagnostics-clear");
    click(&mut scx, "confirm-clear-log");
    assert!(!asking(&mut scx));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
    assert_eq!(std::fs::read_to_string(&old).unwrap(), "");
    let log = settings
        .read_with(&scx, |s, _| {
            s.diagnostics.as_ref().map(|(_, r)| r.log.clone())
        })
        .unwrap();
    assert_eq!(log, Some(super::super::diagnostics::Log::Empty));
}

/// A server whose account has the folder GitHub and the tag Todo.
fn server_with_places() -> Arc<nimbra_core::testing::Fake> {
    let server = server_with("me@work.example", "w1");
    let places = [
        mail::Label::new("github", "GitHub"),
        mail::Label::tag("todo", "Todo"),
    ];
    server.labels.lock().unwrap().extend(places);
    server
}

fn quick(name: &str, key: Option<&str>) -> crate::quick_actions::QuickAction {
    crate::quick_actions::QuickAction {
        id: format!("id-{name}"),
        name: name.into(),
        key: key.map(Into::into),
        read: Some(true),
        ..Default::default()
    }
}

/// The quick actions' names and the keys in effect.
fn quick_list() -> Vec<(String, Option<String>)> {
    crate::quick_actions::current()
        .iter()
        .map(|a| (a.name.clone(), crate::quick_actions::key_of(a)))
        .collect()
}

#[test]
fn a_quick_action_made_from_the_keyboard_runs_by_its_key() {
    use crate::quick_actions::Then;
    let mut app = gpui::TestAppContext::single();
    let server = server_with_places();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&server));
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-9");
    press(settings, cx, "quick-new", "space");
    // The name has the keyboard; with nothing else set yet, Return saves nothing.
    cx.cx.simulate_input(settings.into(), "File it");
    keys(settings, cx, "enter");
    assert!(quick_list().is_empty());
    // Mark read, by → on its choice.
    press(settings, cx, "quick-read", "right");
    // Its key: E is Mark done's, which it says; Q then G is free.
    press(settings, cx, keys_stop(quick_page::KEY), "space");
    keys(settings, cx, "q");
    keys(settings, cx, "g");
    settings
        .update(cx, |s, _, cx| {
            let choices = s.owner.read(cx).quick_choices();
            assert_eq!(
                choices.folders,
                [("GitHub".to_string(), "github".to_string())]
            );
            assert_eq!(choices.tags, [("Todo".to_string(), "todo".to_string())]);
            // What the lists' rows do.
            let draft = &mut s.quick.as_mut().expect("the page").action;
            assert_eq!(
                (draft.read, draft.key.as_deref()),
                (Some(true), Some("q g"))
            );
            draft.add_tags.push("Todo".into());
            draft.then = Then::Move("GitHub".into());
            cx.notify();
        })
        .unwrap();
    press(settings, cx, "quick-save", "space");
    assert_eq!(
        quick_list(),
        [("File it".to_string(), Some("q g".to_string()))]
    );
    settings
        .read_with(cx, |s, _| assert!(s.quick.is_none()))
        .unwrap();
    // Kept on disk too.
    assert_eq!(
        crate::quick_actions::load(),
        crate::quick_actions::current()
    );

    cx.update(|window, _| window.activate_window());
    crate::app::app_tests::open_the_top(cx);
    cx.simulate_keystrokes("q g");
    cx.run_until_parked();
    let mut labels = server.labels_of("w1");
    labels.sort();
    assert_eq!(labels, ["github", "todo"]);
}

#[test]
fn a_key_moves_between_shortcuts_and_quick_actions_only_when_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-9");
    let wait = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    };
    settings
        .update(cx, |s, _, cx| {
            s.keep_quick(vec![quick("One", Some("q")), quick("Two", None)], cx)
        })
        .unwrap();
    cx.run_until_parked();
    // Mark done typed on Q: asked, then One has no key.
    press(settings, cx, "sc-keys-mark-done", "space");
    keys(settings, cx, "q");
    wait(cx);
    let done = || crate::shortcuts::keys("mark-done");
    assert!(!done().contains(&"q".to_string()), "asked first");
    settings
        .update(cx, |s, _, cx| {
            assert!(s.ask.is_some());
            s.confirm_ask(cx);
        })
        .unwrap();
    assert_eq!(done(), ["q"]);
    assert_eq!(quick_list()[0], ("One".to_string(), None));
    // Two typed on Q: the page says whose it is, and Save takes it.
    press(settings, cx, ("quick-edit", 1usize), "space");
    press(settings, cx, keys_stop(quick_page::KEY), "space");
    keys(settings, cx, "q");
    wait(cx);
    assert_eq!(done(), ["q"], "not before Save");
    press(settings, cx, "quick-save", "space");
    assert!(done().is_empty());
    assert_eq!(quick_list()[1], ("Two".to_string(), Some("q".to_string())));
    // Every shortcut as it came again: a key Nimbra's own have wins.
    settings
        .update(cx, |s, _, cx| {
            s.keep_quick(vec![quick("One", Some("e"))], cx);
            s.apply_shortcuts(Default::default(), cx);
        })
        .unwrap();
    assert_eq!(quick_list(), [("One".to_string(), None)]);
}

#[test]
fn quick_actions_are_put_in_order_and_deleted_from_the_keyboard() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-9");
    settings
        .update(cx, |s, _, cx| {
            s.keep_quick(vec![quick("One", None), quick("Two", None)], cx)
        })
        .unwrap();
    cx.run_until_parked();
    let names = || quick_list().into_iter().map(|(n, _)| n).collect::<Vec<_>>();
    press(settings, cx, ("quick-grip", 0usize), "down");
    assert_eq!(names(), ["Two", "One"]);
    // The grip kept the focus: back up again.
    keys(settings, cx, "up");
    assert_eq!(names(), ["One", "Two"]);
    // Delete asks; Cancel keeps it.
    press(settings, cx, ("quick-delete", 0usize), "space");
    let asks = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| s.quick_delete.is_some() && s.dialog_open())
            .unwrap()
    };
    assert!(asks(cx));
    keys(settings, cx, "escape");
    assert!(!asks(cx));
    assert_eq!(names(), ["One", "Two"]);
    // The bin has the focus again: it asks once more, and Return deletes.
    keys(settings, cx, "space");
    release(settings, cx, "space");
    assert!(asks(cx));
    keys(settings, cx, "enter");
    assert!(!asks(cx));
    assert_eq!(names(), ["Two"]);
    // Esc leaves the page as its back link does, nothing saved.
    press(settings, cx, ("quick-edit", 0usize), "space");
    keys(settings, cx, "escape");
    settings
        .read_with(cx, |s, _| {
            assert!(s.quick.is_none() && s.tab == Tab::Shortcuts)
        })
        .unwrap();
}

#[test]
fn deleting_a_space_is_answered_from_the_keyboard() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = rich_settings(&mut app);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| s.show(Tab::Spaces, None, cx))
        .unwrap();
    cx.run_until_parked();
    let spaces = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.spaces.len());
    assert_eq!(spaces(cx), 2);
    press(settings, cx, ("space-delete", 0usize), "space");
    assert!(settings.read_with(cx, |s, _| s.dialog_open()).unwrap());
    // Esc closes the dialog, not Settings, and the button that asked has the focus again.
    keys(settings, cx, "escape");
    assert!(!settings.read_with(cx, |s, _| s.dialog_open()).unwrap());
    assert_eq!(spaces(cx), 2);
    keys(settings, cx, "space");
    release(settings, cx, "space");
    assert!(settings.read_with(cx, |s, _| s.dialog_open()).unwrap());
    keys(settings, cx, "enter");
    // The other one stays, and can be deleted in turn.
    assert_eq!(spaces(cx), 1);
    press(settings, cx, ("space-delete", 0usize), "space");
    keys(settings, cx, "enter");
    assert_eq!(spaces(cx), 0);
}

#[test]
fn a_filter_is_deleted_once_its_question_is_answered() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let account = nimbra.read_with(cx, |n, _| n.settings.accounts[0].id.clone());
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| s.show(Tab::Filters, None, cx))
        .unwrap();
    cx.run_until_parked();
    let filter = |id: &str, query: &str| nimbra_core::filters::Filter {
        id: id.into(),
        query: query.into(),
        archive: true,
        ..Default::default()
    };
    settings
        .update(cx, |s, _, cx| {
            s.filters.list = Some(vec![settings_filters::AccountFilters {
                id: account,
                list: vec![filter("f1", "from:a@b.example"), filter("f2", "invoice")],
            }]);
            cx.notify();
        })
        .unwrap();
    cx.run_until_parked();
    let left = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| {
                let lists = s.filters.list.as_ref().unwrap();
                let ids: Vec<String> = lists[0].list.iter().map(|f| f.id.clone()).collect();
                (s.dialog_open(), ids.join(" "))
            })
            .unwrap()
    };
    press(settings, cx, ("delete-filter", 1usize), "space");
    assert_eq!(left(cx), (true, "f1 f2".into()));
    keys(settings, cx, "escape");
    assert_eq!(left(cx), (false, "f1 f2".into()));
    keys(settings, cx, "space");
    release(settings, cx, "space");
    keys(settings, cx, "enter");
    assert_eq!(left(cx), (false, "f2".into()));
}

#[test]
fn a_list_stays_on_the_screen() {
    let screen = (-100., 900.);
    // Room under the field: there, whole.
    assert_eq!(list_place((200., 230.), 378., screen), (234., 378.));
    // Only over it.
    assert_eq!(list_place((700., 730.), 378., screen), (318., 378.));
    // A short one still fits under the same field.
    assert_eq!(list_place((700., 730.), 74., screen), (734., 74.));
    // On neither side: the roomier one, as tall as that is.
    let small = (0., 500.);
    assert_eq!(list_place((180., 210.), 378., small), (214., 278.));
    assert_eq!(list_place((300., 330.), 378., small), (8., 288.));

    // Across: with its field, or as far left as it takes, never past the left edge.
    assert_eq!(list_left(200., 280., (-100., 900.)), 200.);
    assert_eq!(list_left(700., 280., (-100., 900.)), 612.);
    assert_eq!(list_left(50., 600., (0., 500.)), 8.);
    // A window hanging off the left keeps its list with it.
    assert_eq!(list_left(-40., 280., (0., 900.)), -40.);
}

#[test]
fn grouping_by_sender_is_found_and_switched_on_and_off() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let grouped =
        |cx: &mut gpui::VisualTestContext| nimbra.read_with(cx, |n, _| n.look.group_by_sender);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    for words in ["group mail", "sender"] {
        search_for(settings, cx, words);
        settle(&mut scx, 2);
        let found = scx.debug_bounds("settings-result-group-by-sender");
        assert!(found.is_some(), "{words:?} finds it");
        keys(settings, cx, "secondary-a backspace");
    }
    settings
        .update(cx, |s, _, cx| s.show(Tab::Appearance, None, cx))
        .unwrap();
    cx.run_until_parked();
    assert!(!grouped(cx), "off until asked for");
    press(settings, cx, "group-by-sender", "enter");
    assert!(grouped(cx));
    press(settings, cx, "group-by-sender", "enter");
    assert!(!grouped(cx));
}

#[test]
fn a_theme_is_pasted_undone_and_copied_as_json() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-3");
    let clip = |cx: &mut VisualTestContext, text: &str| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.into()));
    };
    let shown = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            (n.settings.theme_colors, n.settings.custom_colors.clone())
        })
    };
    let undo = |cx: &mut VisualTestContext| {
        let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
        settle(&mut scx, 2);
        scx.debug_bounds("theme-json-undo").is_some()
    };
    let before = shown(cx);

    // Words that are no theme, and one with a wrong colour, change nothing.
    for text in ["hello", r##"{"dark":{"text":"#ffffff","accent":"teal"}}"##] {
        clip(cx, text);
        press(settings, cx, "theme-json-paste", "space");
        assert_eq!(shown(cx), before, "{text}");
        assert!(!undo(cx));
    }

    // A theme becomes Custom at once, and is saved.
    clip(cx, r##"{"name":"Teal","dark":{"accent":"#00aaaa"}}"##);
    press(settings, cx, "theme-json-paste", "space");
    let pasted = shown(cx);
    assert_eq!(pasted.0, Colors::Custom);
    assert_eq!(pasted.1.as_ref().unwrap().dark.accent, "#00aaaa");
    assert_eq!(saved().custom_colors, pasted.1);
    assert!(undo(cx));

    // Undo puts back what it replaced.
    press(settings, cx, "theme-json-undo", "space");
    assert_eq!(shown(cx), before);
    assert_eq!(saved().theme_colors, before.0);
    assert!(!undo(cx));

    // A colour changed since is not thrown away by an Undo.
    press(settings, cx, "theme-json-paste", "space");
    nimbra.update(cx, |n, cx| n.set_custom_color(true, 0, 0x101010, cx));
    assert!(!undo(cx));

    // Copy gives JSON that Paste takes, with every colour in it.
    press(settings, cx, "theme-json-copy", "space");
    let text = cx.read_from_clipboard().and_then(|item| item.text());
    let read = crate::theme_json::read(&text.expect("copied")).expect("a theme");
    assert_eq!(read.colors.dark.background, "#101010");
    assert_eq!(read.colors.dark.accent, "#00aaaa");
    assert!(!read.colors.light.done.is_empty());
}

#[test]
fn community_themes_open_in_the_browser() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-3");
    press(settings, cx, "community-themes", "space");
    let opened = cx.opened_url();
    assert_eq!(opened.as_deref(), Some("https://themes.nimbra.me/"));
}

#[test]
fn a_new_filters_account_is_picked_in_the_field_composing_has() {
    let mut app = gpui::TestAppContext::single();
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (_one, _, nimbra, cx) = launched_with(&mut app, &servers);
    let ids: Vec<String> = nimbra.read_with(cx, |n, _| {
        n.settings.accounts.iter().map(|a| a.id.clone()).collect()
    });
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Filters;
            s.new_filter(ids[0].clone(), "from:shop", cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    settings
        .update(cx, |s, _, cx| {
            let (_, _, width, _) = s.account_anchor(AccountPick::Filter).get();
            assert!(width > 0., "the field is on the page");
            let offered = s.accounts_for(AccountPick::Filter, &ids[0], cx);
            assert_eq!(offered.len(), 2);
            s.pick_filter_account(ids[1].clone(), cx);
            assert_eq!(s.filters.account(), Some(ids[1].as_str()));
        })
        .expect("the Settings window is open");
}

#[test]
fn where_the_next_message_lands_is_picked_under_reading() {
    use crate::list_look::Landing;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    nimbra.update(cx, |n, cx| n.open_settings_on(Some(Tab::Reading), None, cx));
    cx.run_until_parked();
    let settings = nimbra.read_with(cx, |n, _| n.settings_window);
    let settings = settings.expect("Settings opens");
    let landing = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.look.landing);
    assert_eq!(landing(cx), Landing::Bottom, "as ever, until picked");
    press(settings, cx, "landing", "left");
    assert_eq!(landing(cx), Landing::Middle);
    press(settings, cx, "landing", "left");
    assert_eq!(landing(cx), Landing::Top);
}

/// The Settings window on Composing, with templates "Lunch" and "Thanks" there.
fn with_templates(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<SettingsWindow> {
    nimbra.update(cx, |n, cx| {
        for (name, subject) in [("Lunch", "Lunch in {{month}}"), ("Thanks", "")] {
            n.settings
                .save_template(name, "Untitled", subject, "<div>Hi {{to_first_name}}</div>")
                .expect("the template is saved");
        }
        n.save_settings(cx);
    });
    let settings = open_settings(nimbra, cx);
    keys(settings, cx, "secondary-5");
    settings
}

/// The first template as saved on disk: its name, subject and HTML.
fn first_template() -> (String, String, String) {
    let template = saved().templates.remove(0);
    (template.name, template.subject, template.html)
}

/// The field focused, all of it picked, and `text` typed over it.
fn retype(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    field: fn(&SettingsWindow) -> &Entity<TextInput>,
    text: &str,
) {
    settings
        .update(cx, |s, window, cx| {
            let input = field(s).clone();
            input.update(cx, |input, cx| input.select_all_text(cx));
            window.focus(&input.read(cx).focus_handle(cx), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    if text.is_empty() {
        keys(settings, cx, "backspace");
    }
    cx.cx.simulate_input(settings.into(), text);
    cx.run_until_parked();
}

/// What the page's editor reports once `html` is typed in it (tests have no web view).
fn write_text(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, html: &str) {
    settings
        .update(cx, |s, _, cx| {
            s.sig_loaded = s.sig_editor_wanted(cx);
            let event = crate::editor::EditorEvent::Content {
                session: s.sig_session,
                html: html.to_string(),
                text: String::new(),
                edited: true,
            };
            s.signature_editor_event(event, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
}

fn template_errors(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> (Option<SharedString>, Option<SharedString>) {
    settings
        .read_with(cx, |s, _| {
            let editing = s.template_editing.as_ref().expect("the page is open");
            editing.errors()
        })
        .expect("the Settings window is open")
}

#[test]
fn a_templates_name_subject_and_text_are_changed_on_its_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    press(settings, cx, ("template-edit", 0usize), "space");
    retype(settings, cx, |s| &s.template_name, "Dinner");
    retype(
        settings,
        cx,
        |s| &s.template_subject,
        "Dinner on {{weekday}}",
    );
    write_text(settings, cx, "<div>Dear <b>{{to_name|you}}</b></div>");
    let (name, subject, html) = first_template();
    assert_eq!(
        (name.as_str(), subject.as_str()),
        ("Dinner", "Dinner on {{weekday}}")
    );
    assert!(html.contains("<b>{{to_name|you}}</b>"), "{html}");
    assert_eq!(saved().templates.len(), 2);
    // Escape goes back to the list, with the keyboard at the same template.
    keys(settings, cx, "escape");
    settings
        .update(cx, |s, window, cx| {
            assert!(s.template_editing.is_none());
            let pencil = s.stops.handle(("template-edit", 0usize), cx);
            assert!(pencil.is_focused(window));
        })
        .expect("the Settings window is still open");
}

#[test]
fn a_templates_recipients_are_changed_on_its_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    let errors = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| {
                let editing = s.template_editing.as_ref().expect("the page is open");
                editing.recipient_errors.clone()
            })
            .expect("the Settings window is open")
    };
    press(settings, cx, ("template-edit", 0usize), "space");
    // A field is only left in a window in front.
    settings
        .update(cx, |_, window, _| window.activate_window())
        .expect("the Settings window is open");
    cx.run_until_parked();
    let to = "Sam Hill <sam@example.com>, ana@example.com, bob";
    retype(settings, cx, |s| &s.template_recipients[0], to);
    // Half typed: not said yet, and saved without it.
    assert_eq!(errors(cx), [None, None, None]);
    retype(
        settings,
        cx,
        |s| &s.template_recipients[1],
        "kim@example.com",
    );
    let said = t!("sending-wrong-address", address = "bob");
    assert_eq!(errors(cx), [Some(said), None, None]);
    // Re-editing the field clears its error right away.
    retype(
        settings,
        cx,
        |s| &s.template_recipients[0],
        "Sam Hill <sam@example.com>, ana@example.com",
    );
    assert_eq!(errors(cx), [None, None, None]);
    retype(
        settings,
        cx,
        |s| &s.template_recipients[2],
        "log@example.com",
    );
    // The page's other fields leave them.
    write_text(settings, cx, "<div>New</div>");
    retype(settings, cx, |s| &s.template_name, "Dinner");
    let kept = saved().templates.remove(0);
    assert_eq!(kept.name, "Dinner");
    assert_eq!(kept.to, ["sam@example.com", "ana@example.com"]);
    assert_eq!(
        (kept.cc, kept.bcc),
        (
            vec!["kim@example.com".into()],
            vec!["log@example.com".into()]
        )
    );
    // Leaving via Escape during a transient invalid edit keeps the last saved addresses.
    retype(settings, cx, |s| &s.template_recipients[0], "sam@example");
    keys(settings, cx, "escape");
    assert_eq!(
        saved().templates[0].to,
        ["sam@example.com", "ana@example.com"]
    );
    // Opened again, the page shows them; clearing the field empties them.
    press(settings, cx, ("template-edit", 0usize), "space");
    let shown = settings
        .read_with(cx, |s, cx| s.template_recipients[0].read(cx).text())
        .expect("the Settings window is open");
    assert_eq!(shown, "sam@example.com, ana@example.com");
    retype(settings, cx, |s| &s.template_recipients[0], "");
    assert!(saved().templates[0].to.is_empty());
}

#[test]
fn a_new_template_takes_its_recipients_with_its_first_text() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    press(settings, cx, "template-new", "space");
    retype(
        settings,
        cx,
        |s| &s.template_recipients[1],
        "kim@example.com",
    );
    assert_eq!(saved().templates.len(), 2);
    write_text(settings, cx, "<div>Hi</div>");
    let made = saved().templates.remove(2);
    assert_eq!(made.cc, ["kim@example.com"]);
}

#[test]
fn a_template_keeps_its_name_while_the_one_typed_is_taken_or_empty() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    press(settings, cx, ("template-edit", 0usize), "space");
    retype(settings, cx, |s| &s.template_name, "thanks");
    assert_eq!(first_template().0, "Lunch");
    assert_eq!(
        template_errors(settings, cx).0,
        Some(t!("compose-templates-taken"))
    );
    cx.cx.simulate_input(settings.into(), " a lot");
    cx.run_until_parked();
    assert_eq!(first_template().0, "thanks a lot");
    assert_eq!(template_errors(settings, cx).0, None);
    retype(settings, cx, |s| &s.template_name, "");
    assert_eq!(first_template().0, "Lunch");
}

#[test]
fn a_template_left_empty_keeps_its_last_text_and_says_so() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    press(settings, cx, ("template-edit", 0usize), "space");
    let before = first_template().2;
    write_text(settings, cx, "<div><br></div>");
    assert_eq!(first_template().2, before);
    assert_eq!(
        template_errors(settings, cx).1,
        Some(t!("compose-templates-empty"))
    );
    // The subject is saved all the same, and does not hide what is wrong with the text.
    retype(settings, cx, |s| &s.template_subject, "Hello");
    assert_eq!(first_template().1, "Hello");
    assert!(template_errors(settings, cx).1.is_some());
    write_text(settings, cx, "<div>Hello</div>");
    assert!(first_template().2.contains("Hello"));
    assert_eq!(template_errors(settings, cx).1, None);
}

#[test]
fn a_picture_in_a_template_is_saved_inside_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    press(settings, cx, ("template-edit", 0usize), "space");
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(2, 2, image::Rgba([120, 80, 230, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("a picture");
    let picture = crate::paste_media::prepare_image(png.get_ref()).expect("a picture");
    // The editor holds it by its id.
    let whole = format!("<div>Logo <img src=\"{}\"></div>", picture.data_uri);
    let held = settings
        .update(cx, |s, _, _| {
            crate::paste_media::ingest_data_images(&whole, &mut s.sig_images)
        })
        .expect("the Settings window is open");
    assert!(!held.contains("data:image/"), "{held}");
    write_text(settings, cx, &held);
    assert!(first_template().2.contains(&picture.data_uri));
}

#[test]
fn leaving_composing_closes_a_templates_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    press(settings, cx, ("template-edit", 1usize), "space");
    keys(settings, cx, "secondary-1");
    keys(settings, cx, "secondary-5");
    let (open, wanted) = settings
        .read_with(cx, |s, cx| {
            let wanted = s.sig_editor_wanted(cx);
            (
                s.template_editing.is_some(),
                matches!(wanted, Some(Edited::Template(_))),
            )
        })
        .expect("the Settings window is open");
    assert_eq!((open, wanted), (false, false));
}

#[test]
fn a_template_replaced_from_the_composer_is_read_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    let replace = |cx: &mut VisualTestContext, subject: &str| {
        nimbra.update(cx, |n, cx| {
            n.settings
                .save_template("Lunch", "Untitled", subject, "<div>New</div>")
                .expect("the template is saved");
            cx.notify();
        });
        cx.run_until_parked();
    };
    let session = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| s.sig_session)
            .expect("the Settings window is open")
    };
    // Its subject, and whether the editor still holds what it was given as `was`: the app's
    // own takes the new text at once, as another session.
    let shown = |cx: &mut VisualTestContext, was: u64| {
        settings
            .read_with(cx, |s, cx| {
                let held = s.sig_loaded.is_some() && s.sig_session == was;
                (s.template_subject.read(cx).text(), held)
            })
            .expect("the Settings window is open")
    };
    press(settings, cx, ("template-edit", 0usize), "space");
    // What the page saves itself is not read again: the editor keeps its cursor.
    let was = session(cx);
    write_text(settings, cx, "<div>Old</div>");
    assert!(shown(cx, was).1);
    // Replaced while its page is open.
    replace(cx, "One");
    assert_eq!(shown(cx, was), ("One".to_string(), false));
    // Replaced while the list shows, the editor still holding the text from before.
    let was = session(cx);
    write_text(settings, cx, "<div>Old</div>");
    keys(settings, cx, "escape");
    replace(cx, "Two");
    press(settings, cx, ("template-edit", 0usize), "space");
    assert_eq!(shown(cx, was), ("Two".to_string(), false));
}

#[test]
fn a_new_template_is_kept_from_its_first_text() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    let kept = || {
        let templates = saved().templates;
        let names = templates.into_iter().map(|t| (t.name, t.subject));
        names.skip(2).collect::<Vec<_>>()
    };
    // Left without a text, none is made, and the keyboard is back at the button.
    press(settings, cx, "template-new", "space");
    retype(settings, cx, |s| &s.template_name, "Dinner");
    keys(settings, cx, "escape");
    assert_eq!(kept(), []);
    let at_button = settings
        .update(cx, |s, window, cx| {
            s.stops.handle("template-new", cx).is_focused(window)
        })
        .expect("the Settings window is open");
    assert!(at_button);
    // With one, it is made once, and typing on changes that one.
    press(settings, cx, "template-new", "space");
    retype(settings, cx, |s| &s.template_name, "Dinner");
    retype(settings, cx, |s| &s.template_subject, "On {{date}}");
    write_text(settings, cx, "<div>H</div>");
    let reloads = settings
        .read_with(cx, |s, cx| s.sig_loaded != s.sig_editor_wanted(cx))
        .expect("the Settings window is open");
    assert!(!reloads, "the editor keeps its cursor");
    write_text(settings, cx, "<div>Hi</div>");
    retype(settings, cx, |s| &s.template_name, "Supper");
    assert_eq!(kept(), [("Supper".to_string(), "On {{date}}".to_string())]);
}

#[test]
fn a_new_template_never_replaces_another() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = with_templates(&nimbra, cx);
    let before = first_template();
    for typed in ["lunch", ""] {
        press(settings, cx, "template-new", "space");
        retype(settings, cx, |s| &s.template_name, typed);
        write_text(settings, cx, "<div>Other</div>");
        let taken = template_errors(settings, cx).0.is_some();
        assert_eq!(taken, !typed.is_empty());
        keys(settings, cx, "escape");
    }
    assert_eq!(first_template(), before);
    let names: Vec<_> = saved().templates.into_iter().map(|t| t.name).collect();
    let untitled = t!("compose-templates-untitled");
    let second = format!("{untitled} 2");
    assert_eq!(
        names,
        ["Lunch", "Thanks", untitled.as_ref(), second.as_str()]
    );
}

#[test]
fn a_layout_preset_asks_first_over_settings_changed_by_hand() {
    use crate::shortcuts::Preset;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.show(Tab::Appearance, None, cx);
            cx.notify();
        })
        .unwrap();
    cx.run_until_parked();
    let nearest =
        |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| Layout::now(n).nearest());
    let place = |app: Preset| Layout::PRESETS.iter().position(|a| *a == app).unwrap();
    let asks = |cx: &mut VisualTestContext| settings.read_with(cx, |s, _| s.confirm_layout);
    // Nothing changed by hand: at once.
    press(
        settings,
        cx,
        ("layout-preset", place(Preset::Gmail)),
        "enter",
    );
    assert_eq!(asks(cx).unwrap(), None);
    assert_eq!(nearest(cx), (Preset::Gmail, 0));
    nimbra.update(cx, |n, cx| {
        let look = ListLook {
            checkboxes: false,
            ..n.look
        };
        n.set_look(look, cx);
    });
    cx.run_until_parked();
    press(
        settings,
        cx,
        ("layout-preset", place(Preset::Outlook)),
        "enter",
    );
    assert_eq!(asks(cx).unwrap(), Some(Preset::Outlook));
    assert_eq!(nearest(cx), (Preset::Gmail, 1));
    keys(settings, cx, "escape");
    assert_eq!(asks(cx).unwrap(), None);
    assert_eq!(nearest(cx), (Preset::Gmail, 1));
    // The keyboard is back where it was.
    let on_outlook = |cx: &mut VisualTestContext| {
        settings
            .update(cx, |s, window, cx| {
                s.stops
                    .handle(("layout-preset", place(Preset::Outlook)), cx)
                    .is_focused(window)
            })
            .unwrap()
    };
    assert!(on_outlook(cx));
    press(
        settings,
        cx,
        ("layout-preset", place(Preset::Outlook)),
        "enter",
    );
    keys(settings, cx, "enter");
    assert_eq!(asks(cx).unwrap(), None);
    assert_eq!(nearest(cx), (Preset::Outlook, 0));
    assert!(on_outlook(cx));
}

#[test]
fn every_setting_a_preset_sets_is_changed_with_the_keyboard() {
    use crate::shortcuts::Preset;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    // Column titles are only for rows of one line, as Outlook's are.
    nimbra.update(cx, |n, cx| n.use_layout(Preset::Outlook, cx));
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.show(Tab::Appearance, None, cx);
            cx.notify();
        })
        .unwrap();
    cx.run_until_parked();
    let look = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.look);
    let on = |cx: &mut VisualTestContext| {
        let look = look(cx);
        [look.column_titles, look.checkboxes, look.worded_buttons]
    };
    for (i, id) in ["column-titles", "checkboxes", "worded-buttons"]
        .into_iter()
        .enumerate()
    {
        let mut wanted = on(cx);
        wanted[i] = !wanted[i];
        press(settings, cx, id, "space");
        assert_eq!(on(cx), wanted, "{id}");
    }
    assert_eq!(look(cx).mark, Mark::Flag);
    press(settings, cx, "star-or-flag", "left");
    assert_eq!(look(cx).mark, Mark::Star);
    press(settings, cx, "star-or-flag", "right");
    assert_eq!(look(cx).mark, Mark::Flag);
    assert_eq!(look(cx).names, MailboxNames::Outlook);
    press(settings, cx, "mailbox-names", "left");
    assert_eq!(look(cx).names, MailboxNames::AppleMail);
}

#[test]
fn a_key_given_in_the_palette_is_listed_changed_and_removed() {
    let mut app = gpui::TestAppContext::single();
    let server = server_with("me@work.example", "w1");
    let label = nimbra_core::mail::Label::new("L1", "Receipts");
    server.labels.lock().unwrap().push(label);
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server]);
    let id = format!("{}label:{}:L1", crate::shortcuts::ROW, ids[0]);
    let keys_of = || crate::shortcuts::current().get(&id).cloned();
    crate::shortcuts::set_current([(id.clone(), vec!["g r".to_string()])].into());
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-9");
    let wait = |cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    };
    // Typed on a free key: changed at once.
    press(settings, cx, keys_stop(&id), "space");
    keys(settings, cx, "y");
    wait(cx);
    assert_eq!(keys_of(), Some(vec!["y".to_string()]));
    // On Mark done's: asked about first, as for an action.
    press(settings, cx, keys_stop(&id), "space");
    keys(settings, cx, "e");
    wait(cx);
    assert_eq!(keys_of(), Some(vec!["y".to_string()]));
    settings
        .update(cx, |s, _, cx| {
            assert!(s.ask.is_some());
            s.confirm_ask(cx);
        })
        .unwrap();
    assert_eq!(keys_of(), Some(vec!["e".to_string()]));
    assert!(crate::shortcuts::keys("mark-done").is_empty());
    // Mark done takes it back, by the label's name in the question.
    press(settings, cx, "sc-keys-mark-done", "space");
    keys(settings, cx, "e");
    wait(cx);
    settings
        .update(cx, |s, _, cx| {
            let losers = &s.ask.as_ref().expect("asked").losers;
            assert_eq!(losers, std::slice::from_ref(&id));
            let named = s.owner.read(cx).shortcut_name(&losers[0]);
            assert_eq!(named, "Receipts");
            s.confirm_ask(cx);
        })
        .unwrap();
    assert_eq!(keys_of(), None);
    // Its button takes the key away, and the keyboard stays in the list.
    settings
        .update(cx, |s, _, cx| {
            let next = crate::shortcuts::replace(&crate::shortcuts::current(), &id, "y");
            s.apply_shortcuts(next, cx);
        })
        .unwrap();
    cx.run_until_parked();
    let first = crate::shortcuts::TABLE.len();
    press(settings, cx, ("sc-reset", first), "space");
    assert_eq!(keys_of(), None);
    settings
        .update(cx, |s, window, cx| {
            let open = s.stops.handle("palette-keys", cx);
            assert!(open.is_focused(window));
        })
        .unwrap();
    // The button over them opens the palette in the main window.
    press(settings, cx, "palette-keys", "space");
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.palette));
}

//! Nimbra in the tray: closing the main window leaves Nimbra running, checking for mail and
//! notifying, with its icon in the tray (Windows, Linux) to bring the window back.
//!
//! How the window goes away depends on the system:
//! - macOS hides it (`blur::set_visible`), as it always has: the Dock brings it back.
//! - Windows hides it too (`ShowWindow`), and shows it again as it was.
//! - Linux cannot hide a window (Wayland has no such thing), so the window closes and the
//!   app is kept here, away (`AWAY`): the next main window opens around it, as it was, with
//!   its mail, accounts and checks never stopped (`main::open_main_window`). What lived in
//!   the window goes first (`Nimbra::leave_window`). It needs no tray for that: on a desktop
//!   without one (plain GNOME) Nimbra runs on with no icon, which a notification says the
//!   first time (`say_still_running`), and opening it again brings the window back.

use std::cell::{Cell, RefCell};

use gpui::{App, AppContext as _, Entity, Window};

use crate::app::Nimbra;

#[cfg(target_os = "linux")]
#[path = "tray_linux.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "tray_windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "tray_macos.rs"]
mod platform;
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
mod platform {
    pub struct Labels {
        pub open: String,
        pub check: String,
        pub quit: String,
    }
    pub fn install(_labels: Labels) -> bool {
        false
    }
    pub fn remove() {}
    pub fn available() -> bool {
        false
    }
}

/// The id of the notification that Nimbra runs on without a window (`notify`): not about any
/// mail, so a click on it only brings the window back.
#[cfg(target_os = "linux")]
pub const STILL_RUNNING: &str = "still-running";

/// What was clicked: the icon (Open) or an item of its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clicked {
    Open,
    Check,
    Quit,
}

thread_local! {
    /// Linux: the app whose window closed to the tray, until a window opens around it again.
    static AWAY: RefCell<Option<Entity<Nimbra>>> = const { RefCell::new(None) };
    /// The icon shows: there is a tray to go back to.
    static SHOWN: Cell<bool> = const { Cell::new(false) };
    /// The settings, as loaded at launch and changed since.
    static PREFS: Cell<TrayPrefs> = const {
        Cell::new(TrayPrefs {
            keep_in_tray: true,
            unread_count: false,
            told_running: false,
        })
    };
    /// The unread count for the icon (`set_count`), kept while it doesn't show.
    static COUNT: Cell<u32> = const { Cell::new(0) };
    /// The app set the tray up at launch (`install`). Until then a change of the setting is
    /// only kept: the tests never install it, and the system's tray (AppKit's status bar on
    /// a Mac) must not be touched from them.
    static INSTALLED: Cell<bool> = const { Cell::new(false) };
}

/// The tray's preferences, only the desktop app's: kept in `tray.json` in the data folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TrayPrefs {
    /// Nimbra's icon in the tray (the menu bar on macOS), and closing the window leaves
    /// Nimbra running there. On unless turned off.
    pub keep_in_tray: bool,
    /// The unread count beside the icon (macOS only, for now): the Dock badge's number.
    /// Off unless turned on.
    pub unread_count: bool,
    /// Said once that Nimbra runs on after its window closed with no tray (Linux). This
    /// computer's own: not in a settings backup.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub told_running: bool,
}

impl Default for TrayPrefs {
    fn default() -> Self {
        TrayPrefs {
            keep_in_tray: true,
            unread_count: false,
            told_running: false,
        }
    }
}

fn prefs_path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("tray.json")
}

/// The saved preferences; the defaults where none are saved (or the file isn't understood).
pub fn load() -> TrayPrefs {
    crate::window_frame::kept()
        .then(prefs_path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> TrayPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Saves them off the main thread, written whole or not at all.
fn save(prefs: TrayPrefs) {
    let Some(path) = prefs_path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    std::thread::spawn(move || {
        let written = serde_json::to_vec(&prefs)
            .map_err(std::io::Error::other)
            .and_then(|json| crate::folders::write_whole(&path, &json));
        if written.is_err() {
            eprintln!("nimbra: could not save the tray's preferences");
        }
    });
}

/// Shows the icon in the tray as the app starts, unless turned off.
pub fn install() {
    INSTALLED.with(|i| i.set(true));
    let prefs = load();
    PREFS.with(|p| p.set(prefs));
    if prefs.keep_in_tray {
        show_icon();
    }
    #[cfg(target_os = "linux")]
    platform::watch();
}

/// Linux: the desktop's tray has just come (a bar that starts after Nimbra at login, or
/// again; GNOME's extension turned on): the icon goes in it, unless turned off.
#[cfg(target_os = "linux")]
pub fn tray_came() {
    if INSTALLED.with(Cell::get) && kept_in_tray() {
        hide_icon();
        show_icon();
    }
}

/// The settings as they are now.
fn prefs() -> TrayPrefs {
    PREFS.with(Cell::get)
}

/// The settings, for a settings backup.
pub fn for_backup() -> TrayPrefs {
    TrayPrefs {
        told_running: false,
        ..prefs()
    }
}

/// Puts a settings backup's in effect and saves them.
pub fn import(imported: TrayPrefs) {
    set_prefs(TrayPrefs {
        told_running: prefs().told_running,
        ..imported
    });
}

/// Whether Nimbra is kept in the tray (the setting, whether or not this desktop has one).
pub fn kept_in_tray() -> bool {
    prefs().keep_in_tray
}

/// Whether the icon shows the unread count: the setting, on a system that can show it.
pub fn counts_unread() -> bool {
    cfg!(target_os = "macos") && prefs().unread_count
}

/// Turns the unread count beside the icon on or off (Settings › Notifications). The app
/// works the number out again after (`update_badge`).
#[cfg(target_os = "macos")]
pub fn set_counts_unread(on: bool) {
    set_prefs(TrayPrefs {
        unread_count: on,
        ..prefs()
    });
}

/// The unread count for the icon, as the badge counts it. On Windows it shows whenever the
/// taskbar button's does; on macOS when its own setting is on.
pub fn set_count(count: u32) {
    if COUNT.with(|c| c.replace(count)) != count {
        show_count();
    }
}

/// The count the icon was last given.
#[cfg(all(test, target_os = "windows"))]
pub fn count() -> u32 {
    COUNT.with(Cell::get)
}

/// Puts the count, or none, on the icon (macOS: beside it) while it shows.
fn show_count() {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    if SHOWN.with(Cell::get) {
        let count = if cfg!(target_os = "windows") || counts_unread() {
            COUNT.with(Cell::get)
        } else {
            0
        };
        platform::set_count(count, &t!("system-taskbar-unread", n = count));
    }
}

/// Turns keeping Nimbra in the tray on or off (Settings › General): the icon comes or goes
/// at once, once the tray is set up (`install`).
pub fn set_kept_in_tray(on: bool) {
    set_prefs(TrayPrefs {
        keep_in_tray: on,
        ..prefs()
    });
}

/// Puts the settings in effect and saves them.
fn set_prefs(prefs: TrayPrefs) {
    PREFS.with(|p| p.set(prefs));
    save(prefs);
    if !INSTALLED.with(Cell::get) {
        return;
    }
    if prefs.keep_in_tray {
        show_icon();
        show_count();
    } else {
        hide_icon();
    }
}

/// Whether this desktop can show a tray icon (Linux: one with a tray; plain GNOME has
/// none without an extension).
pub fn available() -> bool {
    SHOWN.with(Cell::get) || platform::available()
}

fn show_icon() {
    if SHOWN.with(Cell::get) {
        return;
    }
    let shown = platform::install(platform::Labels {
        open: t!("tray-open").to_string(),
        check: t!("tray-check").to_string(),
        quit: t!("tray-quit").to_string(),
    });
    SHOWN.with(|s| s.set(shown));
    show_count();
}

fn hide_icon() {
    platform::remove();
    SHOWN.with(|s| s.set(false));
}

/// Whether closing the main window keeps Nimbra running: in the tray, or on Linux without
/// one too (opening Nimbra again brings the window back). macOS hides the window in any case
/// (the Dock brings it back).
pub fn keeps(_cx: &App) -> bool {
    if cfg!(target_os = "linux") {
        INSTALLED.with(Cell::get) && kept_in_tray()
    } else {
        !cfg!(target_os = "macos") && SHOWN.with(Cell::get)
    }
}

/// Whether the app is away in the tray with no window (Linux): closing its last window
/// must not quit it.
pub fn holds_app() -> bool {
    AWAY.with(|away| away.borrow().is_some())
}

/// Closes the main window to the tray.
pub fn put_away(window: &mut Window, cx: &mut App) {
    #[cfg(target_os = "linux")]
    {
        let Some(Some(app)) = window.root::<Nimbra>() else {
            return;
        };
        app.update(cx, |app, cx| app.leave_window(cx));
        AWAY.with(|away| *away.borrow_mut() = Some(app));
        window.remove_window();
        say_still_running();
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cx;
        crate::blur::set_visible(window, false);
    }
}

/// Says once, where no icon shows it, that Nimbra runs on without its window, and how to
/// bring it back or quit.
#[cfg(target_os = "linux")]
fn say_still_running() {
    if SHOWN.with(Cell::get) || prefs().told_running {
        return;
    }
    let told = TrayPrefs {
        told_running: true,
        ..prefs()
    };
    PREFS.with(|p| p.set(told));
    save(told);
    crate::freedesktop::notifications::show(
        STILL_RUNNING,
        &t!("tray-still-running"),
        &t!("tray-still-running-detail"),
        None,
        false,
        None,
        false,
    );
}

/// The argument the login entries start Nimbra with (`system::set_open_at_login`).
pub const AT_LOGIN: &str = "--background";

/// Whether Nimbra was opened at login, by its own login entry: with `AT_LOGIN`, or on the
/// Mac as a login item (`system::opened_as_login_item`). Asked once, as the app starts.
pub fn launched_at_login() -> bool {
    #[cfg(target_os = "macos")]
    if crate::system::opened_as_login_item() {
        return true;
    }
    std::env::args().skip(1).any(|arg| arg == AT_LOGIN)
}

/// Linux: starts the app away in the tray, with no window yet. False elsewhere, where the
/// window opens and is hidden instead.
pub fn start_away(cx: &mut App) -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    let app = cx.new(Nimbra::new);
    AWAY.with(|away| *away.borrow_mut() = Some(app));
    true
}

/// Brings the main window back from the tray. False when it was not away (Linux).
pub fn bring_back(cx: &mut App) -> bool {
    let Some(app) = AWAY.with(|away| away.borrow_mut().take()) else {
        return false;
    };
    #[cfg(target_os = "linux")]
    crate::freedesktop::notifications::withdraw(STILL_RUNNING);
    crate::open_main_window(cx, Some(app));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nimbra_stays_in_the_tray_unless_turned_off() {
        assert!(TrayPrefs::default().keep_in_tray);
        assert!(parse(b"{}").keep_in_tray);
        assert!(!parse(br#"{"keep_in_tray":false}"#).keep_in_tray);
        assert!(parse(b"not json").keep_in_tray);
    }

    #[test]
    fn the_unread_count_is_off_unless_turned_on() {
        assert!(!TrayPrefs::default().unread_count);
        // Saved before the count was a setting.
        assert!(!parse(br#"{"keep_in_tray":false}"#).unread_count);
        let prefs = parse(br#"{"keep_in_tray":true,"unread_count":true}"#);
        assert!(prefs.keep_in_tray && prefs.unread_count);
    }

    #[test]
    fn it_is_said_once_that_nimbra_runs_on() {
        assert!(!parse(br#"{"keep_in_tray":true}"#).told_running);
        let told = TrayPrefs {
            told_running: true,
            ..Default::default()
        };
        assert!(parse(&serde_json::to_vec(&told).unwrap()).told_running);
        // Another computer the backup goes to is told in its turn.
        PREFS.with(|p| p.set(told));
        assert!(!for_backup().told_running);
    }

    #[test]
    fn the_login_argument_is_one_the_app_reads() {
        assert_eq!(AT_LOGIN, "--background");
        assert!(AT_LOGIN.starts_with("--"));
        // nimbra-mcp starts Nimbra with it too, so an assistant doesn't open its window.
        assert_eq!(crate::mcp::relay::IN_BACKGROUND, AT_LOGIN);
    }
}

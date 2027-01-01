//! Nimbra — a mail client concept, mocked in GPUI with static data.
// A release build on Windows is a window app: no console opens with it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// First: `t!` is declared there, for every module after it.
#[macro_use]
mod i18n;
mod a11y;
mod about;
mod activation;
mod ai;
mod app;
mod app_icon;
#[cfg(target_os = "macos")]
mod appkit;
mod arrival;
mod autohide;
mod background_copy;
mod blur;
mod checking;
mod color_rules;
mod color_rules_kept;
mod composer_place;
mod csd;
mod data;
mod daylight;
mod dedup;
mod smart_import;
mod smart_mailboxes;
// How the interface follows the system's text size and contrast (Settings › Appearance).
mod display_prefs;
// Windows' accessibility display settings, read and watched.
#[cfg(target_os = "windows")]
mod display_windows;
mod drag_scroll;
mod edge_scroll;
mod editor;
mod eml_files;
mod erase;
mod flags;
mod folders;
mod frames;
#[cfg(target_os = "linux")]
mod freedesktop;
mod glide;
mod gmail_sorting;
mod help;
mod http;
mod input;
mod inspiration;
mod integration;
mod invite;
mod keyboard;
mod link_window;
mod list_look;
mod listing;
mod logging;
#[cfg(target_os = "windows")]
mod webview_drops;
// Windows' default mail app; its ProgID checks are tested everywhere.
#[cfg(any(target_os = "windows", test))]
mod mail_app_windows;
mod mail_views;
mod mcp;
mod memory;
#[cfg(target_os = "windows")]
mod network_windows;
mod news;
mod notes;
mod notify;
#[cfg(target_os = "linux")]
mod omarchy;
mod one_instance;
mod reply_later;
// macOS's low limit on open files; what it is raised to is tested on Linux too.
#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
mod open_files;
mod paste_media;
mod pending;
mod picker;
mod place;
mod popup;
mod primary;
mod print;
#[cfg(target_os = "linux")]
mod print_linux;
#[cfg(not(target_os = "macos"))]
mod program;
mod question;
mod quick_actions;
mod quitting;
mod quoted;
#[cfg(target_os = "linux")]
mod rich_editor;
mod saving;
mod scheduled_box;
mod scrollbars;
mod session;
mod shortcuts;
mod side_scroll;
mod sidebar_prefs;
mod signature_images;
mod sky;
mod space_pager;
mod storage;
mod swipe;
mod system;
#[cfg_attr(
    not(target_os = "macos"),
    expect(
        dead_code,
        reason = "only the macOS Contacts reader uses its card helpers"
    )
)]
mod system_contacts;
mod tally;
#[cfg(target_os = "windows")]
mod taskbar;
#[cfg(test)]
mod test_memory;
mod text_tail;
mod theme;
mod theme_json;
mod toast;
mod tooltip;
mod tray;
mod turns;
mod ui;
mod update;
mod usage;
mod wallpaper;
// The same on Windows, drawn by the app (its tests run everywhere).
#[cfg(any(test, target_os = "windows"))]
mod wallpaper_windows;
mod webkeys;
// Tests have the stand-in web view on the Mac (`webview`), and leave the real one's helpers unused.
#[cfg_attr(all(target_os = "macos", test), allow(dead_code))]
mod webview;
mod when;
#[cfg(target_os = "macos")]
mod widgets;
mod window_frame;
#[cfg(target_os = "windows")]
mod windows_user;
#[cfg(target_os = "linux")]
mod x11;

// The engine, as it was before it moved to its own crate: `crate::mail` and the like.
use nimbra_core::{
    blocking, contacts, discover, gmail, imap_mail, jmap, leaving, mail, mailto, microsoft,
    openpgp, outbox, rich, scheduled, sending, servers, settings, signature, smime, smtp, store,
    tls,
};

use std::borrow::Cow;

use crate::ui::to_screen;

use gpui::{
    App, AssetSource, Bounds, KeyBinding, SharedString, WindowBounds, WindowOptions, point,
    prelude::*, px, size,
};

use app::{
    AboutNimbra, ActualSize, CheckForUpdates, Compose, Diagnostics, Dismiss, DockDrafts, DockInbox,
    DockSent, DockSnoozed, DockStarred, FindInMessage, FindPrev, GoNumber, HideApp, HideOthers,
    HideWindow, MenuCommandPalette, MenuCompose, MenuFindInMessage, MenuForwardAsAttachment,
    MenuForwardMessage, MenuMarkDone, MenuMarkUnread, MenuMoveTo, MenuReload, MenuReply,
    MenuReplyAll, MenuReportSpam, MenuSearch, MenuShortcuts, MenuSnooze, MenuStar, MenuToggleList,
    MenuToggleOriginal, MenuToggleSidebar, MenuToggleTheme, MenuTrash, MenuUndo, MenuViewSource,
    Minimize, Nimbra, OpenSettings, OpenSidebarRow, Print, PrintMessage, Quit, ReleaseNotes,
    Reload, ReportProblem, ShowAll, TextBigger, TextDefault, TextSmaller, ToggleList, ToggleTheme,
    UseDarkAppearance, UseLightAppearance, UseSystemAppearance, ZoomIn, ZoomOut,
};

/// Icons are compiled into the binary so the app has no runtime file dependencies.
macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        &[$((
            concat!("icons/", $name, ".svg"),
            include_bytes!(concat!("../assets/icons/", $name, ".svg")) as &[u8],
        )),*]
    };
}

static ICONS: &[(&str, &[u8])] = icons![
    "wordmark",
    // Spaces' own (`spaces::ICONS`) and the switcher's New Space.
    "plus",
    "briefcase",
    "house",
    "heart",
    "code",
    "layers",
    "pencil",
    "sticky-note",
    "palette",
    "bell-off",
    "eye-off",
    "smile",
    "user",
    "rocket",
    "book-open",
    "check",
    "inbox",
    "wifi-off",
    "text-size",
    "star",
    "star-fill",
    "star-minus",
    "flag",
    "flag-fill",
    "flag-off",
    "clock",
    "clock-arrow-up",
    "send",
    "draft",
    "done",
    "circle-check",
    "circle-pause",
    "ring",
    "loader-circle",
    "badge-check",
    "shield-alert",
    "copy",
    "scissors",
    "clipboard-paste",
    "x",
    "minus",
    "square",
    "detach",
    "attach",
    "pop-out",
    "dock",
    "trash",
    "sign-out",
    "settings",
    "search",
    "reply",
    "reply-all",
    "forward",
    "up",
    "down",
    // The Ask panel's field: ask, and stop the answer.
    "arrow-up",
    "stop",
    "sparkles",
    "languages",
    "wand-sparkles",
    "clip",
    "grip",
    "play",
    "more",
    "tag",
    "bell",
    "users",
    "calendar",
    "map-pin",
    "phone",
    "news",
    "mails",
    "circle-ellipsis",
    "zap",
    "file",
    "image",
    "link",
    "sun",
    "moon",
    "sun-moon",
    "sidebar",
    "back",
    "next",
    "reload",
    "list",
    "mail",
    "mail-dot",
    "mail-open",
    "user-x",
    "user-clock",
    "fold",
    "unfold",
    "bold",
    "italic",
    "underline",
    "bullets",
    "numbers",
    "quote",
    "clear-format",
    "undo",
    "redo",
    "crescent",
    "strikethrough",
    "text-color",
    "font",
    "align-left",
    "outdent",
    "indent",
    "folder",
    "folder-input",
    "ban",
    "thumbs-up",
    "thumbs-down",
    "alert",
    "archive",
    "funnel",
    "cloud-off",
    "pulse",
    "eye",
    "hat-glasses",
    "lock",
    "key",
    "external",
    "printer",
    "download",
    "file-text",
    "file-plus",
    "sheet",
    "presentation",
    "music",
    "file-code",
    "film",
    "key-command",
    "key-shift",
    "key-option",
    "key-enter",
    "key-backspace",
    "key-delete",
    "key-tab",
    "key-up",
    "key-down",
    "key-left",
    "key-right",
];

/// The fonts Nimbra brings with it.
fn bundled_fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Medium.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-SemiBold.ttf").as_slice()),
        // Italic and bold italic, for the text the app draws itself (the reader):
        // without them it is upright.
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Italic.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-SemiBoldItalic.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/GeistMono-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/GeistMono-Medium.ttf").as_slice()),
        // Only for Inbox zero's Classic headline and line of the day (`theme::serif`).
        Cow::Borrowed(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf").as_slice()),
    ]
}

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(ICONS.iter().map(|(name, _)| (*name).into()).collect())
    }
}

thread_local! {
    /// The main window, to bring back when the Dock icon is clicked.
    pub(crate) static MAIN_WINDOW: std::cell::Cell<Option<gpui::AnyWindowHandle>> =
        const { std::cell::Cell::new(None) };
}

/// The main window, with its app.
pub(crate) fn main_window(_cx: &App) -> Option<gpui::WindowHandle<Nimbra>> {
    MAIN_WINDOW.with(|main| main.get())?.downcast::<Nimbra>()
}

/// Shows the main window again (Dock icon click while it is hidden).
pub(crate) fn show_main_window(cx: &mut App) {
    let opened = tray::bring_back(cx);
    if let Some(handle) = MAIN_WINDOW.with(|main| main.get()) {
        handle
            .update(cx, |_, window, _| {
                if !opened {
                    blur::set_visible(window, true);
                } else if let Some(token) = activation::take() {
                    // Opened again from the tray (Linux): in front with the token of what
                    // brought it back, if there is one (`activation`).
                    window.activate_window_with_token(token);
                }
            })
            .ok();
    }
}

/// The main window's close button (the desktop's, or the app's own frame's, `csd`). On a
/// Mac it hides the window, as ⌘W does: the Dock brings it back. Elsewhere Nimbra runs on
/// without it, still checking for mail (`tray::keeps`), or, with that turned off, quits, the same
/// way as Ctrl+Q (what has to be finished first still is: `Nimbra::finish_before_quit`).
pub(crate) fn close_main_window(window: &mut gpui::Window, cx: &mut App) {
    if cfg!(target_os = "macos") {
        blur::set_visible(window, false);
    } else if tray::keeps(cx) {
        // After this event: the window may go.
        let handle = window.window_handle();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| tray::put_away(window, cx))
                .ok();
        });
    } else {
        cx.quit();
    }
}

/// Saves where the main window is, a moment after it stops moving or resizing.
/// On Wayland only its size: the compositor places windows and never says where, so the
/// place kept from an X11 session stays as it was.
fn keep_frame(window: &mut gpui::Window, cx: &mut gpui::Context<Nimbra>) {
    let moves = std::rc::Rc::new(std::cell::Cell::new(0u64));
    let kept_place = session::wayland()
        .then(|| window_frame::load().map_or((0., 0.), |saved| (saved.frame.x, saved.frame.y)));
    cx.observe_window_bounds(window, move |_, window, cx| {
        if window.is_fullscreen() {
            return;
        }
        let (bounds, maximized) = match window.window_bounds() {
            WindowBounds::Maximized(bounds) => (bounds, true),
            WindowBounds::Windowed(bounds) => (bounds, false),
            WindowBounds::Fullscreen(_) => return,
        };
        let Some(display) = window
            .display(cx)
            .and_then(|display| display.uuid().ok())
            .map(|id| id.to_string())
        else {
            return;
        };
        let (x, y) = kept_place.unwrap_or((bounds.origin.x.into(), bounds.origin.y.into()));
        let saved = window_frame::Saved {
            frame: window_frame::Frame {
                x,
                y,
                width: bounds.size.width.into(),
                height: bounds.size.height.into(),
                maximized,
            },
            display,
        };
        moves.set(moves.get() + 1);
        let (moves, this_move) = (moves.clone(), moves.get());
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(500))
                .await;
            if moves.get() == this_move {
                cx.background_spawn(async move { window_frame::save(saved) })
                    .await;
            }
        })
        .detach();
    })
    .detach();
}

/// The keys that stay as they are, whatever is changed in Settings › Shortcuts: Quit, copy,
/// zoom, Escape, switching account. Every other key is in `shortcuts::TABLE`.
pub fn fixed_bindings() -> Vec<KeyBinding> {
    let mut bindings = vec![
        // Copies text selected in the reader.
        crate::shortcuts::fixed("secondary-c", input::Copy, Some("Mail")),
        // In the bar that finds words in a conversation, as Return goes to the next.
        KeyBinding::new("shift-enter", FindPrev, Some("FindBar")),
        KeyBinding::new("ctrl-c", input::Copy, Some("Mail")),
        // Windows' and Linux's older key for it (`input::insert_keys`).
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-insert", input::Copy, Some("Mail")),
        // Selects all of the email that has the keyboard (Linux's WPE views draw in the app).
        #[cfg(target_os = "linux")]
        KeyBinding::new("ctrl-a", input::SelectAll, Some("NimbraEmail")),
        KeyBinding::new("escape", Dismiss, None),
        // ⌘+ makes emails' text bigger, as in Mail and Safari; ⌘= too: ⌘+ is ⌘⇧= on most
        // keyboards.
        crate::shortcuts::fixed("secondary-=", TextBigger, None),
        crate::shortcuts::fixed("secondary-+", TextBigger, None),
        crate::shortcuts::fixed("secondary--", TextSmaller, None),
        crate::shortcuts::fixed("secondary-0", TextDefault, None),
        // With ⌥, the whole interface.
        crate::shortcuts::fixed("alt-secondary-=", ZoomIn, None),
        crate::shortcuts::fixed("alt-secondary-+", ZoomIn, None),
        crate::shortcuts::fixed("alt-secondary--", ZoomOut, None),
        crate::shortcuts::fixed("alt-secondary-0", ActualSize, None),
        crate::shortcuts::fixed("secondary-q", Quit, None),
        crate::shortcuts::fixed("alt-secondary-h", HideOthers, None),
        crate::shortcuts::fixed("alt-shift-secondary-i", ReportProblem, None),
        // Walking the window: ← to the sidebar (a shortcut of the table), → back with what
        // is under the cursor.
        KeyBinding::new(
            "right",
            OpenSidebarRow,
            Some("Mail && Sidebar && !TextInput"),
        ),
        crate::shortcuts::fixed("secondary-1", GoNumber(1), Some("Mail")),
        crate::shortcuts::fixed("secondary-2", GoNumber(2), Some("Mail")),
        crate::shortcuts::fixed("secondary-3", GoNumber(3), Some("Mail")),
        crate::shortcuts::fixed("secondary-4", GoNumber(4), Some("Mail")),
        crate::shortcuts::fixed("secondary-5", GoNumber(5), Some("Mail")),
        crate::shortcuts::fixed("secondary-6", GoNumber(6), Some("Mail")),
        crate::shortcuts::fixed("secondary-7", GoNumber(7), Some("Mail")),
        crate::shortcuts::fixed("secondary-8", GoNumber(8), Some("Mail")),
        crate::shortcuts::fixed("secondary-9", GoNumber(9), Some("Mail")),
        // Escape belongs to the message editor while it has the keyboard (it closes its
        // link box). Its formatting and the composer's keys come from the table.
        KeyBinding::new("escape", gpui::NoAction, Some("Editor")),
    ];
    // The search panel's switch had ⌥⇥ before it was a shortcut of the table: it stays on a
    // Mac. Elsewhere Alt+Tab is the system's, and never comes here.
    if cfg!(target_os = "macos") {
        bindings.push(KeyBinding::new(
            "alt-tab",
            crate::app::SearchAnywhere,
            Some(crate::shortcuts::FINDER),
        ));
    }
    crate::shortcuts::unique(bindings)
}

/// The fixed keys a shortcut cannot take, each with what it does (the editor's own keys
/// are not the app's, and are left out).
pub fn fixed_keys() -> Vec<(String, SharedString)> {
    fixed_bindings()
        .iter()
        .filter(|binding| !binding.action().as_any().is::<gpui::NoAction>())
        .map(|binding| {
            let key = binding
                .keystrokes()
                .iter()
                .map(|k| k.unparse(crate::shortcuts::OS))
                .collect::<Vec<_>>()
                .join(" ");
            (key, fixed_name(binding.action().name()))
        })
        .collect()
}

/// `fixed_keys`, and the Spaces' while there are any, for a quick action's key or one given to
/// a row of the palette: neither takes the place of a Space's (`spaces::space_key_label`).
pub fn fixed_in_mail() -> Vec<(String, SharedString)> {
    let mut keys = fixed_keys();
    if app::spaces::space_keys_on() {
        let spaces = app::spaces::space_keys();
        let own = spaces.iter().filter(|key| !shortcuts::in_table(key));
        keys.extend(own.map(|key| (key.to_string(), t!("shortcuts-fixed-go-space"))));
    }
    keys
}

/// The fixed keys that the shortcut `id` cannot take.
pub fn fixed_for(id: &str) -> Vec<(String, SharedString)> {
    match id.starts_with(shortcuts::ROW) {
        true => fixed_in_mail(),
        false => fixed_keys(),
    }
}

/// What a fixed key does, as the conflict prompt says it.
fn fixed_name(action: &str) -> SharedString {
    match action.rsplit("::").next().unwrap_or(action) {
        "SendMail" => t!("shortcuts-fixed-send-mail"),
        "SaveDraft" => t!("shortcuts-fixed-save-draft"),
        "ToggleFullCompose" => t!("shortcuts-fixed-toggle-full-compose"),
        "Undo" => t!("shortcuts-fixed-undo"),
        "Copy" => t!("shortcuts-fixed-copy"),
        "Dismiss" => t!("shortcuts-fixed-dismiss"),
        "Confirm" => t!("shortcuts-fixed-confirm"),
        "ZoomIn" => t!("shortcuts-fixed-zoom-in"),
        "ZoomOut" => t!("shortcuts-fixed-zoom-out"),
        "ActualSize" => t!("shortcuts-fixed-actual-size"),
        "TextBigger" => t!("shortcuts-fixed-text-bigger"),
        "TextSmaller" => t!("shortcuts-fixed-text-smaller"),
        "TextDefault" => t!("shortcuts-fixed-text-default"),
        "Quit" => t!("shortcuts-fixed-quit"),
        "HideApp" => t!("shortcuts-fixed-hide-app"),
        "HideOthers" => t!("shortcuts-fixed-hide-others"),
        "Minimize" => t!("shortcuts-fixed-minimize"),
        "OpenSettings" => t!("shortcuts-fixed-open-settings"),
        "ReportProblem" => t!("shortcuts-fixed-report-problem"),
        "Diagnostics" => t!("shortcuts-fixed-diagnostics"),
        "Print" => t!("shortcuts-fixed-print"),
        "PrintMessage" => t!("shortcuts-fixed-print-message"),
        "OpenSidebarRow" => t!("shortcuts-fixed-open-sidebar-row"),
        "GoNumber" => t!("shortcuts-fixed-go-number"),
        "GoSpace" => t!("shortcuts-fixed-go-space"),
        "HideWindow" => t!("shortcuts-fixed-hide-window"),
        "SearchAnywhere" => t!("shortcuts-action-search-anywhere"),
        _ => t!("shortcuts-fixed-other"),
    }
}

/// A menu item for an action whose keys can be changed. macOS gives the item the action's
/// first key that works anywhere in the app as its key equivalent. An action with no such
/// key (only letters, say, which would fire while typing) goes through its `twin`, which
/// has no key, and the title names the key instead.
fn shortcut_item(
    title: SharedString,
    id: &str,
    action: impl gpui::Action,
    twin: impl gpui::Action,
) -> gpui::MenuItem {
    let anywhere = shortcuts::find(id).is_some_and(|shortcut| {
        shortcuts::keys(id)
            .iter()
            .any(|key| shortcuts::context_for(shortcut, key).is_none())
    });
    if anywhere {
        gpui::MenuItem::action(title, action)
    } else {
        gpui::MenuItem::action(with_key(title, id), twin)
    }
}

/// "Reply  (R)": a title with the action's key, for an item without a key equivalent.
fn with_key(title: SharedString, id: &str) -> SharedString {
    let key = shortcuts::label(id);
    if key.is_empty() {
        title
    } else {
        format!("{title}  ({key})").into()
    }
}

/// The menu bar. Items only carry shortcuts that use ⌘ and never clash with the message
/// editor; the rest (E, R, S…) are menu-only twins without a shortcut, so a letter typed in
/// the editor never triggers them. See `MenuReply` and friends.
fn app_menus() -> Vec<gpui::Menu> {
    use gpui::{Menu, MenuItem, OsAction};
    vec![
        Menu {
            disabled: false,
            name: "Nimbra".into(),
            windows_menu: false,
            items: vec![
                MenuItem::action(t!("menu-app-about-nimbra"), AboutNimbra),
                MenuItem::action(t!("menu-app-check-for-updates"), CheckForUpdates),
                MenuItem::separator(),
                MenuItem::action(t!("menu-app-settings"), OpenSettings),
                MenuItem::separator(),
                MenuItem::action(t!("menu-app-hide-nimbra"), HideApp),
                MenuItem::action(t!("menu-app-hide-others"), HideOthers),
                MenuItem::action(t!("menu-app-show-all"), ShowAll),
                MenuItem::separator(),
                MenuItem::action(t!("menu-app-quit-nimbra"), Quit),
            ],
        },
        Menu {
            disabled: false,
            name: t!("menu-file"),
            windows_menu: false,
            items: vec![
                shortcut_item(t!("menu-file-new-message"), "compose", Compose, MenuCompose),
                shortcut_item(t!("menu-file-check-for-mail"), "reload", Reload, MenuReload),
                MenuItem::separator(),
                MenuItem::action(t!("menu-file-print-conversation"), Print),
                MenuItem::action(t!("menu-file-print-this-message"), PrintMessage),
                MenuItem::separator(),
                MenuItem::action(t!("menu-file-close-window"), HideWindow),
            ],
        },
        // The Edit menu gives ⌘X, ⌘C, ⌘V and ⌘A to whichever view has the keyboard,
        // including the message editor (a web view only gets them through the menu).
        Menu {
            disabled: false,
            name: t!("menu-edit"),
            windows_menu: false,
            items: vec![
                MenuItem::os_action(t!("menu-edit-cut"), input::Cut, OsAction::Cut),
                MenuItem::os_action(t!("menu-edit-copy"), input::Copy, OsAction::Copy),
                MenuItem::os_action(t!("menu-edit-paste"), input::Paste, OsAction::Paste),
                MenuItem::os_action(
                    t!("menu-edit-select-all"),
                    input::SelectAll,
                    OsAction::SelectAll,
                ),
                MenuItem::separator(),
                MenuItem::action(t!("menu-edit-find-mail"), MenuSearch),
                shortcut_item(
                    t!("shortcuts-action-find-in-message"),
                    "find-in-message",
                    FindInMessage,
                    MenuFindInMessage,
                ),
                MenuItem::action(
                    with_key(t!("menu-edit-command-palette"), "command-palette"),
                    MenuCommandPalette,
                ),
            ],
        },
        Menu {
            disabled: false,
            name: t!("menu-view"),
            windows_menu: false,
            items: vec![
                MenuItem::action(t!("menu-view-show-or-hide-sidebar"), MenuToggleSidebar),
                shortcut_item(
                    t!("menu-view-show-or-hide-list"),
                    "toggle-list",
                    ToggleList,
                    MenuToggleList,
                ),
                MenuItem::action(
                    t!("menu-view-original-formatting-or-reader"),
                    MenuToggleOriginal,
                ),
                MenuItem::separator(),
                MenuItem::action(t!("menu-view-default-text-size"), TextDefault),
                MenuItem::action(t!("menu-view-bigger-text"), TextBigger),
                MenuItem::action(t!("menu-view-smaller-text"), TextSmaller),
                MenuItem::separator(),
                MenuItem::action(t!("menu-view-actual-size"), ActualSize),
                MenuItem::action(t!("menu-view-zoom-in"), ZoomIn),
                MenuItem::action(t!("menu-view-zoom-out"), ZoomOut),
                MenuItem::separator(),
                // Checked by `set_menu_check`, which finds it by these titles.
                MenuItem::submenu(Menu {
                    disabled: false,
                    name: t!("menu-appearance"),
                    windows_menu: false,
                    items: vec![
                        MenuItem::action(t!("menu-appearance-system"), UseSystemAppearance),
                        MenuItem::action(t!("menu-appearance-light"), UseLightAppearance),
                        MenuItem::action(t!("menu-appearance-dark"), UseDarkAppearance),
                        MenuItem::separator(),
                        shortcut_item(
                            t!("menu-appearance-switch-light-and-dark"),
                            "toggle-theme",
                            ToggleTheme,
                            MenuToggleTheme,
                        ),
                    ],
                }),
            ],
        },
        Menu {
            disabled: false,
            name: t!("menu-message"),
            windows_menu: false,
            items: vec![
                MenuItem::action(with_key(t!("menu-message-reply"), "reply"), MenuReply),
                MenuItem::action(
                    with_key(t!("menu-message-reply-all"), "reply-all"),
                    MenuReplyAll,
                ),
                MenuItem::action(
                    with_key(t!("menu-message-forward"), "forward-message"),
                    MenuForwardMessage,
                ),
                MenuItem::action(
                    t!("menu-message-forward-as-attachment"),
                    MenuForwardAsAttachment,
                ),
                MenuItem::action(t!("menu-message-view-source"), MenuViewSource),
                MenuItem::separator(),
                MenuItem::action(
                    with_key(t!("menu-message-mark-done"), "mark-done"),
                    MenuMarkDone,
                ),
                MenuItem::action(
                    with_key(t!("menu-message-mark-read-or-unread"), "mark-unread"),
                    MenuMarkUnread,
                ),
                MenuItem::action(with_key(t!("menu-message-star"), "toggle-star"), MenuStar),
                MenuItem::action(with_key(t!("menu-message-snooze"), "snooze"), MenuSnooze),
                MenuItem::action(with_key(t!("menu-message-move-to"), "move-to"), MenuMoveTo),
                MenuItem::action(t!("menu-message-move-to-trash"), MenuTrash),
                MenuItem::action(
                    with_key(t!("menu-message-report-spam"), "report-spam"),
                    MenuReportSpam,
                ),
                MenuItem::separator(),
                MenuItem::action(with_key(t!("menu-message-undo"), "undo"), MenuUndo),
            ],
        },
        Menu {
            disabled: false,
            name: t!("menu-window"),
            windows_menu: true,
            items: vec![
                MenuItem::action(t!("menu-window-minimize"), Minimize),
                MenuItem::action(t!("menu-window-close-window"), HideWindow),
            ],
        },
        Menu {
            disabled: false,
            name: t!("menu-help"),
            windows_menu: false,
            items: vec![
                MenuItem::action(t!("menu-help-report-a-problem"), ReportProblem),
                MenuItem::action(
                    with_key(t!("menu-help-keyboard-shortcuts"), "shortcuts"),
                    MenuShortcuts,
                ),
                MenuItem::action(t!("menu-help-release-notes"), ReleaseNotes),
                MenuItem::separator(),
                MenuItem::action(t!("menu-help-diagnostics"), Diagnostics),
            ],
        },
    ]
}

/// Binds every key again, with the shortcuts in effect (`shortcuts::current`), and sets the
/// menu bar to show them, and the Dock menu, in the language shown. At launch, and whenever
/// a shortcut or the language changes.
pub fn apply_shortcuts(cx: &mut App) {
    cx.clear_key_bindings();
    input::bind_keys(cx);
    cx.bind_keys(app::compose_pill_bindings());
    cx.bind_keys(app::label_sheet_bindings());
    cx.bind_keys(app::space_sheet_bindings());
    cx.bind_keys(app::rule_sheet_bindings());
    cx.bind_keys(app::account_link_bindings());
    cx.bind_keys(app::settings_key_bindings());
    cx.bind_keys(app::palette_key_bindings());
    // Tab into the open conversation and through it; before the table, as below.
    cx.bind_keys(app::reader_key_bindings());
    // ⌃1 to ⌃9 (Alt off a Mac), only while there are Spaces, and before the table: a key a
    // preset or the user gave to something else stays theirs.
    if app::spaces::space_keys_on() {
        cx.bind_keys(app::spaces::space_bindings());
    }
    // Only those no shortcut has now (`quick_actions::key_of`).
    let current = shortcuts::current();
    cx.bind_keys(quick_actions::bindings());
    cx.bind_keys(shortcuts::bindings(&current));
    cx.bind_keys(fixed_bindings());
    cx.bind_keys(input::palette_bindings(&current));
    cx.set_menus(app_menus());
    cx.set_dock_menu(dock_menu());
}

/// The Dock icon's menu.
fn dock_menu() -> Vec<gpui::MenuItem> {
    use gpui::MenuItem;
    vec![
        MenuItem::action(t!("menu-dock-new-message"), Compose),
        MenuItem::separator(),
        MenuItem::action(t!("menu-dock-inbox"), DockInbox),
        MenuItem::action(t!("menu-dock-starred"), DockStarred),
        MenuItem::action(t!("menu-dock-snoozed"), DockSnoozed),
        MenuItem::action(t!("menu-dock-drafts"), DockDrafts),
        MenuItem::action(t!("menu-dock-sent"), DockSent),
    ]
}

/// Whether a render node's GPU is virtio's (vendor 0x1af4): only a virtual machine has
/// one.
#[cfg(target_os = "linux")]
fn virtio_gpu() -> bool {
    let Ok(nodes) = std::fs::read_dir("/sys/class/drm") else {
        return false;
    };
    nodes.flatten().any(|node| {
        node.file_name().to_string_lossy().starts_with("renderD")
            && std::fs::read_to_string(node.path().join("device/vendor"))
                .is_ok_and(|vendor| vendor.trim() == "0x1af4")
    })
}

fn main() {
    memory::shape_heap();
    // Started by an assistant as its MCP helper (an AppImage's one program): relay, and
    // nothing of the app.
    if std::env::args().nth(1).as_deref() == Some("--mcp") {
        let code = mcp::relay::run();
        std::process::exit(if code == std::process::ExitCode::SUCCESS {
            0
        } else {
            1
        });
    }
    // An assistant's question alone, about a made-up message (`scripts/assistant-demo.sh`):
    // no account is read and nothing is sent.
    #[cfg(all(target_os = "macos", debug_assertions))]
    if let Some(message) = std::env::var_os("NIMBRA_SEND_WINDOW") {
        folders::install();
        popup::install();
        gpui_platform::application()
            .with_assets(Assets)
            .with_quit_mode(gpui::QuitMode::Explicit)
            .run(move |cx: &mut App| {
                cx.text_system()
                    .add_fonts(bundled_fonts())
                    .expect("bundled fonts should load");
                let language = crate::settings::load().language;
                crate::i18n::set(crate::i18n::resolve(language.as_deref()));
                crate::scrollbars::init();
                app::send_window::try_out(&message, cx);
            });
        return;
    }
    // In a VM with a virtio GPU, Mesa's virgl OpenGL driver passes GPUI's surface check but
    // never presents a frame: the window stays empty. Software OpenGL (llvmpipe) draws. A
    // VM's own Vulkan driver (Venus), when there is one, is still taken before OpenGL. One
    // set by the user stays, 0 too.
    #[cfg(target_os = "linux")]
    let software_gl = std::env::var_os("LIBGL_ALWAYS_SOFTWARE").is_none() && virtio_gpu();
    #[cfg(target_os = "linux")]
    if software_gl {
        // SAFETY: first thing in main, before any other thread exists.
        unsafe { std::env::set_var("LIBGL_ALWAYS_SOFTWARE", "1") };
    }
    // Started by the portable copy it replaced: once that one has ended (`update_windows`).
    #[cfg(target_os = "windows")]
    update::wait_for_previous();
    logging::install();
    // A second launch brings the running Nimbra forward instead (Windows; a Mac never
    // starts a second copy).
    if !one_instance::claim() {
        return;
    }
    // WebView2 draws in a child window, which a DirectComposition window covers: the reader
    // and the editor would be blank. GPUI draws without it when this is set.
    // WebView2 keeps its files in the app's cache folder, not next to the app.
    #[cfg(target_os = "windows")]
    // SAFETY: first thing in main, before any other thread exists.
    unsafe {
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "1");
        if let Some(cache) = folders::cache() {
            std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", cache.join("WebView2"));
        }
    }
    // What is printed goes to the debug log, where there is no terminal to print to.
    logging::keep_in_file();
    #[cfg(target_os = "linux")]
    if software_gl {
        eprintln!("nimbra: virtio GPU: software OpenGL (LIBGL_ALWAYS_SOFTWARE=1)");
    }
    // Room for many accounts' stores and connections.
    #[cfg(target_os = "macos")]
    open_files::raise_limit();
    // The engine's folders, before it opens anything.
    folders::install();
    // The programs a portable copy's last update set aside, now that they have ended.
    #[cfg(target_os = "windows")]
    update::remove_replaced();
    // Reads the account's sign-in and mail while the app and its window start.
    app::prefetch();
    // Whether WebKit's sandbox runs here, tried while the window is made: the first web view
    // waits for the answer.
    #[cfg(target_os = "linux")]
    let _ = std::thread::Builder::new()
        .name("nimbra-sandbox".into())
        .spawn(webview::wpe::chosen);
    // Assistants, if the user turned them on (`mcp`): their own thread.
    mcp::start_if_on();
    // The desktop widgets ask the running app what to show.
    #[cfg(target_os = "macos")]
    widgets::start();
    memory::install();
    // Before any window builds its pipelines.
    erase::install();
    quitting::install();
    popup::install();
    // Nimbra quits by itself when its last window closes (`on_window_closed`), unless it is
    // away in the tray (`tray`): GPUI's own quitting with the last window (Windows, Linux)
    // would end it there.
    let app = gpui_platform::application()
        .with_assets(Assets)
        .with_quit_mode(gpui::QuitMode::Explicit);
    // Wayland or X11, as the session is (`session`).
    #[cfg(target_os = "linux")]
    let app = session::choose(app);
    // Clicking the Dock icon while the window is hidden brings it back.
    app.on_reopen(show_main_window);
    // Links from other apps, also the one that launched Nimbra: they wait for the app.
    app.on_open_urls(|urls| integration::post(integration::Event::OpenUrls(urls)));
    app.run(|cx: &mut App| {
        session::note(cx);
        // WPE WebKit's, for the emails drawn by the app (Linux).
        #[cfg(target_os = "linux")]
        webview::wpe::install(cx);
        // Blitz's, the other engine they can be drawn with (Linux).
        #[cfg(target_os = "linux")]
        webview::blitz::install(cx);
        integration::install();
        // The icon picked in Settings, back on the Dock.
        app_icon::restore();
        app::install_system_actions(cx);
        cx.text_system()
            .add_fonts(bundled_fonts())
            .expect("bundled fonts should load");

        // Arrows and the like go to a web view that has the keyboard, not through GPUI.
        webkeys::install();
        cx.on_action(|_: &AboutNimbra, _| about::show());
        cx.on_action(|_: &ReportProblem, cx| help::report_problem(cx));
        cx.on_action(|_: &ReleaseNotes, cx| help::release_notes(cx));
        cx.on_action(|_: &HideApp, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        // ⌘Q from any window. ⌘W in a window other than the main one (a message, a
        // composer, Settings) closes it; the main window handles its own ⌘W (it hides).
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &HideWindow, cx| {
            let main = MAIN_WINDOW.with(|main| main.get());
            if let Some(window) = cx.active_window()
                && Some(window) != main
            {
                // After this key press is handled: the window is busy dispatching it now.
                cx.defer(move |cx| {
                    window
                        .update(cx, |_, window, _| window.remove_window())
                        .ok();
                });
            }
        });
        // The language, before any menu or window says anything.
        let settings = crate::settings::load();
        crate::i18n::set(crate::i18n::resolve(settings.language.as_deref()));
        crate::notify::set_actions(&settings.notification_actions);
        // The keys and the menu bar, with the shortcuts changed on this Mac.
        shortcuts::set_current(shortcuts::load());
        quick_actions::set_current(quick_actions::load());
        apply_shortcuts(cx);
        question::init(cx);

        // The interface zoom and colours, before anything is sized or drawn: the size
        // picked, times the system's text size unless that is not followed.
        crate::display_prefs::init();
        crate::ui::apply_interface_size(settings.interface_zoom);
        crate::theme::set_colors(settings.theme_colors);
        crate::theme::set_custom(settings.custom_colors.clone());
        crate::scrollbars::init();
        // The tray icon first: opened at login (`--background`) with Nimbra kept in the
        // tray, it starts there, checking for mail, with no window (`tray::start_away`).
        // A Mac has no tray to keep it in but always hides the window: the Dock brings it
        // back.
        tray::install();
        let away = tray::launched_at_login() && (cfg!(target_os = "macos") || tray::keeps(cx));
        if !(away && tray::start_away(cx)) {
            open_main_window(cx, None);
            if away {
                // Windows and macOS: hidden at once, as the close button does.
                if let Some(main) = MAIN_WINDOW.with(|main| main.get()) {
                    main.update(cx, |_, window, cx| tray::put_away(window, cx))
                        .ok();
                }
                // And out of the front, so the window that was there keeps the focus.
                #[cfg(target_os = "macos")]
                system::hide_app();
            }
        }
        // Quit with the main window. A menu pop-up closing must not end the app.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() && !tray::holds_app() {
                cx.quit();
            }
        })
        .detach();
        // Set up notifications before anything else, so a click on one that launched the
        // app is not missed (it waits in `integration` until the app reads it).
        notify::show_while_active();
        if !away {
            cx.activate(true);
        }
    });
}

/// Opens the main window, around `app` when it comes back from the tray (Linux and
/// Windows: `tray`), else around a new app.
pub(crate) fn open_main_window(cx: &mut App, app: Option<gpui::Entity<Nimbra>>) {
    // At the zoom, but never larger than the screen it opens on (a large interface size on
    // a small screen): the panes give way below it.
    let least = crate::ui::min_window_size(
        crate::ui::MIN_WINDOW,
        crate::ui::zoom(),
        crate::ui::main_screen_room(cx),
    );
    let min_size = (f32::from(least.width), f32::from(least.height));
    // Back where it was, on the same display, if that is still connected.
    let saved = window_frame::load().and_then(|saved| {
        let display = cx
            .displays()
            .into_iter()
            .find(|d| d.uuid().is_ok_and(|id| id.to_string() == saved.display))?;
        let mut whole = window_frame::Frame::of(display.bounds());
        // Wayland never says where a window is, so its place was not kept on this display
        // (`keep_frame`): only its size counts, whichever display it was on.
        if session::wayland() {
            (whole.x, whole.y) = (0., 0.);
        }
        Some((
            display.id(),
            window_frame::clamp(saved.frame, &[whole], min_size)?,
        ))
    });
    // Its own size, or the screen's at a large interface size.
    let first = crate::ui::min_window_size(
        (1480., 920.),
        crate::ui::zoom(),
        crate::ui::main_screen_room(cx),
    );
    let mut bounds = Bounds::centered(None, first, cx);
    // NIMBRA_SHIFT=<px> nudges the window sideways (used to test the backdrop blur).
    if let Some(shift) = std::env::var("NIMBRA_SHIFT")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        bounds.origin.x += to_screen(shift);
    }
    let window_bounds = match saved {
        Some((_, frame)) => {
            let restored = Bounds::new(
                point(px(frame.x), px(frame.y)),
                size(px(frame.width), px(frame.height)),
            );
            if frame.maximized {
                WindowBounds::Maximized(restored)
            } else {
                WindowBounds::Windowed(restored)
            }
        }
        None => WindowBounds::Windowed(bounds),
    };
    let main_window = cx
        .open_window_sync(
            WindowOptions {
                window_background: crate::ui::main_window_background(),
                window_min_size: Some(least),
                ..crate::ui::app_window(
                    "Nimbra",
                    window_bounds,
                    saved.map(|(display, _)| display),
                    18.,
                )
            },
            |window, cx| {
                // Where Geist's capitals sit in a line, so avatars centre their initials. Not
                // before the window is made: it waits for the system's fonts (Linux).
                crate::ui::measure_capitals(cx);
                blur::apply(window, crate::ui::sidebar_blur());
                // The desktop switching between light and dark (macOS tells the app
                // through AppKit, `integration`).
                #[cfg(not(target_os = "macos"))]
                window
                    .observe_window_appearance(|_, _| {
                        integration::post(integration::Event::Appearance)
                    })
                    .detach();
                // The glass shows the desktop picture, not the windows behind.
                wallpaper::install(window);
                // Hovers and the pointer follow it with another app in front too.
                blur::track_pointer_always(window);
                // The close button hides it, sends it to the tray or quits.
                window.on_window_should_close(cx, |window, cx| {
                    close_main_window(window, cx);
                    false
                });
                // The app as it was when its window was closed to the tray, or a new one.
                let view = app.unwrap_or_else(|| cx.new(Nimbra::new));
                view.update(cx, |_, cx| keep_frame(window, cx));
                window.focus(&view.read(cx).focus_handle(), cx);
                view
            },
        )
        .expect("window should open");
    MAIN_WINDOW.with(|main| main.set(Some(main_window.into())));
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{KeyContext, Keymap};

    /// Every key the app binds, as `apply_shortcuts` binds them.
    fn keymap() -> Keymap {
        keymap_with(&Default::default())
    }

    fn keymap_with(overrides: &shortcuts::Overrides) -> Keymap {
        let mut keymap = Keymap::new(input::bindings());
        keymap.add_bindings(app::compose_pill_bindings());
        keymap.add_bindings(app::label_sheet_bindings());
        keymap.add_bindings(app::space_sheet_bindings());
        keymap.add_bindings(app::rule_sheet_bindings());
        keymap.add_bindings(app::reader_key_bindings());
        keymap.add_bindings(shortcuts::bindings(overrides));
        keymap.add_bindings(fixed_bindings());
        keymap.add_bindings(input::palette_bindings(overrides));
        keymap
    }

    /// Compose and Print have these keys off a Mac: given to them here, so it is so on each.
    #[test]
    fn the_palettes_keys_win_over_the_shortcuts() {
        let overrides = [("compose", "ctrl-n"), ("print", "ctrl-p")]
            .map(|(id, key)| (id.to_string(), vec![key.to_string()]));
        let keymap = keymap_with(&overrides.into());
        for (key, moves, else_runs) in [
            ("ctrl-n", "text_input::Down", "nimbra::Compose"),
            ("ctrl-p", "text_input::Up", "nimbra::Print"),
        ] {
            let first = |path: &[&str]| run(&keymap, path, &[key]).into_iter().next();
            assert_eq!(
                first(&["Mail", "Palette", "TextInput"]).as_deref(),
                Some(moves)
            );
            assert_eq!(
                first(&["Mail", "Finder", "TextInput"]).as_deref(),
                Some(moves)
            );
            assert_eq!(first(&["Modal SpaceMenu"]).as_deref(), Some(moves));
            assert_eq!(first(&["Mail", "TextInput"]).as_deref(), Some(else_runs));
        }

        // If the user moves Ctrl+P from Print onto `command-palette`, keep it able to close.
        let custom = [
            ("command-palette".to_string(), vec!["ctrl-p".to_string()]),
            ("print".to_string(), Vec::new()),
        ];
        let keymap = keymap_with(&custom.into());
        assert_eq!(
            run(&keymap, &["Mail", "Palette", "TextInput"], &["ctrl-p"])
                .into_iter()
                .next()
                .as_deref(),
            Some("nimbra::TogglePalette")
        );
    }

    /// The actions `keys` (one keystroke after another) run with the keyboard in `path`
    /// (the key contexts from the window's root down).
    fn run(keymap: &Keymap, path: &[&str], keys: &[&str]) -> Vec<String> {
        let path: Vec<KeyContext> = path.iter().map(|c| KeyContext::parse(c).unwrap()).collect();
        let mut typed = Vec::new();
        let mut actions = Vec::new();
        for key in keys {
            typed.push(crate::shortcuts::keystroke(key).unwrap());
            let (bindings, pending) = keymap.bindings_for_input(&typed, &path);
            actions.extend(bindings.iter().map(|b| b.action().name().to_string()));
            if !pending {
                typed.clear();
            }
        }
        actions
    }

    /// Keys typed in a sheet over the main window (a password, say): bare letters,
    /// digits, punctuation, the list's keys, and the composer's and mail view's chords.
    fn typed_keys() -> Vec<String> {
        let mut keys: Vec<String> = ('a'..='z').map(String::from).collect();
        keys.extend(('a'..='z').map(|c| format!("shift-{c}")));
        keys.extend(('0'..='9').map(String::from));
        keys.extend(
            [
                "-",
                "=",
                "/",
                "shift-/",
                "?",
                ".",
                ",",
                "[",
                "]",
                "space",
                "shift-space",
                "enter",
                "backspace",
                "delete",
                "up",
                "down",
                "home",
                "end",
                "cmd-enter",
                "ctrl-enter",
                "cmd-s",
                "cmd-shift-a",
                "cmd-shift-enter",
                "cmd-shift-f",
                "cmd-shift-s",
                "cmd-z",
                "cmd-shift-z",
                "ctrl-y",
                "ctrl-home",
                "ctrl-end",
                "cmd-f",
                "cmd-backspace",
                "cmd-1",
                "cmd-up",
                // The fields' word and line keys.
                "alt-left",
                "alt-right",
                "alt-shift-left",
                "alt-shift-right",
                "shift-cmd-left",
                "shift-cmd-right",
                "shift-home",
                "shift-end",
                "alt-backspace",
                "alt-delete",
                "cmd-delete",
                "ctrl-e",
            ]
            .map(String::from),
        );
        keys
    }

    /// The characters `font` has a glyph for, by the ranges of its character maps (format 4,
    /// the one the bundled fonts have). A range is taken whole, so it can only say more than
    /// the font has.
    fn mapped(font: &[u8]) -> Vec<std::ops::RangeInclusive<u32>> {
        let u16_at = |at: usize| u32::from(u16::from_be_bytes([font[at], font[at + 1]]));
        let u32_at = |at: usize| ((u16_at(at) << 16) | u16_at(at + 2)) as usize;
        let cmap = (0..u16_at(4) as usize)
            .map(|n| 12 + n * 16)
            .find(|&at| &font[at..at + 4] == b"cmap")
            .map(|at| u32_at(at + 8))
            .expect("a character map");
        (0..u16_at(cmap + 2) as usize)
            .flat_map(|n| {
                let map = cmap + u32_at(cmap + 4 + n * 8 + 4);
                assert_eq!(u16_at(map), 4, "the character map's format");
                // The ranges' ends, two bytes more, then their starts.
                let size = u16_at(map + 6) as usize;
                (0..size / 2).map(move |n| {
                    let end = map + 14 + n * 2;
                    u16_at(end + size + 2)..=u16_at(end)
                })
            })
            .collect()
    }

    /// Geist comes with six Greek letters only, and draws ω as Ω ("ΓνΩστοποιήσεις"). They are
    /// taken out of the fonts' character maps, so the system's font draws the whole word. A
    /// new version of the fonts brings them back.
    #[test]
    fn no_bundled_font_has_a_few_greek_letters() {
        // The micro sign is no Greek letter: Geist keeps its own ("µs").
        let geist = mapped(&super::bundled_fonts()[0]);
        assert!(geist.iter().any(|r| r.contains(&0xb5)));
        for (n, font) in super::bundled_fonts().iter().enumerate() {
            let mapped = mapped(font);
            assert!(mapped.iter().any(|r| r.contains(&u32::from('A'))), "{n}");
            for letter in 0x370..=0x3ff {
                assert!(
                    !mapped.iter().any(|r| r.contains(&letter)),
                    "font {n} maps {letter:#x}"
                );
            }
        }
    }

    /// A field's action for a key with the main modifier: `mac`'s with ⌘, `other`'s with
    /// Ctrl on Linux and Windows.
    fn by_system(mac: &str, other: &str) -> &'static str {
        let name = if cfg!(target_os = "macos") {
            mac
        } else {
            other
        };
        format!("text_input::{name}").leak()
    }

    #[test]
    fn keys_in_a_sheet_never_reach_the_window_beneath() {
        let keymap = keymap();
        // With a field of the sheet focused, only the field's own keys apply; with none
        // (a dialog's buttons), none at all.
        for path in [vec![shortcuts::MODAL, "TextInput"], vec![shortcuts::MODAL]] {
            for key in typed_keys() {
                for action in run(&keymap, &path, &[key.as_str()]) {
                    assert!(
                        action.starts_with("text_input::"),
                        "{key} in {path:?} runs {action}"
                    );
                }
            }
            // Sequences too (G then I: Inbox).
            for second in ["i", "s", "d", "t", "a", "b", "l"] {
                let actions = run(&keymap, &path, &["g", second]);
                assert!(
                    actions.is_empty(),
                    "g {second} in {path:?} runs {actions:?}"
                );
            }
        }
        // A field in a sheet moves and deletes by word and line as anywhere else.
        for (key, action) in [
            ("alt-left", "text_input::WordLeft"),
            ("alt-shift-right", "text_input::SelectWordRight"),
            ("alt-backspace", "text_input::DeleteWordLeft"),
            (
                "cmd-backspace",
                by_system("DeleteToStart", "DeleteWordLeft"),
            ),
            (
                "shift-cmd-left",
                by_system("SelectToStart", "SelectWordLeft"),
            ),
        ] {
            assert_eq!(
                run(&keymap, &[shortcuts::MODAL, "TextInput"], &[key]),
                [action]
            );
        }
        // Escape still closes the sheet.
        assert_eq!(
            run(&keymap, &[shortcuts::MODAL, "TextInput"], &["escape"]),
            ["nimbra::Dismiss"]
        );
    }

    #[test]
    fn letters_typed_while_the_editor_loads_are_not_answers() {
        let keymap = keymap();
        for key in ["r", "a", "f"] {
            let loading = ["Composer", shortcuts::EDITOR_LOADING];
            assert!(run(&keymap, &loading, &[key]).is_empty(), "{key}");
            // Outside the message, or with the editor there (an email clicked keeps the
            // app's own focus in it), they answer.
            for path in [&["Composer"][..], &["Composer", shortcuts::EDITOR]] {
                assert_eq!(run(&keymap, path, &[key]).len(), 1, "{key} {path:?}");
            }
        }
    }

    #[test]
    fn the_same_keys_act_without_a_sheet() {
        // What a sheet turns off, so that the test above checks something.
        let keymap = keymap();
        assert_eq!(run(&keymap, &["Mail"], &["c"]), ["nimbra::Compose"]);
        assert_eq!(run(&keymap, &["Mail"], &["g", "i"]), ["nimbra::GoInbox"]);
        assert_eq!(
            run(&keymap, &["Composer", "TextInput"], &["cmd-enter"]),
            ["nimbra::SendMail"]
        );
    }

    #[test]
    fn a_field_keeps_its_word_and_line_keys() {
        // In the composer's fields and the search field, the field's own meaning wins:
        // ⌘⌫ deletes to the start of the line there (Ctrl+Backspace, off a Mac, the word
        // before), and trashes only in the list.
        let keymap = keymap();
        for path in [
            vec!["Mail", "Composer", "TextInput"],
            vec!["Mail", "TextInput"],
        ] {
            for (key, action) in [
                ("alt-left", "text_input::WordLeft"),
                ("alt-right", "text_input::WordRight"),
                ("alt-shift-left", "text_input::SelectWordLeft"),
                ("alt-shift-right", "text_input::SelectWordRight"),
                ("cmd-left", by_system("Home", "WordLeft")),
                ("cmd-right", by_system("End", "WordRight")),
                (
                    "shift-cmd-left",
                    by_system("SelectToStart", "SelectWordLeft"),
                ),
                (
                    "shift-cmd-right",
                    by_system("SelectToEnd", "SelectWordRight"),
                ),
                ("shift-home", "text_input::SelectToStart"),
                ("shift-end", "text_input::SelectToEnd"),
                ("alt-backspace", "text_input::DeleteWordLeft"),
                ("alt-delete", "text_input::DeleteWordRight"),
                (
                    "cmd-backspace",
                    by_system("DeleteToStart", "DeleteWordLeft"),
                ),
                ("cmd-delete", by_system("DeleteToEnd", "DeleteWordRight")),
                ("ctrl-e", "text_input::End"),
                ("ctrl-a", "text_input::SelectAll"),
            ] {
                assert_eq!(run(&keymap, &path, &[key]), [action], "{key} in {path:?}");
            }
        }
        assert_eq!(
            run(&keymap, &["Mail"], &["cmd-backspace"]),
            ["nimbra::Trash"]
        );
    }
}

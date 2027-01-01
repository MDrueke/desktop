//! What the Linux desktop does for Nimbra outside its windows, over D-Bus and XDG files: the
//! unread count on the launcher icon, opening at login, the default mail app, notifications,
//! waking from sleep, the network coming back, and the display options (animations,
//! contrast). Each works on any desktop that follows the freedesktop.org specifications
//! (GNOME, KDE, Cinnamon, Xfce).
//!
//! Every call that goes to D-Bus is made on a thread of its own: a desktop without one of
//! these services answers late or never, and the app's window never waits for it. zbus's API
//! is async: each of those threads drives its calls with `zbus::block_on`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock, PoisonError};

use futures::StreamExt as _;
use zbus::{Connection, MessageStream, OwnedVariant, Variant};

use crate::integration::{DisplayOptions, Event, MailApp, post};

/// The app's id: its desktop file's name, its icon's and its D-Bus name's.
pub const APP_ID: &str = "com.riangle.nimbra";

/// Its desktop file, as the desktop knows it.
const DESKTOP_FILE: &str = "com.riangle.nimbra.desktop";

/// Starts listening: sleep, the network, the display options and the answers to
/// notifications. Once, when the app starts.
pub fn install() {
    std::thread::Builder::new()
        .name("nimbra-system-bus".into())
        .spawn(watch_system)
        .ok();
    std::thread::Builder::new()
        .name("nimbra-settings".into())
        .spawn(watch_settings)
        .ok();
    gpui_platform_linux::on_background_blur_changed(|| post(Event::DisplayOptions));
    notifications::listen();
    refresh_open_at_login();
}

// ---- The session bus, shared ----

/// Keep successful replies only. A bus or notification service that is still
/// starting at login gets another chance on the next request.
fn cached<T>(cell: &OnceLock<T>, read: impl FnOnce() -> Option<T>) -> Option<&T> {
    if cell.get().is_none() {
        let _ = cell.set(read()?);
    }
    cell.get()
}

fn session() -> Option<&'static Connection> {
    static SESSION: OnceLock<Connection> = OnceLock::new();
    cached(&SESSION, || {
        zbus::block_on(Connection::session())
            .map_err(|error| log::warn!("no D-Bus session bus: {error}"))
            .ok()
    })
}

/// Work for the session bus, run in order on one thread (`send`).
type Job = Box<dyn FnOnce(&Connection) + Send>;

/// Runs `job` with the session bus on its own thread, never the caller's.
fn send(job: impl FnOnce(&Connection) + Send + 'static) {
    static JOBS: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    let jobs = JOBS.get_or_init(|| {
        let (sender, jobs) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("nimbra-session-bus".into())
            .spawn(move || {
                for job in jobs {
                    if let Some(bus) = session() {
                        job(bus);
                    }
                }
            })
            .ok();
        Mutex::new(sender)
    });
    jobs.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .send(Box::new(job))
        .ok();
}

// ---- The unread count ----

/// Shows `count` on the launcher's icon (GNOME's dock, KDE's task manager, Plank), or none
/// for zero: Unity's LauncherEntry signal, which those docks all read.
pub fn set_badge(count: u32) {
    send(move |bus| {
        let mut properties: HashMap<&str, Variant<'_>> = HashMap::new();
        properties.insert("count", Variant::I64(i64::from(count)));
        properties.insert("count-visible", Variant::Bool(count > 0));
        let app = format!("application://{DESKTOP_FILE}");
        zbus::block_on(bus.emit_signal(
            None::<zbus::names::BusName<'_>>,
            "/com/riangle/nimbra",
            "com.canonical.Unity.LauncherEntry",
            "Update",
            &(app, properties),
        ))
        .map_err(|error| log::info!("the unread count was not sent: {error}"))
        .ok();
    });
}

// ---- Opening at login ----

/// The autostart entry Nimbra writes, per the XDG Autostart specification.
fn autostart_file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config.join("autostart").join(DESKTOP_FILE))
}

pub fn opens_at_login() -> bool {
    autostart_file().is_some_and(|file| file.exists())
}

pub fn set_open_at_login(on: bool) -> Result<(), String> {
    let file =
        autostart_file().ok_or_else(|| t!("system-login-item-no-settings-folder").to_string())?;
    if !on {
        return match std::fs::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(t!("system-login-item-off-failed").to_string()),
        };
    }
    let exe = crate::program::path().map_err(|_| t!("system-login-item-no-program").to_string())?;
    let entry = autostart_entry(&exe.to_string_lossy());
    let folder = file
        .parent()
        .ok_or_else(|| t!("system-login-item-no-settings-folder").to_string())?;
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&file, entry))
        .map_err(|_| t!("system-login-item-save-failed").to_string())
}

/// Points an existing autostart entry at the program running now, so one written by an
/// older Nimbra (an AppImage's mount folder, gone after a reboot) or by a copy since moved
/// (an AppImage first run from Downloads) opens this one at the next login.
/// Not from a development build, which would point it at the build folder.
fn refresh_open_at_login() {
    if cfg!(debug_assertions) {
        return;
    }
    let (Some(file), Ok(exe)) = (autostart_file(), crate::program::path()) else {
        return;
    };
    let Ok(entry) = std::fs::read_to_string(&file) else {
        return;
    };
    if let Some(entry) = with_exec(&entry, &autostart_exec(&exe.to_string_lossy())) {
        std::fs::write(&file, entry)
            .map_err(|error| log::info!("the login entry was not updated: {error}"))
            .ok();
    }
}

/// `entry` with its Exec key set to `exec`, if that changes it. The rest stays as the
/// desktop's settings may have left it (`Hidden`, `X-GNOME-Autostart-enabled`).
fn with_exec(entry: &str, exec: &str) -> Option<String> {
    let mut changed = false;
    let lines: Vec<&str> = entry
        .lines()
        .map(|line| {
            if line.starts_with("Exec=") && line != exec {
                changed = true;
                exec
            } else {
                line
            }
        })
        .collect();
    changed.then(|| lines.join("\n") + "\n")
}

/// The desktop entry that opens Nimbra at login.
fn autostart_entry(exe: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Nimbra\n{}\nIcon={APP_ID}\n\
         X-GNOME-Autostart-enabled=true\nNoDisplay=true\n",
        autostart_exec(exe)
    )
}

/// The entry's Exec key: `exe` quoted as the Desktop Entry specification asks, and told
/// it was opened at login (`tray::AT_LOGIN`).
fn autostart_exec(exe: &str) -> String {
    let mut quoted = String::from("\"");
    for c in exe.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            // A percent sign starts a field code: written twice, it is one.
            '%' => quoted.push_str("%%"),
            '\n' | '\r' => {}
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    // Escaped once more for the desktop file's own string rules.
    let exec = quoted.replace('\\', "\\\\");
    format!("Exec={exec} {}", crate::tray::AT_LOGIN)
}

// ---- The default mail app ----

/// Whether Nimbra is installed where the desktop finds it (its desktop file), which is what
/// it registers as the mail app.
pub fn installed() -> bool {
    ours().is_some()
}

/// Nimbra as the desktop lists its apps (by its desktop file).
fn ours() -> Option<gio::AppInfo> {
    use gio::prelude::AppInfoExt;
    gio::AppInfo::all()
        .into_iter()
        .find(|app| app.id().is_some_and(|id| id == DESKTOP_FILE))
}

/// The app that opens `mailto:` links. Blocking: off the main thread.
pub fn default_mail_app() -> Option<MailApp> {
    use gio::prelude::AppInfoExt;
    let app = gio::AppInfo::default_for_uri_scheme("mailto");
    Some(match app {
        Some(app) => MailApp {
            ours: app.id().is_some_and(|id| id == DESKTOP_FILE),
            name: app.display_name().to_string(),
        },
        None => MailApp {
            ours: false,
            name: String::new(),
        },
    })
}

/// Makes Nimbra the app for `mailto:` links.
pub fn make_default_mail_app() -> futures::channel::oneshot::Receiver<Result<(), String>> {
    let (done, answer) = futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        use gio::prelude::AppInfoExt;
        let made = match ours() {
            None => Err(t!("system-mail-app-not-installed").to_string()),
            Some(app) => app
                .set_as_default_for_type("x-scheme-handler/mailto")
                .map_err(|_| t!("system-mail-app-failed").to_string()),
        };
        done.send(made).ok();
    });
    answer
}

// ---- Sleep and the network ----

/// Waking from sleep (logind) and the network going and coming back (NetworkManager), on the
/// system bus. Waking or the network back ends the app's waits, so mail is checked at once.
fn watch_system() {
    let Ok(bus) = zbus::block_on(Connection::system()) else {
        return;
    };
    let rule = |sender: &'static str, interface: &'static str, member: &'static str| {
        zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(sender)
            .interface(interface)
            .member(member)
            .build()
    };
    let (Ok(sleep), Ok(network)) = (
        rule(
            "org.freedesktop.login1",
            "org.freedesktop.login1.Manager",
            "PrepareForSleep",
        ),
        rule(
            "org.freedesktop.NetworkManager",
            "org.freedesktop.NetworkManager",
            "StateChanged",
        ),
    ) else {
        return;
    };
    // Two streams on one connection, each on its own thread.
    let network_bus = bus.clone();
    std::thread::spawn(move || {
        zbus::block_on(async {
            let Ok(mut messages) = MessageStream::for_match_rule(network, &network_bus, None).await
            else {
                return;
            };
            while let Some(message) = messages.next().await {
                let state = message.and_then(|message| message.body().deserialize::<u32>());
                match state {
                    // NM_STATE_DISCONNECTED
                    Ok(20) => post(Event::NoNetwork),
                    // NM_STATE_CONNECTED_LOCAL, _SITE and _GLOBAL
                    Ok(50 | 60 | 70) => post(Event::Online),
                    _ => {}
                }
            }
        });
    });
    zbus::block_on(async {
        let Ok(mut messages) = MessageStream::for_match_rule(sleep, &bus, None).await else {
            return;
        };
        while let Some(message) = messages.next().await {
            // False: the machine has woken.
            if message.is_ok_and(|message| {
                message
                    .body()
                    .deserialize::<bool>()
                    .is_ok_and(|going| !going)
            }) {
                post(Event::Woke);
            }
        }
    });
}

// ---- Display options ----

/// GNOME's Animations switch is off (`enable-animations`).
static NO_ANIMATIONS: AtomicBool = AtomicBool::new(false);
/// The portal's own Reduce motion (`org.freedesktop.appearance reduced-motion`, newer
/// portals and desktops).
static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
static INCREASE_CONTRAST: AtomicBool = AtomicBool::new(false);
/// GNOME's text scaling factor (Large Text is 125%), in percent.
static TEXT_SCALE: AtomicU16 = AtomicU16::new(100);

/// The display options as last read from the Settings portal. Linux desktops have no
/// Reduce Transparency: it stands for one that doesn't blur what is behind windows (X11, or
/// blur turned off), where a see-through sidebar would show the desktop sharp.
pub fn display_options() -> DisplayOptions {
    DisplayOptions {
        reduce_motion: NO_ANIMATIONS.load(Ordering::Relaxed)
            || REDUCED_MOTION.load(Ordering::Relaxed),
        reduce_transparency: !gpui_platform_linux::background_blur(),
        increase_contrast: INCREASE_CONTRAST.load(Ordering::Relaxed),
        text_scale: followed_text_scale(
            TEXT_SCALE.load(Ordering::Relaxed),
            crate::session::wayland(),
        ),
        forced_colors: None,
    }
}

/// The text scale the interface takes from GNOME's factor (`percent`): all of it on
/// Wayland, none on X11. On X11 (and XWayland, `NIMBRA_X11`) GNOME already folds the
/// factor into `Xft.dpi`, which GPUI's X11 scale comes from, so Large Text is in the scale
/// already and applying it again would draw text at 156%.
fn followed_text_scale(percent: u16, wayland: bool) -> u16 {
    if wayland { percent } else { 100 }
}

const SETTINGS: &str = "org.freedesktop.portal.Settings";
const ANIMATIONS: (&str, &str) = ("org.gnome.desktop.interface", "enable-animations");
const REDUCED_MOTION_KEY: (&str, &str) = ("org.freedesktop.appearance", "reduced-motion");
const CONTRAST: (&str, &str) = ("org.freedesktop.appearance", "contrast");
/// Settings › Accessibility › Large Text, or any factor set by hand.
const TEXT_SCALING: (&str, &str) = ("org.gnome.desktop.interface", "text-scaling-factor");
/// Which buttons a window's title bar has, and on which side (`csd::set_layout`).
const BUTTONS: (&str, &str) = ("org.gnome.desktop.wm.preferences", "button-layout");
/// The settings read and followed.
const WATCHED: [(&str, &str); 5] = [
    ANIMATIONS,
    REDUCED_MOTION_KEY,
    CONTRAST,
    TEXT_SCALING,
    BUTTONS,
];

/// Reads the display options and the title bar's buttons from the Settings portal, then
/// follows their changes.
fn watch_settings() {
    let Some(bus) = session() else {
        return;
    };
    zbus::block_on(async {
        let read = async |(namespace, key): (&str, &str)| -> Option<OwnedVariant> {
            let reply = bus
                .call_method(
                    Some("org.freedesktop.portal.Desktop"),
                    "/org/freedesktop/portal/desktop",
                    Some(SETTINGS),
                    "Read",
                    &(namespace, key),
                )
                .await
                .ok()?;
            reply.body().deserialize::<OwnedVariant>().ok()
        };
        for setting in WATCHED {
            if let Some(value) = read(setting).await {
                apply_setting(setting, &value);
            }
        }
        post(Event::DisplayOptions);
        let Ok(rule) = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface(SETTINGS)
            .member("SettingChanged")
            .build()
        else {
            return;
        };
        let Ok(mut messages) = MessageStream::for_match_rule(rule, bus, None).await else {
            return;
        };
        while let Some(message) = messages.next().await {
            let Ok(message) = message else {
                continue;
            };
            let Ok((namespace, key, value)) = message
                .body()
                .deserialize::<(String, String, OwnedVariant)>()
            else {
                continue;
            };
            let setting = (namespace.as_str(), key.as_str());
            if WATCHED.contains(&setting) && apply_setting(setting, &value) {
                post(Event::DisplayOptions);
            }
        }
    });
}

/// Takes in one setting's value (the portal's Read wraps it in a second variant). Whether
/// it changed: the windows are then drawn again.
fn apply_setting(setting: (&str, &str), value: &Variant<'_>) -> bool {
    let value = match value {
        Variant::Variant(inner) => inner.as_ref(),
        value => value,
    };
    if setting == ANIMATIONS {
        let Variant::Bool(animations) = value else {
            return false;
        };
        NO_ANIMATIONS.swap(!animations, Ordering::Relaxed) != !animations
    } else if setting == REDUCED_MOTION_KEY {
        // 1: reduced motion.
        let Variant::U32(motion) = value else {
            return false;
        };
        let reduced = *motion == 1;
        REDUCED_MOTION.swap(reduced, Ordering::Relaxed) != reduced
    } else if setting == TEXT_SCALING {
        let Variant::F64(factor) = value else {
            return false;
        };
        let percent = crate::integration::text_scale_percent(*factor);
        TEXT_SCALE.swap(percent, Ordering::Relaxed) != percent
    } else if setting == BUTTONS {
        let Variant::Str(layout) = value else {
            return false;
        };
        crate::csd::set_layout(layout)
    } else {
        // 1: higher contrast.
        let Variant::U32(contrast) = value else {
            return false;
        };
        let high = *contrast == 1;
        INCREASE_CONTRAST.swap(high, Ordering::Relaxed) != high
    }
}

// ---- Notifications ----

pub mod notifications {
    //! The Desktop Notifications specification: a thread's notification has Open (a click),
    //! the buttons picked in Settings, and the same thread's is replaced, never stacked.

    use super::*;

    const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
    const PATH: &str = "/org/freedesktop/Notifications";

    /// The server's id for each of Nimbra's notifications shown (`notify`'s ids), and back.
    #[derive(Default)]
    struct Shown {
        by_note: HashMap<String, u32>,
        by_server: HashMap<u32, String>,
    }

    fn shown() -> &'static Mutex<Shown> {
        static SHOWN: OnceLock<Mutex<Shown>> = OnceLock::new();
        SHOWN.get_or_init(Mutex::default)
    }

    /// Follows the answers to notifications: a click or an action, and their closing.
    pub fn listen() {
        std::thread::Builder::new()
            .name("nimbra-notifications".into())
            .spawn(|| {
                let Some(bus) = session() else {
                    return;
                };
                zbus::block_on(async {
                    let Ok(rule) = zbus::MatchRule::builder()
                        .msg_type(zbus::message::Type::Signal)
                        .interface(NOTIFICATIONS)
                        .path(PATH)
                        .build()
                    else {
                        return;
                    };
                    let Ok(mut messages) = MessageStream::for_match_rule(rule, bus, None).await
                    else {
                        return;
                    };
                    while let Some(message) = messages.next().await {
                        if let Ok(message) = message {
                            heard(&message);
                        }
                    }
                });
            })
            .ok();
    }

    /// One signal from the notification server.
    fn heard(message: &zbus::Message) {
        let header = message.header();
        let Some(member) = header.member() else {
            return;
        };
        match member.as_str() {
            // Sent just before the click it is for (the specification's 1.2):
            // what lets the window come forward on Wayland (`activation`).
            "ActivationToken" => {
                if let Ok((server, token)) = message.body().deserialize::<(u32, String)>()
                    && ours(server)
                {
                    crate::activation::offer(&token);
                }
            }
            "ActionInvoked" => {
                if let Ok((server, action)) = message.body().deserialize::<(u32, String)>() {
                    answered(server, &action);
                }
            }
            "NotificationClosed" => {
                if let Ok((server, _reason)) = message.body().deserialize::<(u32, u32)>() {
                    forget(server);
                }
            }
            _ => {}
        }
    }

    /// An action on one of Nimbra's notifications, as the app's event.
    fn answered(server: u32, action: &str) {
        let note = {
            let shown = shown().lock().unwrap_or_else(PoisonError::into_inner);
            shown.by_server.get(&server).cloned()
        };
        if note.as_deref() == Some(crate::tray::STILL_RUNNING) {
            post(Event::Tray(crate::tray::Clicked::Open));
            return;
        }
        let Some(event) = note.and_then(|note| crate::notify::answer(&note, action)) else {
            return;
        };
        // A button acts in the background: the token the server sent for it must not let
        // something else bring the window forward in the meantime.
        if !matches!(&event, Event::Notification { action, .. } if action.brings_forward()) {
            crate::activation::take();
        }
        post(event);
    }

    /// Whether the server's notification `server` is one of Nimbra's.
    fn ours(server: u32) -> bool {
        let shown = shown().lock().unwrap_or_else(PoisonError::into_inner);
        shown.by_server.contains_key(&server)
    }

    fn forget(server: u32) {
        let mut shown = shown().lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(note) = shown.by_server.remove(&server) {
            shown.by_note.remove(&note);
        }
    }

    /// Shows a notification `id` (see `notify`), replacing the one shown before under the
    /// same id. `picture` is a file with the sender's picture; `actions`, whether it has
    /// the buttons (`notify::buttons`). `code` is the mail's verification code, shown under
    /// `body` and with Copy code where that can work (`background_copy`) and the desktop
    /// doesn't add its own (`omarchy`).
    pub fn show(
        id: &str,
        title: &str,
        body: &str,
        code: Option<&str>,
        actions: bool,
        picture: Option<PathBuf>,
        sound: bool,
    ) {
        // A mail made up by a test would show on the screen of whoever runs it.
        if cfg!(test) {
            return;
        }
        let (id, title) = (id.to_string(), title.to_string());
        let body = crate::notify::with_code(body, code);
        let code = code.map(str::to_string);
        let copy = t!("reading-copy-code").to_string();
        // The buttons, in the language shown now.
        let open = t!("system-notification-open").to_string();
        let buttons: Vec<(&str, String)> = if actions {
            crate::notify::buttons()
                .into_iter()
                .map(|(id, label)| (id, label.to_string()))
                .collect()
        } else {
            Vec::new()
        };
        send(move |bus| {
            let replaces = shown()
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .by_note
                .get(&id)
                .copied()
                .unwrap_or(0);
            let markup =
                capabilities(bus).is_none_or(|caps| caps.iter().any(|c| c == "body-markup"));
            let copy_action = code
                .filter(|code| {
                    crate::background_copy::possible()
                        && !(crate::omarchy::will_offer(&title, &body, code)
                            && server_name(bus).is_some_and(crate::omarchy::finds_codes))
                })
                .map(|code| crate::notify::copy_action(&code));
            let body = if markup { escape(&body) } else { body };
            let mut list = vec!["default", open.as_str()];
            if let Some(action) = &copy_action {
                list.extend([action.as_str(), copy.as_str()]);
            }
            for (id, label) in &buttons {
                list.extend([*id, label.as_str()]);
            }
            let mut hints: HashMap<&str, Variant<'_>> = HashMap::new();
            hints.insert("desktop-entry", Variant::from(APP_ID));
            hints.insert("category", Variant::from("email.arrived"));
            // Whose it is, as libnotify says it: where the server gives no activation token,
            // a click only marks the window as urgent, and Omarchy's shell brings forward
            // the urgent window of this process.
            hints.insert("sender-pid", Variant::from(i64::from(std::process::id())));
            if let Some(picture) = picture.as_ref().and_then(|p| p.to_str()) {
                hints.insert("image-path", Variant::from(picture.to_string()));
            }
            // The sound is the app's own (`notify::play`), not the server's.
            hints.insert("suppress-sound", Variant::Bool(true));
            let reply = zbus::block_on(bus.call_method(
                Some(NOTIFICATIONS),
                PATH,
                Some(NOTIFICATIONS),
                "Notify",
                &(
                    "Nimbra",
                    replaces,
                    APP_ID,
                    title.as_str(),
                    body.as_str(),
                    list,
                    hints,
                    -1i32,
                ),
            ));
            let server = match reply.and_then(|reply| reply.body().deserialize::<u32>()) {
                Ok(server) => server,
                // Never the content: only that it failed.
                Err(error) => {
                    log::warn!("notification not shown: {error}");
                    return;
                }
            };
            let mut shown = shown().lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(old) = shown.by_note.insert(id.clone(), server)
                && old != server
            {
                shown.by_server.remove(&old);
            }
            shown.by_server.insert(server, id);
            drop(shown);
            if sound {
                crate::notify::play_mail_sound();
            }
        });
    }

    /// Takes away the notification shown under `id`, if there is one.
    pub fn withdraw(id: &str) {
        let id = id.to_string();
        send(move |bus| {
            let server = {
                let mut shown = shown().lock().unwrap_or_else(PoisonError::into_inner);
                let Some(server) = shown.by_note.remove(&id) else {
                    return;
                };
                shown.by_server.remove(&server);
                server
            };
            zbus::block_on(bus.call_method(
                Some(NOTIFICATIONS),
                PATH,
                Some(NOTIFICATIONS),
                "CloseNotification",
                &(server,),
            ))
            .ok();
        });
    }

    /// What the notification server can do, kept after the first successful query.
    fn capabilities(bus: &Connection) -> Option<&'static [String]> {
        static CAPABILITIES: OnceLock<Vec<String>> = OnceLock::new();
        cached(&CAPABILITIES, || {
            zbus::block_on(bus.call_method(
                Some(NOTIFICATIONS),
                PATH,
                Some(NOTIFICATIONS),
                "GetCapabilities",
                &(),
            ))
            .and_then(|reply| reply.body().deserialize::<Vec<String>>())
            .ok()
        })
        .map(Vec::as_slice)
    }

    /// The notification server's name, kept after the first successful query.
    fn server_name(bus: &Connection) -> Option<&'static str> {
        static NAME: OnceLock<String> = OnceLock::new();
        cached(&NAME, || {
            zbus::block_on(bus.call_method(
                Some(NOTIFICATIONS),
                PATH,
                Some(NOTIFICATIONS),
                "GetServerInformation",
                &(),
            ))
            .and_then(|reply| {
                reply
                    .body()
                    .deserialize::<(String, String, String, String)>()
            })
            .map(|(name, ..)| name)
            .ok()
        })
        .map(String::as_str)
    }

    /// Text for a body that is read as markup: mail never adds any.
    pub(crate) fn escape(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#39;"),
                c => out.push(c),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_lookup_is_retried_and_empty_success_is_remembered() {
        let cell = std::sync::OnceLock::new();
        assert_eq!(super::cached(&cell, || None), None);
        let empty = Vec::<String>::new();
        assert_eq!(super::cached(&cell, || Some(empty.clone())), Some(&empty));
        assert_eq!(
            super::cached(&cell, || panic!("already read")),
            Some(&empty)
        );
    }

    #[test]
    fn a_body_is_never_markup() {
        assert_eq!(
            notifications::escape("<b>Hi</b> & \"you\""),
            "&lt;b&gt;Hi&lt;/b&gt; &amp; &quot;you&quot;"
        );
    }

    #[test]
    fn the_login_entry_quotes_the_program() {
        let entry = autostart_entry("/opt/My Apps/nimbra");
        assert!(entry.contains("Exec=\"/opt/My Apps/nimbra\" --background\n"));
        let entry = autostart_entry("/home/a$b/100%/nim\"bra");
        assert!(entry.contains(r#"Exec="/home/a\\$b/100%%/nim\\"bra" --background"#));
    }

    #[test]
    fn a_login_entry_follows_the_program_where_it_runs_now() {
        let old = autostart_entry("/tmp/.mount_NimbraHAndJo/usr/bin/nimbra");
        let now = autostart_exec("/home/a/Applications/Nimbra.AppImage");
        assert_eq!(
            with_exec(&old, &now),
            Some(autostart_entry("/home/a/Applications/Nimbra.AppImage"))
        );
        // Already right: nothing to write.
        let current = autostart_entry("/home/a/Applications/Nimbra.AppImage");
        assert_eq!(with_exec(&current, &now), None);
        // What the desktop changed in it stays.
        let hidden = old.replace("NoDisplay=true\n", "NoDisplay=true\nHidden=true\n");
        let fixed = with_exec(&hidden, &now).unwrap();
        assert!(fixed.contains(&format!("{now}\n")) && fixed.contains("Hidden=true\n"));
    }

    #[test]
    fn display_settings_are_read_through_the_portals_variant() {
        let off = Variant::Variant(Box::new(Variant::Bool(false)));
        apply_setting(ANIMATIONS, &off);
        assert!(display_options().reduce_motion);
        assert!(apply_setting(ANIMATIONS, &Variant::Bool(true)));
        assert!(!display_options().reduce_motion);
        assert!(!apply_setting(CONTRAST, &Variant::U32(0)));
        assert!(apply_setting(CONTRAST, &Variant::U32(1)));
        assert!(display_options().increase_contrast);
        // The portal's own Reduce motion, whatever GNOME's Animations say.
        assert!(apply_setting(REDUCED_MOTION_KEY, &Variant::U32(1)));
        assert!(display_options().reduce_motion);
        assert!(apply_setting(REDUCED_MOTION_KEY, &Variant::U32(0)));
        assert!(!display_options().reduce_motion);
        // Large Text, and a factor set by hand, kept within what is followed.
        let large = Variant::Variant(Box::new(Variant::F64(1.25)));
        let read = || TEXT_SCALE.load(Ordering::Relaxed);
        assert!(apply_setting(TEXT_SCALING, &large));
        assert_eq!(read(), 125);
        assert!(apply_setting(TEXT_SCALING, &Variant::F64(4.)));
        assert_eq!(read(), 300);
        assert!(apply_setting(TEXT_SCALING, &Variant::F64(1.)));
        assert_eq!(read(), 100);
        assert!(!apply_setting(TEXT_SCALING, &Variant::U32(2)));
    }

    #[test]
    fn gnome_text_scaling_applies_on_wayland_only() {
        // Wayland: GPUI's scale knows nothing of it, so the interface follows it.
        assert_eq!(followed_text_scale(125, true), 125);
        // X11: Xft.dpi already carries it; following it too would apply it twice.
        assert_eq!(followed_text_scale(125, false), 100);
        assert_eq!(followed_text_scale(100, false), 100);
    }
}

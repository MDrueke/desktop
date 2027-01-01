//! System notifications for new mail.
//!
//! On a Mac through the UserNotifications framework; on Windows as toasts
//! (`notify_windows.rs`), and on Linux through the desktop's notification server
//! (`freedesktop::notifications`), which look and act the same. The Mac's framework needs a
//! real app bundle (it identifies the app by its bundle id), so nothing happens when the
//! bare binary is run with `cargo run`. Banners show whether or not Nimbra is the front app
//! (see `show_while_active`).
//!
//! A notification's id is `acct:<account>:<thread>` (older ones: a bare thread id, of the
//! account shown). Each account's are grouped together; a thread's has Archive and Mark as
//! Read; answers reach the app as `integration::Event::Notification`.

#![cfg_attr(
    not(any(target_os = "macos", target_os = "windows", target_os = "linux")),
    allow(dead_code)
)]

#[cfg(any(target_os = "macos", test))]
mod access;
#[cfg(any(target_os = "macos", test))]
pub use access::Access;

#[cfg(target_os = "macos")]
static PERMISSION: std::sync::Mutex<access::Snapshot> =
    std::sync::Mutex::new(access::Snapshot::new());

#[cfg(target_os = "macos")]
pub fn access() -> Access {
    PERMISSION
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .access
}

use crate::integration::NoteAction;
use gpui::SharedString;
use nimbra_core::settings::NotificationAction;

#[cfg(target_os = "windows")]
#[path = "notify_windows.rs"]
mod toasts;
#[cfg(target_os = "windows")]
use toasts::read_settings;
#[cfg(target_os = "windows")]
pub use toasts::{
    bring_forward, brings_forward, forward, launch_link, preview_sound, request_permission,
    show_from, show_while_active, welcome_sound, withdraw,
};

/// What a notification is about. `thread` is "more" for the summary of several.
#[derive(Debug, PartialEq, Eq)]
struct About {
    account: Option<String>,
    thread: String,
}

/// What clicking `action` on notification `id` asks of the app.
#[cfg(target_os = "linux")]
pub(crate) fn answer(id: &str, action: &str) -> Option<crate::integration::Event> {
    about(id).map(|about| event_of(about, action))
}

fn about(id: &str) -> Option<About> {
    if id == "test" {
        return None;
    }
    Some(
        match id
            .strip_prefix("acct:")
            .and_then(|rest| rest.split_once(':'))
        {
            Some((account, thread)) => About {
                account: Some(account.to_string()),
                thread: thread.to_string(),
            },
            None => About {
                account: None,
                thread: id.to_string(),
            },
        },
    )
}

/// The ids a thread's notification may have been shown under (on a Mac).
#[cfg_attr(target_os = "windows", allow(dead_code))]
fn ids_of(account: &str, thread: &str) -> [String; 2] {
    [format!("acct:{account}:{thread}"), thread.to_string()]
}

#[cfg_attr(any(target_os = "windows", target_os = "linux"), allow(dead_code))]
const CATEGORY: &str = "thread";
/// The same with Copy code first, for mail with a code.
#[cfg(target_os = "macos")]
const CATEGORY_WITH_CODE: &str = "thread-code";
pub(crate) const ARCHIVE: &str = "archive";
pub(crate) const MARK_READ: &str = "read";
pub(crate) const TRASH: &str = "trash";
/// Copy code, followed by the code: a click brings it back, so it is kept nowhere else.
const COPY_CODE: &str = "copy-code:";

/// The identifier of the button that copies `code`.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub(crate) fn copy_action(code: &str) -> String {
    format!("{COPY_CODE}{code}")
}

/// The code a clicked button copies, if it is Copy code: 4 to 8 digits, or 6 to 8
/// capitals and digits, as `nimbra_core::codes` finds them, and nothing else, whoever sent
/// the click.
pub(crate) fn code_of(identifier: &str) -> Option<&str> {
    let code = identifier.strip_prefix(COPY_CODE)?;
    let digits = code.bytes().all(|b| b.is_ascii_digit());
    let mixed = code
        .bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    (((4..=8).contains(&code.len()) && digits) || ((6..=8).contains(&code.len()) && mixed))
        .then_some(code)
}

/// What a click on a notification's button (or on the notification) asks of the app.
fn event_of(about: About, identifier: &str) -> crate::integration::Event {
    match code_of(identifier) {
        Some(code) => crate::integration::Event::CopyCode {
            account: about.account,
            thread: about.thread,
            code: code.to_string(),
        },
        None => crate::integration::Event::Notification {
            account: about.account,
            thread: about.thread,
            action: action_of(identifier),
        },
    }
}

pub(crate) fn action_of(identifier: &str) -> NoteAction {
    match identifier {
        ARCHIVE => NoteAction::Archive,
        MARK_READ => NoteAction::MarkRead,
        TRASH => NoteAction::Trash,
        _ => NoteAction::Open,
    }
}

/// The buttons mail notifications show (Settings › Notifications), a bit for each of
/// `NotificationAction::ALL`: Archive and Mark as Read until the settings are read.
static BUTTONS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0b011);

/// Mail notifications show `actions` from now on. A Mac's are registered again with
/// `set_buttons`, which this leaves to its caller (at launch, before the center is set up).
pub fn set_actions(actions: &[NotificationAction]) {
    BUTTONS.store(bits_of(actions), std::sync::atomic::Ordering::Relaxed);
}

fn bits_of(actions: &[NotificationAction]) -> u8 {
    NotificationAction::ALL
        .iter()
        .enumerate()
        .filter(|(_, action)| actions.contains(action))
        .fold(0u8, |bits, (i, _)| bits | 1 << i)
}

/// The buttons a mail notification shows now, in order: each one's identifier and its
/// label in the language shown.
pub(crate) fn buttons() -> Vec<(&'static str, SharedString)> {
    buttons_in(BUTTONS.load(std::sync::atomic::Ordering::Relaxed))
}

fn buttons_in(bits: u8) -> Vec<(&'static str, SharedString)> {
    NotificationAction::ALL
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & 1 << i != 0)
        .map(|(_, action)| match action {
            NotificationAction::Archive => (ARCHIVE, t!("system-notification-archive")),
            NotificationAction::MarkRead => (MARK_READ, t!("system-notification-mark-read")),
            NotificationAction::Trash => (TRASH, t!("system-notification-trash")),
        })
        .collect()
}

/// Whether notifications can work in this process.
#[cfg(target_os = "macos")]
pub fn available() -> bool {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // SAFETY: plain message sends to NSBundle on the main thread.
    unsafe {
        let bundle: *mut AnyObject = msg_send![class!(NSBundle), mainBundle];
        let id: *mut AnyObject = msg_send![bundle, bundleIdentifier];
        !id.is_null()
    }
}

#[cfg(target_os = "macos")]
#[link(name = "UserNotifications", kind = "framework")]
unsafe extern "C" {}

/// An autoreleased NSString.
#[cfg(target_os = "macos")]
unsafe fn ns_string(text: &str) -> *mut objc2::runtime::AnyObject {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // SAFETY: the bytes are valid for their length and copied by the string.
    unsafe {
        let object: *mut AnyObject = msg_send![class!(NSString), alloc];
        let object: *mut AnyObject = msg_send![object,
            initWithBytes: text.as_ptr().cast::<std::ffi::c_void>(),
                   length: text.len(),
                 encoding: 4usize];
        msg_send![object, autorelease]
    }
}

#[cfg(target_os = "macos")]
unsafe fn rust_string(string: *mut objc2::runtime::AnyObject) -> Option<String> {
    use objc2::msg_send;
    if string.is_null() {
        return None;
    }
    // SAFETY: a live NSString; its UTF-8 bytes are copied before returning.
    unsafe {
        let utf8: *const std::os::raw::c_char = msg_send![string, UTF8String];
        (!utf8.is_null()).then(|| {
            std::ffi::CStr::from_ptr(utf8)
                .to_string_lossy()
                .into_owned()
        })
    }
}

#[cfg(target_os = "macos")]
unsafe fn center() -> *mut objc2::runtime::AnyObject {
    use objc2::{class, msg_send};
    // SAFETY: only called inside an app bundle (`available`).
    unsafe { msg_send![class!(UNUserNotificationCenter), currentNotificationCenter] }
}

/// Whether macOS lets Nimbra badge its icon (Notifications settings), as last read. Until
/// read, and outside an app bundle, it does.
static BADGES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn badges_allowed() -> bool {
    BADGES.load(std::sync::atomic::Ordering::Relaxed)
}

/// On macOS, the guide reads the full permission state instead.
#[cfg(not(target_os = "macos"))]
static ALERTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[cfg(not(target_os = "macos"))]
pub fn alerts_allowed() -> bool {
    ALERTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Logs whether the system currently allows this app to notify. Diagnostic only:
/// prints a status number, never any mail content.
#[cfg(not(target_os = "macos"))]
pub fn log_permission() {
    read_settings(true);
}

/// Reads again whether badges are allowed (they are changed in System Settings).
pub fn refresh_settings() {
    read_settings(false);
}

#[cfg(target_os = "macos")]
fn read_settings(log: bool) {
    drop(query_settings(log));
}

/// Called on the main thread. The completion may run on any queue.
#[cfg(target_os = "macos")]
pub fn query_settings(log: bool) -> futures::channel::oneshot::Receiver<Access> {
    use objc2::runtime::AnyObject;
    use objc2::{msg_send, sel};
    use std::sync::atomic::Ordering::Relaxed;

    let revision = PERMISSION
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .begin();
    let (done, answer) = futures::channel::oneshot::channel();
    let done = std::cell::Cell::new(Some(done));
    let finish = move |access: Access, badge: Option<bool>| {
        let mut state = PERMISSION
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let previous = state.access;
        if state.accept(revision, access) {
            let changed = badge.is_some_and(|value| BADGES.swap(value, Relaxed) != value);
            if previous != access || changed {
                crate::integration::post(crate::integration::Event::BadgeSetting);
            }
        }
        let current = state.access;
        drop(state);
        if let Some(done) = done.take() {
            done.send(current).ok();
        }
    };
    if !available() {
        finish(Access::Unbundled, None);
        return answer;
    }
    let handler = block2::RcBlock::new(move |settings: *mut objc2::runtime::AnyObject| {
        let settings: *mut AnyObject = settings.cast();
        if settings.is_null() {
            finish(Access::Failed, None);
            return;
        }
        // SAFETY: Notification Center supplies a live UNNotificationSettings.
        let (status, alert, badge, style): (isize, isize, isize, Option<isize>) = unsafe {
            let has_style: bool = msg_send![settings, respondsToSelector: sel!(alertStyle)];
            (
                msg_send![settings, authorizationStatus],
                msg_send![settings, alertSetting],
                msg_send![settings, badgeSetting],
                has_style.then(|| msg_send![settings, alertStyle]),
            )
        };
        if log {
            eprintln!(
                "nimbra: notification permission status={status} alerts={alert} style={style:?}"
            );
        }
        finish(
            Access::from_settings(status, alert, style),
            Some(status != 1 && badge != 1),
        );
    });
    // SAFETY: an app bundle is present and the system retains the copied block.
    unsafe {
        let _: () = msg_send![center(), getNotificationSettingsWithCompletionHandler: &*handler];
    }
    answer
}

#[cfg(target_os = "macos")]
pub fn open_notification_settings() -> bool {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSString, NSURL};

    // Nimbra's own page first (macOS 13 and later, then older), else the whole pane.
    const LINKS: [&str; 3] = [
        "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=com.riangle.nimbra",
        "x-apple.systempreferences:com.apple.preference.notifications?id=com.riangle.nimbra",
        "x-apple.systempreferences:com.apple.preference.notifications",
    ];
    let workspace = NSWorkspace::sharedWorkspace();
    LINKS.iter().any(|link| {
        NSURL::URLWithString(&NSString::from_str(link)).is_some_and(|url| workspace.openURL(&url))
    })
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn read_settings(_log: bool) {}

/// Lets banners appear while Nimbra is the front app too (by default macOS drops a
/// notification silently when its app is active), takes the answers to notifications, and
/// registers the actions on a thread's notification.
#[cfg(target_os = "macos")]
pub fn show_while_active() {
    use objc2::runtime::ClassBuilder;
    use objc2::runtime::{AnyClass, AnyObject, AnyProtocol, Sel};
    use objc2::{class, msg_send, sel};
    use std::sync::Once;

    // Banner, list (Notification Center) and sound.
    const PRESENT: usize = (1 << 4) | (1 << 3) | (1 << 1);

    extern "C" fn will_present(
        _: &AnyObject,
        _: Sel,
        _center: *mut AnyObject,
        _notification: *mut AnyObject,
        handler: *mut AnyObject,
    ) {
        if handler.is_null() {
            return;
        }
        let handler = handler as *mut block2::Block<dyn Fn(usize)>;
        // SAFETY: the framework passes a live completion block taking the options.
        unsafe { (*handler).call((PRESENT,)) };
    }

    // May be called on any thread: it only reads the response and posts an event.
    extern "C" fn did_receive(
        _: &AnyObject,
        _: Sel,
        _center: *mut AnyObject,
        response: *mut AnyObject,
        handler: *mut AnyObject,
    ) {
        // SAFETY: the framework passes a live UNNotificationResponse and completion block;
        // strings are copied out before returning, inside a pool of our own.
        unsafe {
            objc2::rc::autoreleasepool(|_| {
                if response.is_null() {
                    return;
                }
                let action = rust_string(msg_send![response, actionIdentifier]);
                let notification: *mut AnyObject = msg_send![response, notification];
                if notification.is_null() {
                    return;
                }
                let request: *mut AnyObject = msg_send![notification, request];
                if request.is_null() {
                    return;
                }
                let id = rust_string(msg_send![request, identifier]);
                let mut action = action.unwrap_or_default();
                // A Mac's buttons are the same for every notification: the code is its own.
                if action == COPY_CODE {
                    let content: *mut AnyObject = msg_send![request, content];
                    let info: *mut AnyObject = msg_send![content, userInfo];
                    let code: *mut AnyObject = msg_send![info, objectForKey: ns_string("code")];
                    action.push_str(&rust_string(code).unwrap_or_default());
                    if code_of(&action).is_none() {
                        return;
                    }
                }
                if let Some(about) = id.as_deref().and_then(about) {
                    crate::integration::post(event_of(about, &action));
                }
            });
            if !handler.is_null() {
                let handler = handler as *mut block2::Block<dyn Fn()>;
                (*handler).call(());
            }
        }
    }

    static SET: Once = Once::new();
    if !available() {
        return;
    }
    SET.call_once(|| {
        let Some(mut decl) = ClassBuilder::new(c"NimbraNotificationDelegate", class!(NSObject))
        else {
            return;
        };
        if let Some(protocol) = AnyProtocol::get(c"UNUserNotificationCenterDelegate") {
            decl.add_protocol(protocol);
        }
        // SAFETY: the signatures match the delegate methods
        // userNotificationCenter:willPresentNotification:withCompletionHandler: and
        // userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:.
        unsafe {
            decl.add_method(
                sel!(userNotificationCenter:willPresentNotification:withCompletionHandler:),
                will_present as extern "C" fn(_, _, _, _, _),
            );
            decl.add_method(
                sel!(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:),
                did_receive as extern "C" fn(_, _, _, _, _),
            );
        }
        decl.register();
        let Some(class) = AnyClass::get(c"NimbraNotificationDelegate") else {
            return;
        };
        // SAFETY: main thread; the delegate is created once and deliberately never freed,
        // because the notification center only keeps a weak reference to it.
        unsafe {
            let delegate: *mut AnyObject = msg_send![class, new];
            let center = center();
            let _: () = msg_send![center, setDelegate: delegate];
        }
        set_buttons();
    });
}

/// Gives a mail notification its buttons (`buttons`), in the language shown; again after
/// the language or the buttons change, so the next notification's follow them.
#[cfg(target_os = "macos")]
pub fn set_buttons() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    if !available() {
        return;
    }
    // SAFETY: main thread. The actions, categories and set are autoreleased and retained by
    // the center, which replaces the categories it had.
    unsafe {
        let center = center();
        // No options: the action runs without bringing Nimbra forward.
        let action = |id: &str, title: &str| -> *mut AnyObject {
            msg_send![class!(UNNotificationAction),
                actionWithIdentifier: ns_string(id), title: ns_string(title), options: 0usize]
        };
        // Copy code first, then the buttons picked; without it, those alone.
        let actions: Vec<*mut AnyObject> =
            std::iter::once(action(COPY_CODE, &t!("reading-copy-code")))
                .chain(buttons().iter().map(|(id, label)| action(id, label)))
                .collect();
        if actions.iter().any(|a| a.is_null()) {
            return;
        }
        let category = |id: &str, actions: &[*mut AnyObject]| -> *mut AnyObject {
            let actions: *mut AnyObject = msg_send![class!(NSArray),
                arrayWithObjects: actions.as_ptr(), count: actions.len()];
            let intents: *mut AnyObject = msg_send![class!(NSArray), array];
            msg_send![class!(UNNotificationCategory),
                categoryWithIdentifier: ns_string(id),
                               actions: actions,
                     intentIdentifiers: intents,
                               options: 0usize]
        };
        let both = [
            category(CATEGORY, &actions[1..]),
            category(CATEGORY_WITH_CODE, &actions),
        ];
        if both.iter().any(|c| c.is_null()) {
            return;
        }
        let both: *mut AnyObject = msg_send![class!(NSArray),
            arrayWithObjects: both.as_ptr(), count: both.len()];
        let categories: *mut AnyObject = msg_send![class!(NSSet), setWithArray: both];
        let _: () = msg_send![center, setNotificationCategories: categories];
    }
}

/// Wait for the system's answer before trying a sample notification. An error
/// differs from a user declining permission.
#[cfg(target_os = "macos")]
pub async fn authorize() -> Option<bool> {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    match query_settings(false).await.ok()? {
        Access::Ready => return Some(true),
        Access::NotAsked => {}
        Access::Denied | Access::Quiet => return Some(false),
        _ => return None,
    }
    const OPTIONS: usize = (1 << 2) | (1 << 1) | 1;
    let (done, answer) = futures::channel::oneshot::channel();
    {
        let done = std::cell::Cell::new(Some(done));
        let handler = block2::RcBlock::new(
            move |granted: objc2::runtime::Bool, error: *mut objc2::runtime::AnyObject| {
                let error: *mut AnyObject = error.cast();
                if let Some(done) = done.take() {
                    let result = if error.is_null() {
                        Some(granted.as_bool())
                    } else {
                        // SAFETY: the authorization callback supplies a live NSError.
                        unsafe { log_error("authorization", error) };
                        None
                    };
                    done.send(result).ok();
                }
            },
        );
        // SAFETY: main thread, inside an app bundle. The framework copies the
        // completion block and keeps it until the answer arrives.
        unsafe {
            let _: () = msg_send![center(), requestAuthorizationWithOptions: OPTIONS,
                                                     completionHandler: &*handler];
        }
    }
    let granted = answer.await.ok().flatten();
    let current = query_settings(true).await.ok()?;
    Some(granted? && current == Access::Ready)
}

/// Log only the system domain and numeric code. NSError's description and user
/// info can contain details of the message.
#[cfg(target_os = "macos")]
unsafe fn log_error(step: &str, error: *mut objc2::runtime::AnyObject) {
    use objc2::msg_send;
    // SAFETY: callers check the NSError passed to a completion block for null.
    unsafe {
        let code: isize = msg_send![error, code];
        let domain = rust_string(msg_send![error, domain]).unwrap_or_default();
        eprintln!("nimbra: notification {step} failed ({domain} {code})");
    }
}

#[cfg(not(target_os = "macos"))]
pub async fn authorize() -> Option<bool> {
    request_permission();
    log_permission();
    Some(alerts_allowed())
}

pub async fn start_notifications(test: bool) {
    let allowed = authorize().await;
    if should_test(test, allowed) {
        show("test", "Nimbra", &t!("app-mailbox-notify-test"), true);
    }
}

fn should_test(test: bool, allowed: Option<bool>) -> bool {
    test && allowed == Some(true)
}

thread_local! {
    /// The sound being previewed: kept until it is done, or it would stop at once.
    static PLAYING: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Plays the mail sound now (Settings' preview), as a notification would. Nothing when the
/// app has no sound of its own (a bare debug binary).
#[cfg(target_os = "macos")]
pub fn preview_sound() {
    play(MAIL_SOUND);
}

/// The hello that greets a new user, with the first screen's animation.
#[cfg(target_os = "macos")]
pub fn welcome_sound() {
    play("welcome.caf");
}

/// Plays one of the app's own sounds (in its Resources) now. Nothing when it has none (a
/// bare debug binary).
#[cfg(target_os = "macos")]
fn play(name: &str) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // Tests run from the repo too, and would play them aloud on the developer's Mac.
    if cfg!(test) {
        return;
    }
    let bundled = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.join("Resources").join(name)));
    // A debug build run from the repo plays them from assets/sounds.
    #[cfg(debug_assertions)]
    let bundled = bundled.filter(|path| path.exists()).or_else(|| {
        Some(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/sounds")
                .join(name),
        )
    });
    let Some(path) = bundled.filter(|path| path.exists()) else {
        return;
    };
    // SAFETY: main thread; an NSSound made here and kept (retained) in PLAYING until the
    // next one replaces it, so it plays to the end.
    unsafe {
        if let Some(old) = PLAYING.with(|p| p.take()) {
            let old = old as *mut AnyObject;
            let _: bool = msg_send![old, stop];
            let _: () = msg_send![old, release];
        }
        let sound: *mut AnyObject = msg_send![class!(NSSound), alloc];
        let sound: *mut AnyObject = msg_send![sound,
            initWithContentsOfFile: ns_string(&path.to_string_lossy()),
                       byReference: true];
        if sound.is_null() {
            return;
        }
        let _: bool = msg_send![sound, play];
        PLAYING.with(|p| p.set(Some(sound as usize)));
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn preview_sound() {}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn welcome_sound() {}

/// The sound every mail notification plays: a file in the app's Resources (macOS takes
/// AIFF, WAV or CAF of up to 30 seconds).
#[cfg(target_os = "macos")]
const MAIL_SOUND: &str = "mail.caf";

/// The name the chime is installed under in `~/Library/Sounds`.
#[cfg(target_os = "macos")]
const INSTALLED_SOUND: &str = "Nimbra.caf";

/// Puts the chime where notifications can find it, once a run, and gives its name. macOS
/// looks for a notification's sound in `~/Library/Sounds` (an app outside the App Store
/// has no container of its own), not in the app, so it is copied there, and again when a
/// new version brings a different one. `None` when the app has no chime (a bare debug
/// binary) or it cannot be copied: the system's sound plays then.
#[cfg(target_os = "macos")]
fn mail_sound() -> Option<&'static str> {
    static INSTALLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let installed = *INSTALLED.get_or_init(|| {
        let install = || -> Option<()> {
            let exe = std::env::current_exe().ok()?;
            let bundled =
                std::fs::read(exe.parent()?.parent()?.join("Resources").join(MAIL_SOUND)).ok()?;
            let sounds = std::path::Path::new(&std::env::var_os("HOME")?).join("Library/Sounds");
            let target = sounds.join(INSTALLED_SOUND);
            if std::fs::read(&target).ok().as_deref() != Some(bundled.as_slice()) {
                std::fs::create_dir_all(&sounds).ok()?;
                // Written whole, then renamed into place.
                let partial = sounds.join(".Nimbra.caf.partial");
                std::fs::write(&partial, &bundled).ok()?;
                std::fs::rename(&partial, &target).ok()?;
            }
            Some(())
        };
        install().is_some()
    });
    installed.then_some(INSTALLED_SOUND)
}

/// The line a notification shows the mail's verification code on: the code alone, or none
/// when `body` (the subject) has it already.
pub(crate) fn code_line<'a>(body: &str, code: Option<&'a str>) -> Option<&'a str> {
    code.filter(|code| {
        !body
            .split(|c: char| !c.is_alphanumeric())
            .any(|w| w == *code)
    })
}

/// A notification's text, with the mail's verification code under it (`code_line`).
#[cfg(not(target_os = "windows"))]
pub(crate) fn with_code(body: &str, code: Option<&str>) -> String {
    match code_line(body, code) {
        Some(code) => format!("{body}\n{code}"),
        None => body.to_string(),
    }
}

/// Shows a notification. `id` identifies it (see the module), so the same thread never
/// stacks up twice; `sound` plays Nimbra's mail sound with it.
pub fn show(id: &str, title: &str, body: &str, sound: bool) {
    show_from(id, title, body, None, sound, None);
}

#[cfg(any(target_os = "macos", test))]
/// Acceptance by the system does not guarantee a visible banner (Focus, Do Not Disturb).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestStatus {
    Sending,
    Accepted,
    Blocked,
    Failed,
}

#[cfg(target_os = "macos")]
pub async fn send_test(sound: bool) -> TestStatus {
    // A test never requests permission behind the setup guide.
    match query_settings(false).await {
        Ok(Access::Ready) => {}
        Ok(Access::Denied | Access::Quiet | Access::NotAsked) => return TestStatus::Blocked,
        _ => return TestStatus::Failed,
    }
    let (done, answer) = futures::channel::oneshot::channel();
    submit(
        "test",
        "Nimbra",
        &t!("settings-guide-sample"),
        None,
        sound,
        None,
        Some(done),
    );
    answer.await.unwrap_or(TestStatus::Failed)
}

/// Who a new mail is from, for its notification.
pub struct Sender<'a> {
    /// The Mac shows the sender as a person (`from_sender`); a toast or a Linux notification
    /// has the title for it.
    #[cfg_attr(any(target_os = "windows", target_os = "linux"), allow(dead_code))]
    pub name: &'a str,
    #[cfg_attr(any(target_os = "windows", target_os = "linux"), allow(dead_code))]
    pub address: &'a str,
    /// Their picture: PNG, JPEG or GIF bytes.
    pub picture: Option<&'a [u8]>,
}

/// As `show`, for mail from `sender`: with the app's Communication Notifications
/// entitlement (`communicates`), the sender's picture stands in for the app's icon, as in
/// Messages; without it, the picture shows beside the text. A verification `code` in the mail
/// is shown under the subject, with Copy code.
#[cfg(target_os = "macos")]
pub fn show_from(
    id: &str,
    title: &str,
    body: &str,
    code: Option<&str>,
    sound: bool,
    sender: Option<Sender<'_>>,
) {
    submit(id, title, body, code, sound, sender, None);
}

#[cfg(target_os = "macos")]
fn submit(
    id: &str,
    title: &str,
    body: &str,
    code: Option<&str>,
    sound: bool,
    sender: Option<Sender<'_>>,
    done: Option<futures::channel::oneshot::Sender<TestStatus>>,
) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    if !available() {
        return;
    }
    let about = about(id);
    // SAFETY: main thread, inside an app bundle; every object created here is autoreleased
    // or released before returning.
    unsafe {
        let content: *mut AnyObject = msg_send![class!(UNMutableNotificationContent), new];
        if content.is_null() {
            return;
        }
        let _: () = msg_send![content, setTitle: ns_string(title)];
        let _: () = msg_send![content, setBody: ns_string(&with_code(body, code))];
        if let Some(code) = code {
            // For its Copy code (`did_receive`), also when Nimbra has quit since.
            let info: *mut AnyObject = msg_send![class!(NSDictionary),
                dictionaryWithObject: ns_string(code), forKey: ns_string("code")];
            let _: () = msg_send![content, setUserInfo: info];
        }
        if sound {
            // Nimbra's own chime (from assets/sounds, installed by `mail_sound`), or the
            // system's when the app has none.
            let sound: *mut AnyObject = match mail_sound() {
                Some(name) => {
                    msg_send![class!(UNNotificationSound), soundNamed: ns_string(name)]
                }
                None => msg_send![class!(UNNotificationSound), defaultSound],
            };
            let _: () = msg_send![content, setSound: sound];
        }
        if let Some(about) = &about {
            let group = format!("acct:{}", about.account.as_deref().unwrap_or_default());
            let _: () = msg_send![content, setThreadIdentifier: ns_string(&group)];
            if about.thread != "more" {
                let category = if code.is_some() {
                    CATEGORY_WITH_CODE
                } else {
                    CATEGORY
                };
                let _: () = msg_send![content, setCategoryIdentifier: ns_string(category)];
            }
        }
        let mut shown: *mut AnyObject = content;
        if let Some(sender) = &sender {
            let conversation = about.as_ref().map_or(id, |about| about.thread.as_str());
            let from = if communicates() {
                from_sender(content, sender, conversation)
            } else {
                std::ptr::null_mut()
            };
            if from.is_null() {
                if let Some(picture) = sender.picture {
                    attach(content, picture);
                }
            } else {
                shown = from;
            }
        }
        let nil: *mut AnyObject = std::ptr::null_mut();
        let request: *mut AnyObject = msg_send![class!(UNNotificationRequest),
            requestWithIdentifier: ns_string(id), content: shown, trigger: nil];
        if !request.is_null() {
            let done = std::cell::Cell::new(done);
            let handler = block2::RcBlock::new(move |error: *mut objc2::runtime::AnyObject| {
                let error: *mut AnyObject = error.cast();
                if !error.is_null() {
                    // The framework supplies a live NSError for this callback.
                    log_error("submission", error);
                }
                if let Some(done) = done.take() {
                    let result = if error.is_null() {
                        TestStatus::Accepted
                    } else {
                        TestStatus::Failed
                    };
                    done.send(result).ok();
                }
            });
            let _: () = msg_send![center(),
                addNotificationRequest: request,
                 withCompletionHandler: &*handler];
        }
        let _: () = msg_send![content, release];
    }
}

/// Whether this copy of the app was signed with the Communication Notifications entitlement
/// (from a provisioning profile: `scripts/sign-macos.sh`). Without it macOS shows no sender
/// in the icon's place, so the picture is attached instead.
#[cfg(target_os = "macos")]
fn communicates() -> bool {
    use std::ffi::c_void;
    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        fn SecTaskCreateFromSelf(allocator: *const c_void) -> *mut c_void;
        fn SecTaskCopyValueForEntitlement(
            task: *mut c_void,
            entitlement: *const c_void,
            error: *mut *mut c_void,
        ) -> *const c_void;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(object: *const c_void);
        fn CFBooleanGetValue(boolean: *const c_void) -> bool;
        fn CFGetTypeID(object: *const c_void) -> usize;
        fn CFBooleanGetTypeID() -> usize;
    }
    static COMMUNICATES: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *COMMUNICATES.get_or_init(|| {
        // SAFETY: the task and the value are released once read; an NSString is a CFString.
        unsafe {
            let task = SecTaskCreateFromSelf(std::ptr::null());
            if task.is_null() {
                return false;
            }
            let name = ns_string("com.apple.developer.usernotifications.communication");
            let value =
                SecTaskCopyValueForEntitlement(task, name as *const c_void, std::ptr::null_mut());
            CFRelease(task);
            if value.is_null() {
                return false;
            }
            let on = CFGetTypeID(value) == CFBooleanGetTypeID() && CFBooleanGetValue(value);
            CFRelease(value);
            on
        }
    })
}

/// `content` as a message from `sender` (Intents' `INSendMessageIntent`, donated as an
/// incoming interaction): its picture in the icon's place. Null when the system refuses it.
#[cfg(target_os = "macos")]
unsafe fn from_sender(
    content: *mut objc2::runtime::AnyObject,
    sender: &Sender<'_>,
    conversation: &str,
) -> *mut objc2::runtime::AnyObject {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    #[link(name = "Intents", kind = "framework")]
    unsafe extern "C" {}
    /// `INPersonHandleTypeEmailAddress`, `INOutgoingMessageTypeOutgoingMessageText` and
    /// `INInteractionDirectionIncoming`.
    const EMAIL: isize = 1;
    const TEXT: isize = 1;
    const INCOMING: isize = 2;
    let nil: *mut AnyObject = std::ptr::null_mut();
    // SAFETY: main thread; every object made here is autoreleased or released, and the
    // classes exist from macOS 12, which the app requires for notifications.
    unsafe {
        let handle: *mut AnyObject = msg_send![class!(INPersonHandle), alloc];
        let handle: *mut AnyObject =
            msg_send![handle, initWithValue: ns_string(sender.address), type: EMAIL];
        let image: *mut AnyObject = match sender.picture {
            Some(bytes) => {
                let data: *mut AnyObject = msg_send![class!(NSData),
                    dataWithBytes: bytes.as_ptr().cast::<std::ffi::c_void>(), length: bytes.len()];
                msg_send![class!(INImage), imageWithImageData: data]
            }
            None => nil,
        };
        let person: *mut AnyObject = msg_send![class!(INPerson), alloc];
        let person: *mut AnyObject = msg_send![person,
            initWithPersonHandle: handle,
            nameComponents: nil,
            displayName: ns_string(sender.name),
            image: image,
            contactIdentifier: nil,
            customIdentifier: ns_string(sender.address)];
        let intent: *mut AnyObject = msg_send![class!(INSendMessageIntent), alloc];
        let intent: *mut AnyObject = msg_send![intent,
            initWithRecipients: nil,
            outgoingMessageType: TEXT,
            content: nil,
            speakableGroupName: nil,
            conversationIdentifier: ns_string(conversation),
            serviceName: nil,
            sender: person,
            attachments: nil];
        if !image.is_null() {
            let _: () = msg_send![intent, setImage: image, forParameterNamed: ns_string("sender")];
        }
        let interaction: *mut AnyObject = msg_send![class!(INInteraction), alloc];
        let interaction: *mut AnyObject =
            msg_send![interaction, initWithIntent: intent, response: nil];
        let _: () = msg_send![interaction, setDirection: INCOMING];
        let _: () = msg_send![interaction, donateInteractionWithCompletion: nil];
        let mut error: *mut AnyObject = nil;
        let updated: *mut AnyObject =
            msg_send![content, contentByUpdatingWithProvider: intent, error: &mut error];
        let _: () = msg_send![interaction, release];
        let _: () = msg_send![intent, release];
        let _: () = msg_send![person, release];
        let _: () = msg_send![handle, release];
        updated
    }
}

/// Attaches `picture` to `content`: the system takes it from a file, which it moves into its
/// own store when the request is added, so it is written to one of its own first and left
/// for the system to take.
#[cfg(target_os = "macos")]
unsafe fn attach(content: *mut objc2::runtime::AnyObject, picture: &[u8]) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    let extension = match picture {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xff, 0xd8, ..] => "jpg",
        [b'G', b'I', b'F', ..] => "gif",
        _ => return,
    };
    let mut name = [0u8; 8];
    if getrandom::fill(&mut name).is_err() {
        return;
    }
    let name: String = name.iter().map(|b| format!("{b:02x}")).collect();
    let path = std::env::temp_dir().join(format!("nimbra-sender-{name}.{extension}"));
    if std::fs::write(&path, picture).is_err() {
        return;
    }
    // SAFETY: called from `show_with_picture` on the main thread with a live content object;
    // the URL and array are autoreleased.
    unsafe {
        let url: *mut AnyObject =
            msg_send![class!(NSURL), fileURLWithPath: ns_string(&path.to_string_lossy())];
        let nil: *mut AnyObject = std::ptr::null_mut();
        let mut error: *mut AnyObject = std::ptr::null_mut();
        let attachment: *mut AnyObject = msg_send![class!(UNNotificationAttachment),
            attachmentWithIdentifier: ns_string("sender"), URL: url, options: nil, error: &mut error];
        if attachment.is_null() {
            // Refused: the system will not take it.
            let _ = std::fs::remove_file(&path);
            return;
        }
        let attachments: *mut AnyObject = msg_send![class!(NSArray), arrayWithObject: attachment];
        let _: () = msg_send![content, setAttachments: attachments];
    }
}

/// Takes a thread's notification out of Notification Center (read, archived or deleted
/// here). Asynchronous; nothing happens when there is none.
#[cfg(target_os = "macos")]
pub fn withdraw(account: &str, thread: &str) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    if !available() {
        return;
    }
    // SAFETY: main thread, inside an app bundle; the strings and array are autoreleased.
    unsafe {
        let ids = ids_of(account, thread).map(|id| ns_string(&id));
        let ids: *mut AnyObject =
            msg_send![class!(NSArray), arrayWithObjects: ids.as_ptr(), count: ids.len()];
        if !ids.is_null() {
            let _: () = msg_send![center(), removeDeliveredNotificationsWithIdentifiers: ids];
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn request_permission() {}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn show_while_active() {}

/// Windows and Linux build a notification's buttons with it (`buttons`), in the language
/// shown.
#[cfg(not(target_os = "macos"))]
pub fn set_buttons() {}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn show_from(
    _id: &str,
    _title: &str,
    _body: &str,
    _code: Option<&str>,
    _sound: bool,
    _sender: Option<Sender<'_>>,
) {
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn withdraw(_account: &str, _thread: &str) {}

#[cfg(target_os = "linux")]
pub use linux::{play_mail_sound, preview_sound, show_from, welcome_sound, withdraw};

#[cfg(target_os = "linux")]
mod linux {
    use super::{Sender, about, ids_of};
    use std::path::PathBuf;

    const MAIL_SOUND: (&str, &[u8]) = ("mail.wav", include_bytes!("../assets/sounds/mail.wav"));
    const WELCOME_SOUND: (&str, &[u8]) = (
        "welcome.wav",
        include_bytes!("../assets/sounds/welcome.wav"),
    );

    /// Shows a notification for `id` (see the module), replacing the same thread's.
    /// A verification `code` in the mail is shown under the subject, with Copy code.
    pub fn show_from(
        id: &str,
        title: &str,
        body: &str,
        code: Option<&str>,
        sound: bool,
        sender: Option<Sender<'_>>,
    ) {
        let actions = about(id).is_some_and(|about| about.thread != "more");
        let picture = sender
            .as_ref()
            .and_then(|sender| sender.picture)
            .and_then(picture_file);
        crate::freedesktop::notifications::show(id, title, body, code, actions, picture, sound);
    }

    /// Takes a thread's notification away (read, archived or deleted here).
    pub fn withdraw(account: &str, thread: &str) {
        for id in ids_of(account, thread) {
            crate::freedesktop::notifications::withdraw(&id);
        }
    }

    pub fn preview_sound() {
        play(MAIL_SOUND);
    }

    pub fn welcome_sound() {
        play(WELCOME_SOUND);
    }

    pub fn play_mail_sound() {
        play(MAIL_SOUND);
    }

    /// Plays one of the app's sounds with the desktop's own player (PipeWire's, PulseAudio's
    /// or ALSA's, whichever there is), from a copy in the cache. Never through a shell.
    fn play((name, sound): (&str, &[u8])) {
        let Some(file) = crate::folders::cache().map(|cache| cache.join("sounds").join(name))
        else {
            return;
        };
        let written = std::fs::read(&file).is_ok_and(|bytes| bytes == sound)
            || file
                .parent()
                .is_some_and(|folder| std::fs::create_dir_all(folder).is_ok())
                && std::fs::write(&file, sound).is_ok();
        if !written {
            return;
        }
        std::thread::spawn(move || {
            for player in ["pw-play", "paplay", "aplay"] {
                let played = std::process::Command::new(player)
                    .arg(&file)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
                if played.is_ok_and(|status| status.success()) {
                    return;
                }
            }
        });
    }

    /// The sender's picture as a file in the cache (named after its contents, so the same
    /// one is written once): the notification server reads it from there. None when it is
    /// not a PNG, JPEG or GIF or cannot be written.
    fn picture_file(picture: &[u8]) -> Option<PathBuf> {
        use sha2::Digest;
        let extension = match picture {
            [0x89, b'P', b'N', b'G', ..] => "png",
            [0xff, 0xd8, ..] => "jpg",
            [b'G', b'I', b'F', ..] => "gif",
            _ => return None,
        };
        let digest = sha2::Sha256::digest(picture);
        let name: String = digest.iter().take(12).map(|b| format!("{b:02x}")).collect();
        let folder = crate::folders::cache()?.join("notification-pictures");
        let path = folder.join(format!("{name}.{extension}"));
        if !path.exists() {
            std::fs::create_dir_all(&folder).ok()?;
            std::fs::write(&path, picture).ok()?;
        }
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_requires_both_an_opt_in_and_permission() {
        assert!(!should_test(true, None));
        assert!(!should_test(true, Some(false)));
        assert!(!should_test(false, Some(true)));
        assert!(should_test(true, Some(true)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn tests_play_no_sound() {
        welcome_sound();
        preview_sound();
        assert_eq!(PLAYING.with(|p| p.take()), None);
    }

    #[test]
    fn an_id_says_whose_thread_it_is() {
        assert_eq!(
            about("acct:a1:t9"),
            Some(About {
                account: Some("a1".into()),
                thread: "t9".into()
            })
        );
        // The first account's id is "".
        assert_eq!(
            about("acct::t9"),
            Some(About {
                account: Some(String::new()),
                thread: "t9".into()
            })
        );
        assert_eq!(
            about("t9"),
            Some(About {
                account: None,
                thread: "t9".into()
            })
        );
        assert_eq!(about("test"), None);
    }

    #[test]
    fn a_thread_is_withdrawn_under_both_ids() {
        assert_eq!(ids_of("a1", "t9"), ["acct:a1:t9", "t9"]);
    }

    #[test]
    fn only_our_actions_act() {
        assert_eq!(action_of("archive"), NoteAction::Archive);
        assert_eq!(action_of("read"), NoteAction::MarkRead);
        assert_eq!(action_of("trash"), NoteAction::Trash);
        assert_eq!(
            action_of("com.apple.UNNotificationDefaultActionIdentifier"),
            NoteAction::Open
        );
        assert_eq!(
            action_of("com.apple.UNNotificationDismissActionIdentifier"),
            NoteAction::Open
        );
    }

    #[test]
    fn copy_code_brings_back_its_code_and_nothing_else() {
        use crate::integration::Event;
        let answer = |action: &str| event_of(about("acct:a1:t9").unwrap(), action);
        let Event::CopyCode {
            account,
            thread,
            code,
        } = answer(&copy_action("482913"))
        else {
            panic!("Copy code was not taken");
        };
        assert_eq!(
            (account.as_deref(), thread.as_str(), code.as_str()),
            (Some("a1"), "t9", "482913")
        );
        assert_eq!(code_of(&copy_action("4F7A92C1")), Some("4F7A92C1"));
        for other in [
            "copy-code:",
            "copy-code:123",
            "copy-code:4F7A",
            "copy-code:4f7a92c1",
            "copy-code:rm -rf",
            "archive",
        ] {
            assert_eq!(code_of(other), None, "{other}");
            assert!(matches!(answer(other), Event::Notification { .. }));
        }
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn a_code_is_shown_under_the_subject() {
        assert_eq!(with_code("Sign in", None), "Sign in");
        assert_eq!(with_code("Sign in", Some("482913")), "Sign in\n482913");
        // Once is enough.
        let subject = "482913 is your login code";
        assert_eq!(with_code(subject, Some("482913")), subject);
        assert_eq!(
            with_code("Order 14829130", Some("482913")),
            "Order 14829130\n482913"
        );
    }

    #[test]
    fn notifications_show_the_buttons_picked_in_order() {
        use NotificationAction::*;
        let ids = |actions: &[NotificationAction]| -> Vec<&str> {
            buttons_in(bits_of(actions))
                .into_iter()
                .map(|(id, _)| id)
                .collect()
        };
        assert_eq!(ids(&[Archive, MarkRead]), [ARCHIVE, MARK_READ]);
        assert_eq!(ids(&[Trash, Archive]), [ARCHIVE, TRASH]);
        assert_eq!(bits_of(&[Archive, MarkRead]), 0b011);
        assert!(ids(&[]).is_empty());
        // Each button comes back as the action it names.
        for (id, _) in buttons_in(bits_of(&NotificationAction::ALL)) {
            assert_ne!(action_of(id), NoteAction::Open);
        }
    }
}

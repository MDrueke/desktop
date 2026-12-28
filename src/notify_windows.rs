//! New-mail notifications on Windows: toasts, as the Mac's banners are.
//!
//! - **Who they are from.** Windows shows a toast under the app it names (its AppUserModelID,
//!   the same id as the Mac app's bundle). An installed app has none of its own, so Nimbra
//!   names itself in the registry (this user's, `HKCU`) at start: its name and icon.
//! - **What a toast shows.** The sender and subject, the sender's picture in a circle where
//!   the app's icon would be, and the buttons picked in Settings, like the Mac's.
//! - **Clicks.** A toast and its buttons carry a `nimbra:` link. Windows hands it to Nimbra's
//!   own COM class (`activator`), registered for this user beside the app's name: it calls
//!   the running Nimbra, starting one if none runs, and lets it come to the front, which
//!   Windows refuses to a program nobody just clicked. Where that class cannot be set up
//!   (Windows 10 before 1809, or registering failed), a toast opens the link instead:
//!   Windows starts a second Nimbra with it, which hands it to the one running through a
//!   message-only window (`forward`). Either way the running one acts on it
//!   (`integration::Event::Notification`). The link carries a key kept in the app's folder,
//!   so a web page that opens a `nimbra:` link can do nothing with it. The same window takes
//!   the `mailto:` link a second Nimbra was started with as the mail app (`one_instance`),
//!   which only opens a composer.
//! - **Sound.** Windows plays an unpackaged app's toast only with its own sounds, so the
//!   toast is silent and Nimbra plays its chime itself, unless Windows says not to disturb.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::Win32::Foundation::{ERROR_NOT_FOUND, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Shell::{
    QUNS_ACCEPTS_NOTIFICATIONS, SHQueryUserNotificationState,
    SetCurrentProcessExplicitAppUserModelID,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowExW,
    FindWindowW, GetMessageW, GetWindowThreadProcessId, HWND_MESSAGE, IsIconic, IsWindowVisible,
    MSG, RegisterClassW, SMTO_ABORTIFHUNG, SW_RESTORE, SW_SHOW, SendMessageTimeoutW,
    SetForegroundWindow, ShowOwnedPopups, ShowWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COPYDATA,
    WNDCLASSW,
};
use windows::core::{GUID, HSTRING, PCWSTR, w};

use super::{ALERTS, Sender, about, action_of, buttons, code_line, code_of, copy_action, event_of};

/// The id Windows knows Nimbra's toasts and taskbar button by: the Mac app's bundle id.
/// The installer's Start menu shortcut carries the same one (`windows/installer.iss`).
const APP_ID: &str = "com.riangle.nimbra";

/// The links a toast opens: `nimbra:notification?...`.
const SCHEME: &str = "nimbra";

/// The message-only window a second Nimbra hands its link to.
const LISTENER: PCWSTR = w!("Nimbra.Notifications");

/// Marks a `WM_COPYDATA` as a Nimbra link ("NIMB").
const LINK_MESSAGE: usize = 0x4e49_4d42;

/// The longest link taken: a key, an action and two ids.
const LINK_MAX: usize = 4096;

/// Nimbra's COM class for toast clicks (`activator`). Never changed: toasts already in the
/// notification center name it.
const ACTIVATOR: GUID = GUID::from_u128(0x4f72e309_55fe_42f5_8c60_0ca184233428);
const ACTIVATOR_KEY: &str = "{4F72E309-55FE-42F5-8C60-0CA184233428}";

/// The first Windows build that calls an app's COM class named in the registry alone,
/// without a Start menu shortcut (Windows 10 1809): a portable copy has none.
const FIRST_ACTIVATOR_BUILD: u32 = 17763;

/// Set once Windows can call the `activator` for a click: toasts shown from then on ask it
/// to, and the ones before open their link.
static ACTIVATOR_READY: AtomicBool = AtomicBool::new(false);

const MAIL_SOUND: &[u8] = include_bytes!("../assets/sounds/mail.wav");
const WELCOME_SOUND: &[u8] = include_bytes!("../assets/sounds/welcome.wav");
const ICON: &[u8] = include_bytes!("../assets/app-icon.png");

/// Sets Windows up for Nimbra's toasts, once: its name in the registry, the link that brings
/// a click back, and the window that takes one from a second Nimbra. A link Nimbra was
/// started with is acted on too. Not in tests: this user's clicks would go to the test program,
/// not to the Nimbra they have installed, until that one starts again.
pub fn show_while_active() {
    if cfg!(test) {
        return;
    }
    static SET: std::sync::Once = std::sync::Once::new();
    SET.call_once(|| {
        // SAFETY: sets this process's own id, before any window shows.
        if let Err(error) =
            unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_ID)) }
        {
            eprintln!("nimbra: app id not set ({error})");
        }
        register();
        listen();
        activator::serve();
        clear_old_pictures();
        if let Some(link) = launch_link() {
            take(&link);
        }
        read_settings(false);
    });
}

/// Windows asks nothing before an app's first toast: it is allowed until turned off in
/// Settings › System › Notifications.
pub fn request_permission() {}

/// Reads whether Windows lets Nimbra show toasts (Settings › System › Notifications).
pub fn read_settings(log: bool) {
    let allowed = notifier().as_ref().and_then(permission);
    if log {
        eprintln!("nimbra: notifications allowed={allowed:?}");
    }
}

fn permission(notifier: &ToastNotifier) -> Option<bool> {
    let allowed = allowed(notifier.Setting())
        .map_err(|error| {
            eprintln!(
                "nimbra: cannot check notification permission ({:?})",
                error.code()
            );
        })
        .ok()?;
    if ALERTS.swap(allowed, Ordering::Relaxed) != allowed {
        crate::integration::post(crate::integration::Event::BadgeSetting);
    }
    Some(allowed)
}

/// Whether what Windows answered lets Nimbra show toasts. Until an app's first toast Windows
/// has no setting for it and answers "not found": nobody has turned it off.
fn allowed(setting: windows::core::Result<NotificationSetting>) -> windows::core::Result<bool> {
    match setting {
        Ok(setting) => Ok(setting == NotificationSetting::Enabled),
        Err(error) if error.code() == ERROR_NOT_FOUND.to_hresult() => Ok(true),
        Err(error) => Err(error),
    }
}

fn chime(sound: bool, permission: Option<bool>, accepts: impl FnOnce() -> bool) -> bool {
    sound && permission == Some(true) && accepts()
}

pub fn preview_sound() {
    play(MAIL_SOUND);
}

pub fn welcome_sound() {
    play(WELCOME_SOUND);
}

/// Plays a WAV from the app itself, cutting off the one playing.
fn play(sound: &'static [u8]) {
    // SAFETY: the bytes are a whole WAV, static, so they outlive the asynchronous play.
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(sound.as_ptr().cast()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

/// Shows a toast for `id` (see the module above `notify`). A toast already shown for the
/// same thread is replaced, not stacked. A verification `code` in the mail is shown under
/// the subject, with Copy code.
pub fn show_from(
    id: &str,
    title: &str,
    body: &str,
    code: Option<&str>,
    sound: bool,
    sender: Option<Sender<'_>>,
) {
    let Some(notifier) = notifier() else {
        return;
    };
    let allowed = permission(&notifier);
    if allowed == Some(false) {
        return;
    }
    let about = about(id);
    let picture = sender
        .as_ref()
        .and_then(|sender| sender.picture)
        .and_then(picture_file);
    let xml = toast_xml(
        id,
        title,
        body,
        code,
        about.as_ref().is_some_and(|a| a.thread != "more"),
        picture.as_deref(),
        ACTIVATOR_READY.load(Ordering::Acquire),
    );
    let shown = (|| -> windows::core::Result<()> {
        let document = XmlDocument::new()?;
        document.LoadXml(&HSTRING::from(xml))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        if let Some(about) = &about {
            toast.SetTag(&HSTRING::from(short_id(&about.thread)))?;
            toast.SetGroup(&HSTRING::from(group_of(about.account.as_deref())))?;
        }
        notifier.Show(&toast)
    })();
    match shown {
        Ok(()) => {
            if chime(sound, allowed, accepts_notifications) {
                play(MAIL_SOUND);
            }
        }
        // Never the content: only that it failed.
        Err(error) => eprintln!("nimbra: notification not shown ({error})"),
    }
}

/// Takes a thread's toast out of the notification center (read, archived or deleted here).
pub fn withdraw(account: &str, thread: &str) {
    let removed = ToastNotificationManager::History().and_then(|history| {
        history.RemoveGroupedTagWithId(
            &HSTRING::from(short_id(thread)),
            &HSTRING::from(group_of(Some(account))),
            &HSTRING::from(APP_ID),
        )
    });
    // Nothing to take away is not worth a line.
    let _ = removed;
}

/// What shows Nimbra's toasts. None in tests: a mail they make up would show on the screen of
/// whoever runs them, as if from their own Nimbra.
fn notifier() -> Option<ToastNotifier> {
    if cfg!(test) {
        return None;
    }
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))
        .map_err(|error| eprintln!("nimbra: cannot create toast notifier ({:?})", error.code()))
        .ok()
}

/// Whether Windows is taking notifications now: not in a presentation, a full-screen game
/// or Do not disturb. The chime keeps quiet otherwise.
fn accepts_notifications() -> bool {
    // SAFETY: a plain query.
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| state == QUNS_ACCEPTS_NOTIFICATIONS)
}

/// The toast: sender and subject, the sender's picture, and on a thread's its buttons,
/// each a `nimbra:` link (see the module). With `called`, Windows hands a click to the
/// `activator`, the toast itself in front and its buttons in the background; without, it
/// opens the link. Silent: the chime is played by `show_from`.
fn toast_xml(
    id: &str,
    title: &str,
    body: &str,
    code: Option<&str>,
    actions: bool,
    picture: Option<&str>,
    called: bool,
) -> String {
    let link = |action: &str| escape(&link(action, id));
    let (open, button) = if called {
        ("foreground", "background")
    } else {
        ("protocol", "protocol")
    };
    let mut xml = format!(
        "<toast launch=\"{}\" activationType=\"{open}\"><visual><binding template=\"ToastGeneric\">\
         <text hint-maxLines=\"1\">{}</text><text>{}</text>",
        link("open"),
        escape(title),
        escape(body),
    );
    if let Some(code) = code_line(body, code) {
        xml.push_str(&format!("<text>{}</text>", escape(code)));
    }
    if let Some(picture) = picture {
        xml.push_str(&format!(
            "<image placement=\"appLogoOverride\" hint-crop=\"circle\" src=\"{}\"/>",
            escape(picture)
        ));
    }
    xml.push_str("</binding></visual>");
    let mut shown: Vec<(String, gpui::SharedString)> = Vec::new();
    if let Some(code) = code {
        shown.push((copy_action(code), t!("reading-copy-code")));
    }
    if actions {
        shown.extend(buttons().into_iter().map(|(id, label)| (id.into(), label)));
    }
    if !shown.is_empty() {
        xml.push_str("<actions>");
        for (action, label) in shown {
            xml.push_str(&format!(
                "<action content=\"{}\" activationType=\"{button}\" arguments=\"{}\"/>",
                escape(&label),
                link(&action),
            ));
        }
        xml.push_str("</actions>");
    }
    xml.push_str("<audio silent=\"true\"/></toast>");
    xml
}

/// Text made safe inside an XML element or a quoted attribute.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Control characters are not allowed in XML 1.0, but tabs and line breaks are.
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

/// The link for `action` on the toast `id`, with this user's key.
fn link(action: &str, id: &str) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("action", action)
        .append_pair("id", id)
        .append_pair("key", &key().unwrap_or_default())
        .finish();
    format!("{SCHEME}:notification?{query}")
}

/// A toast's tag or group: Windows takes at most 64 characters, so a longer id goes by a
/// hash of it (FNV-1a, stable from one version to the next).
fn short_id(id: &str) -> String {
    if id.chars().count() <= 64 {
        return id.to_string();
    }
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("h{hash:016x}")
}

fn group_of(account: Option<&str>) -> String {
    short_id(&format!("acct:{}", account.unwrap_or_default()))
}

/// The key a link must carry to be acted on: random, made once, kept in the app's folder
/// (which only this user can read), never shown.
fn key() -> Option<String> {
    static KEY: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    KEY.get_or_init(|| {
        let path = crate::folders::data_file("notification-key")?;
        if let Ok(kept) = std::fs::read_to_string(&path) {
            let kept = kept.trim();
            if kept.len() == 32 && kept.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Some(kept.to_string());
            }
        }
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).ok()?;
        let made: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, &made).ok()?;
        Some(made)
    })
    .clone()
}

/// The `nimbra:` link this Nimbra was started with, if it was (a click on a toast while
/// Nimbra was not running, or the one a second Nimbra was started with).
pub fn launch_link() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|arg| arg.len() <= LINK_MAX && is_link(arg))
}

fn is_link(text: &str) -> bool {
    text.split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case(SCHEME))
}

/// Acts on a link: a link to an email (`nimbra://message/…`) opens it, as one from any other
/// app does; a notification's does what it asks, if its key is this user's. Anything else
/// only brings Nimbra forward.
fn take(link: &str) {
    if nimbra_core::links::parse(link).is_some() {
        crate::integration::post(crate::integration::Event::OpenUrls(vec![link.to_string()]));
        return;
    }
    let event = parse(link, key().as_deref());
    crate::integration::post(event.unwrap_or(crate::integration::Event::OpenUrls(Vec::new())));
}

/// The event a link asks for, when it is well formed and carries `key`.
fn parse(link: &str, key: Option<&str>) -> Option<crate::integration::Event> {
    let url = url::Url::parse(link).ok()?;
    if !url.scheme().eq_ignore_ascii_case(SCHEME) || url.path() != "notification" {
        return None;
    }
    let (mut action, mut id, mut given) = (None, None, None);
    for (name, value) in url.query_pairs() {
        match name.as_ref() {
            "action" => action = Some(value.into_owned()),
            "id" => id = Some(value.into_owned()),
            "key" => given = Some(value.into_owned()),
            _ => {}
        }
    }
    let key = key.filter(|key| !key.is_empty())?;
    if !same(given?.as_bytes(), key.as_bytes()) {
        return None;
    }
    let about = about(&id?)?;
    Some(event_of(about, action.as_deref().unwrap_or_default()))
}

/// Whether the running Nimbra comes forward for `link`: for all but a notification's
/// buttons (Archive, Mark as Read, Trash, Copy code), which act in the background. Asked by the second
/// Nimbra that hands it over (`one_instance`), which has no key: the running one still
/// checks it before acting.
pub fn brings_forward(link: &str) -> bool {
    let Ok(url) = url::Url::parse(link) else {
        return true;
    };
    if !url.scheme().eq_ignore_ascii_case(SCHEME) || url.path() != "notification" {
        return true;
    }
    let action = url
        .query_pairs()
        .find(|(name, _)| name == "action")
        .map(|(_, value)| value.into_owned());
    let action = action.unwrap_or_default();
    code_of(&action).is_none() && action_of(&action).brings_forward()
}

/// Nimbra's main window (GPUI's window class, titled Nimbra), shown if hidden in the tray,
/// restored if minimized, and put in front. Only a process Windows lets come to the front
/// can: the one a click started, or this one while the `activator` is called.
pub fn bring_forward() {
    // SAFETY: plain Win32 calls on a window handle Windows just gave.
    unsafe {
        let Ok(window) = FindWindowW(w!("Zed::Window"), w!("Nimbra")) else {
            return;
        };
        if !IsWindowVisible(window).as_bool() {
            let _ = ShowWindow(window, SW_SHOW);
            // With its notices still up (`blur::set_visible` hides them with it).
            let _ = ShowOwnedPopups(window, true);
        }
        if IsIconic(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}

/// A click Windows handed to the `activator`: its link, acted on as one a second Nimbra
/// hands over. Brought to the front from here, while Windows allows it; a notification's
/// buttons act in the background.
fn clicked(link: &str) {
    if link.len() > LINK_MAX || !is_link(link) {
        return;
    }
    if brings_forward(link) {
        bring_forward();
    }
    take(link);
}

/// Compares in the same time whatever the bytes, so the key cannot be guessed piece by piece.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// Hands `link` (a `nimbra:` or `mailto:` one) to the Nimbra already running, letting it
/// come to the front. False when there is none to take it.
pub fn forward(link: &str) -> bool {
    let text: Vec<u16> = link.encode_utf16().collect();
    // SAFETY: plain Win32 calls; the data is valid for the length given until SendMessage
    // returns, which is when the receiver has copied it.
    unsafe {
        let Ok(listener) = FindWindowExW(Some(HWND_MESSAGE), None, LISTENER, PCWSTR::null()) else {
            return false;
        };
        let mut process = 0u32;
        GetWindowThreadProcessId(listener, Some(&mut process));
        if process != 0 {
            let _ = AllowSetForegroundWindow(process);
        }
        let data = COPYDATASTRUCT {
            dwData: LINK_MESSAGE,
            cbData: (text.len() * 2) as u32,
            lpData: text.as_ptr() as *mut _,
        };
        let mut answer = 0usize;
        let sent = SendMessageTimeoutW(
            listener,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const COPYDATASTRUCT as isize),
            SMTO_ABORTIFHUNG,
            5000,
            Some(&mut answer),
        );
        sent.0 != 0 && answer == 1
    }
}

/// The message-only window, on a thread of its own, that takes links from a second Nimbra.
fn listen() {
    std::thread::spawn(|| {
        // SAFETY: a window class and a message-only window of this thread's own, and its
        // message loop, for as long as the app runs.
        unsafe {
            let Ok(module) = GetModuleHandleW(None) else {
                return;
            };
            let class = WNDCLASSW {
                lpfnWndProc: Some(listener_proc),
                hInstance: module.into(),
                lpszClassName: LISTENER,
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return;
            }
            if CreateWindowExW(
                WINDOW_EX_STYLE(0),
                LISTENER,
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(module.into()),
                None,
            )
            .is_err()
            {
                return;
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                DispatchMessageW(&message);
            }
        }
    });
}

unsafe extern "system" fn listener_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_COPYDATA {
        // SAFETY: Windows passes a COPYDATASTRUCT valid until this returns; its bytes are
        // copied out first, and only a link's worth.
        let link = unsafe {
            let data = lparam.0 as *const COPYDATASTRUCT;
            if data.is_null() || (*data).dwData != LINK_MESSAGE || (*data).lpData.is_null() {
                return LRESULT(0);
            }
            let units = (*data).cbData as usize / 2;
            if units > LINK_MAX.max(crate::one_instance::LINK_MOST) {
                return LRESULT(0);
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(
                (*data).lpData as *const u16,
                units,
            ))
        };
        if link.len() <= LINK_MAX && is_link(&link) {
            take(&link);
            return LRESULT(1);
        }
        // An email link a second Nimbra was started with (a composer for it, nothing more),
        // or an `.eml` file's path (a window of its own).
        let links = crate::one_instance::links_in(std::iter::once(link));
        if links.is_empty() {
            return LRESULT(0);
        }
        crate::integration::post(crate::integration::Event::OpenUrls(links));
        return LRESULT(1);
    }
    // SAFETY: every other message goes to Windows' own handling.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Names Nimbra to Windows for this user: its toasts' name and icon, and the `nimbra:` link
/// that brings a click back to this copy of Nimbra.
fn register() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe = exe.to_string_lossy();
    let app = format!("Software\\Classes\\AppUserModelId\\{APP_ID}");
    set(&app, "DisplayName", "Nimbra");
    if let Some(icon) = icon_file() {
        set(&app, "IconUri", &icon.to_string_lossy());
    }
    // The `activator`, started as this copy of Nimbra when none runs (COM adds
    // `-Embedding`, which Nimbra takes as no link).
    set(&app, "CustomActivator", ACTIVATOR_KEY);
    set(
        &format!("Software\\Classes\\CLSID\\{ACTIVATOR_KEY}\\LocalServer32"),
        "",
        &format!("\"{exe}\""),
    );
    let scheme = format!("Software\\Classes\\{SCHEME}");
    set(&scheme, "", "URL:Nimbra");
    set(&scheme, "URL Protocol", "");
    set(
        &format!("{scheme}\\DefaultIcon"),
        "",
        &format!("\"{exe}\",0"),
    );
    set(
        &format!("{scheme}\\shell\\open\\command"),
        "",
        &format!("\"{exe}\" \"%1\""),
    );
}

/// Windows' build number (19045 for Windows 10 22H2), as the registry says it. Not
/// `GetVersionEx`, which answers an app without a manifest entry for the version that
/// Windows 8 is.
fn windows_build() -> Option<u32> {
    let mut data = [0u16; 32];
    let mut size = (data.len() * 2) as u32;
    // SAFETY: the buffer and its size in bytes live through the call.
    let read = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if read.is_err() {
        return None;
    }
    let text = String::from_utf16_lossy(&data[..(size as usize / 2).min(data.len())]);
    text.trim_end_matches('\0').trim().parse().ok()
}

/// Whether this Windows calls an app's COM class for its toasts (`FIRST_ACTIVATOR_BUILD`).
fn calls_activators(build: Option<u32>) -> bool {
    build.is_some_and(|build| build >= FIRST_ACTIVATOR_BUILD)
}

/// Writes one text value under `HKEY_CURRENT_USER` (the key made if needed); `""` is the
/// key's default value.
fn set(key: &str, name: &str, value: &str) {
    let data: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
    let name = (!name.is_empty()).then(|| HSTRING::from(name));
    // SAFETY: the strings and the data live through the call; the size is in bytes.
    let written = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            name.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr())),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
    if written.is_err() {
        eprintln!("nimbra: could not register notifications ({})", written.0);
    }
}

/// The app's icon as a file, for the toasts' header (written again when it changes).
fn icon_file() -> Option<PathBuf> {
    let path = crate::folders::cache()?.join("nimbra-icon.png");
    if std::fs::read(&path).ok().as_deref() != Some(ICON) {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, ICON).ok()?;
    }
    Some(path)
}

/// Where senders' pictures wait for their toasts: Windows reads a toast's image from a file.
fn pictures_folder() -> Option<PathBuf> {
    crate::folders::cache().map(|cache| cache.join("notification-pictures"))
}

/// The picture as a file (named after its contents, so the same one is written once), as
/// the link a toast takes. None when it is not a PNG, JPEG or GIF or cannot be written.
fn picture_file(picture: &[u8]) -> Option<String> {
    use sha2::Digest;
    let extension = match picture {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xff, 0xd8, ..] => "jpg",
        [b'G', b'I', b'F', ..] => "gif",
        _ => return None,
    };
    let digest = sha2::Sha256::digest(picture);
    let name: String = digest.iter().take(12).map(|b| format!("{b:02x}")).collect();
    let folder = pictures_folder()?;
    let path = folder.join(format!("{name}.{extension}"));
    if !path.exists() {
        std::fs::create_dir_all(&folder).ok()?;
        std::fs::write(&path, picture).ok()?;
    }
    url::Url::from_file_path(&path).ok().map(String::from)
}

/// Pictures of toasts more than two days old: Windows has let those toasts go by then.
fn clear_old_pictures() {
    let Some(entries) = pictures_folder().and_then(|folder| std::fs::read_dir(folder).ok()) else {
        return;
    };
    let old = std::time::Duration::from_secs(2 * 24 * 60 * 60);
    for entry in entries.flatten() {
        let stale = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > old);
        if stale {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Nimbra's COM class for toast clicks (`ACTIVATOR`): Windows calls it with a toast's or a
/// button's link, in this Nimbra if it runs (registered here) or in one it starts.
mod activator {
    use std::ffi::c_void;
    use std::sync::atomic::Ordering;

    use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER};
    use windows::Win32::System::Com::{
        CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, CoInitializeEx, CoRegisterClassObject,
        IClassFactory, IClassFactory_Impl, REGCLS_MULTIPLEUSE,
    };
    use windows::Win32::UI::Notifications::{
        INotificationActivationCallback, INotificationActivationCallback_Impl,
        NOTIFICATION_USER_INPUT_DATA,
    };
    use windows::core::{BOOL, GUID, IUnknown, Interface, PCWSTR, Ref, implement};

    use super::{ACTIVATOR, ACTIVATOR_READY, LINK_MAX, calls_activators, clicked, windows_build};

    /// Registers the class for as long as Nimbra runs, on a thread of its own in COM's
    /// multithreaded apartment: Windows' calls come on COM's own threads, never the UI's.
    /// Toasts ask for it only once it is registered and Windows calls such classes.
    pub(super) fn serve() {
        std::thread::spawn(|| {
            // SAFETY: COM for this thread, which never leaves it; the class object lives in
            // COM's table until the process ends, so the cookie is never revoked.
            unsafe {
                if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                    return;
                }
                let factory: IClassFactory = Factory.into();
                match CoRegisterClassObject(
                    &ACTIVATOR,
                    &factory,
                    CLSCTX_LOCAL_SERVER,
                    REGCLS_MULTIPLEUSE,
                ) {
                    Ok(_) => {
                        if calls_activators(windows_build()) {
                            ACTIVATOR_READY.store(true, Ordering::Release);
                        }
                    }
                    Err(error) => eprintln!("nimbra: toast clicks open links ({error})"),
                }
            }
            // The apartment lasts while a thread is in it.
            loop {
                std::thread::park();
            }
        });
    }

    #[implement(INotificationActivationCallback)]
    struct Callback;

    impl INotificationActivationCallback_Impl for Callback_Impl {
        fn Activate(
            &self,
            _app: &PCWSTR,
            arguments: &PCWSTR,
            _data: *const NOTIFICATION_USER_INPUT_DATA,
            _count: u32,
        ) -> windows::core::Result<()> {
            if arguments.is_null() {
                return Ok(());
            }
            // SAFETY: Windows passes a string ended by a zero, valid for this call; only a
            // link's worth is read.
            let link = unsafe {
                let length = (0..=LINK_MAX)
                    .find(|&at| *arguments.0.add(at) == 0)
                    .unwrap_or(LINK_MAX + 1);
                if length > LINK_MAX {
                    return Ok(());
                }
                String::from_utf16_lossy(std::slice::from_raw_parts(arguments.0, length))
            };
            clicked(&link);
            Ok(())
        }
    }

    #[implement(IClassFactory)]
    struct Factory;

    impl IClassFactory_Impl for Factory_Impl {
        fn CreateInstance(
            &self,
            outer: Ref<IUnknown>,
            iid: *const GUID,
            object: *mut *mut c_void,
        ) -> windows::core::Result<()> {
            if iid.is_null() || object.is_null() {
                return Err(E_POINTER.into());
            }
            // SAFETY: COM's out pointer, checked above.
            unsafe { *object = std::ptr::null_mut() };
            if !outer.is_null() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            let callback: INotificationActivationCallback = Callback.into();
            // SAFETY: the interface asked for, into COM's out pointer.
            unsafe { callback.query(iid, object) }.ok()
        }

        fn LockServer(&self, _lock: BOOL) -> windows::core::Result<()> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integration::{Event, NoteAction};
    use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, WIN32_ERROR};

    #[test]
    fn tests_never_reach_the_real_notifications() {
        assert!(notifier().is_none());
    }

    #[test]
    fn tests_leave_the_notifications_of_the_installed_nimbra_alone() {
        use windows::Win32::UI::Shell::GetCurrentProcessExplicitAppUserModelID;
        show_while_active();
        // The first thing set up, and seen by this process only.
        // SAFETY: a plain query; the id, if there is one, is left to the process's end.
        assert!(unsafe { GetCurrentProcessExplicitAppUserModelID() }.is_err());
    }

    #[test]
    fn a_chime_requires_current_permission_and_an_available_desktop() {
        for permission in [None, Some(false)] {
            assert!(!chime(true, permission, || panic!("already blocked")));
        }
        assert!(!chime(false, Some(true), || true));
        assert!(!chime(true, Some(true), || false));
        assert!(chime(true, Some(true), || true));
    }

    #[test]
    fn an_app_windows_has_no_record_of_yet_may_notify() {
        let failed = |error: WIN32_ERROR| Err(windows::core::Error::from(error.to_hresult()));
        assert_eq!(allowed(failed(ERROR_NOT_FOUND)), Ok(true));
        assert!(allowed(failed(ERROR_ACCESS_DENIED)).is_err());
        assert_eq!(allowed(Ok(NotificationSetting::Enabled)), Ok(true));
        assert_eq!(
            allowed(Ok(NotificationSetting::DisabledForApplication)),
            Ok(false)
        );
    }

    #[test]
    fn a_link_with_the_key_names_the_thread_and_the_action() {
        let link = format!(
            "nimbra:notification?{}",
            url::form_urlencoded::Serializer::new(String::new())
                .append_pair("action", "archive")
                .append_pair("id", "acct:me@example.com:18c2f")
                .append_pair("key", "k1")
                .finish()
        );
        let Some(Event::Notification {
            account,
            thread,
            action,
        }) = parse(&link, Some("k1"))
        else {
            panic!("the link was not taken");
        };
        assert_eq!(account.as_deref(), Some("me@example.com"));
        assert_eq!(thread, "18c2f");
        assert_eq!(action, NoteAction::Archive);
    }

    #[test]
    fn only_a_click_on_the_toast_brings_nimbra_forward() {
        assert!(brings_forward("nimbra:notification?action=open&id=t&key=k"));
        assert!(brings_forward("nimbra:notification?id=t&key=k"));
        assert!(!brings_forward(
            "nimbra:notification?action=archive&id=t&key=k"
        ));
        assert!(!brings_forward(
            "nimbra:notification?action=read&id=t&key=k"
        ));
        assert!(!brings_forward(
            "nimbra:notification?action=trash&id=t&key=k"
        ));
        assert!(!brings_forward(
            "nimbra:notification?action=copy-code%3A482913&id=t&key=k"
        ));
        assert!(brings_forward("mailto:ann@example.com"));
        assert!(brings_forward("nimbra://message/abc"));
    }

    #[test]
    fn a_link_without_the_right_key_does_nothing() {
        let link = "nimbra:notification?action=archive&id=acct%3Aa%3At&key=wrong";
        assert!(parse(link, Some("k1")).is_none());
        assert!(
            parse(
                "nimbra:notification?action=archive&id=acct%3Aa%3At",
                Some("k1")
            )
            .is_none()
        );
        assert!(parse("nimbra:notification?action=open&id=t&key=", None).is_none());
        assert!(parse("https://example.com/notification?key=k1", Some("k1")).is_none());
    }

    #[test]
    fn the_toast_escapes_what_the_mail_says() {
        let xml = toast_xml(
            "acct:a:t",
            "Ann <ann@x>",
            "Q&A \"today\"",
            None,
            true,
            None,
            false,
        );
        assert!(xml.contains("Ann &lt;ann@x&gt;"));
        assert!(xml.contains("Q&amp;A &quot;today&quot;"));
        assert!(xml.contains("content=\"Archive\""));
        let more = toast_xml("acct:a:more", "Nimbra", "2 more", None, false, None, false);
        assert!(!more.contains("<actions>"));
    }

    #[test]
    fn copy_code_carries_the_code_through_the_link() {
        let xml = toast_xml("acct:a:t", "Ann", "Hi", Some("482913"), true, None, true);
        assert!(xml.contains("<text>482913</text>"));
        assert!(xml.contains("action=copy-code%3A482913&amp;id="));
        assert!(xml.contains("content=\"Archive\""));
        let link = "nimbra:notification?action=copy-code%3A482913&id=acct%3Aa%3At&key=k1";
        let Some(Event::CopyCode { thread, code, .. }) = parse(link, Some("k1")) else {
            panic!("the link was not taken");
        };
        assert_eq!((thread.as_str(), code.as_str()), ("t", "482913"));
        assert!(parse(link, Some("k2")).is_none());
    }

    #[test]
    fn a_click_goes_to_the_activator_once_windows_calls_it_and_else_opens_the_link() {
        let called = toast_xml("acct:a:t", "Ann", "Hi", None, true, None, true);
        assert!(called.starts_with("<toast launch=\"nimbra:notification?"));
        assert!(called.contains("activationType=\"foreground\""));
        assert!(called.contains("<action content=\"Archive\" activationType=\"background\""));
        assert!(!called.contains("protocol"));
        let linked = toast_xml("acct:a:t", "Ann", "Hi", None, true, None, false);
        assert!(linked.contains("activationType=\"protocol\""));
        assert!(!linked.contains("foreground") && !linked.contains("background"));
    }

    #[test]
    fn only_windows_10_1809_and_later_call_the_activator() {
        assert!(!calls_activators(None));
        assert!(!calls_activators(Some(17134)));
        assert!(calls_activators(Some(17763)));
        assert!(calls_activators(Some(19045)));
        assert!(calls_activators(Some(26100)));
    }

    #[test]
    fn windows_says_its_build() {
        assert!(windows_build().is_some_and(|build| build >= 10240));
    }

    #[test]
    fn long_ids_fit_a_toast_tag() {
        assert_eq!(short_id("18c2f"), "18c2f");
        let long = "x".repeat(80);
        assert_eq!(short_id(&long).len(), 17);
        assert_eq!(short_id(&long), short_id(&long));
    }
}

//! What macOS tells Nimbra outside its windows: links to open, answers to notifications,
//! quitting, waking from sleep, the network coming back, display and appearance changes.
//! Each arrives as an `Event` on one channel, in order, from whichever thread macOS used,
//! and the app reads them on the main thread. What arrives before the app is ready (a link
//! that launched it) waits in the channel.

use std::cell::RefCell;
use std::sync::{Mutex, OnceLock, PoisonError};

use futures::channel::{mpsc, oneshot};

// Most are only sent by the macOS side.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Event {
    /// Links from other apps (`mailto:`), as macOS hands them over.
    OpenUrls(Vec<String>),
    /// A click on Nimbra's tray icon or an item of its menu (`tray`).
    Tray(crate::tray::Clicked),
    /// The desktop's tray started (`tray::tray_came`).
    #[cfg(target_os = "linux")]
    TrayCame,
    /// A `mailto:` link clicked in a message, from the account it is in when known, and the
    /// window it was clicked in.
    Mailto {
        link: String,
        account: Option<String>,
        window: Option<gpui::AnyWindowHandle>,
    },
    /// A web link clicked in an email's web view, for the same check as a click in the
    /// reader's text before the browser opens it (`Nimbra::open_web_link`).
    WebLink {
        link: String,
        account: Option<String>,
        window: gpui::AnyWindowHandle,
    },
    /// An item of a picture's menu, picked in an email's web view (`image_menu`).
    MailImage {
        image: crate::app::image_menu::MailImage,
        act: crate::app::image_menu::ImageAct,
    },
    /// An answer to a notification. No account: the one shown (older notifications).
    Notification {
        account: Option<String>,
        thread: String,
        action: NoteAction,
    },
    /// A click on Copy code, on the notification of mail with a verification code.
    CopyCode {
        account: Option<String>,
        thread: String,
        code: String,
    },
    /// Quitting was put off: it would lose something (see `quitting`).
    QuitPutOff,
    Woke,
    Online,
    /// The network is gone.
    NoNetwork,
    /// Reduce Motion, Reduce Transparency, Increase Contrast or the system's text size
    /// changed (read them again: `read_display_options`).
    DisplayOptions,
    /// The desktop picture was read again (`wallpaper_windows`).
    #[cfg(target_os = "windows")]
    Wallpaper,
    /// The system switched between light and dark.
    Appearance,
    /// Badges were allowed or disallowed in System Settings › Notifications.
    BadgeSetting,
    /// A desktop widget asks what to show (`widgets`). Dropping `answer` leaves it as it is.
    #[cfg(target_os = "macos")]
    WidgetAsked {
        kind: crate::widgets::Kind,
        answer: std::sync::mpsc::SyncSender<crate::widgets::Content>,
    },
    /// The last desktop widget of this kind was taken away.
    #[cfg(target_os = "macos")]
    WidgetGone(crate::widgets::Kind),
    /// The assistants' server (`mcp`) asks for the signed-in accounts and their connections.
    #[cfg_attr(test, allow(dead_code))]
    McpAccounts(oneshot::Sender<Vec<crate::mcp::Linked>>),
    /// The assistants' server asks what the user has on screen (`get_open`).
    #[cfg_attr(test, allow(dead_code))]
    McpOnScreen(oneshot::Sender<crate::mcp::OnScreen>),
    /// An assistant connects for the first time: may it? Dropping `answer` is a no for now
    /// (asked again next time).
    McpPair {
        client: String,
        answer: oneshot::Sender<bool>,
    },
    /// An assistant asks to send one of its drafts: Nimbra shows it and asks the user.
    McpSend(Box<crate::mcp::SendAsked>),
    /// The user opens an assistant's draft, shown in the conversation, in Nimbra.
    McpOpenDraft(Box<crate::mcp::OpenAsked>),
    /// The user opens Nimbra from the conversation, on this account's inbox if there is one.
    McpOpen(Option<String>),
    /// An assistant asks to make or delete a filter: Nimbra shows it and asks the user.
    #[cfg_attr(test, allow(dead_code))]
    McpFilter(Box<crate::mcp::FilterAsked>),
    /// An assistant asks to set up a smart mailbox or change a setting: Nimbra asks the user.
    #[cfg_attr(test, allow(dead_code))]
    McpSetup(Box<crate::mcp::SetupAsked>),
    /// An assistant suggests changes to a draft the user wrote: Nimbra asks, then marks them.
    #[cfg_attr(test, allow(dead_code))]
    McpSuggest(Box<crate::mcp::suggest::SuggestAsked>),
    /// The assistants' server asks what the user typed in a draft since it was saved.
    #[cfg_attr(test, allow(dead_code))]
    McpTyped(Box<crate::mcp::suggest::TypedAsked>),
    /// An assistant reads the settings, or asks what a change of them comes to.
    #[cfg_attr(test, allow(dead_code))]
    McpSettings(Box<crate::mcp::settings_json::SettingsAsked>),
    /// An assistant snoozes threads, or cancels their snooze: the snoozed list is the app's.
    #[cfg_attr(test, allow(dead_code))]
    McpSnooze(Box<crate::mcp::show::SnoozeAsked>),
    /// The user presses something in the emails shown in the conversation: Nimbra asks first.
    McpChoice(Box<crate::mcp::choices::ChoiceAsked>),
    /// The user opens a file shown in the conversation: Quick Look has it.
    McpPreview(Box<crate::mcp::PreviewAsked>),
    /// An assistant connected, or its connection ended.
    McpConnected {
        client: String,
        on: bool,
    },
    /// The conversations' notes were read, or one changed (`notes`).
    Notes,
    /// The Reply later pile was read, or changed (`reply_later`).
    ReplyLater,
    /// The colour rules were read, or changed (`color_rules_kept`).
    ColorRules,
    /// The smart mailboxes were read, or changed (`smart_mailboxes`).
    SmartMailboxes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum NoteAction {
    Open,
    Archive,
    MarkRead,
    Trash,
}

impl NoteAction {
    /// Whether answering a notification this way brings Nimbra forward: only a click on the
    /// notification itself does. Its buttons act in the background.
    pub fn brings_forward(self) -> bool {
        self == NoteAction::Open
    }
}

struct Channel {
    sender: mpsc::UnboundedSender<Event>,
    receiver: Mutex<Option<mpsc::UnboundedReceiver<Event>>>,
}

fn channel() -> &'static Channel {
    static CHANNEL: OnceLock<Channel> = OnceLock::new();
    CHANNEL.get_or_init(|| {
        let (sender, receiver) = mpsc::unbounded();
        Channel {
            sender,
            receiver: Mutex::new(Some(receiver)),
        }
    })
}

/// From any thread.
pub fn post(event: Event) {
    channel().sender.unbounded_send(event).ok();
}

/// The events, for their one reader.
pub fn take_events() -> Option<Listener> {
    let receiver = channel()
        .receiver
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()?;
    Some(Listener(receiver))
}

/// A link clicked in a message: a `mailto:` one opens Nimbra's composer (from `account`,
/// the one the message is in, when known) instead of another mail app. Whether it was one.
pub fn mailto_from_mail(
    link: &str,
    account: Option<String>,
    window: Option<gpui::AnyWindowHandle>,
) -> bool {
    if !crate::mailto::is_mailto(link) {
        return false;
    }
    post(Event::Mailto {
        link: link.to_string(),
        account,
        window,
    });
    true
}

/// Hands a web link clicked in an email's web view to the app (`Event::WebLink`). False when
/// it is not a web link.
pub fn web_link_from_mail(
    link: &str,
    account: Option<String>,
    window: gpui::AnyWindowHandle,
) -> bool {
    let lower = link.trim_start().to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return false;
    }
    post(Event::WebLink {
        link: link.to_string(),
        account,
        window,
    });
    true
}

/// Hands what was picked in the menu of a picture in an email's web view to the app
/// (`Event::MailImage`).
pub fn image_from_mail(
    image: crate::app::image_menu::MailImage,
    act: crate::app::image_menu::ImageAct,
) {
    post(Event::MailImage { image, act });
}

pub struct Listener(mpsc::UnboundedReceiver<Event>);

impl Listener {
    pub async fn next(&mut self) -> Option<Event> {
        futures::StreamExt::next(&mut self.0).await
    }
}

thread_local! {
    static PAUSES: RefCell<Vec<oneshot::Sender<()>>> = const { RefCell::new(Vec::new()) };
}

/// Waits for `timer`, or less if `end_pauses` is called first (the Mac woke, the network
/// came back): GPUI's timers do not count time asleep. Whether it was cut short. Main
/// thread only.
pub async fn pause(timer: impl std::future::Future<Output = ()>) -> bool {
    let (end, ended) = oneshot::channel();
    PAUSES.with(|pauses| {
        let mut pauses = pauses.borrow_mut();
        // Those whose timer ended first.
        pauses.retain(|pause| !pause.is_canceled());
        pauses.push(end);
    });
    match futures::future::select(std::pin::pin!(timer), ended).await {
        futures::future::Either::Left(_) => false,
        futures::future::Either::Right((result, _)) => result.is_ok(),
    }
}

pub fn end_pauses() {
    let pauses = PAUSES.with(|pauses| std::mem::take(&mut *pauses.borrow_mut()));
    for end in pauses {
        end.send(()).ok();
    }
}

/// The system's accessibility display settings, as last read: Reduce Motion, Reduce
/// Transparency, Increase Contrast (Windows: a contrast theme), the system's text size, and
/// on Windows the colours of the contrast theme that is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayOptions {
    pub reduce_motion: bool,
    pub reduce_transparency: bool,
    pub increase_contrast: bool,
    /// The system's text size, in percent (100 where it has none: macOS, KDE): Windows'
    /// Settings › Accessibility › Text size, GNOME's Large Text and text scaling factor (on
    /// Wayland: X11 has it in its scale already).
    pub text_scale: u16,
    /// Windows' contrast theme, while one is on: the interface takes its colours.
    pub forced_colors: Option<ForcedColors>,
}

impl Default for DisplayOptions {
    fn default() -> Self {
        DisplayOptions {
            reduce_motion: false,
            reduce_transparency: false,
            increase_contrast: false,
            text_scale: 100,
            forced_colors: None,
        }
    }
}

/// A Windows contrast theme's colours (`GetSysColor`), each `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForcedColors {
    /// Behind text: COLOR_WINDOW.
    pub window: u32,
    /// Text: COLOR_WINDOWTEXT.
    pub text: u32,
    /// Buttons and panels: COLOR_BTNFACE.
    pub button: u32,
    /// What is selected: COLOR_HIGHLIGHT.
    pub highlight: u32,
    /// Words on what is selected: COLOR_HIGHLIGHTTEXT.
    pub highlight_text: u32,
    /// Links: COLOR_HOTLIGHT.
    pub link: u32,
    /// What can't be used: COLOR_GRAYTEXT.
    pub disabled: u32,
}

impl ForcedColors {
    /// Whether the theme is a dark one: light text on a dark window.
    pub fn dark(&self) -> bool {
        let luma = |hex: u32| {
            let [r, g, b] = [hex >> 16, hex >> 8, hex].map(|c| (c & 0xff) as f32 / 255.);
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        luma(self.window) < luma(self.text)
    }
}

/// The system's text sizes that are followed, in percent: Windows goes up to 225%, GNOME's
/// factor from 0.5 to 3.
const TEXT_SCALE_RANGE: (u16, u16) = (50, 300);

/// A text scale factor (1.25) as a percent within `TEXT_SCALE_RANGE`. A Mac has none to read.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn text_scale_percent(factor: f64) -> u16 {
    if !factor.is_finite() || factor <= 0. {
        return 100;
    }
    ((factor * 100.).round() as u16).clamp(TEXT_SCALE_RANGE.0, TEXT_SCALE_RANGE.1)
}

/// A Windows `COLORREF` (`0x00BBGGRR`) as `0xRRGGBB`.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn colorref_to_rgb(color: u32) -> u32 {
    let (r, g, b) = (color & 0xff, (color >> 8) & 0xff, (color >> 16) & 0xff);
    (r << 16) | (g << 8) | b
}

static OPTIONS: Mutex<Option<DisplayOptions>> = Mutex::new(None);

#[cfg(test)]
thread_local! {
    static TEST_OPTIONS: std::cell::Cell<DisplayOptions> =
        std::cell::Cell::new(DisplayOptions::default());
}

pub fn display_options() -> DisplayOptions {
    if cfg!(test) {
        #[cfg(test)]
        return TEST_OPTIONS.with(|options| options.get());
    }
    let known = *OPTIONS.lock().unwrap_or_else(PoisonError::into_inner);
    known.unwrap_or_else(read_display_options)
}

/// Reads the system's options again, keeps them and returns them. Main thread. Tests never
/// read the machine's: they run with every option off, as the Mac or desktop running them
/// may be set otherwise (a CI Mac reducing motion would stop every slide and flying card
/// they check).
pub fn read_display_options() -> DisplayOptions {
    let options = if cfg!(test) {
        DisplayOptions::default()
    } else {
        platform::display_options()
    };
    *OPTIONS.lock().unwrap_or_else(PoisonError::into_inner) = Some(options);
    options
}

/// Tests: this thread draws as if the system were set to `options` (each test's own, so
/// tests running side by side never see another's).
#[cfg(test)]
pub fn set_display_options_for_tests(options: DisplayOptions) {
    TEST_OPTIONS.with(|o| o.set(options));
}

/// Starts listening to the Mac. Main thread, once the app has launched.
pub fn install() {
    platform::install();
    read_display_options();
}

/// Which app opens `mailto:` links. Blocking: call it off the main thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailApp {
    pub ours: bool,
    pub name: String,
}

pub use platform::{
    app_is_active, default_mail_app, mac_is_dark, make_default_mail_app, set_app_appearance,
    set_menu_check,
};

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::{CStr, c_char, c_void};
    use std::sync::Once;

    use objc2::runtime::ClassBuilder;
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{class, msg_send, sel};

    use super::{DisplayOptions, Event, MailApp, post};

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSWorkspaceDidWakeNotification: *mut AnyObject;
        static NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification: *mut AnyObject;
        static NSAppearanceNameAqua: *mut AnyObject;
        static NSAppearanceNameDarkAqua: *mut AnyObject;
    }

    #[link(name = "Network", kind = "framework")]
    unsafe extern "C" {
        fn nw_path_monitor_create() -> *mut c_void;
        fn nw_path_monitor_set_queue(monitor: *mut c_void, queue: *mut c_void);
        /// `handler` is a block taking the path (`nw_path_monitor_update_handler_t`).
        fn nw_path_monitor_set_update_handler(monitor: *mut c_void, handler: *const c_void);
        fn nw_path_monitor_start(monitor: *mut c_void);
        fn nw_path_get_status(path: *mut c_void) -> i32;
        fn nw_path_uses_interface_type(path: *mut c_void, interface_type: i32) -> bool;
    }

    unsafe extern "C" {
        fn dispatch_queue_create(label: *const c_char, attr: *mut c_void) -> *mut c_void;
    }

    const NW_PATH_STATUS_SATISFIED: i32 = 1;
    const NW_PATH_STATUS_UNSATISFIED: i32 = 2;
    const UTF8: usize = 4;

    /// An autoreleased NSString. Main thread or inside an autorelease pool.
    unsafe fn ns_string(text: &str) -> *mut AnyObject {
        // SAFETY: the bytes are valid for their length; the string copies them.
        unsafe {
            let string: *mut AnyObject = msg_send![class!(NSString), alloc];
            let string: *mut AnyObject = msg_send![string,
                initWithBytes: text.as_ptr().cast::<std::ffi::c_void>(),
                       length: text.len(),
                     encoding: UTF8];
            msg_send![string, autorelease]
        }
    }

    unsafe fn rust_string(string: *mut AnyObject) -> Option<String> {
        if string.is_null() {
            return None;
        }
        // SAFETY: a live NSString; its UTF-8 buffer is copied before the string can go.
        unsafe {
            let utf8: *const c_char = msg_send![string, UTF8String];
            (!utf8.is_null()).then(|| CStr::from_ptr(utf8).to_string_lossy().into_owned())
        }
    }

    pub fn install() {
        static INSTALLED: Once = Once::new();
        INSTALLED.call_once(|| {
            disable_app_nap();
            check_spelling_while_typing();
            observe_workspace();
            observe_appearance();
            watch_network();
        });
    }

    /// Underlines misspelled words in the composer. WebKit checks spelling as you type only
    /// while `WebContinuousSpellCheckingEnabled` is on, and nothing turns it on in an app
    /// without Safari's Edit menu. Registered as a default, so turning it off from the
    /// right-click menu's Spelling and Grammar still sticks.
    fn check_spelling_while_typing() {
        // SAFETY: main thread; the dictionary and its key and value are made here and
        // autoreleased, and NSUserDefaults lives for the life of the process.
        unsafe {
            let defaults: *mut AnyObject = msg_send![class!(NSUserDefaults), standardUserDefaults];
            if defaults.is_null() {
                return;
            }
            let on: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: true];
            let key = ns_string("WebContinuousSpellCheckingEnabled");
            if on.is_null() || key.is_null() {
                return;
            }
            let values: *mut AnyObject =
                msg_send![class!(NSDictionary), dictionaryWithObject: on, forKey: key];
            if values.is_null() {
                return;
            }
            let _: () = msg_send![defaults, registerDefaults: values];
        }
    }

    /// Keeps macOS App Nap from throttling background timers and mail checks when Nimbra's
    /// window is hidden or occluded, while still allowing normal idle system sleep.
    fn disable_app_nap() {
        // NSActivityUserInitiatedAllowingIdleSystemSleep: disables App Nap timer coalescing
        // without preventing the Mac from sleeping on idle.
        // (NSActivityUserInitiated, 0x00FF_FFFF | 1 << 20, without IdleSystemSleepDisabled, 1 << 20.)
        const OPTIONS: u64 = 0x00EF_FFFF;
        // SAFETY: main thread; NSProcessInfo lives for the life of the process and the
        // returned activity token is retained for the life of the app.
        unsafe {
            let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
            if info.is_null() {
                return;
            }
            let token: *mut AnyObject = msg_send![
                info,
                beginActivityWithOptions: OPTIONS,
                                  reason: ns_string("Checking for new mail")
            ];
            if !token.is_null() {
                let _: *mut AnyObject = msg_send![token, retain];
            }
        }
    }

    fn observe_workspace() {
        // SAFETY: AppKit's notification name constants, read once they are linked.
        let (wake, options) = unsafe {
            (
                NSWorkspaceDidWakeNotification,
                NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification,
            )
        };
        observe(wake, false);
        observe(options, true);
    }

    fn observe(name: *mut AnyObject, options: bool) {
        let block = block2::RcBlock::new(move |_note: *mut objc2::runtime::AnyObject| {
            if options {
                super::read_display_options();
                post(Event::DisplayOptions);
            } else {
                post(Event::Woke);
            }
        });
        // SAFETY: main thread, and the block runs on the main queue (it reads AppKit). The
        // center copies the block; the observer it returns is retained here and kept for
        // the life of the app, as the observation is.
        unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            if workspace.is_null() || name.is_null() {
                return;
            }
            let center: *mut AnyObject = msg_send![workspace, notificationCenter];
            let main: *mut AnyObject = msg_send![class!(NSOperationQueue), mainQueue];
            if center.is_null() || main.is_null() {
                return;
            }
            let nil: *mut AnyObject = std::ptr::null_mut();
            let observer: *mut AnyObject = msg_send![center,
                addObserverForName: name, object: nil, queue: main, usingBlock: &*block];
            if !observer.is_null() {
                let _: *mut AnyObject = msg_send![observer, retain];
            }
        }
    }

    /// `NSApp.effectiveAppearance` is observable: it changes with the Mac's appearance,
    /// whichever windows are shown.
    fn observe_appearance() {
        extern "C" fn changed(
            _: &AnyObject,
            _: Sel,
            _key: *mut AnyObject,
            _object: *mut AnyObject,
            _change: *mut AnyObject,
            _context: *mut c_void,
        ) {
            post(Event::Appearance);
        }
        let Some(mut decl) = ClassBuilder::new(c"NimbraAppearanceObserver", class!(NSObject))
        else {
            return;
        };
        // SAFETY: the signature matches observeValueForKeyPath:ofObject:change:context:.
        unsafe {
            decl.add_method(
                sel!(observeValueForKeyPath:ofObject:change:context:),
                changed as extern "C" fn(_, _, _, _, _, _),
            );
        }
        decl.register();
        let Some(class) = AnyClass::get(c"NimbraAppearanceObserver") else {
            return;
        };
        // SAFETY: main thread. KVO does not retain the observer: it is made once and kept
        // for the life of the app, which is as long as NSApp is observed.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return;
            }
            let observer: *mut AnyObject = msg_send![class, new];
            let nil: *mut c_void = std::ptr::null_mut();
            let _: () = msg_send![app, addObserver: observer,
                                        forKeyPath: ns_string("effectiveAppearance"),
                                           options: 0usize,
                                           context: nil];
        }
    }

    /// Network.framework calls on its own queue with the current path at once, then on
    /// every change. Becoming usable again, or switching interfaces (Wi-Fi to Ethernet, or
    /// turning a VPN on or off) while usable, posts `Event::Online`; no usable path,
    /// `Event::NoNetwork`.
    fn watch_network() {
        use std::sync::atomic::{AtomicU8, Ordering};
        // u8::MAX: first callback (a network there from the start is not posted).
        // 0: offline. Otherwise bit 7 set plus a bit per active nw_interface_type_t (0..=4).
        const UNSET: u8 = u8::MAX;
        const ONLINE_BIT: u8 = 1 << 7;
        let last = AtomicU8::new(UNSET);
        let handler = block2::RcBlock::new(move |path: *mut c_void| {
            // SAFETY: Network passes a live path for the duration of the call.
            let state = if !path.is_null()
                && unsafe { nw_path_get_status(path) } == NW_PATH_STATUS_SATISFIED
            {
                let mut mask = ONLINE_BIT;
                for kind in 0..=4 {
                    // SAFETY: as above, a live path; `kind` is one of nw_interface_type_t's
                    // values (0 to 4).
                    if unsafe { nw_path_uses_interface_type(path, kind) } {
                        mask |= 1 << kind;
                    }
                }
                mask
            } else {
                0
            };
            // SAFETY: as above.
            if !path.is_null() && unsafe { nw_path_get_status(path) } == NW_PATH_STATUS_UNSATISFIED
            {
                post(Event::NoNetwork);
            }
            let prev = last.swap(state, Ordering::Relaxed);
            if prev != UNSET && (state & ONLINE_BIT != 0) && state != prev {
                post(Event::Online);
            }
        });
        // SAFETY: the monitor and its queue live as long as the app and are never released;
        // Network copies the handler block. The label is a static C string.
        unsafe {
            let queue =
                dispatch_queue_create(c"com.riangle.nimbra.network".as_ptr(), std::ptr::null_mut());
            let monitor = nw_path_monitor_create();
            if queue.is_null() || monitor.is_null() {
                return;
            }
            nw_path_monitor_set_queue(monitor, queue);
            nw_path_monitor_set_update_handler(monitor, &*handler as *const _ as *const c_void);
            nw_path_monitor_start(monitor);
        }
    }

    pub fn display_options() -> DisplayOptions {
        // SAFETY: main thread; the shared workspace lives as long as the app.
        unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            if workspace.is_null() {
                return DisplayOptions::default();
            }
            let motion: bool = msg_send![workspace, accessibilityDisplayShouldReduceMotion];
            let transparency: bool =
                msg_send![workspace, accessibilityDisplayShouldReduceTransparency];
            let contrast: bool = msg_send![workspace, accessibilityDisplayShouldIncreaseContrast];
            // macOS has no text size an app can read: Accessibility › Display › Text size
            // reaches only the apps it lists, and Larger Text is the display's scaling,
            // which GPUI follows.
            DisplayOptions {
                reduce_motion: motion,
                reduce_transparency: transparency,
                increase_contrast: contrast,
                ..DisplayOptions::default()
            }
        }
    }

    /// `Some(dark)` makes the app's own panels, menus and window buttons light or dark;
    /// `None` lets them follow the Mac again. Main thread. Not in tests, which have none of
    /// them: asking for the app makes the test process known to the Mac as one.
    pub fn set_app_appearance(dark: Option<bool>) {
        if cfg!(test) {
            return;
        }
        // SAFETY: main thread; NSApp and the named appearances live as long as the app.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return;
            }
            let appearance: *mut AnyObject = match dark {
                None => std::ptr::null_mut(),
                Some(dark) => {
                    let name = if dark {
                        NSAppearanceNameDarkAqua
                    } else {
                        NSAppearanceNameAqua
                    };
                    msg_send![class!(NSAppearance), appearanceNamed: name]
                }
            };
            let _: () = msg_send![app, setAppearance: appearance];
        }
    }

    /// Nimbra is the app in use: also while one of its pop-ups, not a main window, has the
    /// keyboard for a moment. Main thread. Always in tests, as on Windows: a test process is
    /// no app AppKit makes active (a CI runner, a terminal), and the notices wait for one.
    pub fn app_is_active() -> bool {
        if cfg!(test) {
            return true;
        }
        // SAFETY: main thread; NSApp exists once the app runs.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return false;
            }
            let active: bool = msg_send![app, isActive];
            active
        }
    }

    /// The Mac's own appearance, also while the app forces one of its own. Main thread.
    pub fn mac_is_dark() -> bool {
        // SAFETY: main thread. The global defaults hold `AppleInterfaceStyle` = "Dark" while
        // the Mac is dark (also under Auto); it is absent in light.
        unsafe {
            let defaults: *mut AnyObject = msg_send![class!(NSUserDefaults), standardUserDefaults];
            if defaults.is_null() {
                return false;
            }
            let style: *mut AnyObject =
                msg_send![defaults, stringForKey: ns_string("AppleInterfaceStyle")];
            rust_string(style).is_some_and(|style| style.eq_ignore_ascii_case("dark"))
        }
    }

    /// Puts a check mark on the item titled `checked` in the menu bar submenu at `path`
    /// (titles), and takes it off the others. Main thread. Not in tests, which have no menu
    /// bar: asking for it would start AppKit's app in the test process.
    pub fn set_menu_check(path: &[&str], checked: &str) {
        if cfg!(test) {
            return;
        }
        // SAFETY: main thread; every menu and item is checked for null before use, and
        // titles are compared as NSStrings made here.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return;
            }
            let mut menu: *mut AnyObject = msg_send![app, mainMenu];
            for title in path {
                if menu.is_null() {
                    return;
                }
                let item: *mut AnyObject = msg_send![menu, itemWithTitle: ns_string(title)];
                if item.is_null() {
                    return;
                }
                menu = msg_send![item, submenu];
            }
            if menu.is_null() {
                return;
            }
            let wanted = ns_string(checked);
            let count: isize = msg_send![menu, numberOfItems];
            for index in 0..count {
                let item: *mut AnyObject = msg_send![menu, itemAtIndex: index];
                if item.is_null() {
                    continue;
                }
                let title: *mut AnyObject = msg_send![item, title];
                let same: bool = msg_send![title, isEqualToString: wanted];
                let state: isize = if same { 1 } else { 0 };
                let _: () = msg_send![item, setState: state];
            }
        }
    }

    /// Thread-safe: `URLForApplicationToOpenURL:` may be called from any thread. Apple's in
    /// tests, whatever this Mac's is.
    pub fn default_mail_app() -> Option<MailApp> {
        if cfg!(test) {
            return Some(MailApp {
                ours: false,
                name: "Mail".into(),
            });
        }
        objc2::rc::autoreleasepool(|_| {
            // SAFETY: inside an autorelease pool; each object is checked for null.
            unsafe {
                let url: *mut AnyObject =
                    msg_send![class!(NSURL), URLWithString: ns_string("mailto:")];
                let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
                if url.is_null() || workspace.is_null() {
                    return None;
                }
                let app: *mut AnyObject = msg_send![workspace, URLForApplicationToOpenURL: url];
                if app.is_null() {
                    return Some(MailApp {
                        ours: false,
                        name: String::new(),
                    });
                }
                // This copy of Nimbra, not just any with its bundle id (an older one in
                // Applications, a build elsewhere).
                let main: *mut AnyObject = msg_send![class!(NSBundle), mainBundle];
                let ours: *mut AnyObject = if main.is_null() {
                    std::ptr::null_mut()
                } else {
                    msg_send![main, bundleURL]
                };
                let real_path = |url: *mut AnyObject| -> Option<String> {
                    if url.is_null() {
                        return None;
                    }
                    let url: *mut AnyObject = msg_send![url, URLByResolvingSymlinksInPath];
                    if url.is_null() {
                        return None;
                    }
                    let path: *mut AnyObject = msg_send![url, path];
                    rust_string(path).map(|path| path.trim_end_matches('/').to_string())
                };
                let is_ours = real_path(ours).is_some_and(|ours| real_path(app) == Some(ours));
                let path: *mut AnyObject = msg_send![app, path];
                let files: *mut AnyObject = msg_send![class!(NSFileManager), defaultManager];
                let name = if path.is_null() || files.is_null() {
                    None
                } else {
                    rust_string(msg_send![files, displayNameAtPath: path])
                };
                let name = name.unwrap_or_default();
                Some(MailApp {
                    ours: is_ours,
                    name: name.strip_suffix(".app").unwrap_or(&name).to_string(),
                })
            }
        })
    }

    /// Makes this copy of Nimbra the app that opens `mailto:` links. macOS may ask the user
    /// first; the answer arrives when they have chosen. Main thread.
    pub fn make_default_mail_app() -> futures::channel::oneshot::Receiver<Result<(), String>> {
        let (done, answer) = futures::channel::oneshot::channel();
        let done = std::cell::Cell::new(Some(done));
        let finish = move |result: Result<(), String>| {
            if let Some(done) = done.take() {
                done.send(result).ok();
            }
        };
        // SAFETY: main thread; every object is checked for null, and the block is copied to
        // the heap, where the workspace retains it until it has called it.
        unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            let main: *mut AnyObject = msg_send![class!(NSBundle), mainBundle];
            let app: *mut AnyObject = if main.is_null() {
                std::ptr::null_mut()
            } else {
                msg_send![main, bundleURL]
            };
            let selector = sel!(setDefaultApplicationAtURL:toOpenURLsWithScheme:completionHandler:);
            let can: bool = if workspace.is_null() {
                false
            } else {
                msg_send![workspace, respondsToSelector: selector]
            };
            if app.is_null() || !can {
                finish(Err("not available".into()));
                return answer;
            }
            // Called on a queue of the workspace's choosing. An empty error is the user
            // keeping their current app when macOS asked (NSUserCancelledError).
            const CANCELLED: isize = 3072;
            let handler = block2::RcBlock::new(move |error: *mut objc2::runtime::AnyObject| {
                let error: *mut AnyObject = error.cast();
                objc2::rc::autoreleasepool(|_| {
                    finish(if error.is_null() {
                        Ok(())
                    } else {
                        let code: isize = msg_send![error, code];
                        let message: *mut AnyObject = msg_send![error, localizedDescription];
                        Err(if code == CANCELLED {
                            String::new()
                        } else {
                            rust_string(message).unwrap_or_else(|| "failed".into())
                        })
                    });
                })
            });
            let _: () = msg_send![workspace, setDefaultApplicationAtURL: app,
                                                  toOpenURLsWithScheme: ns_string("mailto"),
                                                     completionHandler: &*handler];
        }
        answer
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::DisplayOptions;

    pub fn install() {
        #[cfg(target_os = "linux")]
        crate::freedesktop::install();
        #[cfg(target_os = "windows")]
        {
            crate::display_windows::install();
            crate::network_windows::watch();
        }
    }

    pub fn display_options() -> DisplayOptions {
        #[cfg(target_os = "linux")]
        return crate::freedesktop::display_options();
        #[cfg(target_os = "windows")]
        return crate::display_windows::display_options();
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        DisplayOptions::default()
    }

    pub fn set_app_appearance(_dark: Option<bool>) {}

    /// On Windows, whether a window of Nimbra's is the one in front. Not in tests: they run
    /// with no window of theirs in front (a CI runner's service session, a terminal).
    /// Linux has no way to ask (Wayland never says), and its notices are drawn in the main
    /// window, so it is taken as always.
    pub fn app_is_active() -> bool {
        #[cfg(target_os = "windows")]
        if !cfg!(test) {
            use windows::Win32::System::Threading::GetCurrentProcessId;
            use windows::Win32::UI::WindowsAndMessaging::{
                GetForegroundWindow, GetWindowThreadProcessId,
            };
            // SAFETY: plain queries.
            return unsafe {
                let mut process = 0u32;
                GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut process));
                process == GetCurrentProcessId()
            };
        }
        true
    }

    pub fn mac_is_dark() -> bool {
        false
    }

    pub fn set_menu_check(_path: &[&str], _checked: &str) {}

    #[cfg(target_os = "linux")]
    pub use crate::freedesktop::{default_mail_app, make_default_mail_app};

    #[cfg(target_os = "windows")]
    pub use crate::mail_app_windows::{default_mail_app, make_default_mail_app};

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    pub fn default_mail_app() -> Option<super::MailApp> {
        None
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    pub fn make_default_mail_app() -> futures::channel::oneshot::Receiver<Result<(), String>> {
        let (done, answer) = futures::channel::oneshot::channel();
        done.send(Err("not available".into())).ok();
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_ends_early_when_asked() {
        let ended = futures::executor::block_on(async {
            let pause = pause(futures::future::pending());
            let mut pause = std::pin::pin!(pause);
            assert!(futures::poll!(pause.as_mut()).is_pending());
            end_pauses();
            futures::poll!(pause.as_mut())
        });
        assert_eq!(ended, std::task::Poll::Ready(true));
    }

    #[test]
    fn a_pause_ends_with_its_timer() {
        assert!(!futures::executor::block_on(pause(futures::future::ready(
            ()
        ))));
    }

    #[test]
    fn pauses_that_ended_with_their_timer_are_not_kept() {
        for _ in 0..100 {
            futures::executor::block_on(pause(futures::future::ready(())));
        }
        assert!(PAUSES.with(|pauses| pauses.borrow().len()) <= 1);
    }

    #[test]
    fn windows_colours_and_text_sizes_are_read_as_the_app_keeps_them() {
        // COLORREF is blue, green, red from the top.
        assert_eq!(super::colorref_to_rgb(0x00ff_8000), 0x0080ff);
        assert_eq!(super::colorref_to_rgb(0x0012_3456), 0x563412);
        let theme = |window, text| super::ForcedColors {
            window,
            text,
            button: window,
            highlight: 0x1aebff,
            highlight_text: 0x000000,
            link: 0xffff00,
            disabled: 0x3ff23f,
        };
        // Windows' Night sky and Desert themes.
        assert!(theme(0x000000, 0xffffff).dark());
        assert!(!theme(0xfffaef, 0x3d3d3d).dark());
        // Text sizes as percents, kept within what is followed.
        assert_eq!(super::text_scale_percent(1.), 100);
        assert_eq!(super::text_scale_percent(1.25), 125);
        assert_eq!(super::text_scale_percent(2.25), 225);
        assert_eq!(super::text_scale_percent(0.2), 50);
        assert_eq!(super::text_scale_percent(9.), 300);
        assert_eq!(super::text_scale_percent(f64::NAN), 100);
        assert_eq!(super::text_scale_percent(0.), 100);
    }
}

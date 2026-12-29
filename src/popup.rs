//! The small pop-up windows (menus, the Undo and notice pills, the update's card): how they
//! come and go, and keeping the app's own notices with its window.
//!
//! A pop-up is a window of its own, and AppKit animates a window's alpha smoothly: one
//! fades in, and fades out before it is closed (`remove_popup`). A notice also rises as it
//! comes and sinks as it goes, by moving its picture in Core Animation, never the window:
//! moving a window frame by frame does not keep pace with what is drawn in it, and
//! jitters. The notices at the bottom of the main window are its child
//! windows at its level, so they move with it and stay behind other apps' windows when
//! Nimbra is not in front, rather than floating over everything as pop-ups do.

/// Pop-ups never become the main window. GPUI's panel class (`GPUIPanel`, every pop-up:
/// menus, tooltips, notices) says it can, so a menu that takes the keyboard (↑↓, Return,
/// Esc) also took the main window's place, and its traffic lights and the rest dimmed as if
/// another app were in front each time a menu opened. A panel that takes the keys while the
/// window stays main is how AppKit's own panels behave. Run before the app does.
pub fn install() {
    install_platform::run();
}

#[cfg(target_os = "macos")]
mod install_platform {
    use objc2::ffi::method_setImplementation;
    use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Method, Sel};
    use objc2::sel;

    extern "C" fn never(_: &AnyObject, _: Sel) -> Bool {
        Bool::NO
    }

    pub fn run() {
        let Some(panel) = AnyClass::get(c"GPUIPanel") else {
            return;
        };
        // GPUI's own answer (yes), on the class itself: never one it inherits, which would be
        // NSWindow's, for every window (the main one too).
        let wanted = sel!(canBecomeMainWindow);
        if !panel.instance_methods().iter().any(|m| m.name() == wanted) {
            return;
        }
        let Some(method) = panel.instance_method(wanted) else {
            return;
        };
        // SAFETY: on the main thread before the app runs and any window exists. The
        // function has the method's signature, BOOL (id, SEL), and only this class (GPUI's
        // pop-ups) answers differently; its windows can still take the keyboard.
        unsafe {
            let imp = std::mem::transmute::<extern "C" fn(&AnyObject, Sel) -> Bool, Imp>(never);
            method_setImplementation(method as *const Method, imp);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod install_platform {
    pub fn run() {}
}

/// How long a pop-up takes to go (seconds): it is closed after.
pub const FADE: f64 = 0.22;

/// How long a pop-up takes to come in (seconds): a little longer, so a notice is seen to
/// rise and settle.
#[cfg(target_os = "macos")]
const ENTER: f64 = 0.34;

/// How far a notice at the bottom of the window rises as it comes in, and sinks as it goes
/// (points). Within the margin its window keeps around it (28), so it is never cut off.
#[cfg(target_os = "macos")]
const RISE: f64 = 20.;

/// Easing curves, as CSS writes them (cubic-bezier control points).
#[cfg(target_os = "macos")]
type Curve = [f32; 4];
/// Quick, then settling gently into place.
#[cfg(target_os = "macos")]
const SETTLE: Curve = [0.16, 1., 0.3, 1.];
/// Slow at first, then away.
#[cfg(target_os = "macos")]
const AWAY: Curve = [0.4, 0., 1., 1.];

#[cfg(target_os = "macos")]
mod platform {
    use std::cell::Cell;

    use crate::appkit::{NSRect, ns_window};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    thread_local! {
        /// The main window's NSWindow, as last drawn (`note_main`).
        static MAIN: Cell<usize> = const { Cell::new(0) };
    }

    /// A notice belongs to its window here and never shows over another app in full screen.
    pub fn held_back() -> bool {
        false
    }

    pub fn note_main(window: &gpui::Window) {
        if let Some(ns_window) = ns_window(window) {
            MAIN.with(|main| main.set(ns_window as usize));
        }
    }

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_msgSend();
    }

    /// A CAMediaTimingFunction for `curve`.
    ///
    /// # Safety
    /// Main thread only.
    unsafe fn timing(curve: super::Curve) -> *mut AnyObject {
        // `functionWithControlPoints::::` has unnamed parts, which `msg_send!` cannot spell.
        type Send = unsafe extern "C" fn(
            *const objc2::runtime::AnyClass,
            objc2::runtime::Sel,
            f32,
            f32,
            f32,
            f32,
        ) -> *mut AnyObject;
        // SAFETY: objc_msgSend with the signature of +[CAMediaTimingFunction
        // functionWithControlPoints::::] (four floats in, an object out), on the main
        // thread as `timing` asks.
        unsafe {
            let send: Send = std::mem::transmute(objc_msgSend as *const ());
            let select = objc2::runtime::Sel::register(c"functionWithControlPoints::::");
            let [a, b, c, d] = curve;
            send(class!(CAMediaTimingFunction), select, a, b, c, d)
        }
    }

    /// Runs `animate` (on the window's animator proxy) over `seconds`, along `curve`.
    ///
    /// # Safety
    /// Main thread only, with a live NSWindow.
    unsafe fn animated(
        ns_window: *mut AnyObject,
        seconds: f64,
        curve: super::Curve,
        animate: impl FnOnce(*mut AnyObject),
    ) {
        // SAFETY: main thread and a live NSWindow, as the caller promises; the animation
        // group begun here is ended below.
        unsafe {
            let _: () = msg_send![class!(NSAnimationContext), beginGrouping];
            let context: *mut AnyObject = msg_send![class!(NSAnimationContext), currentContext];
            let _: () = msg_send![context, setDuration: seconds];
            let timing = timing(curve);
            if !timing.is_null() {
                let _: () = msg_send![context, setTimingFunction: timing];
            }
            let animator: *mut AnyObject = msg_send![ns_window, animator];
            animate(animator);
            let _: () = msg_send![class!(NSAnimationContext), endGrouping];
        }
    }

    /// Moves what `ns_window` draws from `from` points above where it is to `to` (negative:
    /// below), easing, in Core Animation: only the picture moves, not the window or its
    /// layout, so it keeps pace. With `hold`, it stays at `to` (the window is on its way out).
    ///
    /// # Safety
    /// Main thread only, with a live NSWindow.
    unsafe fn slide(
        ns_window: *mut AnyObject,
        from: f64,
        to: f64,
        seconds: f64,
        curve: super::Curve,
        hold: bool,
    ) {
        // SAFETY: main thread and a live NSWindow, as the caller promises; its content view
        // is checked for nil.
        unsafe {
            let view: *mut AnyObject = msg_send![ns_window, contentView];
            if view.is_null() {
                return;
            }
            let layer: *mut AnyObject = msg_send![view, layer];
            if layer.is_null() {
                return;
            }
            let path: *mut AnyObject = msg_send![class!(NSString),
                stringWithUTF8String: c"transform.translation.y".as_ptr()];
            let animation: *mut AnyObject =
                msg_send![class!(CABasicAnimation), animationWithKeyPath: path];
            let from: *mut AnyObject = msg_send![class!(NSNumber), numberWithDouble: from];
            let to: *mut AnyObject = msg_send![class!(NSNumber), numberWithDouble: to];
            let _: () = msg_send![animation, setFromValue: from];
            let _: () = msg_send![animation, setToValue: to];
            let _: () = msg_send![animation, setDuration: seconds];
            let timing = timing(curve);
            if !timing.is_null() {
                let _: () = msg_send![animation, setTimingFunction: timing];
            }
            if hold {
                let forwards: *mut AnyObject = msg_send![class!(NSString),
                    stringWithUTF8String: c"forwards".as_ptr()];
                let _: () = msg_send![animation, setFillMode: forwards];
                let _: () = msg_send![animation, setRemovedOnCompletion: false];
            }
            let key: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: c"nimbra.slide".as_ptr()];
            let _: () = msg_send![layer, addAnimation: animation, forKey: key];
        }
    }

    /// The Mac's pop-ups are tied to their window by `attach_to_front` and `enter`.
    pub struct Opener;
    pub fn opener(_cx: &gpui::App) -> Opener {
        Opener
    }
    pub fn belong(_window: &gpui::Window, _opener: Opener) {}
    pub fn draw_from(_window: &gpui::Window, _origin: gpui::Point<gpui::Pixels>) {}

    /// Keeps a pop-up on the desktop (Space) it opened on, as the window it belongs to.
    /// GPUI opens pop-ups able to join every Space, so a notice still on screen followed
    /// a swipe to another desktop, without its window. It may still show over Nimbra in
    /// full screen.
    pub fn stay_on_its_desktop(window: &gpui::Window) {
        // NSWindowCollectionBehaviorManaged | NSWindowCollectionBehaviorFullScreenAuxiliary.
        const BEHAVIOR: usize = 1 << 2 | 1 << 8;
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        // SAFETY: main thread, a live NSWindow.
        unsafe {
            let _: () = msg_send![ns_window, setCollectionBehavior: BEHAVIOR];
        }
    }

    /// Shows a pop-up opened hidden (`open_over_apps`), on whatever desktop the user is on.
    pub fn show_over_apps(window: &gpui::Window, keyboard: bool) {
        // NSWindowCollectionBehaviorCanJoinAllSpaces |
        // NSWindowCollectionBehaviorFullScreenAuxiliary.
        const BEHAVIOR: usize = 1 << 0 | 1 << 8;
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        let nil: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: main thread, a live NSWindow.
        unsafe {
            let _: () = msg_send![ns_window, setCollectionBehavior: BEHAVIOR];
            // It stays, and Nimbra stays hidden, if it is.
            let _: () = msg_send![ns_window, setCanHide: false];
            if keyboard {
                let _: () = msg_send![ns_window, makeKeyAndOrderFront: nil];
            } else {
                let _: () = msg_send![ns_window, orderFront: nil];
            }
        }
    }

    pub fn attach_to_front(window: &gpui::Window) {
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        // SAFETY: main thread, live NSWindows: the app's key (or main) window and this one.
        unsafe {
            // The window in front: the app's key window, else its main one, else (the app not
            // in front yet, as it starts) Nimbra's main window. Never the pop-up itself, which
            // is key already when it takes the keyboard.
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let key: *mut AnyObject = msg_send![app, keyWindow];
            let main: *mut AnyObject = msg_send![app, mainWindow];
            let noted = MAIN.with(Cell::get) as *mut AnyObject;
            let Some(parent) = [key, main, noted]
                .into_iter()
                .find(|w| !w.is_null() && *w != ns_window)
            else {
                return;
            };
            let level: isize = msg_send![parent, level];
            let _: () = msg_send![ns_window, setLevel: level];
            // NSWindowAbove = 1.
            let _: () = msg_send![parent, addChildWindow: ns_window, ordered: 1isize];
        }
    }

    pub fn enter(window: &gpui::Window, attach: bool) {
        enter_on(window, attach, false)
    }

    /// `enter`, attached to the app's key window (a message window, say) instead of the
    /// main one: a child window brings its parent forward with it.
    pub fn enter_over_key(window: &gpui::Window) {
        enter_on(window, true, true)
    }

    fn enter_on(window: &gpui::Window, attach: bool, over_key: bool) {
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        // SAFETY: main thread, a live NSWindow (and the main window's, while it is noted).
        unsafe {
            if attach {
                let key: *mut AnyObject = if over_key {
                    let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
                    msg_send![app, keyWindow]
                } else {
                    std::ptr::null_mut()
                };
                let main = MAIN.with(Cell::get) as *mut AnyObject;
                let parent = if key.is_null() || key == ns_window {
                    main
                } else {
                    key
                };
                if !parent.is_null() && parent != ns_window {
                    let level: isize = msg_send![parent, level];
                    let _: () = msg_send![ns_window, setLevel: level];
                    // NSWindowAbove = 1.
                    let _: () = msg_send![parent, addChildWindow: ns_window, ordered: 1isize];
                }
            }
            let _: () = msg_send![ns_window, setAlphaValue: 0f64];
        }
        // Its layer is made as it is first drawn: both start then, together.
        window.on_next_frame(move |window, _| {
            let Some(ns_window) = crate::appkit::ns_window(window) else {
                return;
            };
            // SAFETY: main thread, live NSWindows (the main window's, while it is noted).
            unsafe {
                // A child window brings its parent forward with it. A notice on the main
                // window while another of Nimbra's windows is in front (Settings, say, where
                // an account was signed out) leaves that one in front: the main window goes
                // back behind it, with the notice.
                if attach && !over_key {
                    let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
                    let key: *mut AnyObject = msg_send![app, keyWindow];
                    let main = MAIN.with(Cell::get) as *mut AnyObject;
                    if !key.is_null() && !main.is_null() && key != main && key != ns_window {
                        let number: isize = msg_send![key, windowNumber];
                        // NSWindowBelow = -1.
                        let _: () = msg_send![main, orderWindow: -1isize, relativeTo: number];
                    }
                }
                animated(ns_window, super::ENTER, super::SETTLE, |animator| {
                    let _: () = msg_send![animator, setAlphaValue: 1f64];
                });
                // A notice rises into place from below.
                if attach {
                    slide(
                        ns_window,
                        -super::RISE,
                        0.,
                        super::ENTER,
                        super::SETTLE,
                        false,
                    );
                }
            }
        });
    }

    pub fn leave(window: &gpui::Window) {
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        // SAFETY: main thread, a live NSWindow.
        unsafe {
            animated(ns_window, super::FADE, super::AWAY, |animator| {
                let _: () = msg_send![animator, setAlphaValue: 0f64];
            });
            // A notice (a child of the main window, `enter`) sinks back the way it came.
            let parent: *mut AnyObject = msg_send![ns_window, parentWindow];
            if !parent.is_null() {
                slide(ns_window, 0., -super::RISE, super::FADE, super::AWAY, true);
            }
        }
    }

    /// The display number (CGDirectDisplayID) of the screen holding `at` (AppKit's
    /// global coordinates).
    pub fn screen_number_at(at: (f64, f64)) -> Option<u32> {
        // SAFETY: class methods and getters on live AppKit objects, on the main thread.
        unsafe {
            let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
            let count: usize = msg_send![screens, count];
            for i in 0..count {
                let screen: *mut AnyObject = msg_send![screens, objectAtIndex: i];
                let frame: NSRect = msg_send![screen, frame];
                let inside = at.0 >= frame.origin.x
                    && at.0 < frame.origin.x + frame.size.width
                    && at.1 >= frame.origin.y
                    && at.1 < frame.origin.y + frame.size.height;
                if !inside {
                    continue;
                }
                return screen_number(screen);
            }
            None
        }
    }

    /// The display number (CGDirectDisplayID) of the screen AppKit has `window` on now: the
    /// one its bounds (`Window::bounds`) are measured from.
    pub fn screen_number_of(window: &gpui::Window) -> Option<u32> {
        let ns_window = ns_window(window)?;
        // SAFETY: main thread, a live NSWindow and its screen.
        unsafe {
            let screen: *mut AnyObject = msg_send![ns_window, screen];
            if screen.is_null() {
                return None;
            }
            screen_number(screen)
        }
    }

    /// An NSScreen's display number (CGDirectDisplayID).
    ///
    /// # Safety
    /// Main thread only, with a live NSScreen.
    unsafe fn screen_number(screen: *mut AnyObject) -> Option<u32> {
        // SAFETY: main thread and a live NSScreen, as the caller promises.
        unsafe {
            let description: *mut AnyObject = msg_send![screen, deviceDescription];
            let key: *mut AnyObject = msg_send![class!(NSString),
                stringWithUTF8String: c"NSScreenNumber".as_ptr()];
            let number: *mut AnyObject = msg_send![description, objectForKey: key];
            if number.is_null() {
                return None;
            }
            let number: u32 = msg_send![number, unsignedIntValue];
            Some(number)
        }
    }

    /// The part of display `number` (CGDirectDisplayID) windows may use, clear of the menu
    /// bar and the Dock: (left, top, width, height) from the display's top left, in points.
    pub fn visible_area(number: u32) -> Option<(f64, f64, f64, f64)> {
        // SAFETY: class methods and getters on live AppKit objects, on the main thread.
        unsafe {
            let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
            let count: usize = msg_send![screens, count];
            for i in 0..count {
                let screen: *mut AnyObject = msg_send![screens, objectAtIndex: i];
                let description: *mut AnyObject = msg_send![screen, deviceDescription];
                let key: *mut AnyObject = msg_send![class!(NSString),
                    stringWithUTF8String: c"NSScreenNumber".as_ptr()];
                let value: *mut AnyObject = msg_send![description, objectForKey: key];
                if value.is_null() {
                    continue;
                }
                let value: u32 = msg_send![value, unsignedIntValue];
                if value != number {
                    continue;
                }
                let frame: NSRect = msg_send![screen, frame];
                let visible: NSRect = msg_send![screen, visibleFrame];
                // AppKit measures from the bottom left; the display's top left is wanted.
                return Some((
                    visible.origin.x - frame.origin.x,
                    (frame.origin.y + frame.size.height) - (visible.origin.y + visible.size.height),
                    visible.size.width,
                    visible.size.height,
                ));
            }
            None
        }
    }
}

#[cfg(target_os = "macos")]
mod cursor {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    pub fn pointing(on: bool) {
        // SAFETY: main thread; NSCursor's shared cursors live for the app's whole run.
        unsafe {
            let cursor: *mut AnyObject = if on {
                msg_send![class!(NSCursor), pointingHandCursor]
            } else {
                msg_send![class!(NSCursor), arrowCursor]
            };
            let _: () = msg_send![cursor, set];
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod cursor {
    pub fn pointing(_on: bool) {}
}

/// The pointing hand while the pointer is over a button of a pop-up that never takes the
/// keyboard (the Undo pill): GPUI sets the cursor only for the window it counts as hovered,
/// and the main window and the email's web view under the pop-up set theirs back. On the
/// Mac only; elsewhere the button's own cursor is used.
pub fn pointing_cursor(on: bool) {
    cursor::pointing(on);
}

#[cfg(target_os = "windows")]
pub use platform::hwnd;

/// Windows: GPUI opens a pop-up always on top of every app (`WS_EX_TOPMOST`), so a notice
/// ("Update ready", the sending pill) showed over a full-screen game, and Do not disturb
/// can't hold an app's own windows back. Each pop-up belongs to Nimbra instead, as on the
/// Mac: owned by the Nimbra window in front (the main one when Nimbra isn't), and not on
/// top of everything. An owned window stays above its owner and goes behind other apps'
/// windows with it.
#[cfg(target_os = "windows")]
mod platform {
    use std::cell::{Cell, RefCell};

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        GW_OWNER, GWLP_HWNDPARENT, GetWindow, GetWindowRect, HWND_NOTOPMOST, IsWindow,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos,
    };

    thread_local! {
        /// The main window's handle, as last drawn (`note_main`).
        static MAIN: Cell<isize> = const { Cell::new(0) };
        /// The pop-ups Windows still has, some of them closed already (`opener`).
        static OPENED: RefCell<Vec<(isize, gpui::WindowId)>> = const { RefCell::new(Vec::new()) };
    }

    pub fn hwnd(window: &gpui::Window) -> Option<HWND> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return None;
        };
        Some(HWND(handle.hwnd.get() as *mut _))
    }

    pub fn note_main(window: &gpui::Window) {
        if let Some(hwnd) = hwnd(window) {
            MAIN.with(|main| main.set(hwnd.0 as isize));
        }
    }

    pub fn stay_on_its_desktop(_window: &gpui::Window) {}
    pub fn show_over_apps(_window: &gpui::Window, _keyboard: bool) {}

    /// Another app is in front. A notice is a window of its own here, owned by the main
    /// window, and Windows keeps an owned window just above its owner: one shown over
    /// another app brought Nimbra's main window up over it too, as if Nimbra had taken
    /// over. (Over a full-screen game it showed on top of everything.)
    pub fn held_back() -> bool {
        !crate::integration::app_is_active()
    }

    /// The Nimbra window in front as a pop-up is about to open (this thread's active one),
    /// which it is to belong to (`belong`).
    pub struct Opener(isize);

    /// Taken before the pop-up opens: one that takes the keyboard is already the active
    /// window once it exists, and owned by the main window instead, it brought the main
    /// window up over the one it opened from (Settings' lists).
    ///
    /// Never a pop-up that has closed: GPUI destroys its window a moment later, and until
    /// then it can still be the active one. Windows destroys what a window owns with it, so
    /// a menu that opens itself anew (Snooze's Pick a date) went with its old window.
    pub fn opener(cx: &gpui::App) -> Opener {
        let open: Vec<_> = cx.windows().iter().map(|w| w.window_id()).collect();
        // SAFETY: plain queries on the main thread; a window that is gone has no owner.
        let (active, closed) = unsafe {
            let closed: Vec<isize> = OPENED.with_borrow_mut(|opened| {
                opened.retain(|(popup, _)| IsWindow(Some(HWND(*popup as *mut _))).as_bool());
                opened
                    .iter()
                    .filter(|(_, id)| !open.contains(id))
                    .map(|(popup, _)| *popup)
                    .collect()
            });
            (GetActiveWindow().0 as isize, closed)
        };
        Opener(still_open(active, &closed, |popup| {
            // SAFETY: as above.
            unsafe { GetWindow(HWND(popup as *mut _), GW_OWNER) }
                .map_or(0, |owner| owner.0 as isize)
        }))
    }

    /// `window`, or the nearest window it belongs to that is not one of the `closed` pop-ups
    /// (0 for none).
    fn still_open(mut window: isize, closed: &[isize], owner: impl Fn(isize) -> isize) -> isize {
        while closed.contains(&window) {
            window = owner(window);
        }
        window
    }

    /// Moves a pop-up so what it draws starts at `origin`, as a window's bounds give it. One
    /// opens a few pixels higher: Windows keeps the frame it does not show all below what is
    /// drawn, and GPUI counts half of it above. For one that must sit exactly on something.
    pub fn draw_from(window: &gpui::Window, origin: gpui::Point<gpui::Pixels>) {
        let Some(popup) = hwnd(window) else {
            return;
        };
        let off = origin - window.bounds().origin;
        let pixels =
            |length: gpui::Pixels| (f32::from(length) * window.scale_factor()).round() as i32;
        // SAFETY: plain Win32 calls on the main thread, with a live window of this process.
        unsafe {
            let mut at = RECT::default();
            if GetWindowRect(popup, &mut at).is_ok() {
                let _ = SetWindowPos(
                    popup,
                    None,
                    at.left + pixels(off.x),
                    at.top + pixels(off.y),
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    /// Makes the pop-up Nimbra's (see the module): called for every pop-up as it opens.
    pub fn belong(window: &gpui::Window, opener: Opener) {
        let Some(popup) = hwnd(window) else {
            return;
        };
        OPENED.with_borrow_mut(|opened| {
            opened.retain(|(known, _)| *known != popup.0 as isize);
            opened.push((popup.0 as isize, window.window_handle().window_id()));
        });
        // SAFETY: plain Win32 calls on the main thread, with live windows of this process.
        unsafe {
            // The Nimbra window it opened from, else the main window.
            let active = HWND(opener.0 as *mut _);
            let owner = if !active.is_invalid() && active != popup {
                active
            } else {
                HWND(MAIN.with(Cell::get) as *mut _)
            };
            if !owner.is_invalid() && owner != popup {
                SetWindowLongPtrW(popup, GWLP_HWNDPARENT, owner.0 as isize);
            }
            let _ = SetWindowPos(
                popup,
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn screen_number_of(_window: &gpui::Window) -> Option<u32> {
        None
    }
    pub fn attach_to_front(_window: &gpui::Window) {}
    pub fn enter(_window: &gpui::Window, _attach: bool) {}
    pub fn enter_over_key(_window: &gpui::Window) {}
    pub fn leave(_window: &gpui::Window) {}
    pub fn screen_number_at(_at: (f64, f64)) -> Option<u32> {
        None
    }
    pub fn visible_area(_number: u32) -> Option<(f64, f64, f64, f64)> {
        None
    }

    #[cfg(test)]
    mod tests {
        use super::still_open;

        #[test]
        fn a_pop_up_never_belongs_to_one_that_has_closed() {
            // The main window (1), its menu (2) and a menu opened from that one (3).
            let owner = |window| if window > 1 { window - 1 } else { 0 };
            assert_eq!(still_open(1, &[], owner), 1);
            assert_eq!(still_open(2, &[], owner), 2, "an open menu may own another");
            assert_eq!(still_open(2, &[2], owner), 1);
            assert_eq!(still_open(3, &[2, 3], owner), 1);
            assert_eq!(still_open(0, &[2], owner), 0);
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod platform {
    pub fn held_back() -> bool {
        false
    }
    pub fn note_main(_window: &gpui::Window) {}
    pub struct Opener;
    pub fn opener(_cx: &gpui::App) -> Opener {
        Opener
    }
    pub fn belong(_window: &gpui::Window, _opener: Opener) {}
    pub fn draw_from(_window: &gpui::Window, _origin: gpui::Point<gpui::Pixels>) {}
    pub fn screen_number_of(_window: &gpui::Window) -> Option<u32> {
        None
    }
    pub fn stay_on_its_desktop(_window: &gpui::Window) {}
    pub fn show_over_apps(_window: &gpui::Window, _keyboard: bool) {}
    pub fn attach_to_front(_window: &gpui::Window) {}
    pub fn enter(_window: &gpui::Window, _attach: bool) {}
    pub fn enter_over_key(_window: &gpui::Window) {}
    pub fn leave(_window: &gpui::Window) {}
    pub fn screen_number_at(_at: (f64, f64)) -> Option<u32> {
        None
    }
    pub fn visible_area(_number: u32) -> Option<(f64, f64, f64, f64)> {
        None
    }
}

/// Whether Nimbra's notices are held back now: on Windows, while another app is in front.
/// A notice opens as a window of its own there, and even one that never takes the keyboard
/// brought Nimbra up over the app in use, or showed over a full-screen game. What it says
/// stays where it always is (an update in Settings and the sidebar).
///
/// Never in tests: they run with no window of theirs in front (a CI runner's service
/// session, a terminal), and must not depend on the machine's foreground window or its
/// notification state.
pub fn held_back() -> bool {
    !cfg!(test) && platform::held_back()
}

/// Puts a pop-up exactly where it is wanted, on Windows, where one opens a few pixels off.
pub fn draw_from(window: &gpui::Window, origin: gpui::Point<gpui::Pixels>) {
    platform::draw_from(window, origin);
}

/// Notes the main window, which the notices are attached to (`enter`). Called as it draws.
pub fn note_main(window: &gpui::Window) {
    platform::note_main(window);
}

/// A pop-up window coming in: it fades in. With `attach`, it is one of the main window's
/// notices: it becomes its child window, at its level, and rises into place as it fades.
pub fn enter(window: &gpui::Window, attach: bool) {
    platform::enter(window, attach);
}

/// `enter` for a notice of another window than the main one: attached to the key window.
pub fn enter_over_key(window: &gpui::Window) {
    platform::enter_over_key(window);
}

/// A pop-up window going: it fades out, and a notice sinks as it does (closed `FADE` later,
/// by `menus::remove_popup`).
pub fn leave(window: &gpui::Window) {
    platform::leave(window);
}

/// Where a window of `size` opens: on the main window's display, centred over the main
/// window, and kept inside the part of that display windows may use (clear of the menu bar
/// and the Dock). With no main window, centred on the primary display. Called outside the
/// main window's own update (from a `defer`), since it reads that window.
pub fn over_main_window(
    size: gpui::Size<gpui::Pixels>,
    cx: &mut gpui::App,
) -> (Option<gpui::DisplayId>, gpui::Bounds<gpui::Pixels>) {
    use gpui::{Bounds, point, px};
    let main = crate::main_window(cx).and_then(|handle| {
        handle
            .update(cx, |_, window, cx| {
                (window.bounds(), window.display(cx).map(|d| d.id()))
            })
            .ok()
    });
    let Some((main, Some(display))) = main else {
        return (None, Bounds::centered(None, size, cx));
    };
    let area = usable_area(display, cx).unwrap_or(main);
    let centred = Bounds::centered_at(main.center(), size);
    // Inside the area; one wider or taller than it starts at its top left.
    let fit = |start: f32, len: f32, lo: f32, room: f32| start.min(lo + room - len).max(lo);
    let x = fit(
        f32::from(centred.origin.x),
        f32::from(size.width),
        f32::from(area.origin.x),
        f32::from(area.size.width),
    );
    let y = fit(
        f32::from(centred.origin.y),
        f32::from(size.height),
        f32::from(area.origin.y),
        f32::from(area.size.height),
    );
    (Some(display), Bounds::new(point(px(x), px(y)), size))
}

/// The part of `display` windows may use (clear of the menu bar and the Dock where the system
/// says where they are), in the display's own coordinates, as a window's are.
pub fn usable_area(display: gpui::DisplayId, cx: &gpui::App) -> Option<gpui::Bounds<gpui::Pixels>> {
    use gpui::{Bounds, point, px, size};
    u32::try_from(u64::from(display))
        .ok()
        .and_then(platform::visible_area)
        .map(|(x, y, w, h)| {
            Bounds::new(
                point(px(x as f32), px(y as f32)),
                size(px(w as f32), px(h as f32)),
            )
        })
        .or_else(|| cx.find_display(display).map(|d| d.bounds()))
}

/// The room a window has on `display` (the primary one if None), in screen points: clear of
/// the menu bar and the Dock where the system says where they are, otherwise the whole
/// display less room for a panel or taskbar.
pub fn usable_size(
    display: Option<gpui::DisplayId>,
    cx: &gpui::App,
) -> Option<gpui::Size<gpui::Pixels>> {
    const PANEL: f32 = 48.;
    let display = display
        .and_then(|id| cx.find_display(id))
        .or_else(|| cx.primary_display())?;
    if let Some((_, _, w, h)) = u32::try_from(u64::from(display.id()))
        .ok()
        .and_then(platform::visible_area)
    {
        return Some(gpui::size(gpui::px(w as f32), gpui::px(h as f32)));
    }
    let whole = display.visible_bounds().size;
    Some(gpui::size(
        whole.width,
        (whole.height - gpui::px(PANEL)).max(gpui::px(0.)),
    ))
}

/// The display `window` is on. A pop-up placed by a window's bounds opens on that display:
/// GPUI places a new window relative to the display it is given (the primary one if none),
/// as it gives a window's bounds relative to its own.
///
/// Asked of AppKit where it can be, as the bounds are: GPUI learns that a window moved to
/// another screen only a moment later, and bounds from the new screen read with the old
/// one's display place a pop-up off where it belongs.
pub fn display_of(window: &gpui::Window, cx: &gpui::App) -> Option<gpui::DisplayId> {
    platform::screen_number_of(window)
        .and_then(|number| {
            cx.displays()
                .into_iter()
                .map(|display| display.id())
                .find(|id| u64::from(*id) == u64::from(number))
        })
        .or_else(|| window.display(cx).map(|display| display.id()))
}

/// The display a point on the screen is on, given as AppKit gives it (from the bottom of
/// the main screen). A pop-up moved to a point (`blur::move_to`) opens on that display
/// first, so it is drawn at that display's scale. Asked of AppKit: GPUI's displays all
/// say they start at 0, 0, so their bounds cannot tell.
pub fn display_at(at: (f64, f64), cx: &gpui::App) -> Option<gpui::DisplayId> {
    let number = platform::screen_number_at(at)?;
    cx.displays()
        .into_iter()
        .map(|display| display.id())
        .find(|id| u64::from(*id) == u64::from(number))
}

/// Whether `window` is one of the app's pop-ups (`open`), not a window of its own.
pub fn is_popup(window: gpui::AnyWindowHandle) -> bool {
    POPUPS.with_borrow(|popups| popups.contains(&window))
}

/// Opens a pop-up: a borderless, transparent window at `bounds` (on `display_id`, so it is
/// drawn at that display's scale) that is never moved by hand, resized or minimized, with
/// no AppKit shadow (each draws its own). Every pop-up opens through here.
///
/// With `attach`, it becomes a child of the window in front (the app's key window, else its
/// main one, else Nimbra's main window as last drawn), at that window's level: it stays over that window only, moves with it, and
/// goes behind other apps' windows with it, instead of floating over everything at the
/// pop-up level. The notices pass `false`: they attach to the main window (`enter`).
///
/// A pop-up is never resized once open: one that needs another size is closed
/// (`remove_popup`) and opened again. GPUI resizes a window later (`Window::resize`), and
/// its record of the window's size can miss that, which leaves the content drawn at the
/// old size in the new window.
pub fn open<V: 'static + gpui::Render>(
    cx: &mut gpui::App,
    bounds: gpui::Bounds<gpui::Pixels>,
    display_id: Option<gpui::DisplayId>,
    focus: bool,
    attach: bool,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V>,
) -> anyhow::Result<gpui::WindowHandle<V>> {
    open_shown(cx, bounds, display_id, focus, attach, true, build)
}

/// `open` for a question asked while the user is in another app: over that app, also in full
/// screen, without bringing Nimbra or its other windows forward. With `focus` it takes the
/// keyboard, and gives it back to that app once it closes. A Mac's: elsewhere it is `open`.
pub fn open_over_apps<V: 'static + gpui::Render>(
    cx: &mut gpui::App,
    bounds: gpui::Bounds<gpui::Pixels>,
    display_id: Option<gpui::DisplayId>,
    focus: bool,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V>,
) -> anyhow::Result<gpui::WindowHandle<V>> {
    // Shown only once it is set up: showing a window that hides with its app brings a hidden
    // Nimbra back, with all its windows.
    let show = !cfg!(target_os = "macos");
    open_shown(cx, bounds, display_id, focus, false, show, |window, cx| {
        let view = build(window, cx);
        platform::show_over_apps(window, focus);
        view
    })
}

fn open_shown<V: 'static + gpui::Render>(
    cx: &mut gpui::App,
    bounds: gpui::Bounds<gpui::Pixels>,
    display_id: Option<gpui::DisplayId>,
    focus: bool,
    attach: bool,
    show: bool,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V>,
) -> anyhow::Result<gpui::WindowHandle<V>> {
    let kind = anchored(bounds, focus, cx);
    let attached = kind.is_some();
    let grabs = attached && focus;
    let opener = platform::opener(cx);
    let opened = cx.open_window_sync(
        gpui::WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: kind.unwrap_or(gpui::WindowKind::PopUp),
            display_id,
            focus,
            show,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: gpui::WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        |window, cx| {
            // Known as a pop-up from its first frame, drawn before `open_window_sync` returns.
            POPUPS.with_borrow_mut(|popups| {
                popups.retain(|open| cx.windows().contains(open));
                popups.push(window.window_handle());
            });
            crate::blur::no_window_shadow(window);
            platform::stay_on_its_desktop(window);
            platform::belong(window, opener);
            if attach {
                platform::attach_to_front(window);
            }
            build(window, cx)
        },
    );
    if attached && let Ok(handle) = &opened {
        ANCHORED.with_borrow_mut(|anchored| {
            anchored.retain(|open| cx.windows().contains(open));
            anchored.push((*handle).into());
        });
    }
    if grabs && let Ok(handle) = &opened {
        keys_to((*handle).into(), cx);
    }
    opened
}

/// Whether `window` is one of the pop-ups attached to a window on Wayland (an `xdg_popup`,
/// not a window of its own): what asks for a toplevel (the print dialog's parent) takes
/// the main window instead. Never elsewhere.
#[cfg(target_os = "linux")]
pub fn anchored_popup(window: gpui::AnyWindowHandle) -> bool {
    ANCHORED.with_borrow(|anchored| anchored.contains(&window))
}

thread_local! {
    /// Every pop-up opened (`open`), the closed ones dropped as the next opens.
    static POPUPS: std::cell::RefCell<Vec<gpui::AnyWindowHandle>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The pop-ups opened attached to a window (Wayland), the closed ones dropped as the
    /// next opens.
    static ANCHORED: std::cell::RefCell<Vec<gpui::AnyWindowHandle>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The pop-up that takes the keyboard on Wayland, and the keys passed to it (`keys_to`).
    static KEYS_TO: std::cell::RefCell<Option<(gpui::AnyWindowHandle, gpui::Subscription)>> =
        const { std::cell::RefCell::new(None) };
}

/// Keys pressed in another of the app's windows go to `popup` while it is open, and only
/// to it: on Wayland a pop-up that takes the keyboard should get it with its grab, but a
/// desktop that leaves it with the window under the pop-up (Hyprland, sway) would have had
/// ↑↓, Return and Esc move the list behind the menu instead. Only the newest such pop-up.
fn keys_to(popup: gpui::AnyWindowHandle, cx: &mut gpui::App) {
    let passing = cx.intercept_keystrokes(move |event, window, cx| {
        if window.window_handle() == popup {
            return;
        }
        let key = event.keystroke.clone();
        // Its own handlers may let a key go on: it still has the keyboard, so nothing else
        // gets it while it is open.
        if popup
            .update(cx, |_, popup, cx| {
                popup.dispatch_keystroke(key, cx);
            })
            .is_ok()
        {
            cx.stop_propagation();
        }
    });
    KEYS_TO.with(|keys| keys.replace(Some((popup, passing))));
}

/// Whether a pop-up open now has the keys pressed in the app's other windows (`keys_to`).
#[cfg(target_os = "linux")]
pub fn has_keys(cx: &gpui::App) -> bool {
    KEYS_TO.with_borrow(|keys| {
        keys.as_ref()
            .is_some_and(|(popup, _)| cx.windows().contains(popup))
    })
}

/// On Wayland, a pop-up at `bounds` as the compositor's own pop-up of the window in front
/// (an xdg_popup): an app can't place a window of its own there, and one opened as
/// `PopUp` became an ordinary window wherever the compositor put it (tiled, on Hyprland).
/// It is put at its place in that window, moved back onto the screen where it would go
/// past an edge, and moves with the window. Every window there is opened at 0, 0
/// (`ui::app_window`), so `bounds` are already in the window's own points. One that takes
/// the keyboard grabs the pointer as a menu does: a click in another app closes it. None
/// elsewhere, or with no window to hold it.
fn anchored(
    bounds: gpui::Bounds<gpui::Pixels>,
    focus: bool,
    cx: &gpui::App,
) -> Option<gpui::WindowKind> {
    use gpui::popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions};
    if !crate::session::wayland() {
        return None;
    }
    let parent = cx
        .active_window()
        .or_else(|| crate::main_window(cx).map(Into::into))?;
    Some(gpui::WindowKind::AnchoredPopup(PopupOptions {
        parent,
        // A point at the window's top left, and the pop-up as far from it as it is placed.
        anchor_rect: gpui::Bounds::new(
            gpui::point(gpui::px(0.), gpui::px(0.)),
            gpui::size(gpui::px(1.), gpui::px(1.)),
        ),
        anchor: PopupAnchor::TopLeft,
        gravity: PopupGravity::BottomRight,
        constraint_adjustment: PopupConstraintAdjustment::SLIDE_X
            | PopupConstraintAdjustment::SLIDE_Y,
        // Placed by a point in what the window draws: from the window's own edge, where
        // its frame keeps a margin for its shadow (`csd::window`).
        offset: bounds.origin - crate::csd::margin(parent),
        grab: focus,
    }))
}

/// Closes a pop-up (with `close`) on a click anywhere outside it, leaving out the `margin`
/// of transparent edge its window keeps around what it draws. Polled, because clicks on
/// an email's web view or on another app never reach this app's handlers. The click that
/// opened it may still be held down (a right-click opens a menu on the way down): only a
/// press that starts after every button has been let go counts.
pub fn close_on_outside_click<V: 'static>(
    window: &mut gpui::Window,
    cx: &mut gpui::Context<V>,
    margin: f32,
    close: impl Fn(&mut V, &mut gpui::Window, &mut gpui::Context<V>) + 'static,
) {
    // On Wayland no window sees the pointer outside it: a press in one of the app's other
    // windows is counted there (`csd::presses`), and the desktop closes the pop-up on one
    // in another app.
    let presses = crate::csd::presses();
    cx.spawn_in(window, async move |this, cx| {
        let mut armed = false;
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(30))
                .await;
            if !crate::blur::mouse_down() {
                armed = true;
            }
            let open = this.update_in(cx, |this, window, cx| {
                let outside = if crate::session::wayland() {
                    crate::csd::presses() != presses
                } else {
                    armed && crate::blur::mouse_pressed_outside(window, f64::from(margin))
                };
                if outside {
                    close(this, window, cx);
                    false
                } else {
                    true
                }
            });
            if !matches!(open, Ok(true)) {
                break;
            }
        }
    })
    .detach();
}

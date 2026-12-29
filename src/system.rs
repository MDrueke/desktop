//! Small system integrations: the unread count on the app's icon, the display options,
//! opening at login, and (on Linux) opening a link.

/// The number on the Dock icon and beside the menu bar icon: nothing for zero, and at most
/// 9999+.
#[cfg(target_os = "macos")]
pub fn badge_label(count: u32) -> String {
    match count {
        0 => String::new(),
        10_000.. => "9999+".to_string(),
        n => n.to_string(),
    }
}

/// Shows `count` on the Dock icon, or nothing for zero.
#[cfg(target_os = "macos")]
pub fn set_badge(count: u32) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    let Ok(label) = std::ffi::CString::new(badge_label(count)) else {
        return;
    };
    // SAFETY: called on the main thread; the dock tile and the string are live AppKit
    // objects for the duration of the call.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let tile: *mut AnyObject = msg_send![app, dockTile];
        if tile.is_null() {
            return;
        }
        let text: *mut AnyObject =
            msg_send![class!(NSString), stringWithUTF8String: label.as_ptr()];
        let _: () = msg_send![tile, setBadgeLabel: text];
    }
}

/// On the taskbar button (`taskbar`).
#[cfg(target_os = "windows")]
pub fn set_badge(count: u32) {
    crate::taskbar::set_badge(count);
}

/// On the launcher's icon (`freedesktop`).
#[cfg(target_os = "linux")]
pub fn set_badge(count: u32) {
    crate::freedesktop::set_badge(count);
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn set_badge(_count: u32) {}

/// Whether the Mac is set to reduce motion (System Settings › Accessibility), as last
/// told: it is read once and again on every change, not on each frame.
pub fn reduces_motion() -> bool {
    crate::integration::display_options().reduce_motion
}

#[cfg(target_os = "macos")]
#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

/// Whether this system can open Nimbra at login: on the Mac from macOS 13 (SMAppService),
/// so on macOS 12 Settings leaves the switch out.
#[cfg(target_os = "macos")]
pub fn can_open_at_login() -> bool {
    objc2::runtime::AnyClass::get(c"SMAppService").is_some()
}

/// Whether macOS opened Nimbra as a login item. SMAppService starts the app with no
/// arguments, so `tray::AT_LOGIN` never comes on the Mac: the Apple event that opened the
/// app says so instead. It is only there while the app finishes launching, so this is
/// asked once, at startup (`main`).
#[cfg(target_os = "macos")]
pub fn opened_as_login_item() -> bool {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    const OPEN_APPLICATION: u32 = u32::from_be_bytes(*b"oapp"); // kAEOpenApplication
    const PROP_DATA: u32 = u32::from_be_bytes(*b"prdt"); // keyAEPropData
    const LOGIN_ITEM: u32 = u32::from_be_bytes(*b"lgit"); // keyAELaunchedAsLogInItem
    // SAFETY: main thread, inside applicationDidFinishLaunching; every object is checked
    // for nil before it is sent a message.
    unsafe {
        let manager: *mut AnyObject =
            msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
        if manager.is_null() {
            return false;
        }
        let event: *mut AnyObject = msg_send![manager, currentAppleEvent];
        if event.is_null() {
            return false;
        }
        let id: u32 = msg_send![event, eventID];
        if id != OPEN_APPLICATION {
            return false;
        }
        let prop: *mut AnyObject = msg_send![event, paramDescriptorForKeyword: PROP_DATA];
        if prop.is_null() {
            return false;
        }
        let code: u32 = msg_send![prop, enumCodeValue];
        code == LOGIN_ITEM
    }
}

/// Hides the app (⌘H) so it does not stay in front with no window: opened at login, Nimbra
/// starts with its window hidden and the Dock brings it back.
#[cfg(target_os = "macos")]
pub fn hide_app() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // SAFETY: main thread; the shared application exists once it has launched.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let nil: *mut AnyObject = std::ptr::null_mut();
        let _: () = msg_send![app, hide: nil];
    }
}

/// No Dock icon and no menu bar: for a window shown alone while testing.
#[cfg(all(target_os = "macos", debug_assertions))]
pub fn out_of_the_dock() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // SAFETY: main thread; the shared application exists once it has launched.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        // NSApplicationActivationPolicyAccessory = 1.
        let _: bool = msg_send![app, setActivationPolicy: 1isize];
    }
}

#[cfg(target_os = "linux")]
pub fn can_open_at_login() -> bool {
    true
}

#[cfg(target_os = "windows")]
pub fn can_open_at_login() -> bool {
    true
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub fn can_open_at_login() -> bool {
    false
}

/// Whether Nimbra is set to open at login.
#[cfg(target_os = "macos")]
pub fn opens_at_login() -> bool {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    // Tests never read the Mac's own login items.
    if cfg!(test) {
        return false;
    }
    let Some(class) = AnyClass::get(c"SMAppService") else {
        return false;
    };
    // SAFETY: main thread; SMAppService exists (macOS 13+), checked above.
    unsafe {
        let service: *mut AnyObject = msg_send![class, mainAppService];
        if service.is_null() {
            return false;
        }
        let status: isize = msg_send![service, status];
        status == 1 // SMAppServiceStatusEnabled
    }
}

/// Turns opening at login on or off. Needs macOS 13 and the app bundle (Nimbra.app).
#[cfg(target_os = "macos")]
pub fn set_open_at_login(on: bool) -> Result<(), String> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    if std::env::current_exe()
        .map(|exe| !exe.to_string_lossy().contains(".app/Contents/MacOS/"))
        .unwrap_or(true)
    {
        return Err(t!("system-login-item-needs-app").to_string());
    }
    let Some(class) = AnyClass::get(c"SMAppService") else {
        return Err(t!("system-login-item-needs-macos-13").to_string());
    };
    // SAFETY: main thread; SMAppService exists, checked above; the error out-pointer is
    // a local that AppKit may fill with an autoreleased NSError.
    unsafe {
        let service: *mut AnyObject = msg_send![class, mainAppService];
        if service.is_null() {
            return Err(t!("system-login-item-unavailable").to_string());
        }
        let mut error: *mut AnyObject = std::ptr::null_mut();
        let ok: bool = if on {
            msg_send![service, registerAndReturnError: &mut error]
        } else {
            msg_send![service, unregisterAndReturnError: &mut error]
        };
        if !ok {
            return Err(if on {
                t!("system-login-item-refused-macos").to_string()
            } else {
                t!("system-login-item-off-failed").to_string()
            });
        }
    }
    Ok(())
}

/// An XDG autostart entry.
#[cfg(target_os = "linux")]
pub fn opens_at_login() -> bool {
    crate::freedesktop::opens_at_login()
}

#[cfg(target_os = "linux")]
pub fn set_open_at_login(on: bool) -> Result<(), String> {
    crate::freedesktop::set_open_at_login(on)
}

/// Windows: the user's own Run key, which Windows starts at sign-in (and lists, with a
/// switch, in Settings › Apps › Startup).
#[cfg(target_os = "windows")]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(target_os = "windows")]
const RUN_VALUE: &str = "Nimbra";

/// A value named Nimbra in the user's Run key.
#[cfg(target_os = "windows")]
pub fn opens_at_login() -> bool {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::HSTRING;
    // SAFETY: the strings live through the call; only the value's presence is asked for.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(RUN_KEY),
            &HSTRING::from(RUN_VALUE),
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        ) == ERROR_SUCCESS
    }
}

/// Adds Nimbra to the user's Run key, quoted and told it was opened at login
/// (`tray::AT_LOGIN`), or takes it out.
#[cfg(target_os = "windows")]
pub fn set_open_at_login(on: bool) -> Result<(), String> {
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW,
    };
    use windows::core::HSTRING;
    let key = HSTRING::from(RUN_KEY);
    let name = HSTRING::from(RUN_VALUE);
    if !on {
        // SAFETY: the strings live through the call.
        let deleted = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &name) };
        return if deleted == ERROR_SUCCESS || deleted == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(t!("system-login-item-off-failed").to_string())
        };
    }
    let exe = crate::program::path().map_err(|_| t!("system-login-item-no-program").to_string())?;
    let command = format!("\"{}\" {}", exe.display(), crate::tray::AT_LOGIN);
    let data: Vec<u16> = command.encode_utf16().chain(Some(0)).collect();
    // SAFETY: the strings and the data live through the call; the size is in bytes.
    let written = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
    if written == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(t!("system-login-item-save-failed").to_string())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub fn opens_at_login() -> bool {
    false
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub fn set_open_at_login(_on: bool) -> Result<(), String> {
    Err(t!("system-login-item-macos-only").to_string())
}

/// Opens a checked link (web or mail) with the desktop's own app for it, through GIO.
/// Never through a shell. From the AppImage, through the
/// system's xdg-open with the system's environment instead: the GIO inside would start the
/// browser with the AppImage's GTK, and needs a helper the AppImage doesn't carry.
#[cfg(target_os = "linux")]
pub fn open_link(link: &str) {
    if std::env::var_os("NIMBRA_HOST_PWD").is_some() {
        let mut command = std::process::Command::new("xdg-open");
        command
            .arg(link)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        gpui::restore_host_environment(&mut command);
        match command.spawn() {
            // Waited for off this thread, so it leaves no zombie behind.
            Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
            Err(error) => eprintln!("nimbra: could not open a link ({error})"),
        }
        return;
    }
    // Without what is set for WebKit's processes (`memory::shape_heap`).
    use gio::prelude::AppLaunchContextExt as _;
    let context = gio::AppLaunchContext::new();
    let own = std::env::var("NIMBRA_APPIMAGE_ENV").unwrap_or_default();
    for name in own.split_whitespace().chain(["NIMBRA_APPIMAGE_ENV"]) {
        context.unsetenv(name);
    }
    if let Err(error) = gio::AppInfo::launch_default_for_uri(link, Some(&context)) {
        eprintln!("nimbra: could not open a link ({error})");
    }
}

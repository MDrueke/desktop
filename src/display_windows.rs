//! Windows: the accessibility display settings Nimbra follows, read and watched.
//!
//! - A contrast theme (Settings › Accessibility › Contrast themes, `SPI_GETHIGHCONTRAST`):
//!   the interface takes the theme's colours (`GetSysColor`), as Windows' own apps do.
//! - Animation effects (Settings › Accessibility › Visual effects,
//!   `SPI_GETCLIENTAREAANIMATION`): off reduces motion.
//! - Transparency effects (`UISettings::AdvancedEffectsEnabled`): off reduces transparency.
//! - Text size (Settings › Accessibility › Text size, `UISettings::TextScaleFactor`).
//!
//! Windows broadcasts `WM_SETTINGCHANGE` to top-level windows when contrast or animation
//! change: a hidden window of its own hears it (a message-only window would not), on the
//! main thread, whose messages GPUI's loop delivers. Text size and transparency are told
//! through `UISettings`' events, on a thread of Windows'. Either posts
//! `Event::DisplayOptions`, and the app reads them all again on the main thread.

use std::cell::{Cell, RefCell};

use windows::UI::ViewManagement::UISettings;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_HOTLIGHT,
    COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, RegisterClassW, SPI_GETCLIENTAREAANIMATION,
    SPI_GETHIGHCONTRAST, SPI_SETCLIENTAREAANIMATION, SPI_SETHIGHCONTRAST,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_DISPLAYCHANGE, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WNDCLASSW,
};
use windows::core::{PCWSTR, w};

use crate::integration::{DisplayOptions, Event, ForcedColors, colorref_to_rgb, post};

/// The window class of the hidden window that hears of changes.
const CLASS: PCWSTR = w!("Nimbra.DisplaySettings");

thread_local! {
    /// Kept for the life of the app: its events stop when it is dropped.
    static UI_SETTINGS: RefCell<Option<UISettings>> = const { RefCell::new(None) };
    static WINDOW: Cell<isize> = const { Cell::new(0) };
}

/// Starts watching. Main thread, once.
pub fn install() {
    if WINDOW.with(Cell::get) != 0 {
        return;
    }
    // SAFETY: plain Win32 calls on the main thread; the class and window are this process's
    // and live as long as it does.
    unsafe {
        if let Ok(module) = GetModuleHandleW(None) {
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: module.into(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            // Registered once; again it fails, and the class is already there.
            RegisterClassW(&class);
            // A top-level window, never shown: a message-only one hears no broadcasts.
            if let Ok(window) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module.into()),
                None,
            ) {
                WINDOW.with(|w| w.set(window.0 as isize));
            }
        }
    }
    let Ok(settings) = UISettings::new() else {
        return;
    };
    let changed = || {
        windows::Foundation::TypedEventHandler::new(|_, _| {
            post(Event::DisplayOptions);
            Ok(())
        })
    };
    // Older Windows may lack either event: what it has is followed.
    settings.TextScaleFactorChanged(&changed()).ok();
    settings.AdvancedEffectsEnabledChanged(&changed()).ok();
    UI_SETTINGS.with(|s| *s.borrow_mut() = Some(settings));
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_SETTINGCHANGE {
        let what = wparam.0 as u32;
        // A contrast theme or animations turned on or off; a theme's colours changing come
        // as WM_SYSCOLORCHANGE.
        if what == SPI_SETHIGHCONTRAST.0 || what == SPI_SETCLIENTAREAANIMATION.0 {
            post(Event::DisplayOptions);
        }
    } else if message == WM_SYSCOLORCHANGE {
        post(Event::DisplayOptions);
    } else if message == WM_DISPLAYCHANGE {
        crate::wallpaper_windows::reload();
    }
    // SAFETY: the window's own message, passed on as it came.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// What Windows is set to now. Main thread.
pub fn display_options() -> DisplayOptions {
    let settings = UI_SETTINGS
        .with(|s| s.borrow().clone())
        .or_else(|| UISettings::new().ok());
    let text_scale = settings
        .as_ref()
        .and_then(|s| s.TextScaleFactor().ok())
        .map_or(100, crate::integration::text_scale_percent);
    let effects = settings
        .as_ref()
        .and_then(|s| s.AdvancedEffectsEnabled().ok())
        .unwrap_or(true);
    let forced_colors = contrast_theme_on().then(forced_colors);
    DisplayOptions {
        reduce_motion: !animations_on(),
        reduce_transparency: !effects,
        increase_contrast: forced_colors.is_some(),
        text_scale,
        forced_colors,
    }
}

fn contrast_theme_on() -> bool {
    let mut contrast = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: a HIGHCONTRASTW of its own size, which the call fills in.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some(&mut contrast as *mut HIGHCONTRASTW as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    read.is_ok() && contrast.dwFlags.contains(HCF_HIGHCONTRASTON)
}

fn animations_on() -> bool {
    let mut on = windows::core::BOOL(1);
    // SAFETY: a BOOL, which the call fills in.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut on as *mut windows::core::BOOL as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    read.is_err() || on.as_bool()
}

fn forced_colors() -> ForcedColors {
    // SAFETY: plain queries of the system's colours.
    let color = |index: SYS_COLOR_INDEX| colorref_to_rgb(unsafe { GetSysColor(index) });
    ForcedColors {
        window: color(COLOR_WINDOW),
        text: color(COLOR_WINDOWTEXT),
        button: color(COLOR_BTNFACE),
        highlight: color(COLOR_HIGHLIGHT),
        highlight_text: color(COLOR_HIGHLIGHTTEXT),
        link: color(COLOR_HOTLIGHT),
        disabled: color(COLOR_GRAYTEXT),
    }
}

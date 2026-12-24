//! The unread count on Nimbra's taskbar button (Windows), as the Mac shows it on the Dock
//! icon: a small red circle with the number, drawn over the icon's corner.

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, CreateBitmap,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER,
    DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FW_BOLD, GdiFlush, HBITMAP,
    OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, FindWindowW, GetWindowThreadProcessId, HICON, ICONINFO,
};
use windows::core::{HSTRING, w};

/// The badge's size in pixels; Windows shrinks it to the taskbar's overlay size.
const SIZE: i32 = 32;

/// The badge's red (Windows' own, as in its notification badges).
pub const RED: (u8, u8, u8) = (0xc4, 0x2b, 0x1c);

thread_local! {
    static TASKBAR: RefCell<Option<ITaskbarList3>> = const { RefCell::new(None) };
    /// The count shown now, so the badge is drawn again only when it changes.
    static SHOWN: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Shows `count` on the taskbar button, or nothing for zero. On the main thread.
pub fn set_badge(count: u32) {
    if SHOWN.get() == Some(count) {
        return;
    }
    let Some(window) = main_window() else {
        return;
    };
    let Some(taskbar) = taskbar() else {
        return;
    };
    // SAFETY: the main window's handle, a live taskbar object, and an icon destroyed once
    // the taskbar has copied it.
    let shown = unsafe {
        if count == 0 {
            taskbar.SetOverlayIcon(window, HICON::default(), &HSTRING::new())
        } else {
            let Some(icon) = badge(&label(count)) else {
                return;
            };
            let said = taskbar.SetOverlayIcon(
                window,
                icon,
                &HSTRING::from(t!("system-taskbar-unread", n = count).as_ref()),
            );
            let _ = DestroyIcon(icon);
            said
        }
    };
    // Until the taskbar button exists the call fails; the next change tries again.
    if shown.is_ok() {
        SHOWN.set(Some(count));
    }
}

/// The text on the badge: up to 99, then 99+.
pub fn label(count: u32) -> String {
    if count > 99 {
        "99+".into()
    } else {
        count.to_string()
    }
}

fn taskbar() -> Option<ITaskbarList3> {
    TASKBAR.with(|taskbar| {
        if taskbar.borrow().is_none() {
            // SAFETY: COM is set up on the main thread by GPUI; the object is kept.
            let made: Option<ITaskbarList3> = unsafe {
                CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                    .ok()
                    .filter(|list: &ITaskbarList3| list.HrInit().is_ok())
            };
            *taskbar.borrow_mut() = made;
        }
        taskbar.borrow().clone()
    })
}

/// Nimbra's main window (GPUI's class, titled Nimbra), in this process.
fn main_window() -> Option<HWND> {
    // SAFETY: plain Win32 lookups.
    unsafe {
        let window = FindWindowW(w!("Zed::Window"), w!("Nimbra")).ok()?;
        let mut process = 0u32;
        GetWindowThreadProcessId(window, Some(&mut process));
        (process == GetCurrentProcessId()).then_some(window)
    }
}

/// Draws the badge: a red circle with `text` in white, its edges smoothed.
fn badge(text: &str) -> Option<HICON> {
    let font = match text.chars().count() {
        1 => 24,
        2 => 20,
        _ => 15,
    };
    let area = RECT {
        left: 0,
        top: 0,
        right: SIZE,
        bottom: SIZE,
    };
    let words = text_coverage(text, SIZE, font, area)?;
    let center = (SIZE as f32 - 1.) / 2.;
    let radius = SIZE as f32 / 2.;
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let i = (y * SIZE + x) as usize;
            let distance = ((x as f32 - center).powi(2) + (y as f32 - center).powi(2)).sqrt();
            let circle = (radius - distance + 0.5).clamp(0., 1.);
            let ink = f32::from(words[i]) / 255. * circle;
            let mix = |red: u8| (f32::from(red) * (1. - ink) + 255. * ink).round() as u8;
            // BGRA, not premultiplied.
            pixels[i * 4] = mix(RED.2);
            pixels[i * 4 + 1] = mix(RED.1);
            pixels[i * 4 + 2] = mix(RED.0);
            pixels[i * 4 + 3] = (circle * 255.).round() as u8;
        }
    }
    icon_of(&pixels, SIZE)
}

/// An icon of `pixels`, `size` wide and high: BGRA, not premultiplied, from the top. The
/// caller's to destroy.
pub fn icon_of(pixels: &[u8], size: i32) -> Option<HICON> {
    if pixels.len() != (size * size * 4) as usize {
        return None;
    }
    // SAFETY: a DIB section of our own, written then handed to the icon, which copies it;
    // both bitmaps are deleted after.
    unsafe {
        let (color, bits) = dib(size)?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits, pixels.len());
        let mask = CreateBitmap(size, size, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

/// How much of each pixel the text covers (0 to 255), drawn by Windows in white on black
/// in the middle of `area`, `font` pixels high, on a square of `size`.
pub fn text_coverage(text: &str, size: i32, font: i32, mut area: RECT) -> Option<Vec<u8>> {
    // SAFETY: a memory DC with our bitmap and font selected, all deleted before returning;
    // the bitmap's bits are read after GdiFlush.
    unsafe {
        let (bitmap, bits) = dib(size)?;
        let dc = CreateCompatibleDC(None);
        let old_bitmap = SelectObject(dc, bitmap.into());
        let font = CreateFontW(
            -font,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe UI"),
        );
        let old_font = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, COLORREF(0x00ff_ffff));
        let mut text: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(
            dc,
            &mut text,
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let _ = GdiFlush();
        let pixels = std::slice::from_raw_parts(bits, (size * size * 4) as usize);
        // The green channel: grey anti-aliasing is the same in all three.
        let coverage = pixels.as_chunks::<4>().0.iter().map(|p| p[1]).collect();
        SelectObject(dc, old_font);
        SelectObject(dc, old_bitmap);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bitmap.into());
        Some(coverage)
    }
}

/// A `size` × `size`, 32-bit, top-down bitmap, zeroed, and its pixels.
unsafe fn dib(size: i32) -> Option<(HBITMAP, *mut u8)> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    // SAFETY: a plain DIB section; Windows gives its pixels in `bits`.
    let bitmap =
        unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    (!bits.is_null()).then_some((bitmap, bits.cast()))
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn the_badge_stops_at_99() {
        assert_eq!(label(7), "7");
        assert_eq!(label(99), "99");
        assert_eq!(label(100), "99+");
    }
}

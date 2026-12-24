//! The unread count on Nimbra's tray icon (Windows): the taskbar button's red badge, drawn
//! into the icon itself, at the size the tray shows it (16 pixels at 100%), since the tray
//! has no overlay of its own.

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits,
};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO};

use crate::taskbar::{RED, icon_of, label, text_coverage};

/// `icon`, `size` pixels wide and high, with `count` on it: a new icon, the caller's to
/// destroy. None when it can't be drawn.
pub fn with_count(icon: HICON, size: i32, count: u32) -> Option<HICON> {
    let mut pixels = pixels_of(icon, size)?;
    draw(&mut pixels, size, count)?;
    icon_of(&pixels, size)
}

/// The pixels of `icon`: BGRA, not premultiplied, from the top.
fn pixels_of(icon: HICON, size: i32) -> Option<Vec<u8>> {
    let mut info = ICONINFO::default();
    // SAFETY: GetIconInfo gives two bitmaps of our own, deleted here; the buffer holds the
    // size × size pixels asked for.
    unsafe {
        GetIconInfo(icon, &mut info).ok()?;
        let mut pixels = vec![0u8; (size * size * 4) as usize];
        let mut wanted = BITMAPINFO {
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
        let dc = CreateCompatibleDC(None);
        let rows = GetDIBits(
            dc,
            info.hbmColor,
            0,
            size as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut wanted,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
        (rows == size).then_some(pixels)
    }
}

/// Draws the badge for `count` over the bottom right of `pixels`, with a thin clear edge
/// that keeps it apart from the icon.
fn draw(pixels: &mut [u8], size: i32, count: u32) -> Option<()> {
    let text = label(count);
    let part = |sixteenths: i32| (size * sixteenths + 8) / 16;
    let (width, height, font) = match text.chars().count() {
        1 => (part(11), part(11), part(11)),
        2 => (part(14), part(11), part(10)),
        _ => (size, part(10), part(8)),
    };
    let area = RECT {
        left: size - width,
        top: size - height,
        right: size,
        bottom: size,
    };
    // Digits have nothing below the line they stand on: lifted to look centred.
    let lifted = RECT {
        bottom: area.bottom - part(2),
        ..area
    };
    let words = text_coverage(&text, size, font, lifted)?;
    let radius = height as f32 / 2.;
    let middle = area.top as f32 + radius;
    let (first, last) = (area.left as f32 + radius, size as f32 - radius);
    let edge = size as f32 / 16.;
    for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i as i32 % size) as f32 + 0.5;
        let y = (i as i32 / size) as f32 + 0.5;
        // From the line between the centres of the badge's round ends.
        let distance = (x - x.clamp(first, last)).hypot(y - middle);
        let badge = (radius - distance + 0.5).clamp(0., 1.);
        let clear = (radius + edge - distance + 0.5).clamp(0., 1.);
        let ink = f32::from(words[i]) / 255.;
        let under = f32::from(pixel[3]) / 255. * (1. - clear);
        let alpha = badge + under * (1. - badge);
        if alpha > 0. {
            for (channel, red) in pixel.iter_mut().zip([RED.2, RED.1, RED.0]) {
                let over = f32::from(red) * (1. - ink) + 255. * ink;
                let mixed = over * badge + f32::from(*channel) * under * (1. - badge);
                *channel = (mixed / alpha).round() as u8;
            }
        }
        pixel[3] = (alpha * 255.).round() as u8;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plain blue icon with `count` drawn on it.
    fn drawn(size: i32, count: u32) -> Vec<[u8; 4]> {
        let mut pixels = [255, 0, 0, 255].repeat((size * size) as usize);
        draw(&mut pixels, size, count).expect("the badge is drawn");
        pixels.as_chunks::<4>().0.to_vec()
    }

    #[test]
    fn the_badge_covers_the_corner_and_leaves_the_icon_showing() {
        // The tray's sizes at 100%, 125%, 150% and 200%.
        for size in [16, 20, 24, 32] {
            for count in [1, 42, 100] {
                let pixels = drawn(size, count);
                let is = |test: fn(&[u8; 4]) -> bool| pixels.iter().any(test);
                assert_eq!(pixels[0], [255, 0, 0, 255], "{size} px, {count}: the icon");
                assert!(
                    is(|p| *p == [RED.2, RED.1, RED.0, 255]),
                    "{size} px, {count}: the red"
                );
                assert!(
                    is(|p| p[1] > 200 && p[2] > 200 && p[3] == 255),
                    "{size} px, {count}: the number"
                );
            }
        }
    }

    #[test]
    fn each_count_reads_differently_up_to_99() {
        assert_ne!(drawn(16, 1), drawn(16, 2));
        assert_ne!(drawn(16, 9), drawn(16, 10));
        assert_ne!(drawn(16, 99), drawn(16, 100));
        assert_eq!(drawn(16, 100), drawn(16, 2000));
    }
}

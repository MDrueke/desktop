//! The sidebar's glass on Windows (`wallpaper.rs` says what it is on a Mac): the desktop
//! picture, blurred, drawn by the app itself in the sidebar, where the picture is on screen.
//!
//! The window stays opaque: Windows' own materials need DirectComposition, which Nimbra
//! turns off for WebView2, and Acrylic turns solid once another app is in front. So the
//! sidebar keeps its solid colour (`theme::sidebar_alpha`), and the picture is laid over it
//! at `SHOWS`, which comes out as the Mac's sidebar over its picture does.
//!
//! Each monitor's picture is read and blurred once, small, off the main thread (`reload`);
//! again when the picture (`watch`) or the monitors (`display_windows`) change. What is
//! behind the sidebar is cut out of it as the sidebar is drawn (`cut`), some thousand pixels,
//! which follows the window as it moves. Without a picture the sidebar is solid.

#![cfg_attr(not(target_os = "windows"), allow(dead_code))]

use image::{Rgba, RgbaImage, imageops};

/// How much of the picture shows: what the Mac's sidebar, at 88%, leaves of it.
const SHOWS: f32 = 0.12;
/// How much the picture is blurred, in points, as on a Mac.
const BLUR: f32 = 40.;
/// The longest side of a monitor's blurred picture, and its size to the monitor's at most.
const MAX_SIDE: f32 = 512.;
const MAX_SCALE: f32 = 0.25;
/// Screen pixels to one of a cut's: the blur hides more detail than that.
const CUT: f32 = 8.;

/// A place on the desktop, in its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Area {
    fn middle(self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }

    /// How far `(x, y)` is from it, squared; 0 inside.
    fn distance(self, (x, y): (f32, f32)) -> f32 {
        let dx = (self.x - x).max(x - self.x - self.w).max(0.);
        let dy = (self.y - y).max(y - self.y - self.h).max(0.);
        dx * dx + dy * dy
    }
}

/// How Windows lays the picture on a monitor (Personalization › Background).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Position {
    Center,
    Tile,
    Stretch,
    Fit,
    Fill,
    Span,
}

/// Where a picture of `size` goes for `fit`, from the top left of `monitor`. `desktop` is
/// every monitor together, which a spanned picture covers.
fn placed(fit: Position, size: (f32, f32), monitor: Area, desktop: Area) -> Area {
    let (w, h) = size;
    let scaled = |on: Area, scale: f32| Area {
        x: on.x - monitor.x + (on.w - w * scale) / 2.,
        y: on.y - monitor.y + (on.h - h * scale) / 2.,
        w: w * scale,
        h: h * scale,
    };
    let cover = |on: Area| scaled(on, (on.w / w).max(on.h / h));
    match fit {
        Position::Center => scaled(monitor, 1.),
        Position::Tile => Area { x: 0., y: 0., w, h },
        Position::Stretch => Area {
            x: 0.,
            y: 0.,
            w: monitor.w,
            h: monitor.h,
        },
        Position::Fit => scaled(monitor, (monitor.w / w).min(monitor.h / h)),
        Position::Fill => cover(monitor),
        Position::Span => cover(desktop),
    }
}

/// How much of the picture to lay over a fade that hides `covered` of the rows with the
/// sidebar's plain colour, so that a bare stretch comes out as it was.
fn over_fade(covered: f32) -> f32 {
    SHOWS * covered / (1. - SHOWS * (1. - covered))
}

/// `monitor` as Windows draws it, small and blurred: `picture` laid on `color`. `dpi` is the
/// monitor's scale.
fn blurred(
    picture: Option<&RgbaImage>,
    color: [u8; 3],
    fit: Position,
    monitor: Area,
    desktop: Area,
    dpi: f32,
) -> RgbaImage {
    let scale = (MAX_SIDE / monitor.w.max(monitor.h)).min(MAX_SCALE);
    let side = |length: f32| ((length * scale).round() as u32).max(1);
    let (width, height) = (side(monitor.w), side(monitor.h));
    let [r, g, b] = color;
    let mut small = RgbaImage::from_pixel(width, height, Rgba([r, g, b, 255]));
    let Some(picture) = picture.filter(|p| p.width() > 0 && p.height() > 0) else {
        return small;
    };
    let size = (picture.width() as f32, picture.height() as f32);
    let at = placed(fit, size, monitor, desktop);
    if fit == Position::Tile {
        let tile = imageops::thumbnail(picture, side(size.0), side(size.1));
        for (x, y, pixel) in small.enumerate_pixels_mut() {
            image::Pixel::blend(pixel, tile.get_pixel(x % tile.width(), y % tile.height()));
        }
    } else {
        // Only what is on the monitor, so a very wide picture is not made whole.
        let (left, top) = (at.x.max(0.), at.y.max(0.));
        let (right, bottom) = ((at.x + at.w).min(monitor.w), (at.y + at.h).min(monitor.h));
        if right <= left || bottom <= top {
            return small;
        }
        let across = |from: f32| ((from - at.x) / at.w * size.0).round() as u32;
        let down = |from: f32| ((from - at.y) / at.h * size.1).round() as u32;
        let (x, y) = (
            across(left).min(picture.width() - 1),
            down(top).min(picture.height() - 1),
        );
        let part = imageops::crop_imm(
            picture,
            x,
            y,
            across(right).saturating_sub(x).max(1),
            down(bottom).saturating_sub(y).max(1),
        );
        let part = imageops::thumbnail(&*part, side(right - left), side(bottom - top));
        imageops::overlay(
            &mut small,
            &part,
            (left * scale).round() as i64,
            (top * scale).round() as i64,
        );
    }
    imageops::blur(&small, BLUR * dpi * scale)
}

/// What `monitor`'s blurred picture (`small`) has at `area`, in `width` by `height` pixels as
/// GPUI takes them (BGRA), each row as opaque as `opacity` says. Read between the pixels, so
/// it does not step as the window moves; past the monitor's edge, as at the edge.
fn cut(
    small: &RgbaImage,
    monitor: Area,
    area: Area,
    (width, height): (u32, u32),
    opacity: impl Fn(u32) -> f32,
) -> RgbaImage {
    // Which two pixels a place is between, and how far to the second.
    let between = |at: f32, from: f32, length: f32, pixels: u32| {
        let last = (pixels - 1) as f32;
        let at = ((at - from) / length * pixels as f32 - 0.5).clamp(0., last);
        let first = at.floor();
        (first as u32, (first + 1.).min(last) as u32, at - first)
    };
    RgbaImage::from_fn(width, height, |x, y| {
        let place =
            |i: u32, n: u32, from: f32, length: f32| from + (i as f32 + 0.5) / n as f32 * length;
        let (x0, x1, fx) = between(
            place(x, width, area.x, area.w),
            monitor.x,
            monitor.w,
            small.width(),
        );
        let (y0, y1, fy) = between(
            place(y, height, area.y, area.h),
            monitor.y,
            monitor.h,
            small.height(),
        );
        let channel = |c: usize| {
            let at = |x, y| f32::from(small.get_pixel(x, y)[c]);
            let top = at(x0, y0) * (1. - fx) + at(x1, y0) * fx;
            let bottom = at(x0, y1) * (1. - fx) + at(x1, y1) * fx;
            (top * (1. - fy) + bottom * fy).round() as u8
        };
        let alpha = (opacity(y).clamp(0., 1.) * 255.).round() as u8;
        Rgba([channel(2), channel(1), channel(0), alpha])
    })
}

#[cfg(target_os = "windows")]
pub use system::{fade, reload, sidebar};

#[cfg(target_os = "windows")]
mod system {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Duration;

    use gpui::{
        Bounds, Corners, IntoElement, Pixels, ScrollHandle, Styled, canvas, point, px, size,
    };
    use image::RgbaImage;
    use windows::Win32::Foundation::{COLORREF, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        ClientToScreen, MONITOR_DEFAULTTONEAREST, MonitorFromRect,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    };
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RegNotifyChangeKeyValue,
        RegOpenKeyExW,
    };
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows::Win32::UI::Shell::{
        DWPOS_CENTER, DWPOS_FIT, DWPOS_SPAN, DWPOS_STRETCH, DWPOS_TILE, DesktopWallpaper,
        IDesktopWallpaper,
    };
    use windows::core::{PCWSTR, PWSTR, w};

    use super::{Area, CUT, Position, SHOWS, blurred, cut, over_fade};
    use crate::erase::Edge;
    use crate::integration::{Event, colorref_to_rgb, post};

    /// Changes come several at a time, and before Windows has the new picture in place.
    const SETTLE: Duration = Duration::from_millis(300);

    struct Monitor {
        area: Area,
        small: RgbaImage,
    }

    /// The pictures as last read, and which reading they are of.
    static MONITORS: Mutex<Option<(u64, Arc<Vec<Monitor>>)>> = Mutex::new(None);
    /// The newest reading asked for; 0 before the first.
    static ASKED: AtomicU64 = AtomicU64::new(0);

    /// The parts of the sidebar with a cut of their own.
    #[derive(Clone, Copy)]
    enum Part {
        Whole,
        Top,
        Bottom,
    }

    /// What a cut was made of: the same again needs no new one.
    #[derive(PartialEq)]
    struct Of {
        reading: u64,
        area: Area,
        strength: f32,
    }

    type Cut = (Of, Arc<gpui::RenderImage>);

    thread_local! {
        /// The cut last drawn for each `Part`. The main window's: only it has the sidebar.
        static CUTS: RefCell<[Option<Cut>; 3]> =
            const { RefCell::new([None, None, None]) };
    }

    /// Reads the desktop pictures again, off the main thread, then `Event::Wallpaper`.
    /// Nothing before the sidebar first asked for them.
    pub fn reload() {
        if ASKED.load(Ordering::Relaxed) != 0 {
            read(SETTLE);
        }
    }

    /// Reads them again whenever the user's `Control Panel` settings change, the picture
    /// (`Desktop`) and the plain colour (`Colors`) among them. Windows broadcasts nothing for
    /// a picture picked in Settings, or a slideshow's next one, but always writes it there.
    fn watch() {
        std::thread::Builder::new()
            .name("nimbra-wallpaper-watch".into())
            .spawn(|| {
                let mut key = HKEY::default();
                // SAFETY: a constant path, and a key the call fills in, kept for the life of
                // the app. The wait blocks this thread, which has nothing else to do.
                unsafe {
                    let path = w!("Control Panel");
                    let open = RegOpenKeyExW(HKEY_CURRENT_USER, path, None, KEY_NOTIFY, &mut key);
                    if open.is_err() {
                        return;
                    }
                    let what = REG_NOTIFY_CHANGE_LAST_SET;
                    while RegNotifyChangeKeyValue(key, true, what, None, false).is_ok() {
                        reload();
                    }
                }
            })
            .ok();
    }

    fn read(after: Duration) {
        let reading = ASKED.fetch_add(1, Ordering::Relaxed) + 1;
        let newest = move || ASKED.load(Ordering::Relaxed) == reading;
        std::thread::Builder::new()
            .name("nimbra-wallpaper".into())
            .spawn(move || {
                std::thread::sleep(after);
                if !newest() {
                    return;
                }
                let monitors = monitors().unwrap_or_else(|error| {
                    log::warn!("the desktop picture can't be read: {error}");
                    Vec::new()
                });
                {
                    let mut known = MONITORS.lock().unwrap_or_else(PoisonError::into_inner);
                    if !newest() {
                        return;
                    }
                    *known = Some((reading, Arc::new(monitors)));
                }
                post(Event::Wallpaper);
            })
            .ok();
    }

    /// The desktop picture over the sidebar's colour, its first child, `inset` from its top
    /// (`SidebarPlace::inset`) and with its corners, both in design points.
    pub fn sidebar(inset: f32, radius: f32) -> Option<impl IntoElement> {
        (!crate::display_prefs::opaque_sidebar()).then(|| {
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let radius = radius * crate::ui::zoom();
                    paint(Part::Whole, bounds, radius, 1., |_| SHOWS, window);
                },
            )
            .absolute()
            .top(crate::ui::dp(inset))
            .bottom_0()
            .left_0()
            // Under its border too, which is clear while it floats.
            .right(px(-1.))
        })
    }

    /// The desktop picture over the sidebar's fade at `edge` (`erase::fade_at`, with the same
    /// `height`, `clear` and `scroll`): the fade lays the sidebar's plain colour over its rows.
    pub fn fade(
        edge: Edge,
        height: f32,
        clear: f32,
        scroll: ScrollHandle,
    ) -> Option<impl IntoElement> {
        (!crate::display_prefs::opaque_sidebar()).then(|| {
            let fade = canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let strength =
                        crate::erase::strength(edge, scroll.offset(), scroll.max_offset(), clear);
                    if strength == 0. {
                        return;
                    }
                    let (part, top) = match edge {
                        Edge::Bottom => (Part::Bottom, false),
                        _ => (Part::Top, true),
                    };
                    let covered = move |down: f32| {
                        let from_edge = if top { down } else { 1. - down };
                        over_fade(strength * crate::erase::covered(from_edge))
                    };
                    paint(part, bounds, 0., strength, covered, window);
                },
            )
            .absolute()
            .left_0()
            .right_0()
            .h(px(height));
            match edge {
                Edge::Bottom => fade.bottom_0(),
                _ => fade.top_0(),
            }
        })
    }

    /// Paints what is behind `bounds`, as opaque as `opacity` says (0 to 1 down the bounds,
    /// the same for the same `strength`).
    fn paint(
        part: Part,
        bounds: Bounds<Pixels>,
        radius: f32,
        strength: f32,
        opacity: impl Fn(f32) -> f32,
        window: &mut gpui::Window,
    ) {
        if ASKED.load(Ordering::Relaxed) == 0 {
            read(Duration::ZERO);
            watch();
        }
        let known = MONITORS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some((reading, monitors)) = known else {
            return;
        };
        let Some(area) = on_screen(bounds, window) else {
            return;
        };
        let middle = area.middle();
        let Some(monitor) = monitors
            .iter()
            .min_by(|a, b| a.area.distance(middle).total_cmp(&b.area.distance(middle)))
        else {
            return;
        };
        let of = Of {
            reading,
            area,
            strength,
        };
        let slot = part as usize;
        let known = CUTS.with_borrow(|cuts| {
            cuts[slot]
                .as_ref()
                .filter(|(made_of, _)| *made_of == of)
                .map(|(_, image)| image.clone())
        });
        let across = (area.w / CUT).ceil().max(1.);
        // A fade is short, and as smooth as its rows are many.
        let down = match part {
            Part::Whole => area.h / CUT,
            Part::Top | Part::Bottom => area.h,
        };
        let down = down.ceil().max(1.);
        let image = known.unwrap_or_else(|| {
            // One more all round: GPUI keeps pictures side by side, and drawn larger, one's
            // edge would mix with its neighbour's.
            let (w, h) = (area.w / across, area.h / down);
            let wider = Area {
                x: area.x - w,
                y: area.y - h,
                w: area.w + 2. * w,
                h: area.h + 2. * h,
            };
            let size = (across as u32 + 2, down as u32 + 2);
            let pixels = cut(&monitor.small, monitor.area, wider, size, |row| {
                opacity((row as f32 - 0.5) / down)
            });
            let image = Arc::new(gpui::RenderImage::new([image::Frame::new(pixels)]));
            let old = CUTS.with_borrow_mut(|cuts| cuts[slot].replace((of, image.clone())));
            if let Some((_, old)) = old {
                window.drop_image(old).ok();
            }
            image
        });
        let corners = Corners::all(px(radius));
        let (w, h) = (bounds.size.width / across, bounds.size.height / down);
        let whole = Bounds::new(
            point(bounds.left() - w, bounds.top() - h),
            size(bounds.size.width + w * 2., bounds.size.height + h * 2.),
        );
        window
            .paint_image(bounds, whole, corners, image, 0, false)
            .ok();
    }

    /// Where `bounds` of the window is on the desktop now, asked of Windows: GPUI's own
    /// place for the window is in points of its monitor.
    fn on_screen(bounds: Bounds<Pixels>, window: &gpui::Window) -> Option<Area> {
        let hwnd = crate::popup::hwnd(window)?;
        let mut origin = POINT::default();
        // SAFETY: this window's live handle, on its thread, and a POINT the call fills in.
        if !unsafe { ClientToScreen(hwnd, &mut origin) }.as_bool() {
            return None;
        }
        let scale = window.scale_factor();
        let area = Area {
            x: origin.x as f32 + f32::from(bounds.left()) * scale,
            y: origin.y as f32 + f32::from(bounds.top()) * scale,
            w: f32::from(bounds.size.width) * scale,
            h: f32::from(bounds.size.height) * scale,
        };
        (area.w > 0. && area.h > 0.).then_some(area)
    }

    /// Every monitor with its picture blurred. Blocking: a thread of its own.
    fn monitors() -> windows::core::Result<Vec<Monitor>> {
        struct Com;
        impl Drop for Com {
            fn drop(&mut self) {
                // SAFETY: matches the CoInitializeEx below, on the same thread.
                unsafe { CoUninitialize() };
            }
        }
        // SAFETY: this thread is ours and has no COM yet; every interface made here is
        // released before `_com` is dropped.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        let _com = Com;
        // SAFETY: COM is on, and the strings passed live through each call.
        unsafe {
            let desktop: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)?;
            let position = desktop.GetPosition()?;
            let fit = if position == DWPOS_CENTER {
                Position::Center
            } else if position == DWPOS_TILE {
                Position::Tile
            } else if position == DWPOS_STRETCH {
                Position::Stretch
            } else if position == DWPOS_FIT {
                Position::Fit
            } else if position == DWPOS_SPAN {
                Position::Span
            } else {
                Position::Fill
            };
            let COLORREF(color) = desktop.GetBackgroundColor()?;
            let [_, r, g, b] = colorref_to_rgb(color).to_be_bytes();
            let mut found = Vec::new();
            for index in 0..desktop.GetMonitorDevicePathCount()? {
                let Ok(id) = desktop.GetMonitorDevicePathAt(index) else {
                    continue;
                };
                let id = take(id);
                // One unplugged since is still counted, with no place.
                let Ok(rect) = desktop.GetMonitorRECT(PCWSTR(id.as_ptr())) else {
                    continue;
                };
                let area = Area {
                    x: rect.left as f32,
                    y: rect.top as f32,
                    w: (rect.right - rect.left) as f32,
                    h: (rect.bottom - rect.top) as f32,
                };
                if area.w <= 0. || area.h <= 0. {
                    continue;
                }
                // Empty where the background is a plain colour.
                let path = desktop
                    .GetWallpaper(PCWSTR(id.as_ptr()))
                    .map(|path| take(path))
                    .unwrap_or_default();
                let path = String::from_utf16_lossy(path.strip_suffix(&[0]).unwrap_or(&path));
                found.push((area, dpi(rect), path));
            }
            let left = found.iter().map(|m| m.0.x).fold(f32::MAX, f32::min);
            let top = found.iter().map(|m| m.0.y).fold(f32::MAX, f32::min);
            let right = found.iter().map(|m| m.0.x + m.0.w).fold(f32::MIN, f32::max);
            let bottom = found.iter().map(|m| m.0.y + m.0.h).fold(f32::MIN, f32::max);
            let whole = Area {
                x: left,
                y: top,
                w: right - left,
                h: bottom - top,
            };
            // Most often one picture on all of them, kept only while they are made.
            let mut last: Option<(String, Option<RgbaImage>)> = None;
            let mut monitors = Vec::new();
            for (area, dpi, path) in found {
                if last.as_ref().is_none_or(|(known, _)| *known != path) {
                    drop(last.take());
                    last = Some((path.clone(), open(&path)));
                }
                let picture = last.as_ref().and_then(|(_, picture)| picture.as_ref());
                // A picture that can't be read is not a plain background: solid there.
                if picture.is_none() && !path.is_empty() {
                    continue;
                }
                monitors.push(Monitor {
                    area,
                    small: blurred(picture, [r, g, b], fit, area, whole, dpi),
                });
            }
            Ok(monitors)
        }
    }

    /// The picture at `path`, or, in a format Nimbra doesn't read (HEIC, BMP), the copy
    /// Windows makes of the one it shows.
    fn open(path: &str) -> Option<RgbaImage> {
        if path.is_empty() {
            return None;
        }
        let read = |path: &std::path::Path| {
            let reader = image::ImageReader::open(path).ok()?;
            let picture = reader.with_guessed_format().ok()?.decode().ok()?;
            Some(picture.into_rgba8())
        };
        read(std::path::Path::new(path)).or_else(|| {
            let themes = std::path::PathBuf::from(std::env::var_os("APPDATA")?);
            read(&themes.join(r"Microsoft\Windows\Themes\TranscodedWallpaper"))
        })
    }

    /// A monitor's scale (1 at 96 dots an inch).
    fn dpi(rect: RECT) -> f32 {
        let (mut x, mut y) = (96, 96);
        // SAFETY: a RECT and two numbers that live through the calls.
        unsafe {
            let monitor = MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y).ok();
        }
        x as f32 / 96.
    }

    /// A string COM gave, copied with its NUL, and freed.
    ///
    /// # Safety
    /// A NUL-terminated string from COM's allocator, not used after.
    unsafe fn take(text: PWSTR) -> Vec<u16> {
        if text.is_null() {
            return vec![0];
        }
        // SAFETY: as the caller promises.
        unsafe {
            let mut copy = text.as_wide().to_vec();
            copy.push(0);
            CoTaskMemFree(Some(text.0 as *const _));
            copy
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: Area = Area {
        x: 1920.,
        y: 0.,
        w: 1600.,
        h: 800.,
    };
    const DESKTOP: Area = Area {
        x: 0.,
        y: 0.,
        w: 3520.,
        h: 1080.,
    };

    fn area(x: f32, y: f32, w: f32, h: f32) -> Area {
        Area { x, y, w, h }
    }

    #[test]
    fn a_picture_goes_where_windows_puts_it() {
        let at = |fit| placed(fit, (400., 400.), MONITOR, DESKTOP);
        assert_eq!(at(Position::Center), area(600., 200., 400., 400.));
        assert_eq!(at(Position::Stretch), area(0., 0., 1600., 800.));
        assert_eq!(at(Position::Fit), area(400., 0., 800., 800.));
        assert_eq!(at(Position::Fill), area(0., -400., 1600., 1600.));
        // Over both monitors, from the first one's left edge.
        assert_eq!(at(Position::Span), area(-1920., -1220., 3520., 3520.));
    }

    #[test]
    fn a_blurred_picture_is_small_and_keeps_its_sides() {
        // Red on the left half, blue on the right.
        let picture = RgbaImage::from_fn(1600, 800, |x, _| {
            if x < 800 {
                Rgba([255, 0, 0, 255])
            } else {
                Rgba([0, 0, 255, 255])
            }
        });
        let small = blurred(Some(&picture), [0; 3], Position::Fill, MONITOR, DESKTOP, 1.);
        assert_eq!(small.dimensions(), (400, 200));
        assert!(small.get_pixel(2, 100)[0] > 250);
        assert!(small.get_pixel(397, 100)[2] > 250);
        let middle = small.get_pixel(200, 100);
        assert!(middle[0].abs_diff(middle[2]) < 20, "{middle:?}");
    }

    #[test]
    fn a_fade_leaves_the_bare_sidebar_as_it_was() {
        // A white picture over a black sidebar: what shows is the share of the picture.
        for step in 0..=20 {
            let covered = step as f32 / 20.;
            let left = SHOWS * (1. - covered);
            let laid = over_fade(covered);
            assert!((left * (1. - laid) + laid - SHOWS).abs() < 1e-5);
        }
    }

    #[test]
    fn a_plain_background_is_its_colour() {
        let small = blurred(None, [10, 20, 30], Position::Fill, MONITOR, DESKTOP, 1.);
        assert!(small.pixels().all(|p| *p == Rgba([10, 20, 30, 255])));
    }

    #[test]
    fn every_fit_takes_a_picture_of_any_shape() {
        for fit in [
            Position::Center,
            Position::Tile,
            Position::Stretch,
            Position::Fit,
            Position::Fill,
            Position::Span,
        ] {
            for (w, h) in [(1, 1), (3000, 1), (1, 3000), (700, 500)] {
                let picture = RgbaImage::from_pixel(w, h, Rgba([9, 9, 9, 255]));
                let small = blurred(Some(&picture), [0; 3], fit, MONITOR, DESKTOP, 1.5);
                assert_eq!(small.dimensions(), (400, 200), "{fit:?} {w}x{h}");
            }
        }
    }

    #[test]
    fn a_cut_is_what_is_behind_it_for_gpui() {
        let small = RgbaImage::from_fn(400, 200, |x, _| {
            Rgba([if x < 200 { 200 } else { 0 }, 50, 100, 255])
        });
        let left = area(1920., 0., 240., 800.);
        let pixels = cut(&small, MONITOR, left, (30, 100), |row| row as f32 / 99.);
        // Blue first, and as opaque as its row.
        assert_eq!(*pixels.get_pixel(0, 0), Rgba([100, 50, 200, 0]));
        assert_eq!(*pixels.get_pixel(29, 99), Rgba([100, 50, 200, 255]));
        let right = area(3000., 0., 240., 800.);
        let pixels = cut(&small, MONITOR, right, (30, 100), |_| 1.);
        assert_eq!(*pixels.get_pixel(5, 5), Rgba([100, 50, 0, 255]));
        // Past the monitor's edges, as at the edge.
        let off = area(0., -900., 240., 800.);
        let pixels = cut(&small, MONITOR, off, (30, 100), |_| 1.);
        assert_eq!(*pixels.get_pixel(5, 5), Rgba([100, 50, 200, 255]));
    }

    #[test]
    fn the_nearest_monitor_is_the_one_a_place_is_in() {
        assert_eq!(MONITOR.distance((2000., 100.)), 0.);
        assert_eq!(MONITOR.distance((1910., 100.)), 100.);
    }
}

//! Small stateless building blocks shared by every pane.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    AnimationExt, BoxShadow, Div, FontWeight, Hsla, Pixels, Rems, SharedString, Stateful, Svg,
    Window, WindowId, div, point, prelude::*, px, rems, svg,
};

// ------------------------------------------------------------------ interface zoom
//
// The interface is laid out in design points: its size at 100%. Every window draws them
// through GPUI's rem (`apply_zoom` sets it to 16 design points at the zoom), so sizes made
// with `dp` grow and shrink with Settings › Appearance › Interface size. What arrives from
// the screen (pointer positions, measured bounds) is in screen points: `from_screen` turns
// it into design points, and `to_screen` turns design points into what takes only screen
// points (window sizes, scroll offsets, shadows).

/// The interface's scale, as `f32` bits (1.0 until the settings say otherwise).
static ZOOM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);

#[cfg(test)]
thread_local! {
    /// Tests: each test's own zoom (they run side by side, and one drawing at 200% must not
    /// change the sizes another checks).
    static TEST_ZOOM: std::cell::Cell<f32> = const { std::cell::Cell::new(1.) };
}

/// The interface's scale (1 is its own size).
pub fn zoom() -> f32 {
    #[cfg(test)]
    if cfg!(test) {
        return TEST_ZOOM.with(std::cell::Cell::get);
    }
    f32::from_bits(ZOOM.load(std::sync::atomic::Ordering::Relaxed))
}

/// Sets the scale every window draws at from its next frame.
pub fn set_zoom(zoom: f32) {
    #[cfg(test)]
    TEST_ZOOM.with(|z| z.set(zoom));
    ZOOM.store(zoom.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// The main window's smallest size, in design points: narrow enough for half of a
/// 1920-wide screen (tiling, split view), with the sidebar and the list at their widths and
/// the reading pane taking what is left. In screen points it grows with the zoom, up to
/// what the screen has room for (`min_window_size`): below it the panes give way
/// (`list::Narrow`), as they do for tiling window managers on Linux.
pub const MIN_WINDOW: (f32, f32) = (900., 720.);

/// The interface sizes on offer, in percent (Settings › Appearance › Interface size). All of
/// them on every screen: past what the main window fits at, its panes give way. 200% is the
/// app's own: core's `ZOOM_STEPS` stop at 175%, and an older version reads 200 as 175.
pub const ZOOM_STEPS: [u16; 7] = [90, 100, 110, 125, 150, 175, 200];

/// The least and the most the interface is drawn at, the system's text size included: the
/// smallest interface size, and three times its own size.
const ZOOM_RANGE: (f32, f32) = (0.9, 3.);

/// The interface size saved (`Settings::interface_zoom`) as one of `ZOOM_STEPS`: the nearest,
/// so a value edited by hand can't draw it at a size it was never laid out for.
pub fn interface_size(saved: u16) -> u16 {
    ZOOM_STEPS
        .into_iter()
        .min_by_key(|step| step.abs_diff(saved))
        .unwrap_or(100)
}

/// The zoom the interface is drawn at: the interface size times the system's text size
/// (both in percent), within `ZOOM_RANGE`.
pub fn zoom_for(size: u16, text_scale: u16) -> f32 {
    let zoom = f32::from(interface_size(size)) / 100. * f32::from(text_scale) / 100.;
    zoom.clamp(ZOOM_RANGE.0, ZOOM_RANGE.1)
}

/// Draws every window at the interface size saved, times the system's text size while it
/// is followed (`display_prefs::text_scale`), from their next frame. Whether it changed.
pub fn apply_interface_size(saved: u16) -> bool {
    let zoom = zoom_for(saved, crate::display_prefs::text_scale());
    let changed = zoom != self::zoom();
    set_zoom(zoom);
    changed
}

/// A window's smallest size in screen points: `design` (its smallest in design points) at
/// `zoom`, but never more than `room` (the screen's, when known), so a large interface
/// size never asks for a window larger than the screen.
pub fn min_window_size(
    design: (f32, f32),
    zoom: f32,
    room: Option<gpui::Size<Pixels>>,
) -> gpui::Size<Pixels> {
    let wanted = gpui::size(px(design.0 * zoom), px(design.1 * zoom));
    match room {
        Some(room) => gpui::size(wanted.width.min(room.width), wanted.height.min(room.height)),
        None => wanted,
    }
}

/// A window's size in screen points for `design` (in design points) at the zoom, no larger
/// than the main window's screen has room for: what a window opens at, and its smallest.
pub fn window_size(design: (f32, f32), cx: &gpui::App) -> gpui::Size<Pixels> {
    min_window_size(design, zoom(), main_screen_room(cx))
}

thread_local! {
    /// The display the main window was last drawn on (`note_main_display`).
    static MAIN_DISPLAY: std::cell::Cell<Option<gpui::DisplayId>> =
        const { std::cell::Cell::new(None) };
}

/// Notes the display the main window is on (as it draws and moves), so the room on its
/// screen is known without asking the window, which may be busy.
pub fn note_main_display(display: Option<gpui::DisplayId>) {
    MAIN_DISPLAY.with(|d| d.set(display));
}

/// The room on the screen the main window is on (or, before it first draws, the one it
/// reopens on), in screen points.
pub fn main_screen_room(cx: &gpui::App) -> Option<gpui::Size<Pixels>> {
    let display = MAIN_DISPLAY.with(|d| d.get()).or_else(|| {
        let saved = crate::window_frame::load()?;
        cx.displays()
            .into_iter()
            .find(|d| d.uuid().is_ok_and(|id| id.to_string() == saved.display))
            .map(|d| d.id())
    });
    crate::popup::usable_size(display, cx)
}

/// A colour to pick: none first where there is an `automatic` one (a dashed ring: the
/// app's own, or a label's), then each of `label_colors::PALETTE`, the one `picked` ringed. They wrap onto
/// another line where the row is too narrow. `on_pick(color)` makes each one's click.
///
/// Each is a radio button named by its colour (as the Space sheet names them), the picked
/// one selected. The caller makes the row their group and names it:
/// `.id("label-color-swatches").role(Role::RadioGroup).aria_label(..)`.
pub fn color_swatches(
    t: &crate::theme::Theme,
    id: &'static str,
    automatic: bool,
    picked: Option<&str>,
    mut on_pick: impl FnMut(
        Option<&'static str>,
    )
        -> Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static>,
) -> Div {
    let colors = automatic.then_some((None, None)).into_iter().chain(
        nimbra_core::label_colors::PALETTE
            .iter()
            .map(|(name, color)| (Some(*color), Some(*name))),
    );
    // Their names are looked up only for a screen reader.
    let listening = crate::a11y::listening();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(dp(6.))
        .children(colors.enumerate().map(move |(n, (color, name))| {
            let selected = picked == color;
            let dot = div().size(dp(20.)).rounded_full();
            let dot = match color {
                // As it is, also in Mono: it is the colour Gmail shows.
                Some(color) => dot.when_some(crate::theme::hex_color(color), |d, c| d.bg(c)),
                None => dot.border_1().border_dashed().border_color(t.text3),
            };
            let click = on_pick(color);
            div()
                .id((id, n))
                .when(listening, |d| {
                    let name = match name {
                        Some(name) => {
                            let key = format!("spaces-color-{}", name.to_lowercase());
                            crate::i18n::lookup(&key, None)
                        }
                        None => t!("color-automatic-a11y"),
                    };
                    d.role(gpui::Role::RadioButton)
                        .aria_label(name)
                        .aria_selected(selected)
                })
                .size(dp(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .when(selected, |d| d.border_1().border_color(t.text))
                .child(dot)
                .on_click(move |event, window, cx| click(event, window, cx))
        }))
}

/// A size in design points: `n` points at 100%, scaled with the interface zoom.
pub fn dp(n: f32) -> Rems {
    rems(n / 16.)
}

/// A regular window's options: titled, its content under a transparent title bar, with
/// the traffic lights `traffic_lights` points in from its top left, moved by `title_band`.
/// Each window adds what is its own (a minimum size, a background) with `..app_window(…)`.
pub fn app_window(
    title: impl Into<SharedString>,
    bounds: gpui::WindowBounds,
    display_id: Option<gpui::DisplayId>,
    traffic_lights: f32,
) -> gpui::WindowOptions {
    gpui::WindowOptions {
        window_bounds: Some(on_wayland_at_origin(bounds)),
        display_id,
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(title.into()),
            // Off a Mac, the system's own title bar for now: GPUI leaves the minimize,
            // maximize and close buttons to the app when it is transparent.
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(gpui::point(px(traffic_lights), px(traffic_lights))),
        }),
        // Linux: the window's class, which the dock matches to Nimbra's desktop file.
        app_id: cfg!(target_os = "linux").then(|| "com.riangle.nimbra".to_string()),
        window_decorations: crate::csd::requested(),
        // Moves itself (`title_band` in its root, and its bars), not from AppKit's title
        // bar, which dragged the window from a press on a button in it too.
        app_owns_titlebar_drag: cfg!(target_os = "macos"),
        ..Default::default()
    }
}

/// The main window's background: blurred on a Mac, and on Linux while the sidebar lets the
/// desktop through (`display_prefs::opaque_sidebar`). Opaque elsewhere, where the sidebar is
/// solid (`theme::sidebar_alpha`) and nothing shows through, so the system is told no pixel of
/// it is see-through.
///
/// Windows draws the window without DirectComposition (`GPUI_DISABLE_DIRECT_COMPOSITION`,
/// for WebView2), so its content is opaque whatever this says: blurred, only the system's
/// title bar took the acrylic, and over a light desktop it turned pale under the white
/// buttons dark mode gives it, which then could not be seen.
/// How far the window server blurs what is behind the main window, under the sidebar's
/// glass (macOS): none once the sidebar is opaque (`display_prefs::opaque_sidebar`).
pub fn sidebar_blur() -> i64 {
    if crate::display_prefs::opaque_sidebar() {
        0
    } else {
        40
    }
}

pub fn main_window_background() -> gpui::WindowBackgroundAppearance {
    let glass = cfg!(target_os = "linux") && !crate::display_prefs::opaque_sidebar();
    if cfg!(target_os = "macos") || glass {
        gpui::WindowBackgroundAppearance::Blurred
    } else {
        gpui::WindowBackgroundAppearance::Opaque
    }
}

/// Under everything a window draws on Wayland: `color`, a point past its right and bottom
/// edges. At a fractional scale a window's last row or column of pixels can be half in it
/// (751 points at 1.5 are 1126.5 pixels, in a buffer of 1127), and what the window draws
/// covers only that half: the rest was the cleared buffer, a dark line along the edge (or
/// the desktop through a see-through window). Its first child, behind the rest. Nothing on
/// X11, a Mac or Windows, where a window is a whole number of pixels.
pub fn backdrop(color: Hsla) -> Option<gpui::AnyElement> {
    crate::session::wayland().then(|| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .right(px(-1.))
            .bottom(px(-1.))
            .bg(color)
            .into_any_element()
    })
}

/// On Wayland the compositor places a window, and GPUI's bounds keep the place asked for:
/// asked for at 0, 0, every window's own points are the same as its "screen" ones, so a
/// pop-up placed by its window's bounds plus a point in it lands on that point
/// (`popup::open`). Elsewhere as given.
fn on_wayland_at_origin(bounds: gpui::WindowBounds) -> gpui::WindowBounds {
    if !crate::session::wayland() {
        return bounds;
    }
    let at_origin =
        |b: gpui::Bounds<Pixels>| gpui::Bounds::new(gpui::point(px(0.), px(0.)), b.size);
    match bounds {
        gpui::WindowBounds::Windowed(b) => gpui::WindowBounds::Windowed(at_origin(b)),
        gpui::WindowBounds::Maximized(b) => gpui::WindowBounds::Maximized(at_origin(b)),
        gpui::WindowBounds::Fullscreen(b) => gpui::WindowBounds::Fullscreen(at_origin(b)),
    }
}

/// A PNG (bundled with the app, or made by it) as an image to draw.
pub fn png(bytes: &[u8]) -> std::sync::Arc<gpui::Image> {
    std::sync::Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Png,
        bytes.to_vec(),
    ))
}

/// Design points as screen points, for what takes only those.
pub fn to_screen(n: f32) -> Pixels {
    px(n * zoom())
}

/// Screen points (a pointer's position, measured bounds) as design points.
pub fn from_screen(p: Pixels) -> f32 {
    f32::from(p) / zoom()
}

/// Draws this window at the interface zoom: called first in each window's `render`.
pub fn apply_zoom(window: &mut Window) {
    window.set_rem_size(px(16. * zoom()));
    FRAMES.with_borrow_mut(|frames| {
        if let Some(drawn) = frames.get_mut(&window.window_handle().window_id()) {
            *drawn += 1;
        }
    });
}

thread_local! {
    /// How far each window asked about (`frames`) has been drawn.
    static FRAMES: RefCell<HashMap<WindowId, u64>> = RefCell::default();
}

/// A number that goes up each time this window draws (by one or more), from the first time
/// it is asked for: the same as before means nothing was drawn since.
pub fn frames(window: WindowId) -> u64 {
    FRAMES.with_borrow_mut(|frames| *frames.entry(window).or_default())
}

use crate::theme::{MONO, Theme, Tone, c, gradient};

/// Nimbra's name as its logo: Proxima Nova Bold's capitals, outlined (so the font is not
/// shipped for it), as the About page shows it.
pub fn wordmark(color: Hsla) -> Svg {
    const WIDTH: f32 = 114.;
    svg()
        .path("icons/wordmark.svg")
        .w(dp(WIDTH))
        // As the drawing's own shape.
        .h(dp(WIDTH * 85.38 / 510.21))
        .flex_none()
        .text_color(color)
}

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(dp(size))
        .flex_none()
        .text_color(color)
}

/// An icon turning round once every `period` for as long as it is shown, a spinner. GPUI
/// turns it in the frame it already has: nothing else is laid out or drawn again for it, so
/// it costs next to nothing (an animation would draw the whole window each frame).
pub fn spinning(icon: Svg, period: std::time::Duration) -> Svg {
    icon.with_timed_transformation(gpui::TimedTransformation::rotation(
        period,
        gpui::Transformation::default(),
    ))
}

/// A window's top bar with its 1pt bottom border. The 50pt above the border centre what is in
/// it on y = 25, the line of the traffic lights, with the same space above and below.
pub const TOP_BAR: f32 = 51.;

/// `TOP_BAR` in design points: the traffic lights don't zoom, so the bar they line up with
/// keeps its 51 screen points whatever the interface zoom.
pub fn top_bar() -> f32 {
    TOP_BAR / zoom()
}

pub fn mono(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .font_family(MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_size(dp(11.))
        .line_height(dp(14.))
        .text_color(color)
        .flex_none()
        .child(text.into())
}

pub fn overline(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .font_family(MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_size(dp(10.))
        .line_height(dp(12.))
        .text_color(color)
        .child(text.into())
}

pub fn meta(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(dp(12.))
        .line_height(dp(16.))
        .text_color(color)
        .child(text.into())
}

/// A search field's frame, as the main window's sidebar and Settings both draw it: its
/// height, padding, corners, fill and border. `focused` (you are in the field): its own
/// edge violet and two points thick, inward, following its shape exactly (a ring around it
/// would stand off its corners, and a shadow under it would show through its fill).
/// Otherwise `on` (a search is on, you elsewhere): the same edge, mint. The field's icon,
/// text and ✕ (`search_end`) go inside.
pub fn search_frame(t: &Theme, on: bool, focused: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(dp(8.))
        .pl(dp(10.))
        // With the edge's 1, the ✕ (`search_end`) has the same room on its right as over
        // and under it.
        .pr(dp(7.))
        .rounded(dp(9.))
        .bg(t.hover)
        .border_1()
        .map(|d| {
            let edge = if focused {
                t.focus
            } else if on {
                t.mint
            } else {
                // The light border the other edges have, not `control_edge`: the field
                // is told apart without its edge (its fill, the magnifier, the
                // placeholder and the key), which is what WCAG 1.4.11 asks.
                return d.border_color(t.border);
            };
            d.border_color(edge).shadow(vec![BoxShadow {
                inset: true,
                // From the outer edge: 2 is the border's 1 and one more inside it.
                ..shadow(edge, 0., 0., 2.)
            }])
        })
        // One height, whatever is in it or around it: the field never moves as its ✕
        // (`search_end`) or a key hint comes and goes, as typing starts, or in a column
        // that is short of room.
        .h(dp(36.))
        .flex_none()
}

/// The least a pointer target is across, in points (WCAG 2.5.8).
pub const TARGET: f32 = 24.;

/// The group a `small_target` pad names, for its drawn part's `group_hover`.
pub const TARGET_GROUP: &str = "small-target";

/// The pad of a small control drawn `drawn` points across (a ✕): `TARGET` across, centred
/// on what is drawn and invisible, taking the pointer there; negative margins keep the
/// control's place in the layout as it was. Give the pad the id, role, cursor and click,
/// and put the drawn part (`small_target_face`) inside it.
pub fn small_target(drawn: f32) -> Div {
    let pad = ((TARGET - drawn) / 2.).max(0.);
    div()
        .group(TARGET_GROUP)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(drawn.max(TARGET)))
        .m(dp(-pad))
}

/// What a `small_target` draws: `drawn` across, centred, as the control always looked. Its
/// hover look follows the pointer anywhere on the pad (`group_hover(TARGET_GROUP, …)`).
pub fn small_target_face(drawn: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(drawn))
}

/// The ✕ at the end of a search field (`search_frame`) that ends its search: the same size
/// in every search field, drawn 20 points across and taking the pointer over `TARGET`.
pub fn search_end(t: &Theme) -> Div {
    let selected = t.selected;
    small_target(20.).cursor_pointer().child(
        small_target_face(20.)
            .rounded(dp(5.))
            .group_hover(TARGET_GROUP, move |s| s.bg(selected))
            .child(icon("x", 13., t.text3)),
    )
}

pub fn kbd(t: &Theme, key: &str) -> Div {
    div()
        .flex()
        .flex_none()
        .justify_center()
        .min_w(dp(18.))
        .px(dp(5.))
        .py(dp(2.))
        .rounded(dp(5.))
        .bg(t.kbd_bg)
        .border_1()
        .border_color(t.kbd_border)
        .child(key_label(key, t.text2))
}

/// A key hint as `mono` text, its key symbols drawn as icons the letters' height: Geist
/// Mono has no ⌘, ⌥ or ⌃, so they came from a fallback font, smaller than the letters
/// and off their line, and its own ⇧, ↵, ⌫ and arrows don't match them.
fn key_label(key: &str, color: Hsla) -> Div {
    // A hair between the symbols, and between them and the letters (⇧⌘↵, ⇧Space), as the
    // Mac's menus space them.
    let mut row = div().flex().flex_none().items_center().gap(dp(1.5));
    let mut run = String::new();
    for ch in crate::shortcuts::shown(key).chars() {
        let Some(name) = key_symbol(ch) else {
            run.push(ch);
            continue;
        };
        if !run.is_empty() {
            row = row.child(mono(std::mem::take(&mut run), color));
        }
        // On the letters' line: GPUI sets Geist Mono's capitals a little above the middle of
        // the line the icons are centred on, but not on a Mac, where a glyph centred on the
        // line already sits on the capitals' middle (measured: lifting it 1pt left it 1pt high).
        let up = if cfg!(target_os = "macos") { 0. } else { 0.5 };
        row = row.child(icon(name, 11., color).relative().top(dp(-up)));
    }
    if !run.is_empty() {
        row = row.child(mono(run, color));
    }
    row
}

/// The icon a key hint draws for a key symbol (`key_label`), if `ch` is one.
pub fn key_symbol(ch: char) -> Option<&'static str> {
    Some(match ch {
        '⌘' => "key-command",
        '⇧' => "key-shift",
        '⌥' => "key-option",
        '⌃' => "up",
        '↵' => "key-enter",
        '⌫' => "key-backspace",
        '⌦' => "key-delete",
        '⇥' => "key-tab",
        '↑' => "key-up",
        '↓' => "key-down",
        '←' => "key-left",
        '→' => "key-right",
        _ => return None,
    })
}

/// How far below the middle of their line the initials' capitals sit, as a fraction of
/// the font size (`capitals_below_middle`), for the font `avatar` sets them in. Zero until
/// `measure_capitals` has read the font, which is right for Geist.
static CAPITALS_BELOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// How far below the middle of a line its capitals' middle sits, as a fraction of the font
/// size, from the font's metrics (all in the same units, `descent` either sign). GPUI puts
/// the baseline `(ascent - descent) / 2` below the line's middle, and the capitals rise
/// `cap_height` from it. Geist's (ascent 1005, descent 295, capitals 710) give zero.
pub fn capitals_below_middle(ascent: f32, descent: f32, cap_height: f32, units: f32) -> f32 {
    if units <= 0. {
        return 0.;
    }
    (ascent - descent.abs() - cap_height) / 2. / units
}

/// Reads where Geist SemiBold's capitals sit in their line, for `avatar`. After the bundled
/// fonts are added, as the main window opens.
pub fn measure_capitals(cx: &gpui::App) {
    let text = cx.text_system();
    let font = text.resolve_font(&gpui::Font {
        weight: FontWeight::SEMIBOLD,
        ..gpui::font(crate::theme::SANS)
    });
    let em = px(1.);
    let below = capitals_below_middle(
        text.ascent(font, em).into(),
        text.descent(font, em).into(),
        text.cap_height(font, em).into(),
        1.,
    );
    if below.is_finite() {
        CAPITALS_BELOW.store(below.to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
}

/// Initials on a tone, in a circle `size` points across with a white hairline on its edge.
///
/// The initials are not a box centred in the circle: GPUI snaps such a box to whole pixels
/// (its width rounded up, its edges rounded toward zero) and then the baseline, so they
/// sat up to a pixel and a half off. Their line is as tall and as wide as the circle and
/// laid over it, centred by the text's own alignment, and moved by where the font's
/// capitals sit in a line, so the capitals' middle is the circle's (only the baseline is
/// still rounded to a pixel).
pub fn avatar(tone: Tone, initials: &str, size: f32) -> Div {
    let font_size = size * 0.37;
    let below = f32::from_bits(CAPITALS_BELOW.load(std::sync::atomic::Ordering::Relaxed));
    div()
        .relative()
        .flex_none()
        .size(dp(size))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size(dp(size))
                .rounded_full()
                .bg(tone.gradient())
                .border_1()
                .border_color(c(0xffffff, 0.18)),
        )
        .child(
            div()
                .absolute()
                .top(dp(-below * font_size))
                .left_0()
                .size(dp(size))
                .text_size(dp(font_size))
                .line_height(dp(size))
                .text_center()
                .whitespace_nowrap()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(gpui::white())
                .child(initials.to_string()),
        )
}

/// The hairline on an avatar's edge, as a ring to lay over a picture of `size` points
/// (the initials' circle has it as its border, `avatar`). A ring rather than a border on
/// the picture's own box, which would move the picture in by its width at the top and
/// left, off centre.
pub fn avatar_ring(size: f32) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size(dp(size))
        .rounded_full()
        .border_1()
        .border_color(c(0xffffff, 0.18))
}

pub fn pill(t: &Theme, label: &str, dot: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(6.))
        .pl(dp(7.))
        .pr(dp(9.))
        .py(dp(2.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        .child(div().size(dp(6.)).rounded_full().bg(dot))
        .child(meta(label.to_string(), t.text2))
}

/// What a thread's row says is attached, for `attachment_pill`: a calendar invitation
/// (`Row::has_invite`) and files (`Row::has_attachments`). Not known counts as none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attached {
    pub invite: bool,
    pub files: bool,
}

impl Attached {
    pub fn of(row: &nimbra_core::listing::Row) -> Self {
        Attached {
            invite: row.has_invite == Some(true),
            files: row.has_attachments == Some(true),
        }
    }

    pub fn any(self) -> bool {
        self.invite || self.files
    }

    /// How many glyphs it shows: a calendar, a paperclip, or both.
    pub fn glyphs(self) -> f32 {
        f32::from(u8::from(self.invite) + u8::from(self.files))
    }

    /// How wide `attachment_pill` is, in points: its padding, glyphs and border, to make
    /// room for it before the subject is cut.
    pub fn width(self) -> f32 {
        let glyphs = self.glyphs();
        6. + 12. * glyphs + ATTACHED_GAP * (glyphs - 1.).max(0.) + 6. + 2.
    }
}

/// The space between the calendar and the paperclip in `attachment_pill`, and beside a
/// message's time.
pub const ATTACHED_GAP: f32 = 4.;

/// A thread's invitation and attached files, right after its subject: `pill`'s height,
/// radius and border with a calendar, then a paperclip, as `what` has them, and no colour
/// of its own (no dot, no count).
pub fn attachment_pill(t: &Theme, what: Attached) -> Div {
    div()
        // Half a point up, as `pill` beside the sender: GPUI sets Geist a little low in its
        // line, so centred on the line the paperclip read under the subject's capitals and
        // digits. The same in the list and search.
        .relative()
        .top(dp(-0.5))
        .flex()
        .flex_none()
        .items_center()
        .px(dp(6.))
        .py(dp(2.))
        .rounded_full()
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
        // As tall as `pill`'s words, so both pills are one height.
        .child(
            div()
                .flex()
                .items_center()
                .gap(dp(ATTACHED_GAP))
                .h(dp(16.))
                .when(what.invite, |d| d.child(icon("calendar", 12., t.text2)))
                .when(what.files, |d| d.child(icon("clip", 12., t.text2))),
        )
}

/// A square icon button. On hover the background lights up and the icon brightens; give it
/// an id and `.press(t)` for the pressed state, and a name for screen readers (its glyph
/// has none): `.id("archive").a11y_button(label)`, or with its tooltip
/// `.role(Role::Button).labelled_tip(t.dark, label, key)` (`a11y::Accessible`).
pub fn icon_button(t: &Theme, name: &str) -> Div {
    icon_button_nudged(t, name, 0., 0.)
}

/// `icon_button` with its glyph moved by `dx`, `dy` points in the box, for a glyph whose
/// weight is off its middle (the send plane's tip pulls it up and right).
pub fn icon_button_nudged(t: &Theme, name: &str, dx: f32, dy: f32) -> Div {
    icon_button_of(
        t,
        icon(name, 16., t.text2).relative().left(dp(dx)).top(dp(dy)),
        Svg::into_any_element,
    )
}

/// `icon_button` whose glyph `moved` animates.
pub fn icon_button_moved(
    t: &Theme,
    name: &str,
    moved: impl FnOnce(Svg) -> gpui::AnyElement,
) -> Div {
    icon_button_of(t, icon(name, 16., t.text2), moved)
}

/// `icon_button` for the end of a line of small text.
pub fn icon_button_small(t: &Theme, name: &str) -> Div {
    icon_button_of(t, icon(name, 14., t.text3), Svg::into_any_element).size(dp(26.))
}

/// `icon_button` with its glyph turning (`spinning`): while what it started is under way.
pub fn icon_button_spinning(t: &Theme, name: &str) -> Div {
    icon_button_of(
        t,
        spinning(
            icon(name, 16., t.text2),
            std::time::Duration::from_millis(900),
        ),
        Svg::into_any_element,
    )
}

/// The button around `glyph`, which brightens with the button's hover, as `moved` has it.
fn icon_button_of(t: &Theme, glyph: Svg, moved: impl FnOnce(Svg) -> gpui::AnyElement) -> Div {
    let (hover, bright) = (t.hover, t.text);
    div()
        .group("icon-button")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(30.))
        .rounded(dp(8.))
        .cursor_pointer()
        .own_press()
        .hover(move |s| s.bg(hover))
        .child(moved(
            glyph.group_hover("icon-button", move |s| s.text_color(bright)),
        ))
}

/// Whether the keyboard moved the focus last (Tab, the arrows), rather than a click: the
/// focus ring shows only then, as macOS and Windows do. A mouse down turns it off
/// (`clicks_end_keyboard_focus`). The app draws on one thread.
pub fn keyboard_focus() -> bool {
    KEYBOARD_FOCUS.get()
}

thread_local! {
    static KEYBOARD_FOCUS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Sets `keyboard_focus`; whether it changed.
pub fn set_keyboard_focus(on: bool) -> bool {
    KEYBOARD_FOCUS.replace(on) != on
}

/// In a window's root: a press anywhere in the window puts the focus ring away until a key
/// moves the focus again. Heard from the window itself, as a sheet drawn over it (`occlude`)
/// keeps its presses from the root's own `capture_any_mouse_down`.
pub fn clicks_end_keyboard_focus() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        |_, _, window, _| {
            window.on_mouse_event(|_: &gpui::MouseDownEvent, phase, window, _| {
                if phase == gpui::DispatchPhase::Capture && set_keyboard_focus(false) {
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

thread_local! {
    /// A bar's `app::drag_or_zoom` took this press, so `title_band` leaves it alone (a
    /// second zoom would undo the first). Cleared as each press in the band begins.
    pub static TITLE_PRESS_TAKEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// A press in `title_band` that nothing took: the window moves once the pointer does.
    static BAND_HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// On a Mac, in the root of a window that moves itself (`app_owns_titlebar_drag`), under
/// everything else: the strip along its top, as tall as a top bar, where a press that
/// nothing took moves the window once the pointer moves, and a double click zooms it.
/// AppKit no longer drags the window from there, which it did even from a press on a
/// button (the window moved, then the button clicked); a button keeps its press
/// (`OwnPress`), so it never reaches this. This keeps the window movable from the parts
/// of the strip with no bar of their own (a pane waiting for a conversation, an empty
/// mailbox). Waiting for the pointer to move leaves a click on something under the strip
/// (a sidebar row scrolled up under it) a click.
pub fn title_band() -> Option<Div> {
    cfg!(target_os = "macos").then(|| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(dp(top_bar()))
            .capture_any_mouse_down(|_, _, _| {
                TITLE_PRESS_TAKEN.set(false);
                BAND_HELD.set(false);
            })
            .on_mouse_down(gpui::MouseButton::Left, |event, window, cx| {
                if TITLE_PRESS_TAKEN.get() {
                    return;
                }
                if event.click_count == 2 {
                    crate::app::drag_or_zoom(event, window, cx);
                } else {
                    BAND_HELD.set(true);
                }
            })
            // Only a click: a later press elsewhere, dragged up into the strip (to select
            // text, say), moves nothing.
            .capture_any_mouse_up(|_, _, _| BAND_HELD.set(false))
            .on_mouse_move(|event, window, _| {
                if BAND_HELD.replace(false) && event.pressed_button == Some(gpui::MouseButton::Left)
                {
                    window.start_window_move();
                }
            })
    })
}

/// Where the keyboard is, on a row or a control with `radius` corners: two points of the
/// focus colour inside its own shape, drawn over it rather than as its border (which would
/// take up space and move what is in it). The sidebar's cursor, the list's row, a menu's,
/// the palette's and the search's active row.
pub fn focus_edge(t: &Theme, radius: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(dp(radius))
        .border_2()
        .border_color(t.focus)
}

/// A control keeps a left press to itself: it never reaches what holds the control. Two
/// quick clicks on a button in a top bar are not a double-click on the title bar
/// (`app::drag_or_zoom`, which would zoom the window), and a press on a button in a row
/// neither picks nor drags the row.
pub trait OwnPress: InteractiveElement + Sized {
    fn own_press(self) -> Self {
        self.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}

impl<E: InteractiveElement> OwnPress for E {}

/// A button that acts the moment it is pressed, not when the press is let go. It keeps the
/// press to itself (as `own_press`), and still works from the keyboard (Tab, then Enter or
/// Space) and for a screen reader (its Click), which arrive as a click: as a press with no
/// click count (`pressed_by_key`).
pub trait OnPress: StatefulInteractiveElement + Sized {
    fn on_press(
        self,
        listener: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        let listener = std::rc::Rc::new(listener);
        let keyed = listener.clone();
        self.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            POINTER_PRESS.set(Some(event.position));
            cx.stop_propagation();
            listener(event, window, cx);
        })
        .on_click(move |event, window, cx| {
            // The pointer's click ends a press already acted on (the same press, at the
            // same place); a screen reader's Click comes with no press before it.
            if let gpui::ClickEvent::Mouse(click) = event
                && POINTER_PRESS.take() == Some(click.down.position)
            {
                return;
            }
            let event = gpui::MouseDownEvent {
                button: gpui::MouseButton::Left,
                position: event.position(),
                modifiers: event.modifiers(),
                click_count: 0,
                first_mouse: false,
            };
            keyed(&event, window, cx);
        })
    }
}

impl<E: StatefulInteractiveElement> OnPress for E {}

thread_local! {
    /// Where the pointer last pressed an `on_press` button, until its click comes.
    static POINTER_PRESS: std::cell::Cell<Option<gpui::Point<gpui::Pixels>>> =
        const { std::cell::Cell::new(None) };
}

/// Whether a press `on_press` passed on came from a key (Enter or Space) or a screen
/// reader, not the pointer.
pub fn pressed_by_key(event: &gpui::MouseDownEvent) -> bool {
    event.click_count == 0
}

/// The pressed look for anything clickable, so a click is felt the moment it lands.
pub trait Press {
    /// Icon buttons, rows and menu items: a firmer background while held.
    fn press(self, t: &Theme) -> Self;
    /// Text buttons (their own colours stay): dimmed a little while held.
    fn press_soft(self) -> Self;
}

impl Press for Stateful<Div> {
    fn press(self, t: &Theme) -> Self {
        let held = t.selected;
        self.active(move |s| s.bg(held))
    }

    fn press_soft(self) -> Self {
        self.active(|s| s.opacity(0.72))
    }
}

pub fn shadow(color: Hsla, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), to_screen(y)),
        blur_radius: to_screen(blur),
        spread_radius: to_screen(spread),
        inset: false,
    }
}

/// How long a segmented control's highlight takes to slide to the option picked.
pub const PILL_SLIDE: std::time::Duration = std::time::Duration::from_millis(260);

/// A segmented control's highlight (the list's All / Unread, Settings' choices, the
/// shortcuts' tabs, the source view's switch): `pill`, placed absolutely in the control,
/// `inset` from its left (the control's padding), at `to` (its left and width among the
/// options). Within `PILL_SLIDE` of `switched` (when the option changed) it slides there
/// from `from`, easing out; otherwise, and at once with Reduce motion, it is just there.
/// `key` keys the slide: give each switch a new one, so it starts again from `from`.
pub fn sliding_pill(
    pill: Div,
    key: impl Into<gpui::ElementId>,
    inset: f32,
    from: (f32, f32),
    to: (f32, f32),
    switched: Option<std::time::Instant>,
) -> gpui::AnyElement {
    let sliding = from != to
        && switched.is_some_and(|at| at.elapsed() < PILL_SLIDE)
        && !crate::system::reduces_motion();
    if !sliding {
        return pill.left(dp(inset + to.0)).w(dp(to.1)).into_any_element();
    }
    let ((from_x, from_w), (to_x, to_w)) = (from, to);
    pill.with_animation(
        key,
        gpui::Animation::new(PILL_SLIDE).with_easing(gpui::ease_out_quint()),
        move |d, delta| {
            d.left(dp(inset + from_x + (to_x - from_x) * delta))
                .w(dp(from_w + (to_w - from_w) * delta))
        },
    )
    .into_any_element()
}

/// A dialog's row of buttons: `leading` alone at the left (a way out that throws away, as
/// Discard), and `trailing` together at the right (Cancel, then what the dialog is for).
/// Where the dialog is too narrow for one row, the trailing buttons go to a line of their
/// own under it, still at the right, and wrap there too if they must: never cut off.
pub fn dialog_buttons(
    leading: Option<gpui::AnyElement>,
    trailing: impl IntoIterator<Item = gpui::AnyElement>,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(dp(8.))
        .children(leading)
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_wrap()
                .justify_end()
                .items_center()
                .gap(dp(8.))
                .children(trailing),
        )
}

pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
}

/// A text button. Its words are drawn, not read out: give it an id and the same words for
/// screen readers, `.id("save").a11y_button(label)` (`a11y::Accessible`).
pub fn button(t: &Theme, kind: ButtonKind, label: &str, key: Option<&str>) -> Div {
    let base = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(8.))
        .pl(dp(14.))
        .pr(dp(if key.is_some() { 10. } else { 14. }))
        .py(dp(6.))
        .rounded(dp(9.))
        .cursor_pointer()
        .own_press()
        .font_weight(FontWeight::SEMIBOLD);
    // A secondary button keeps the theme's own border, not `control_edge`: its words show
    // it is a button, which is all WCAG 1.4.11 asks of its edge.
    let (hover, edge, selected) = (t.hover, t.border_strong, t.selected);
    match kind {
        ButtonKind::Primary => base
            // Deeper on hover, eased in and out by `glow`.
            .bg(primary_fill(0.))
            .text_color(crate::theme::primary_words())
            .child(label.to_string())
            .children(key.map(|k| {
                div()
                    .px(dp(5.))
                    .py(dp(2.))
                    .rounded(dp(5.))
                    .bg(c(0xffffff, 0.18))
                    .child(key_label(k, crate::theme::primary_words()))
            })),
        ButtonKind::Secondary => base
            .bg(t.hover)
            .border_1()
            .border_color(edge)
            .hover(move |s| s.bg(selected).border_color(edge))
            .text_color(t.text)
            .child(label.to_string())
            .children(key.map(|k| kbd(t, k))),
        ButtonKind::Ghost => base
            .hover(move |s| s.bg(hover))
            .text_color(t.text)
            .child(label.to_string())
            .children(key.map(|k| kbd(t, k))),
    }
}

/// The primary button's gradient, from at rest (0) to hovered (1): deeper on hover, so its
/// white words read better, inside the button. (A glow around it would spill onto whatever
/// is behind.)
pub fn primary_fill(level: f32) -> gpui::Background {
    let mix = |rest: u32| {
        crate::theme::mixed(
            c(rest, 1.),
            gpui::black(),
            crate::theme::PRIMARY_HOVER_DARKEN * level,
        )
    };
    let (from, to) = crate::theme::primary_button();
    gradient(90., mix(from), mix(to))
}

/// A progress bar's fill: the primary buttons' gradient; in Custom, its accent alone; in
/// Mono, whose buttons are dark grey, the text colour, so the bar shows on a dark card as
/// on a light one.
pub fn bar_fill(t: &Theme) -> gpui::Background {
    match crate::theme::colors() {
        crate::theme::Colors::Mono => t.text.into(),
        crate::theme::Colors::Custom => c(crate::theme::primary().0, 1.).into(),
        _ => brand_fill(),
    }
}

/// The brand's gradient (`theme::primary`), for what carries it without words (a tile, the
/// progress bar): the primary button's is deeper, for its white words (`primary_fill`).
pub fn brand_fill() -> gpui::Background {
    let (from, to) = crate::theme::primary();
    gradient(90., c(from, 1.), c(to, 1.))
}

/// A progress bar `height` tall, its fill moving smoothly from `from` to `to` (each done of
/// all; `id` names the bar), not jumping. A screen reader hears it as a progress indicator
/// at `to`, in percent; the text beside it says what it is.
pub fn progress_bar(t: &Theme, id: &'static str, (from, to): (f32, f32), height: f32) -> Div {
    let (from, to) = (from.clamp(0., 1.), to.clamp(0., 1.));
    let track = div()
        .id(id)
        .role(gpui::Role::ProgressIndicator)
        .aria_numeric_value(f64::from(to * 100.).round())
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(100.)
        .w_full()
        .h(dp(height))
        .rounded_full()
        .bg(t.hover)
        .child(
            div()
                .h_full()
                .rounded_full()
                .bg(bar_fill(t))
                .with_animation(
                    gpui::ElementId::NamedInteger(id.into(), u64::from(to.to_bits())),
                    gpui::Animation::new(std::time::Duration::from_millis(1200))
                        .with_easing(gpui::ease_in_out),
                    move |fill, delta| fill.w(gpui::relative(from + (to - from) * delta)),
                ),
        );
    // A `Div` still, as its callers take it.
    div().w_full().child(track)
}

/// `progress_bar` while there is no total yet: a short bar gliding from one end of the track
/// to the other and back, so it never looks stuck. The text beside it says what is going on.
pub fn busy_bar(t: &Theme, id: &'static str, height: f32) -> Div {
    /// The bar's width, as a share of the track's.
    const WIDTH: f32 = 0.35;
    /// There and back.
    const ROUND: std::time::Duration = std::time::Duration::from_millis(2600);
    div()
        .relative()
        .w_full()
        .h(dp(height))
        .rounded_full()
        .bg(t.hover)
        .child(
            div()
                .absolute()
                .top_0()
                .h_full()
                .w(gpui::relative(WIDTH))
                .rounded_full()
                .bg(bar_fill(t))
                .with_animation(
                    id,
                    gpui::Animation::new(ROUND).repeat().with_max_fps(60.),
                    |bar, delta| {
                        // Slows into each end.
                        let at = 0.5 - 0.5 * (std::f32::consts::TAU * delta).cos();
                        bar.left(gpui::relative(at * (1. - WIDTH)))
                    },
                ),
        )
}

/// Each primary button's glow, by key: whether the pointer is on it, and the fade toward
/// that (from `from`, since `since`).
#[derive(Clone, Copy, Default)]
struct Glow {
    hovered: bool,
    from: f32,
    since: Option<std::time::Instant>,
}

impl Glow {
    /// The glow's level now, 0 to 1, and whether it is still fading.
    fn level(&self) -> (f32, bool) {
        let to = if self.hovered { 1. } else { 0. };
        let Some(since) = self.since else {
            return (to, false);
        };
        let t = (since.elapsed().as_secs_f32() / GLOW_TIME.as_secs_f32()).min(1.);
        let eased = 1. - (1. - t).powi(3);
        (self.from + (to - self.from) * eased, t < 1.)
    }
}

thread_local! {
    static GLOWS: std::cell::RefCell<std::collections::HashMap<&'static str, Glow>> =
        Default::default();
}

const GLOW_TIME: std::time::Duration = std::time::Duration::from_millis(220);

/// Tells a primary button's glow whether the pointer is on it. For a button that has its
/// own hover listener (one per element); others use `glow`, which listens itself.
pub fn glow_hovered(key: &'static str, hovered: bool, window: &mut gpui::Window) {
    GLOWS.with_borrow_mut(|glows| {
        let glow = glows.entry(key).or_default();
        if glow.hovered != hovered {
            *glow = Glow {
                hovered,
                from: glow.level().0,
                since: Some(std::time::Instant::now()),
            };
        }
    });
    window.refresh();
}

/// A primary button whose glow brightens and fades over a moment instead of jumping, from
/// wherever it is when the pointer comes or goes. `key` names it for its whole life.
///
/// The fade is timed by the clock, not by an animation element: one keyed by the hover's
/// changes would give the button a new identity as the pointer arrives, and a click whose
/// press and release land on two identities is lost.
pub fn glow(button: Stateful<Div>, key: &'static str, listen: bool) -> Stateful<Div> {
    let now = GLOWS.with_borrow(|glows| glows.get(key).copied().unwrap_or_default());
    let (level, fading) = now.level();
    let button = if listen {
        button.on_hover(move |hovered, window, _| glow_hovered(key, *hovered, window))
    } else {
        button
    };
    // A button gone while hovered (Send closes the message) is not hovered when it is back:
    // whenever it is drawn, where the pointer really is wins.
    button.relative().bg(primary_fill(level)).child(
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                if now.hovered && !bounds.contains(&window.mouse_position()) {
                    // At rest at once: nobody saw it leave.
                    GLOWS.with_borrow_mut(|glows| {
                        glows.insert(key, Glow::default());
                    });
                    window.refresh();
                } else if fading {
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Builds the tooltip for a button. Pass an empty `key` when there is no shortcut. A screen
/// reader never sees a tooltip: `a11y::Accessible::labelled_tip` sets it and names the
/// element with the same words.
pub fn tip(
    dark: bool,
    label: impl Into<SharedString>,
    key: impl Into<SharedString>,
) -> impl Fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView + 'static {
    crate::tooltip::label(dark, label.into(), key.into())
}

// ------------------------------------------------------------------ loading line

/// Whether a loading line shows, and for how long. A load that is over quickly never shows
/// it (`SHOW_AFTER`), and one that shows stays a moment at least (`SHOWN_FOR`), so a fast
/// load does not flicker it on and off. Once the load is over, the bar finishes the pass it
/// is on, out past the right edge, and only then does the line go.
#[derive(Default)]
pub struct LoadingLine {
    /// Loading since then (whether shown yet or not).
    since: Option<std::time::Instant>,
    /// Shown since then; the bar's first pass began then too. Its position is worked out
    /// from this, never from an animation's own state, so nothing (a redraw, the line
    /// moving in the tree) sends it back to the start before it has crossed the line.
    shown: Option<std::time::Instant>,
    /// The load is over: the line goes then, when the bar's pass ends.
    until: Option<std::time::Instant>,
    /// Waits this long before it shows, when longer than `SHOW_AFTER` (`patient`).
    show_after: Option<std::time::Duration>,
}

/// Draws a view again at `at` (when a `LoadingLine` changes on its own), with one timer
/// (`timer`, kept by the view): one already set for that moment or sooner stays, and no
/// moment drops it. Instead of asking for a frame after frame until then, each of which
/// draws the whole window.
pub fn redraw_at<V: 'static>(
    at: Option<std::time::Instant>,
    timer: &mut Option<(std::time::Instant, gpui::Task<()>)>,
    cx: &mut gpui::Context<V>,
) {
    let now = std::time::Instant::now();
    let Some(at) = at else {
        *timer = None;
        return;
    };
    if timer
        .as_ref()
        .is_some_and(|(set, _)| *set <= at && *set > now)
    {
        return;
    }
    let task = cx.spawn(async move |this, cx| {
        // Not before `at`, even when a timer wakes a little early: drawn sooner, the line
        // would ask for the same moment, and this timer (spent) would stay set for it. The
        // executor's clock is `Instant::now` in the app (tests move it on their own).
        loop {
            let wait = at.saturating_duration_since(cx.background_executor().now());
            if wait.is_zero() {
                break;
            }
            cx.background_executor().timer(wait).await;
        }
        this.update(cx, |_, cx| cx.notify()).ok();
    });
    *timer = Some((at, task));
}

/// A row `height` tall (design points) of a list that scrolls, made by `build` only while it
/// shows: out of the list's view it is an empty box as tall and as wide, so a long list
/// costs what the window shows of it. Where the row is, is known once the window has laid
/// this frame out, so `build` is called then, after the view that made the list has drawn.
/// With a screen reader on, every row is made: it reads those out of view too.
pub fn row_in_view(
    height: f32,
    build: impl FnOnce(&mut Window, &mut gpui::App) -> Option<gpui::AnyElement> + 'static,
) -> gpui::AnyElement {
    gpui::canvas(
        move |bounds, window, cx| {
            let shows = bounds.intersects(&window.content_mask().bounds);
            if !shows && !window.is_a11y_active() {
                return None;
            }
            let mut row = div()
                .size_full()
                .flex()
                .flex_col()
                .child(build(window, cx)?)
                .into_any_element();
            row.layout_as_root(bounds.size.into(), window, cx);
            row.prepaint_at(bounds.origin, window, cx);
            Some(row)
        },
        |_, row, window, cx| {
            if let Some(mut row) = row {
                row.paint(window, cx);
            }
        },
    )
    .flex_none()
    .h(dp(height))
    .into_any_element()
}

/// How long a load runs before its line shows.
const SHOW_AFTER: std::time::Duration = std::time::Duration::from_millis(150);
/// How long a line that showed stays, however soon the load is over.
const SHOWN_FOR: std::time::Duration = std::time::Duration::from_millis(600);
/// How long the strip under the bar takes to fade in, and out at the end of the last pass.
const LINE_FADE: std::time::Duration = std::time::Duration::from_millis(250);
/// One pass of the bar, from wholly off the left edge to wholly off the right one.
const PASS: std::time::Duration = std::time::Duration::from_millis(1400);
/// The bar's width, as a share of the line's.
const BAR: f32 = 0.45;
/// How far past each edge a pass starts and ends, so the bar's slow start and end happen
/// out of sight and what shows of it moves evenly.
const PAST_EDGE: f32 = 0.15;

impl LoadingLine {
    /// A line that shows only for a load that takes a while (`after`): one where a quick
    /// switch (an account, a tab) should never flash it.
    pub fn patient(after: std::time::Duration) -> Self {
        LoadingLine {
            show_after: Some(after),
            ..Default::default()
        }
    }

    /// Whether it is showing (the bar is on the line).
    pub fn showing(&self) -> bool {
        self.shown.is_some()
    }

    /// Called each frame with whether something is loading now. Says when the view must
    /// be drawn again for the line to change on its own (to show, or to stop showing):
    /// one moment, for a timer (`redraw_at`), not a frame after frame until then. While the
    /// line shows, its animation asks for the frames.
    pub fn update(&mut self, loading: bool) -> Option<std::time::Instant> {
        let now = std::time::Instant::now();
        if loading {
            // Back before the line went: it goes on, the bar on the same pass.
            self.until = None;
            let since = *self.since.get_or_insert(now);
            let at = since + self.show_after.unwrap_or(SHOW_AFTER);
            if self.shown.is_none() && now >= at {
                self.shown = Some(now);
            }
            return self.shown.is_none().then_some(at);
        }
        self.since = None;
        let shown = self.shown?;
        let until = match self.until {
            Some(until) => until,
            None if now.saturating_duration_since(shown) < SHOWN_FOR => {
                return Some(shown + SHOWN_FOR);
            }
            None => *self.until.insert(Self::pass_end(shown, now)),
        };
        if now >= until {
            self.shown = None;
            self.until = None;
        }
        None
    }

    /// When the pass the bar is on at `now` ends, with the bar wholly past the right edge.
    fn pass_end(origin: std::time::Instant, now: std::time::Instant) -> std::time::Instant {
        let passes = now.saturating_duration_since(origin).as_nanos() / PASS.as_nanos() + 1;
        origin + PASS * passes as u32
    }

    /// The bar's left edge at `now`, as a share of the line's width: it goes one way only,
    /// from past the left edge to past the right one, and a pass starts again only once
    /// the last one has wholly left the line.
    fn bar_left(origin: std::time::Instant, now: std::time::Instant) -> f32 {
        let pass = PASS.as_secs_f32();
        let p = (now.saturating_duration_since(origin).as_secs_f32() % pass) / pass;
        let eased = 0.5 - 0.5 * (std::f32::consts::PI * p).cos();
        let (from, to) = (-BAR - PAST_EDGE, 1. + PAST_EDGE);
        from + (to - from) * eased
    }

    /// The strip under the bar: it fades in as the line shows, and out as the last pass
    /// ends (the bar is past the edge by then).
    fn strip_opacity(
        shown: std::time::Instant,
        until: Option<std::time::Instant>,
        now: std::time::Instant,
    ) -> f32 {
        let fade = LINE_FADE.as_secs_f32();
        let fade_in = (now.saturating_duration_since(shown).as_secs_f32() / fade).min(1.);
        let fade_out = until.map_or(1., |at| {
            (at.saturating_duration_since(now).as_secs_f32() / fade).min(1.)
        });
        fade_in.min(fade_out)
    }

    /// The thin line on a toolbar's bottom border: a bar glides along it, from one edge to
    /// the other, while something loads. Placed just under the border, it takes no room:
    /// its 2pt strip lies over the border, so nothing below it moves and no gap shows.
    /// `id` names its animation.
    pub fn view(&self, t: &Theme, id: &'static str) -> Div {
        div().relative().flex_none().h_0().child(
            self.drawn(t, Some(t.border), id)
                .absolute()
                .bottom_0()
                .left_0()
                .right_0(),
        )
    }

    /// The bar alone, over a line drawn by what holds it (the Inbox zero horizon).
    pub fn bar_only(&self, t: &Theme, id: &'static str) -> Div {
        self.drawn(t, None, id)
    }

    fn drawn(&self, t: &Theme, strip: Option<Hsla>, id: &'static str) -> Div {
        let line = div().relative().flex_none().h(dp(2.)).overflow_hidden();
        let Some(shown) = self.shown else {
            return line;
        };
        let until = self.until;
        let border = strip.unwrap_or(gpui::transparent_black());
        // Fading in from its tail: the primary colours, or in Mono, whose primary is dark
        // grey, the text colour, so it shows in dark mode as in light (`bar_fill`).
        let (from, to) = if crate::theme::colors() == crate::theme::Colors::Mono {
            (t.text.opacity(0.), t.text)
        } else {
            let (from, to) = crate::theme::primary();
            (c(from, 0.), c(to, 1.))
        };
        line.child(div().absolute().inset_0().with_animation(
            id,
            // Only asks for a frame each time: where the bar is and how much the strip
            // shows come from the clock. Each frame draws the whole window, so no more
            // than 60 a second, smooth still on a 120 Hz display.
            gpui::Animation::new(PASS).repeat().with_max_fps(60.),
            move |line, _| {
                let now = std::time::Instant::now();
                line.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(border)
                        .opacity(Self::strip_opacity(shown, until, now)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .h_full()
                        .w(gpui::relative(BAR))
                        .rounded_full()
                        .bg(gradient(90., from, to))
                        .left(gpui::relative(Self::bar_left(shown, now))),
                )
            },
        ))
    }
}

/// A soft box in `tone` with an alert icon, the message and `after` under it on the right
/// (a button): the error callout's look, still, for a warning that stays (an alias's mail
/// that may be treated as spam, in amber).
///
/// A screen reader finds it as a note saying the message, with `after` inside it.
#[track_caller]
pub fn callout(
    t: &crate::theme::Theme,
    tone: gpui::Hsla,
    message: impl Into<SharedString>,
    after: Option<gpui::AnyElement>,
) -> gpui::Div {
    let at = std::panic::Location::caller();
    callout_as(t, tone, message.into(), after, gpui::Role::Note, at)
}

/// `callout`, its message (with `after`) a node of `role` for screen readers, named by the
/// message: a `Note`, or an `Alert` for an error, which is also announced as it appears
/// (assertive). Only for a screen reader (`a11y::listening`): then its id is keyed by the
/// message and where it was asked for (`at`), so two callouts side by side don't share one.
fn callout_as(
    t: &crate::theme::Theme,
    tone: gpui::Hsla,
    message: SharedString,
    after: Option<gpui::AnyElement>,
    role: gpui::Role,
    at: &'static std::panic::Location<'static>,
) -> gpui::Div {
    let message = sentence(message);
    let column = div()
        .flex_1()
        .min_w(dp(0.))
        .flex()
        .flex_col()
        .gap(dp(8.))
        .child(
            div()
                .text_size(dp(12.5))
                .line_height(dp(18.))
                // Read from the left, even in a centred place (the welcome screen).
                .text_left()
                .text_color(t.text)
                .child(message.clone()),
        )
        .children(after.map(|after| div().flex().justify_end().child(after)));
    let column = if crate::a11y::listening() {
        let key = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            (message.as_ref(), at.file(), at.line(), at.column()).hash(&mut hasher);
            hasher.finish() as usize
        };
        column
            .id(("callout", key))
            .role(role)
            .aria_label(message)
            .when(role == gpui::Role::Alert, |d| {
                d.aria_live(gpui::Live::Assertive)
            })
            .into_any_element()
    } else {
        column.into_any_element()
    };
    div()
        // Read left to right wherever it sits, also in a centered column.
        .text_left()
        .flex()
        .items_start()
        .gap(dp(10.))
        .px(dp(12.))
        .py(dp(10.))
        .rounded(dp(10.))
        .bg(tone.opacity(0.1))
        .border_1()
        .border_color(tone.opacity(0.3))
        .child(div().pt(dp(1.)).child(icon("alert", 15., tone)))
        .child(column)
}

/// `text` starting with a capital, as a sentence does: an error's own words start lowercase
/// ("saving the sign-in to the system keychain: …"). Text that already does, or a script
/// without capitals, is left as it is.
pub fn sentence(text: SharedString) -> SharedString {
    if text.starts_with(char::is_lowercase) {
        crate::i18n::capitalized(&text).into()
    } else {
        text
    }
}

/// What went wrong, in a soft rose box with an alert icon (the Add account sheet, Settings ›
/// Privacy & Security › Contacts). It opens over a moment (its height and opacity) so what
/// holds it grows smoothly instead of jumping. `after`, if any, sits under the message on
/// the right (a button). A screen reader finds it as an alert saying the message.
#[track_caller]
pub fn error_callout(
    t: &crate::theme::Theme,
    error: &SharedString,
    after: Option<gpui::AnyElement>,
) -> gpui::AnyElement {
    opening_callout(t, t.rose, error, after, gpui::Role::Alert)
}

/// The error callout in amber: nothing failed, there is a choice to make first (a
/// certificate to use or trust, with its button under the message). A note for a screen
/// reader, as `callout`.
#[track_caller]
pub fn warning_callout(
    t: &crate::theme::Theme,
    warning: &SharedString,
    after: Option<gpui::AnyElement>,
) -> gpui::AnyElement {
    opening_callout(t, t.amber, warning, after, gpui::Role::Note)
}

#[track_caller]
fn opening_callout(
    t: &crate::theme::Theme,
    tone: gpui::Hsla,
    error: &SharedString,
    after: Option<gpui::AnyElement>,
    role: gpui::Role,
) -> gpui::AnyElement {
    let at = std::panic::Location::caller();
    let callout = callout_as(t, tone, error.clone(), after, role, at);
    if crate::system::reduces_motion() {
        return callout.into_any_element();
    }
    // Each new message opens again (keyed by its text).
    let key = {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        error.hash(&mut hasher);
        hasher.finish() as usize
    };
    div()
        .overflow_hidden()
        .child(callout)
        .with_animation(
            ("error-callout", key),
            gpui::Animation::new(std::time::Duration::from_millis(280))
                .with_easing(gpui::ease_out_quint()),
            // Grows to 240 while it opens, then has no cap at all, so a long message (a
            // certificate's fingerprint, a button under it) is never cut once open.
            |d, delta| {
                if delta < 1. {
                    d.max_h(dp(240. * delta)).opacity(delta)
                } else {
                    d
                }
            },
        )
        .into_any_element()
}

#[cfg(test)]
mod loading_line_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[gpui::test]
    fn one_timer_draws_the_view_when_its_line_changes(cx: &mut gpui::TestAppContext) {
        struct View;
        let view = cx.new(|_| View);
        let mut timer = None;
        let now = Instant::now();
        let (soon, later) = (now + Duration::from_secs(5), now + Duration::from_secs(9));
        view.update(cx, |_, cx| {
            redraw_at(Some(later), &mut timer, cx);
            assert_eq!(timer.as_ref().map(|(at, _)| *at), Some(later));
            // A sooner moment takes its place; a later one leaves the sooner one set.
            redraw_at(Some(soon), &mut timer, cx);
            redraw_at(Some(later), &mut timer, cx);
            assert_eq!(timer.as_ref().map(|(at, _)| *at), Some(soon));
            // Nothing due: no timer.
            redraw_at(None, &mut timer, cx);
            assert!(timer.is_none());
        });
    }

    #[test]
    fn a_load_over_at_once_never_shows_its_line() {
        let mut line = LoadingLine::default();
        // Loading, not shown yet: a frame is wanted for it to show later.
        let at = line.update(true).expect("to show later");
        assert!(at > Instant::now() + SHOW_AFTER - Duration::from_millis(50));
        assert!(line.shown.is_none());
        assert!(line.update(false).is_none());
        assert!(line.shown.is_none() && line.until.is_none());
    }

    #[test]
    fn a_line_that_showed_stays_a_moment_then_ends_with_its_pass() {
        let mut line = LoadingLine {
            since: Some(Instant::now() - SHOW_AFTER),
            ..Default::default()
        };
        assert!(line.update(true).is_none());
        let shown = line.shown.expect("shown");
        // Done at once: it stays its moment, drawn again once it is over.
        assert_eq!(line.update(false), Some(shown + SHOWN_FOR));
        assert!(line.until.is_none());
        // Past its moment: it stays until the pass it is on is over, not a moment less.
        let start = Instant::now() - SHOWN_FOR;
        line.shown = Some(start);
        line.update(false);
        let until = line.until.expect("ending");
        assert!(line.shown.is_some());
        assert_eq!(until, start + PASS);
        // Once the pass is over, the line goes.
        line.until = Some(Instant::now() - Duration::from_millis(1));
        line.update(false);
        assert!(line.shown.is_none() && line.until.is_none());
    }

    #[test]
    fn the_line_ends_only_when_the_bar_is_past_the_right_edge() {
        let origin = Instant::now();
        for ms in [0u64, 300, 700, 1399, 1400, 2100, 5000] {
            let now = origin + Duration::from_millis(ms);
            let end = LoadingLine::pass_end(origin, now);
            assert!(end > now, "ends before {ms}ms");
            assert!(end - now <= PASS);
            // Just before the end the bar is wholly past the right edge.
            assert!(LoadingLine::bar_left(origin, end - Duration::from_millis(1)) >= 1.);
        }
    }

    #[test]
    fn the_bar_crosses_the_whole_line_one_way_before_it_starts_again() {
        let origin = Instant::now();
        let at = |ms: u64| LoadingLine::bar_left(origin, origin + Duration::from_millis(ms));
        let pass = PASS.as_millis() as u64;
        // A pass starts with the bar wholly off the left edge ...
        assert!(at(0) + BAR <= 0.);
        // ... only ever moves right ...
        let mut last = at(0);
        for ms in (10..pass).step_by(10) {
            let left = at(ms);
            assert!(left >= last, "went back at {ms}ms");
            last = left;
        }
        // ... and has wholly left the right edge before the next one starts.
        assert!(at(pass - 1) >= 1.);
        assert!(at(pass) + BAR <= 0.);
    }

    #[test]
    fn a_load_back_before_the_line_ends_keeps_the_bar_going() {
        let start = Instant::now() - SHOWN_FOR;
        let mut line = LoadingLine {
            shown: Some(start),
            ..Default::default()
        };
        line.update(false);
        assert!(line.until.is_some());
        line.update(true);
        assert!(line.until.is_none());
        assert_eq!(line.shown, Some(start));
    }
}

#[cfg(test)]
mod zoom_tests {
    use super::*;

    fn screen(width: f32, height: f32) -> Option<gpui::Size<Pixels>> {
        Some(gpui::size(px(width), px(height)))
    }

    #[test]
    fn every_size_up_to_200_is_on_offer_and_saved_ones_keep_to_a_step() {
        assert_eq!(ZOOM_STEPS.first(), Some(&90));
        assert_eq!(ZOOM_STEPS.last(), Some(&200));
        // Core's steps are all here, so what an older version saved still draws as saved.
        for step in crate::settings::ZOOM_STEPS {
            assert!(ZOOM_STEPS.contains(&step));
            assert_eq!(interface_size(step), step);
        }
        assert_eq!(interface_size(200), 200);
        assert_eq!(interface_size(190), 200);
        assert_eq!(interface_size(500), 200);
        assert_eq!(interface_size(0), 90);
        assert_eq!(interface_size(120), 125);
    }

    #[test]
    fn the_systems_text_size_scales_the_interface_size() {
        // As picked when the system's text is at its own size.
        assert_eq!(zoom_for(100, 100), 1.);
        assert_eq!(zoom_for(175, 100), 1.75);
        assert_eq!(zoom_for(200, 100), 2.);
        // Windows' Text size at 150%, GNOME's Large Text (125%).
        assert_eq!(zoom_for(100, 150), 1.5);
        assert_eq!(zoom_for(110, 125), 1.375);
        assert_eq!(zoom_for(200, 225), 3.);
        // Never smaller than the smallest size, nor past three times its own.
        assert_eq!(zoom_for(90, 50), 0.9);
        assert_eq!(zoom_for(200, 300), 3.);
    }

    #[test]
    fn a_window_is_never_asked_to_be_larger_than_the_screen() {
        // At 200% a 1080p screen (clear of the taskbar) has no room for 1800 by 1440.
        let least = min_window_size(MIN_WINDOW, 2., screen(1920., 1032.));
        assert_eq!(least, gpui::size(px(1800.), px(1032.)));
        let small = min_window_size(MIN_WINDOW, 2., screen(1366., 728.));
        assert_eq!(small, gpui::size(px(1366.), px(728.)));
        // Where it fits, it is as before; the screen not known, too.
        assert_eq!(
            min_window_size(MIN_WINDOW, 1., screen(1920., 1032.)),
            gpui::size(px(900.), px(720.))
        );
        assert_eq!(
            min_window_size(MIN_WINDOW, 1.5, None),
            gpui::size(px(1350.), px(1080.))
        );
    }
}

#[cfg(test)]
mod callout_tests {
    use super::sentence;

    #[test]
    fn a_callout_message_reads_as_a_sentence() {
        assert_eq!(
            sentence("saving the sign-in: Attribute too long".into()).as_ref(),
            "Saving the sign-in: Attribute too long"
        );
        assert_eq!(sentence("Already one".into()).as_ref(), "Already one");
        assert_eq!(sentence("ébauche".into()).as_ref(), "Ébauche");
        assert_eq!(sentence("「日本」".into()).as_ref(), "「日本」");
        assert_eq!(sentence("".into()).as_ref(), "");
    }
}

/// Three dots that rise and brighten in turn: the sign that writing help is at work,
/// wherever it is (the reader's card, the composer's, Settings). Still, when the system
/// asks for less motion.
pub fn ai_dots(color: gpui::Hsla) -> gpui::AnyElement {
    let still = crate::system::reduces_motion();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(3.))
        .h(dp(14.))
        .children((0..3usize).map(move |i| {
            let dot = div().size(dp(5.)).rounded_full().bg(color);
            if still {
                return dot.opacity(0.7).into_any_element();
            }
            dot.with_animation(
                ("ai-dot", i),
                gpui::Animation::new(std::time::Duration::from_millis(1200)).repeat(),
                move |dot, delta| {
                    // Each dot a sixth of a cycle after the one before: up and back once.
                    let phase = (delta - i as f32 / 6.).rem_euclid(1.);
                    let level = if phase < 0.5 {
                        (phase * std::f32::consts::TAU).sin()
                    } else {
                        0.
                    };
                    dot.opacity(0.35 + 0.65 * level).mt(dp(-3. * level))
                },
            )
            .into_any_element()
        }))
        .into_any_element()
}

/// Writing help at work: its dots, in the accent it answers in, and `label` ("Thinking…")
/// beside them, as the place shows its text.
pub fn ai_working(t: &crate::theme::Theme, label: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(8.))
        .child(ai_dots(t.mint))
        .child(label)
}

#[cfg(test)]
mod capitals_tests {
    use super::capitals_below_middle;

    #[test]
    fn geist_capitals_sit_in_the_middle_of_their_line() {
        // Geist SemiBold: ascent 1005, descent 295 (font-kit gives it negative), capitals 710.
        assert_eq!(capitals_below_middle(1005., -295., 710., 1000.), 0.);
        assert_eq!(capitals_below_middle(1005., 295., 710., 1000.), 0.);
    }

    #[test]
    fn capitals_low_or_high_in_their_line_are_measured_from_its_middle() {
        // A tall ascent puts the baseline, and the capitals on it, below the middle: in a
        // line 2 em tall the baseline is 0.15 em down and the capitals' middle 0.05 em.
        let below = capitals_below_middle(1000., -200., 700., 1000.);
        assert!((below - 0.05).abs() < 1e-6, "{below}");
        // A deep descent lifts them above it.
        let above = capitals_below_middle(800., -400., 700., 1000.);
        assert!((above + 0.15).abs() < 1e-6, "{above}");
        // Units of 2048 to the em (TrueType's usual) scale the same.
        let scaled = capitals_below_middle(2048., -410., 1434., 2048.);
        assert!((scaled - (2048. - 410. - 1434.) / 2. / 2048.).abs() < 1e-6);
    }

    #[test]
    fn a_font_without_metrics_is_left_where_its_line_puts_it() {
        assert_eq!(capitals_below_middle(0., 0., 0., 0.), 0.);
    }
}

#[cfg(test)]
mod overline_tests {
    use super::*;

    /// A heading, plain or cut short where it has no room, at the left of a wide line.
    struct Heading(SharedString, bool);

    impl gpui::Render for Heading {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let line = overline(self.0.clone(), gpui::black()).flex_none();
            div()
                .flex()
                .w(dp(400.))
                .child(line.when(self.1, |d| d.truncate()))
        }
    }

    /// "TODAY" is 30 points wide: 36 pixels at 1.2, which came back as 29.999998 points, and
    /// its last letter went to a second line.
    #[gpui::test]
    fn a_heading_with_room_stays_whole_on_one_line_at_every_scale(cx: &mut gpui::TestAppContext) {
        for cut in [false, true] {
            for text in ["TODAY", "LAST WEEK", "YESTERDAY", "ATTACHMENT"] {
                let (_, cx) = cx.add_window_view(|_, _| Heading(text.into(), cut));
                for scale in [1., 1.1, 1.2, 1.25, 1.333, 1.5, 1.6, 1.75, 2., 2.4, 3.] {
                    gpui::note_painted();
                    cx.simulate_scale_factor_change(scale);
                    cx.update(|window, _| window.refresh());
                    cx.run_until_parked();
                    let painted = gpui::note_painted();
                    let (shown, rows) = painted
                        .iter()
                        .rev()
                        .find_map(|painted| match painted {
                            gpui::Painted::Text { shown, rows, .. } => Some((shown, rows)),
                            gpui::Painted::Quad { .. } => None,
                        })
                        .expect("the heading");
                    assert_eq!(
                        (shown.as_str(), rows.len()),
                        (text, 1),
                        "at {scale}, cut: {cut}"
                    );
                }
            }
        }
    }
}

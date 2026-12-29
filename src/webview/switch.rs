//! The email's view on Linux, Windows and macOS, by one of two engines: the platform's web
//! view (WPE WebKit drawn by the app on Linux, `wpe/`; WebView2 on Windows, `windows.rs`;
//! WKWebView on the Mac, `macos.rs`) or Blitz (`blitz/`), drawn by the app on all three. Each view is made by the engine `engine`
//! picks when it is made, so a change of engine takes effect at the next view, with no
//! restart.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use nimbra_core::settings::HtmlRenderer;

use super::Bounds as Rect;
use super::blitz::BlitzView;
#[cfg(target_os = "linux")]
use super::wpe::WpeView as WebView;
// A web view that is a window or view of its own, which draws itself: the app's frame only
// keeps its place. (The Mac's tests run with the stand-in: WebKit stops a test's process.)
#[cfg(all(target_os = "macos", not(test)))]
use super::macos as native;
#[cfg(all(target_os = "macos", test))]
use super::other as native;
#[cfg(target_os = "windows")]
use super::windows as native;
#[cfg(not(target_os = "linux"))]
use native::HtmlView as WebView;
#[cfg(not(target_os = "linux"))]
pub use native::{MOVES_AHEAD_WHILE_SCROLLING, SNAPSHOT_FORMAT, TALLEST_PICTURE};

/// What `snapshot` answers in. Neither of Linux's views takes one (they are drawn in the
/// app's frame), but the app reads any in this one.
#[cfg(target_os = "linux")]
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Png;

/// Never ahead on Linux: both views are drawn in the app's own frame. Elsewhere the web
/// view's may be, and Blitz's is not (`super::moves_ahead_while_scrolling`).
#[cfg(target_os = "linux")]
pub const MOVES_AHEAD_WHILE_SCROLLING: bool = false;

/// The tallest email (points) a picture is taken of (`MailViews::take_snapshots`): short
/// ones only, for memory; they only stand in while a message opens or folds.
#[cfg(target_os = "linux")]
pub const TALLEST_PICTURE: f32 = 1500.;

/// What draws an email.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    /// The platform's web view: WPE WebKit on Linux, WebView2 on Windows.
    WebView,
    Blitz,
}

/// The engine new views are made with: `NIMBRA_HTML` (`webview`, `wpe` or `blitz`) when
/// set, for tests; otherwise the one chosen in Settings › Reading (`choose`), the web view
/// unless Blitz was; and Blitz where the web view can't run (`webview_runs`).
pub fn engine() -> Engine {
    let chosen = if BLITZ_CHOSEN.load(Ordering::Relaxed) {
        Engine::Blitz
    } else {
        Engine::WebView
    };
    pick(asked().or(Some(chosen)), webview_runs())
}

/// Blitz was chosen in Settings (`choose`).
static BLITZ_CHOSEN: AtomicBool = AtomicBool::new(false);

/// The engine chosen in Settings › Reading: views made from now on are drawn by it.
pub fn choose(renderer: HtmlRenderer) {
    BLITZ_CHOSEN.store(renderer == HtmlRenderer::Blitz, Ordering::Relaxed);
    // Its first email need not wait for its fonts.
    if engine() == Engine::Blitz {
        super::blitz::warm();
    }
}

/// The engine `NIMBRA_HTML` sets for this run, whatever is chosen in Settings.
pub fn forced() -> Option<Engine> {
    asked()
}

/// Whether the platform's web view can draw emails here: when not, Blitz does, whatever is
/// chosen. WebView2 is part of Windows (its installer brings it where it is missing), and
/// WebKit of macOS.
pub fn webview_runs() -> bool {
    #[cfg(target_os = "linux")]
    return super::wpe::chosen();
    #[cfg(not(target_os = "linux"))]
    return true;
}

/// The engine `NIMBRA_HTML` asks for, read once (and said in the log).
fn asked() -> Option<Engine> {
    static ASKED: OnceLock<Option<Engine>> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let value = std::env::var("NIMBRA_HTML").ok()?;
        let engine = match value.trim().to_ascii_lowercase().as_str() {
            "blitz" => Engine::Blitz,
            "wpe" | "webkit" | "webview" | "webview2" => Engine::WebView,
            _ => {
                eprintln!("nimbra: NIMBRA_HTML={value} is neither webview nor blitz: left out");
                return None;
            }
        };
        eprintln!("nimbra: emails are drawn by {engine:?} (NIMBRA_HTML)");
        Some(engine)
    })
}

/// The engine: the one asked for, unless it is the web view and the web view can't run.
fn pick(asked: Option<Engine>, webview: bool) -> Engine {
    match asked {
        Some(Engine::WebView) | None if webview => Engine::WebView,
        _ => Engine::Blitz,
    }
}

/// The email's view, of either engine.
// WebView2's view is the larger: a few of them live at a time, each long, so boxing it buys
// nothing.
#[cfg_attr(not(target_os = "linux"), allow(clippy::large_enum_variant))]
pub enum HtmlView {
    Web(WebView),
    Blitz(BlitzView),
}

/// Calls the same method on whichever view it is.
macro_rules! either {
    ($self:ident, $view:ident => $call:expr) => {
        match $self {
            HtmlView::Web($view) => $call,
            HtmlView::Blitz($view) => $call,
        }
    };
}

impl HtmlView {
    /// The web engine’s print page. Blitz generates a PDF without a view.
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        WebView::with_loaded(window, loaded).map(Self::Web)
    }

    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        pressed: impl Fn() + 'static,
    ) -> Option<Self> {
        Self::with_events_over(window, loaded, ended, hovered, pressed, None)
    }

    /// As `with_events`, for a page that stands on `surface` where it is dark (WebKit's
    /// darkening script is made around it once; Blitz's takes it at `set_dark_over`).
    pub fn with_events_over(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        // A web view that is a window or view of its own tells it, as WPE's does; a press on
        // a page Blitz draws reaches the app by itself.
        pressed: impl Fn() + 'static,
        surface: Option<[u8; 3]>,
    ) -> Option<Self> {
        match engine() {
            #[cfg(target_os = "linux")]
            Engine::WebView => {
                WebView::with_events_over(window, loaded, ended, hovered, pressed, surface)
                    .map(Self::Web)
            }
            // Only WPE's darkening is made around the colour it stands on.
            #[cfg(not(target_os = "linux"))]
            Engine::WebView => {
                let _ = surface;
                WebView::with_events(window, loaded, ended, hovered, pressed).map(Self::Web)
            }
            Engine::Blitz => {
                BlitzView::with_events(window, loaded, ended, hovered, pressed).map(Self::Blitz)
            }
        }
    }

    /// Whether it has its email to show (`NIMBRA_BENCH`): once its first tiles are drawn,
    /// where the app draws it (Blitz, WPE); WebView2's once loaded, as it draws itself.
    pub fn drawn(&self) -> bool {
        match self {
            #[cfg(target_os = "linux")]
            HtmlView::Web(view) => view.drawn(),
            #[cfg(not(target_os = "linux"))]
            HtmlView::Web(_) => true,
            HtmlView::Blitz(view) => view.drawn(),
        }
    }

    pub fn set_hole(&self, hole: Option<Rect>) {
        either!(self, view => view.set_hole(hole))
    }

    pub fn set_left(&self, left: f32) {
        either!(self, view => view.set_left(left))
    }

    pub fn set_notches(&self, notches: &[Rect]) {
        either!(self, view => view.set_notches(notches))
    }

    /// Whether it ended for a reason loading it again would not change (Blitz could not
    /// show its email): the app shows its own reader at once, without trying again.
    pub fn ended_for_good(&self) -> bool {
        match self {
            HtmlView::Web(_) => false,
            HtmlView::Blitz(view) => view.ended_for_good(),
        }
    }

    /// Hidden, its top `screen` points are painted ahead, so it opens at once (Blitz's;
    /// WebKit's views are not painted while hidden).
    pub fn paint_ahead(&self, screen: Option<f32>) {
        if let HtmlView::Blitz(view) = self {
            view.paint_ahead(screen);
        }
    }

    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        either!(self, view => view.show(body, images, account))
    }

    pub fn show_page(&self, page: &str) {
        either!(self, view => view.show_page(page))
    }

    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        either!(self, view => view.when_ready(answer))
    }

    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        either!(self, view => view.set_bounds(x, y, width, height))
    }

    pub fn place(&self, full: Rect, clip: Rect) {
        either!(self, view => view.place(full, clip))
    }

    pub fn set_opaque(&self, opaque: bool) {
        either!(self, view => view.set_opaque(opaque))
    }

    pub fn snapshot_top(&self, height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        either!(self, view => view.snapshot_top(height, answer))
    }

    pub fn snapshot(&self, per_point: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        either!(self, view => view.snapshot(per_point, answer))
    }

    pub fn measure(&self, answer: impl Fn(f32, Option<f32>) + Send + 'static) {
        either!(self, view => view.measure(answer))
    }

    /// Whether the app draws the email itself, so that what it draws can go over it:
    /// Blitz's tiles are the app's; WebKit's page is its own.
    pub fn drawn_by_app(&self) -> bool {
        matches!(self, HtmlView::Blitz(_))
    }

    /// The page's node for screen readers, and whether they read the page there: WPE's once
    /// it is bound (`wpe::a11y`), the Mac's web view always (`macos::HtmlView::a11y_id`).
    /// WebView2's is a pane beside the app's tree, and Blitz has none: the app reads a copy
    /// of the email's words in its place.
    pub fn a11y_host(&self) -> Option<(gpui::SharedString, bool)> {
        match self {
            #[cfg(target_os = "linux")]
            HtmlView::Web(view) => view.a11y_host(),
            #[cfg(all(target_os = "macos", not(test)))]
            HtmlView::Web(view) => Some((view.a11y_id(), true)),
            _ => None,
        }
    }

    /// One of the app's own fixed scripts (`webview::LINKS`, `webview::mark_link`): run in
    /// WebKit's page; answered by Blitz from its document.
    pub fn run_script(&self, script: &str, answer: impl Fn(String) + Send + 'static) {
        either!(self, view => view.run_script(script, answer))
    }

    /// Where the pointer is while the main button is held in the email, for a selection to
    /// scroll the conversation.
    pub fn held_at(&self, window: &gpui::Window) -> Option<gpui::Point<gpui::Pixels>> {
        either!(self, view => view.held_at(window))
    }

    pub fn hold_at(&self, at: gpui::Point<gpui::Pixels>) {
        match self {
            #[cfg(target_os = "linux")]
            HtmlView::Web(view) => view.hold_at(at),
            // A web view of its own is told by the page's script (`webview::select_to`).
            #[cfg(not(target_os = "linux"))]
            HtmlView::Web(_) => {
                let _ = at;
            }
            HtmlView::Blitz(view) => view.hold_at(at),
        }
    }

    /// How far a Blitz email is scrolled sideways, which places its links gives not count
    /// (points). WebKit's page rings its own links.
    pub fn scrolled_sideways(&self) -> f32 {
        match self {
            HtmlView::Web(_) => 0.,
            HtmlView::Blitz(view) => view.scrolled_sideways(),
        }
    }

    pub fn focused(&self) -> bool {
        either!(self, view => view.focused())
    }

    pub fn set_zoom(&self, zoom: f32) {
        either!(self, view => view.set_zoom(zoom))
    }

    pub fn set_scale(&self, scale: f32) {
        either!(self, view => view.set_scale(scale))
    }

    pub fn blur(&self) {
        either!(self, view => view.blur())
    }

    pub fn set_visible(&self, visible: bool) {
        either!(self, view => view.set_visible(visible))
    }

    /// Whether clicks on the email go to the app under it.
    pub fn set_click_through(&self, through: bool) {
        either!(self, view => view.set_click_through(through))
    }

    pub fn copy(&self) -> bool {
        either!(self, view => view.copy())
    }

    pub fn print(&self) {
        either!(self, view => view.print())
    }

    pub fn set_dark(&self, dark: bool, darken: bool) {
        either!(self, view => view.set_dark(dark, darken))
    }

    /// As `set_dark`, with a darkened page made around `surface` (the colour it stands on)
    /// instead of the app's.
    pub fn set_dark_over(&self, dark: bool, darken: bool, surface: [u8; 3]) {
        match self {
            #[cfg(target_os = "linux")]
            HtmlView::Web(view) => view.set_dark_over(dark, darken, Some(surface)),
            #[cfg(not(target_os = "linux"))]
            HtmlView::Web(view) => view.set_dark(dark, darken),
            HtmlView::Blitz(view) => view.set_dark_over(dark, darken, Some(surface)),
        }
    }

    /// Where the pointer reaches it. A web view of its own takes its pointer itself: the
    /// app only keeps the place.
    pub fn prepaint(
        &self,
        bounds: gpui::Bounds<gpui::Pixels>,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> gpui::Hitbox {
        match self {
            #[cfg(target_os = "linux")]
            HtmlView::Web(view) => view.prepaint(bounds, window, cx),
            #[cfg(not(target_os = "linux"))]
            HtmlView::Web(_) => window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            HtmlView::Blitz(view) => view.prepaint(bounds, window, cx),
        }
    }

    /// Draws it in the app's frame, where the app draws it (WPE's, Blitz's).
    pub fn paint(&self, hitbox: gpui::Hitbox, window: &mut gpui::Window, cx: &mut gpui::App) {
        match self {
            #[cfg(target_os = "linux")]
            HtmlView::Web(view) => view.paint(hitbox, window, cx),
            #[cfg(not(target_os = "linux"))]
            HtmlView::Web(_) => {}
            HtmlView::Blitz(view) => view.paint(hitbox, window, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_web_view_is_used_where_it_runs_unless_blitz_is_asked_for() {
        assert_eq!(pick(None, true), Engine::WebView);
        assert_eq!(pick(Some(Engine::WebView), true), Engine::WebView);
        assert_eq!(pick(Some(Engine::Blitz), true), Engine::Blitz);
        // Where the web view can't run, Blitz draws the emails.
        assert_eq!(pick(None, false), Engine::Blitz);
        assert_eq!(pick(Some(Engine::WebView), false), Engine::Blitz);
    }
}

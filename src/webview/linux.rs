//! The email's view on Linux, drawn by the app itself, by one of two engines: WPE WebKit
//! (`wpe/`) or Blitz (`blitz/`). Each view is made by the engine `engine` picks when it is
//! made, so a change of engine takes effect at the next view, with no restart.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use nimbra_core::settings::HtmlRenderer;

use super::Bounds as Rect;
use super::blitz::BlitzView;
use super::wpe::WpeView;

/// What `snapshot` answers in. Neither engine's view takes one (they are drawn in the app's
/// frame), but the app reads any in this one.
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Png;

/// Never ahead: the view is drawn in the app's own frame.
pub const MOVES_AHEAD_WHILE_SCROLLING: bool = false;

/// The tallest email (points) a picture is taken of (`MailViews::take_snapshots`): short
/// ones only, for memory; they only stand in while a message opens or folds.
pub const TALLEST_PICTURE: f32 = 1500.;

/// What draws an email.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    WebKit,
    Blitz,
}

/// The engine new views are made with: `NIMBRA_HTML` (`wpe` or `blitz`) when set, for
/// tests; otherwise the one chosen in Settings › Reading (`choose`), WPE WebKit unless
/// Blitz was; and Blitz where WebKit can't run (`wpe::chosen`).
pub fn engine() -> Engine {
    let chosen = if BLITZ_CHOSEN.load(Ordering::Relaxed) {
        Engine::Blitz
    } else {
        Engine::WebKit
    };
    pick(asked().or(Some(chosen)), super::wpe::chosen())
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

/// Whether WebKit can draw emails here: when not, Blitz does, whatever is chosen.
pub fn webkit_runs() -> bool {
    super::wpe::chosen()
}

/// The engine `NIMBRA_HTML` asks for, read once (and said in the log).
fn asked() -> Option<Engine> {
    static ASKED: OnceLock<Option<Engine>> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let value = std::env::var("NIMBRA_HTML").ok()?;
        let engine = match value.trim().to_ascii_lowercase().as_str() {
            "blitz" => Engine::Blitz,
            "wpe" | "webkit" => Engine::WebKit,
            _ => {
                eprintln!("nimbra: NIMBRA_HTML={value} is neither wpe nor blitz: left out");
                return None;
            }
        };
        eprintln!("nimbra: emails are drawn by {engine:?} (NIMBRA_HTML)");
        Some(engine)
    })
}

/// The engine: the one asked for, unless it is WebKit and WebKit can't run.
fn pick(asked: Option<Engine>, webkit: bool) -> Engine {
    match asked {
        Some(Engine::WebKit) | None if webkit => Engine::WebKit,
        _ => Engine::Blitz,
    }
}

/// The email's view, of either engine.
pub enum HtmlView {
    Wpe(WpeView),
    Blitz(BlitzView),
}

/// Calls the same method on whichever view it is.
macro_rules! either {
    ($self:ident, $view:ident => $call:expr) => {
        match $self {
            HtmlView::Wpe($view) => $call,
            HtmlView::Blitz($view) => $call,
        }
    };
}

impl HtmlView {
    /// The print page's view: always WebKit's, as Blitz makes no print page.
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        WpeView::with_loaded(window, loaded).map(Self::Wpe)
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
        pressed: impl Fn() + 'static,
        surface: Option<[u8; 3]>,
    ) -> Option<Self> {
        match engine() {
            Engine::WebKit => {
                WpeView::with_events_over(window, loaded, ended, hovered, pressed, surface)
                    .map(Self::Wpe)
            }
            Engine::Blitz => {
                BlitzView::with_events(window, loaded, ended, hovered, pressed).map(Self::Blitz)
            }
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
            HtmlView::Wpe(_) => false,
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

    /// The page's node for screen readers (`wpe::a11y`). Blitz has none: the app reads a
    /// copy of the email's words in its place, as where WebKit's page hasn't answered yet.
    pub fn a11y_host(&self) -> Option<(gpui::SharedString, bool)> {
        match self {
            HtmlView::Wpe(view) => view.a11y_host(),
            HtmlView::Blitz(_) => None,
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
        either!(self, view => view.hold_at(at))
    }

    /// How far a Blitz email is scrolled sideways, which places its links gives not count
    /// (points). WebKit's page rings its own links.
    pub fn scrolled_sideways(&self) -> f32 {
        match self {
            HtmlView::Wpe(_) => 0.,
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
        either!(self, view => view.set_dark_over(dark, darken, Some(surface)))
    }

    pub fn prepaint(
        &self,
        bounds: gpui::Bounds<gpui::Pixels>,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> gpui::Hitbox {
        either!(self, view => view.prepaint(bounds, window, cx))
    }

    pub fn paint(&self, hitbox: gpui::Hitbox, window: &mut gpui::Window, cx: &mut gpui::App) {
        either!(self, view => view.paint(hitbox, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webkit_is_used_where_it_runs_unless_blitz_is_asked_for() {
        assert_eq!(pick(None, true), Engine::WebKit);
        assert_eq!(pick(Some(Engine::WebKit), true), Engine::WebKit);
        assert_eq!(pick(Some(Engine::Blitz), true), Engine::Blitz);
        // Where WebKit can't run, Blitz draws the emails.
        assert_eq!(pick(None, false), Engine::Blitz);
        assert_eq!(pick(Some(Engine::WebKit), false), Engine::Blitz);
    }
}

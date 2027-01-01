//! The email's web view on Windows: WebView2 through wry, with what wry does not offer done
//! through WebView2's own API and Win32. See `super` for what every platform's view must do.
//!
//! WebView2 is a window of its own laid over the app's, so the Mac's means are matched with
//! a window's:
//! - What of the email shows (the column, short of the sidebar, around a hole for what the
//!   app draws on top) is the view window's region (`region::set`). Outside it the window is
//!   neither drawn nor clicked, so the app shows there and takes the clicks. It is set again
//!   only when it changes in the window's own pixels, not at every step of a scroll.
//! - The window is moved outside the app's frames, so it would run ahead of them while the
//!   conversation scrolls: its picture (`snapshot`) stands in, and nothing of it shows.
//! - WebView2 draws all of its view, however little of it is on screen. So the view is never
//!   taller than `TALLEST`: a taller email is shown through a view that tall, its page
//!   scrolled to the part on screen (`anchor_for`).
//! - Up and down scrolling over the email scrolls the conversation: the page hands it to the
//!   app (`PAGE_SCRIPT`, `wheel`).
//! - `dark_mail.js` is in every page from its start, and does its work only in a page that
//!   carries this view's own mark (`mark`), which no mail can know.
//! - A page is handed over as a string (`NavigateToString`), which WebView2 refuses past
//!   2 MB: a mail with a large picture in it (pictures are in the page as data URLs). One
//!   that size is served instead from the app's own address (`super::PAGE_HOST`), and if
//!   even that fails a note says so, rather than leaving the view blank.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER,
    COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, ICoreWebView2_12, ICoreWebView2_16,
};
use webview2_com::{
    CallDevToolsProtocolMethodCompletedHandler, CapturePreviewCompletedHandler,
    FocusChangedEventHandler, ProcessFailedEventHandler, StatusBarTextChangedEventHandler,
};
use windows::Win32::Foundation::HWND;
use windows::core::{HSTRING, Interface as _};
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::http::{Request, Response, header};
use wry::{Rect, WebView, WebViewBuilder, WebViewBuilderExtWindows as _, WebViewExtWindows as _};

use super::{
    Bounds, PAGE_HOST, anchor_for, dark_script, document_with, head, mark, peeked, visible_part,
};

/// What `snapshot` answers in.
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Png;

/// Whether the view reaches the screen ahead of the app's frame around it while the
/// conversation scrolls (`super::moves_ahead_while_scrolling`): it does, as its window is
/// moved at once (`apply`) and the app's frame is presented later.
pub const MOVES_AHEAD_WHILE_SCROLLING: bool = true;

/// A picture covers the view, starting at `HtmlView::anchor` for a long email.
pub const TALLEST_PICTURE: f32 = TALLEST;

/// The tallest the view is made (points): taller emails are shown through it, scrolled.
const TALLEST: f32 = 4000.;

const WHITE: wry::RGBA = (255, 255, 255, 255);

/// The page under a darkened email before it is recoloured: the app's dark surface, which
/// is what shows under a Mac's see-through view (`Theme::dark().surface`, as `dark_mail.js`).
fn dark_surface() -> wry::RGBA {
    let [r, g, b] = crate::theme::Theme::dark_surface();
    (r, g, b, 255)
}

/// The corner radius of a hole (points), as the Mac's.
const HOLE_RADIUS: f32 = 18.;

/// The app's own scheme, which wry serves on Windows at `https://nimbrapage.localhost/`
/// (`PAGE_HOST`, with `with_https_scheme`).
const PAGE_SCHEME: &str = "nimbrapage";

/// The most `NavigateToString` takes: 2 MB, which WebView2's documentation does not say
/// is counted in bytes of UTF-8 or of UTF-16, so the larger (UTF-16) is counted.
const LARGEST_STRING: usize = 2 * 1024 * 1024;

/// Whether `html` can be handed over as a string (`LARGEST_STRING`).
fn fits_as_string(html: &str) -> bool {
    html.len() <= LARGEST_STRING / 2 || html.encode_utf16().count() * 2 <= LARGEST_STRING
}

/// The page served at the app's own address: its number and its HTML. Only the page last
/// handed over is served, and only at its own path.
type Served = Arc<Mutex<Option<(u64, Arc<[u8]>)>>>;

/// What the app's own address answers `path` (`/<number>`): the page served, while it is
/// the one asked for. WebView2 caches none of it, and the mail's remote pictures are not
/// told where they were shown (no referrer).
fn serve(served: &Served, path: &str) -> Response<Cow<'static, [u8]>> {
    let page = served
        .lock()
        .ok()
        .and_then(|page| page.as_ref().map(|(n, html)| (*n, html.clone())))
        .filter(|(n, _)| path.strip_prefix('/') == Some(n.to_string().as_str()));
    let response = Response::builder()
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::REFERRER_POLICY, "no-referrer")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    match page {
        Some((_, html)) => response
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .body(Cow::Owned(html.to_vec())),
        None => response.status(404).body(Cow::Borrowed(&[][..])),
    }
    .unwrap_or_else(|_| Response::new(Cow::Borrowed(&[][..])))
}

/// What the view shows when an email cannot be loaded at all.
fn too_large() -> String {
    format!(
        "<p style=\"margin:16px 0;opacity:.6\">{}</p>",
        crate::print::esc(&t!("reading-too-large"))
    )
}

/// Nimbra's script in every page, before the mail: up and down scrolling goes to the app
/// (the email is as tall as its page, so it has nothing to scroll), sideways scrolling stays
/// with the email. Only says how far; the app checks what it is told (`wheel`). And a press
/// of the main button (`PRESS`), which the view tells of only when it takes the keyboard,
/// and of the mouse's back and forward buttons (`BACK`, `FORWARD`), which are the app's.
const PAGE_SCRIPT: &str = "(()=>{'use strict';const v=window.chrome&&window.chrome.webview;\
if(!v)return;const post=v.postMessage.bind(v);\
window.addEventListener('wheel',(e)=>{if(Math.abs(e.deltaY)<Math.abs(e.deltaX))return;\
e.preventDefault();post('wheel '+e.deltaY+' '+e.deltaMode);},{capture:true,passive:false});\
window.addEventListener('mousedown',(e)=>{if(e.button===0)post('press');\
else if(e.button===3)post('back');else if(e.button===4)post('forward');},\
{capture:true,passive:true});})();";

/// What `PAGE_SCRIPT` says of a press.
const PRESS: &str = "press";
/// What `PAGE_SCRIPT` says of the mouse's back and forward buttons.
const BACK: &str = "back";
const FORWARD: &str = "forward";

/// A scroll the page hands over (`PAGE_SCRIPT`) as wheel units, Windows' 120 a notch, as
/// the system sent it: WebView2 makes a notch `lines` × 100/3 CSS pixels at zoom 1. Up is
/// positive. `None` for anything else.
fn wheel_units(message: &str, zoom: f32, lines: u32) -> Option<i16> {
    let mut words = message.split(' ');
    if words.next() != Some("wheel") {
        return None;
    }
    let delta: f64 = words.next()?.parse().ok().filter(|d: &f64| d.is_finite())?;
    let mode: u32 = words.next()?.parse().ok()?;
    if words.next().is_some() {
        return None;
    }
    let lines = f64::from(lines.clamp(1, 100));
    let notches = match mode {
        // Pixels (CSS, so at the page's zoom), lines, pages.
        0 => delta * f64::from(zoom) / (lines * 100. / 3.),
        1 => delta / lines,
        2 => delta,
        _ => return None,
    };
    let units = (-notches * 120.).round();
    (units != 0.).then(|| units.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16)
}

/// Left, top, right and bottom, in physical pixels.
type Px = (i32, i32, i32, i32);

/// Where the view window is: left, top, width and height, in physical pixels.
type At = (i32, i32, i32, i32);

/// What of the view window shows and takes clicks (its region), in its own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shown {
    All,
    /// Nothing: its picture stands in for it, or it is out of its column.
    Nothing,
    /// Only this, less a hole with rounded corners.
    Part(Px, Option<Px>),
}

/// Where the view window goes for `frame` (window points) at `scale`, and what of it shows
/// for `seen`, less `hole` (`HtmlView::apply`). Both stay the same while the window moves
/// with the column, as long as nothing cuts into it differently: its size comes from the
/// frame's, not from its rounded edges, and an edge the column does not cut is the
/// window's own.
fn placement(frame: Bounds, seen: Option<Bounds>, hole: Option<Bounds>, scale: f32) -> (At, Shown) {
    /// Closer than this (points) is the same edge, whatever the sums before it rounded to.
    const SAME: f32 = 0.01;
    let px = |v: f32| (v * scale).round() as i32;
    let (width, height) = (px(frame.2).max(1), px(frame.3).max(1));
    let at = (px(frame.0), px(frame.1), width, height);
    let Some(seen) = seen else {
        return (at, Shown::All);
    };
    // An edge the column cuts is where the cut is on screen, as the app draws it; one it
    // does not cut is the window's own.
    let edge = |cuts: bool, edge: f32, from: i32, own: i32, most: i32| {
        if cuts {
            (px(edge) - from).clamp(0, most)
        } else {
            own
        }
    };
    let (right, bottom) = (seen.0 + seen.2, seen.1 + seen.3);
    let part = (
        edge(seen.0 > frame.0 + SAME, seen.0, at.0, 0, width),
        edge(seen.1 > frame.1 + SAME, seen.1, at.1, 0, height),
        edge(right < frame.0 + frame.2 - SAME, right, at.0, width, width),
        edge(
            bottom < frame.1 + frame.3 - SAME,
            bottom,
            at.1,
            height,
            height,
        ),
    );
    if seen.2 <= 0. || seen.3 <= 0. || part.2 <= part.0 || part.3 <= part.1 {
        return (at, Shown::Nothing);
    }
    // Where the hole is over the email, which is all that matters while it scrolls with it;
    // none when it is wholly outside what shows.
    let hole = super::hole_within(frame, hole)
        .map(|(x, y, w, h)| (px(x), px(y), px(x + w), px(y + h)))
        .filter(|h| h.0 < part.2 && h.2 > part.0 && h.1 < part.3 && h.3 > part.1);
    if part == (0, 0, width, height) && hole.is_none() {
        return (at, Shown::All);
    }
    (at, Shown::Part(part, hole))
}

/// Whether the view window is put at `at`, having last been put at `last`. Hidden, it is
/// not moved until something of it shows again, but it is still sized: its page is
/// measured and pictured at the window's size, which is 200 by 200 as it is made.
fn moves(last: Option<At>, at: At, shown: Shown) -> bool {
    let sized = last.is_some_and(|last| (last.2, last.3) == (at.2, at.3));
    last != Some(at) && (shown != Shown::Nothing || !sized)
}

/// Change the clip before moving, so the move redraws both. A window clipped out
/// while scrolling is still at its old position: move it before revealing it.
fn place_window(
    previous: Option<Shown>,
    shown: Shown,
    moves: bool,
    set_region: impl Fn(bool),
    set_bounds: impl FnOnce(),
) {
    let reveal = previous == Some(Shown::Nothing) && shown != Shown::Nothing;
    if !reveal && previous != Some(shown) {
        set_region(!moves);
    }
    if moves {
        set_bounds();
    }
    if reveal {
        set_region(true);
    }
}

pub struct HtmlView {
    view: WebView,
    /// Documents handed over that have not started loading (see `navigation`).
    loads: Rc<Cell<u32>>,
    /// The account of the mail shown, for the `mailto:` links in it.
    account: Rc<RefCell<Option<String>>>,
    /// Whether the mail shown may load its remote images, for its pictures' menu.
    images: Rc<Cell<bool>>,
    /// Whether the keyboard is in the view (WebView2 says when it comes and goes).
    keyboard: Rc<Cell<bool>>,
    /// The zoom last applied (`set_zoom`), shared with the scroll handler.
    zoom: Rc<Cell<f32>>,
    /// This view's mark, for the pages it darkens (`mark`).
    mark: String,
    darkened: Cell<bool>,
    /// Whether the view is on screen (`set_visible`), so Ctrl+C goes to it only then.
    shown: Cell<bool>,
    /// Whether its column has put it in place (`place`). Until then it sits where wry
    /// made it, at the window's top-left corner, so it is not put on screen.
    placed: Cell<bool>,
    /// Clicks on it are the app's (`set_click_through`).
    click_through: Cell<bool>,
    /// The hole cut in it, and how far from the window's left edge the app draws over it
    /// (window points), with where it was last placed (full, clip), to place it again when
    /// either changes.
    hole: Cell<Option<Bounds>>,
    left: Cell<f32>,
    last: Cell<Option<(Bounds, Bounds, bool)>>,
    /// How far down the email its page is scrolled (points; `anchor_for`).
    anchor: Cell<f32>,
    /// Where the view window was last put, and its region as last set (`apply`).
    at: Cell<Option<At>>,
    region: Cell<Option<Shown>>,
    /// The page served at the app's own address (`serve`), and the last one's number.
    served: Served,
    pages: Cell<u64>,
}

impl HtmlView {
    /// Creates the (hidden) web view as a child of the app window, with `loaded` called
    /// each time a page has loaded (its images too).
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        Self::with_events(window, loaded, || {}, |_| {}, || {})
    }

    /// As `with_loaded`, with `ended` called when the process drawing the page has gone:
    /// the view is blank from then on, until a page is loaded in it again. `hovered` gets
    /// the link under the pointer each time that changes.
    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        pressed: impl Fn() + 'static,
    ) -> Option<Self> {
        let mark = mark();
        let pressed = Rc::new(pressed);
        let account = Rc::new(RefCell::new(None::<String>));
        let images = Rc::new(Cell::new(false));
        let keyboard = Rc::new(Cell::new(false));
        let zoom = Rc::new(Cell::new(1f32));
        // The app's window, which the page's scrolling goes to (set once the view is made).
        let host = Rc::new(Cell::new(HWND::default()));
        let served: Served = Arc::default();
        // Neither of wry's navigation handlers, as they are not told whether it was a
        // click: `click::watch` has its own. (wry still refuses every pop-up.) Nothing a
        // mail points at is downloaded, and the view does not take the keyboard when made.
        // JavaScript stays on: WebView2 would run none of Nimbra's own listeners (the
        // scroll hand-off, `dark_mail.js`) without it. The page's policy (`script-src
        // 'none'`) stops every script of the mail's.
        let builder = WebViewBuilder::new()
            .with_incognito(true)
            .with_devtools(false)
            .with_visible(false)
            .with_download_started_handler(|_, _| false)
            .with_focused(false)
            .with_initialization_script(PAGE_SCRIPT)
            .with_initialization_script(dark_script(&mark))
            .with_https_scheme(true)
            .with_custom_protocol(PAGE_SCHEME.into(), {
                let served = served.clone();
                move |_, request: Request<Vec<u8>>| serve(&served, request.uri().path())
            })
            .with_ipc_handler({
                let (zoom, host, pressed) = (zoom.clone(), host.clone(), pressed.clone());
                move |request| {
                    if request.body() == PRESS {
                        pressed();
                    } else if request.body() == BACK || request.body() == FORWARD {
                        navigate(request.body() == BACK, host.get());
                    } else {
                        wheel(request.body(), zoom.get(), host.get());
                    }
                }
            })
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, wry::PageLoadEvent::Finished) {
                    loaded();
                }
            });
        let from = window.window_handle();
        // WebView2 pumps the window's messages while it is made: the app's own tasks wait
        // until it is done, as the app is borrowed here (a render).
        let (view, loads) = gpui_platform_windows::hold_main_thread_tasks(|| {
            let view = builder.build_as_child(window).ok()?;
            // Without the check there is no view at all (the reader shows the mail instead).
            let loads = click::watch(&view, account.clone(), from)?;
            events::watch(&view, keyboard.clone(), ended, hovered, move || pressed());
            picture::watch(&view, images.clone(), account.clone(), from);
            Some((view, loads))
        })?;
        // SAFETY: the live window wry made, a child of the app's.
        host.set(
            unsafe { windows::Win32::UI::WindowsAndMessaging::GetParent(view.hwnd()) }
                .unwrap_or_default(),
        );
        name_for_screen_readers(view.hwnd(), &t!("reading-print-message"));
        Some(Self {
            view,
            loads,
            account,
            images,
            keyboard,
            zoom,
            mark,
            darkened: Cell::new(false),
            shown: Cell::new(false),
            placed: Cell::new(false),
            click_through: Cell::new(false),
            hole: Cell::new(None),
            left: Cell::new(0.),
            last: Cell::new(None),
            anchor: Cell::new(0.),
            at: Cell::new(None),
            region: Cell::new(None),
            served,
            pages: Cell::new(0),
        })
    }

    /// The app's notices are pop-up windows of their own here, above the view
    /// (`menus::NOTICES_IN_WINDOW`): nothing to cut for them.
    pub fn set_notches(&self, _notches: &[(f32, f32, f32, f32)]) {}

    /// Its web process may come back: it is never over for good (Blitz's view on Linux).
    pub fn ended_for_good(&self) -> bool {
        false
    }

    /// Only Blitz's view (Linux) paints a hidden email's first screen ahead.
    pub fn paint_ahead(&self, _screen: Option<f32>) {}

    /// Leaves a rounded hole in the view (window points) where something of the app's
    /// own sits on top of the email, such as a floating reply: the app shows through it
    /// and clicks there reach the app. `None` closes it.
    pub fn set_hole(&self, hole: Option<Bounds>) {
        if self.hole.replace(hole) != hole {
            self.place_again();
        }
    }

    /// Something of the app's own floats over the window from its left edge to `left`
    /// (window points; 0 for nothing), such as the hidden sidebar sliding in: the view is
    /// cut short of it, so the app shows there in full and takes the clicks. Only the
    /// region moves, never the page, so the email is not laid out again.
    pub fn set_left(&self, left: f32) {
        if (self.left.replace(left) - left).abs() >= 0.01 {
            self.place_again();
        }
    }

    fn place_again(&self) {
        if let Some((full, clip, aside)) = self.last.get() {
            self.place(full, clip, aside);
        }
    }

    /// Loads a mail of `account` (its id; `None` for a page that is not one).
    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        self.account.replace(account.map(str::to_string));
        self.images.set(images);
        self.load(&document_with(
            body,
            images,
            &head(&self.mark, self.darkened.get()),
        ));
    }

    /// Loads a whole page made by the app as it is, with its own policy: the print
    /// page (`print::document`).
    pub fn show_page(&self, page: &str) {
        self.account.replace(None);
        self.images.set(false);
        self.load(page);
    }

    fn load(&self, html: &str) {
        // A new page starts at its top.
        self.anchor.set(0.);
        self.at.set(None);
        self.region.set(None);
        self.loads.set(self.loads.get() + 1);
        // The last page served goes, with any large picture in it.
        if let Ok(mut page) = self.served.lock() {
            *page = None;
        }
        let loaded = (fits_as_string(html) && self.view.load_html(html).is_ok())
            || self.load_served(html)
            || {
                log::warn!("an email of {} bytes could not be shown", html.len());
                self.view
                    .load_html(&document_with(
                        &too_large(),
                        false,
                        &head(&self.mark, self.darkened.get()),
                    ))
                    .is_ok()
            };
        if !loaded {
            self.loads.set(self.loads.get().saturating_sub(1));
        }
        self.place_again();
    }

    /// Loads `html` from the app's own address (`serve`), for a page too large to hand
    /// over as a string.
    fn load_served(&self, html: &str) -> bool {
        let n = self.pages.get() + 1;
        self.pages.set(n);
        let Ok(mut page) = self.served.lock() else {
            return false;
        };
        *page = Some((n, Arc::from(html.as_bytes())));
        drop(page);
        let shown = self
            .view
            .load_url(&format!("https://{PAGE_HOST}/{n}"))
            .is_ok();
        if !shown && let Ok(mut page) = self.served.lock() {
            *page = None;
        }
        shown
    }

    /// Asks the print page whether it is ready (`print::READY`); `answer` gets what
    /// it says.
    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        let _ = self
            .view
            .evaluate_script_with_callback(crate::print::READY, answer);
    }

    /// Position and size in window points, all of it shown.
    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        self.apply((x, y, width, height), None, None);
    }

    /// Where a picture of this view starts in the email, in points.
    pub fn anchor(&self) -> f32 {
        self.anchor.get()
    }

    /// When a scroll goes beyond the picture, uncover the view before the new
    /// frame is submitted. Only an already visible view can wait for that frame.
    pub fn showing(&self) -> bool {
        matches!(self.region.get(), Some(Shown::All | Shown::Part(..)))
    }

    /// Even while the picture stands in, keep the page scrolled to the real clip.
    /// Otherwise the view can come back showing an earlier part of a long email.
    pub fn place(&self, full: Bounds, clip: Bounds, aside: bool) {
        self.last.set(Some((full, clip, aside)));
        let seen = visible_part(full, clip, self.left.get());
        let height = full.3.clamp(1., TALLEST);
        let anchor = anchor_for(self.anchor.get(), seen, full, height);
        if (anchor - self.anchor.get()).abs() > 0.25 {
            self.anchor.set(anchor);
            self.scroll_to(anchor);
        }
        let frame = (full.0, full.1 + anchor, full.2, height);
        let shown = if aside { (0., 0., 0., 0.) } else { seen };
        self.apply(frame, Some(shown), self.hole.get());
        // The first time it is in place: shown now if it was asked to be meanwhile.
        if !self.placed.replace(true) && self.shown.get() {
            let _ = self.view.set_visible(true);
        }
    }

    /// Scrolls the page to `anchor` points down the email (sideways it stays).
    fn scroll_to(&self, anchor: f32) {
        let css = anchor / self.zoom.get().max(0.01);
        let _ = self
            .view
            .evaluate_script(&format!("window.scrollTo(window.scrollX,{css})"));
    }

    /// Puts the view window at `frame` (window points) with only `seen` of it showing,
    /// less `hole`; all of it with `seen` `None`. Only what changed is done: while the
    /// conversation scrolls that is the move alone, and while nothing of it shows (its
    /// picture standing in) not even that.
    fn apply(&self, frame: Bounds, seen: Option<Bounds>, hole: Option<Bounds>) {
        let hwnd = self.view.hwnd();
        // SAFETY: the live window wry made.
        let scale = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) } as f32 / 96.;
        let scale = if scale > 0. { scale } else { 1. };
        let (at, shown) = placement(frame, seen, hole, scale);
        let moves = moves(self.at.get(), at, shown);
        let previous = self.region.replace(Some(shown));
        let set_region = |redraw| {
            // SAFETY: the live window wry made.
            unsafe {
                region::set(
                    hwnd,
                    shown,
                    (HOLE_RADIUS * 2. * scale).round() as i32,
                    redraw,
                )
            };
        };
        place_window(previous, shown, moves, set_region, || {
            self.at.set(Some(at));
            let _ = self.view.set_bounds(Rect {
                position: PhysicalPosition::new(at.0, at.1).into(),
                size: PhysicalSize::new(at.2, at.3).into(),
            });
        });
    }

    /// Clear or as it is: only the Mac's web view can be drawn clear while it paints, to
    /// show the picture under it (`mail_views`). Here it always shows.
    pub fn set_opaque(&self, _opaque: bool) {}

    /// A picture of the page's top `height` points: only the Mac's web view makes one
    /// (the picture an email opens with at the next launch). Here none, so an email opens
    /// as it did before.
    pub fn snapshot_top(&self, _height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }

    /// A picture of the view as it is drawn now (PNG), for `answer`; `None` when
    /// WebView2 made none. The app draws it in the email's place while things move
    /// (`reading::email_frame`), as the app's drawing and the web view's reach the screen
    /// at different times. On long emails this is one section (`TALLEST_PICTURE`).
    /// Always at the screen's pixels, whatever `_per_point`: the app shrinks it.
    pub fn snapshot(&self, _per_point: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        let answer = Rc::new(answer);
        let webview = self.view.webview();
        // SAFETY: on the UI thread, with the live webview; the stream lives in the handler
        // until WebView2 has written to it and called it.
        let asked = unsafe {
            let Ok(stream) = windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal(
                windows::Win32::Foundation::HGLOBAL::default(),
                true,
            ) else {
                answer(None);
                return;
            };
            let (written, told) = (stream.clone(), answer.clone());
            let handler = CapturePreviewCompletedHandler::create(Box::new(move |result| {
                told(result.ok().and_then(|()| read_all(&written)));
                Ok(())
            }));
            webview.CapturePreview(
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                &stream,
                &handler,
            )
        };
        if asked.is_err() {
            answer(None);
        }
    }

    /// Where the pointer is in `window`, while a button is held down. Asked of Windows: a
    /// press in the page is WebView2's, and GPUI is not told of its moves.
    pub fn held_at(&self, window: &gpui::Window) -> Option<gpui::Point<gpui::Pixels>> {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::Graphics::Gdi::ScreenToClient;
        use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetParent};
        if !crate::blur::mouse_down() {
            return None;
        }
        let mut at = POINT::default();
        // SAFETY: the live window wry made, a child of the app's; the calls fill `at`.
        unsafe {
            GetCursorPos(&mut at).ok()?;
            let host = GetParent(self.view.hwnd()).ok()?;
            ScreenToClient(host, &mut at).ok().ok()?;
        }
        let scale = window.scale_factor().max(0.01);
        Some(gpui::point(
            gpui::px(at.x as f32 / scale),
            gpui::px(at.y as f32 / scale),
        ))
    }

    /// Runs one of the app's own fixed scripts in the page (`LINKS`, `mark_link`); `answer`
    /// gets what it returns. Never a script made from the mail.
    pub fn run_script(&self, script: &str, answer: impl Fn(String) + Send + 'static) {
        let _ = self.view.evaluate_script_with_callback(script, answer);
    }

    /// Asks how tall the email is (points, at the current zoom); `answer` gets it once
    /// the page has worked it out.
    pub fn measure(&self, answer: impl Fn(f32, Option<f32>) + Send + 'static) {
        let zoom = self.zoom.get();
        let _ = self
            .view
            .evaluate_script_with_callback(super::MEASURE, move |result| {
                if let Some((height, found)) = super::measured(&result, zoom) {
                    answer(height, found);
                }
            });
    }

    /// Whether the keyboard is in the email (it was clicked last), for Ctrl+C.
    pub fn focused(&self) -> bool {
        self.shown.get() && self.keyboard.get()
    }

    /// GPUI's scale for the view's window: only Linux places views in pixels itself.
    pub fn set_scale(&self, _scale: f32) {}

    /// Sizes the email up or down with the mail text size (1 is as the sender made it).
    pub fn set_zoom(&self, zoom: f32) {
        if self.zoom.replace(zoom) != zoom {
            let _ = self.view.zoom(f64::from(zoom));
        }
    }

    /// Gives the keyboard back to the app's own view. A click in the email gives it to
    /// the web view, and hiding the view (a panel opening over it) does not take it back.
    pub fn blur(&self) {
        let _ = self.view.focus_parent();
    }

    /// Whether clicks on the email go to the app under it: a draft's, which opens it to be
    /// written. Windows gives a disabled child window's mouse to its parent, the app's.
    pub fn set_click_through(&self, through: bool) {
        if self.click_through.replace(through) == through {
            return;
        }
        if through && self.keyboard.get() {
            self.blur();
        }
        // SAFETY: the live window wry made.
        unsafe {
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                self.view.hwnd(),
                !through,
            );
        }
    }

    pub fn set_visible(&self, visible: bool) {
        if !visible && self.keyboard.get() {
            self.blur();
        }
        self.shown.set(visible);
        let _ = self.view.set_visible(visible && self.placed.get());
    }

    /// Ctrl+C: copies what is selected in the email, as WebView2 does itself (text with
    /// its formatting). Typed in the email, the key goes to WebView2 directly; this is for
    /// the app's own copy while the email has the keyboard. False when it isn't on screen.
    pub fn copy(&self) -> bool {
        if !self.shown.get() {
            return false;
        }
        for kind in ["keyDown", "keyUp"] {
            let commands = if kind == "keyDown" {
                r#","commands":["copy"]"#
            } else {
                ""
            };
            devtools(
                &self.view,
                "Input.dispatchKeyEvent",
                &format!(r#"{{"type":"{kind}"{commands}}}"#),
            );
        }
        true
    }

    /// Opens the system print dialog for what the view shows; the page sets the paper's
    /// margins itself (`print::document`).
    pub fn print(&self) {
        let webview = self.view.webview();
        // SAFETY: on the UI thread, with the live webview.
        let shown = unsafe {
            webview
                .cast::<ICoreWebView2_16>()
                .and_then(|view| view.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER))
        };
        if shown.is_err() {
            let _ = self.view.print();
        }
    }

    /// Makes the page see a light or dark colour scheme, following the app's theme rather
    /// than the system's (this view only). Emails that ship dark-mode styles then use them;
    /// with `darken`, light emails get a dark page too. Takes effect at the next `show`.
    pub fn set_dark(&self, dark: bool, darken: bool) {
        let darkened = dark && darken;
        self.darkened.set(darkened);
        let _ = self
            .view
            .set_background_color(if darkened { dark_surface() } else { WHITE });
        let scheme = if dark { "dark" } else { "light" };
        devtools(
            &self.view,
            "Emulation.setEmulatedMedia",
            &format!(r#"{{"features":[{{"name":"prefers-color-scheme","value":"{scheme}"}}]}}"#),
        );
    }
}

impl Drop for HtmlView {
    fn drop(&mut self) {
        // A view dropped while it has the keyboard would keep it.
        if self.keyboard.get() {
            self.blur();
        }
    }
}

/// Calls a DevTools method on the view's page; nothing is waited for.
fn devtools(view: &WebView, method: &str, parameters: &str) {
    let webview = view.webview();
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
    // SAFETY: on the UI thread, with the live webview.
    let _ = unsafe {
        webview.CallDevToolsProtocolMethod(
            &HSTRING::from(method),
            &HSTRING::from(parameters),
            &handler,
        )
    };
}

/// Names a web view's window (`name`, the words its stand-in node in the app's tree has) for
/// screen readers. UI Automation shows every visible child window as a pane of the window it
/// is in, here beside the app's own tree (AccessKit's) rather than at the email's or the
/// editor's place in it, and names that pane by the window's text, which wry leaves empty.
/// The page's own tree (WebView2's) is inside the pane: Narrator reaches it there, NVDA and
/// JAWS through the page's window when the keyboard is in it. The app's tree keeps its own
/// copy of the email's text (`reading::speak`) and the message's field (`composer`), as the
/// keyboard never enters a shown email, so Narrator's scan mode meets an email's words twice.
pub(crate) fn name_for_screen_readers(window: HWND, name: &str) {
    // SAFETY: a live window of this thread's (wry's), and a string that lives for the call.
    let _ = unsafe {
        windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(window, &HSTRING::from(name))
    };
}

/// Everything in `stream`, from its start.
fn read_all(stream: &windows::Win32::System::Com::IStream) -> Option<Vec<u8>> {
    use windows::Win32::System::Com::STREAM_SEEK_SET;
    let mut out = Vec::new();
    let mut chunk = vec![0u8; 64 * 1024];
    // SAFETY: a live stream, read into a buffer of the size given.
    unsafe {
        stream.Seek(0, STREAM_SEEK_SET, None).ok()?;
        loop {
            let mut read = 0u32;
            stream
                .Read(
                    chunk.as_mut_ptr().cast(),
                    chunk.len() as u32,
                    Some(&mut read),
                )
                .ok()
                .ok()?;
            if read == 0 {
                break;
            }
            out.extend_from_slice(&chunk[..read as usize]);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The page's scrolling (`PAGE_SCRIPT`), handed to the app's window `host` as the wheel
/// turning where the pointer is, so what is under it scrolls as anywhere else in the app.
fn wheel(message: &str, zoom: f32, host: HWND) {
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, PostMessageW, SPI_GETWHEELSCROLLLINES, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        SystemParametersInfoW, WM_MOUSEWHEEL,
    };
    if host.is_invalid() {
        return;
    }
    let mut lines = 3u32;
    let mut point = POINT::default();
    // SAFETY: plain system calls into locals; `host` is the app's window.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            Some((&mut lines as *mut u32).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        // A page at a time (u32::MAX) reads as the usual three lines.
        if lines == u32::MAX {
            lines = 3;
        }
        let Some(units) = wheel_units(message, zoom, lines) else {
            return;
        };
        if GetCursorPos(&mut point).is_err() {
            return;
        }
        let wparam = WPARAM(usize::from(units as u16) << 16);
        // Screen coordinates, each in 16 bits (signed: a screen left of the main one).
        let lparam =
            LPARAM(((u32::from(point.y as u16) << 16) | u32::from(point.x as u16)) as isize);
        let _ = PostMessageW(Some(host), WM_MOUSEWHEEL, wparam, lparam);
    }
}

/// The mouse's back (or forward) button pressed over the page (`PAGE_SCRIPT`), handed to
/// the app's window `host` as pressed there, so it goes back as anywhere else in the app.
fn navigate(back: bool, host: HWND) {
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, PostMessageW, WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1, XBUTTON2,
    };
    if host.is_invalid() {
        return;
    }
    let mut point = POINT::default();
    // SAFETY: plain system calls into locals; `host` is the app's window.
    unsafe {
        if GetCursorPos(&mut point).is_err() || !ScreenToClient(host, &mut point).as_bool() {
            return;
        }
        let button = if back { XBUTTON1 } else { XBUTTON2 };
        let wparam = WPARAM(usize::from(button) << 16);
        // Client coordinates, each in 16 bits.
        let lparam =
            LPARAM(((u32::from(point.y as u16) << 16) | u32::from(point.x as u16)) as isize);
        for message in [WM_XBUTTONDOWN, WM_XBUTTONUP] {
            let _ = PostMessageW(Some(host), message, wparam, lparam);
        }
    }
}

/// What WebView2 tells: where the keyboard is, and the page's process going.
mod events {
    use super::*;
    use windows::core::PWSTR;

    pub(super) fn watch(
        view: &WebView,
        keyboard: Rc<Cell<bool>>,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        pressed: impl Fn() + 'static,
    ) {
        let controller = view.controller();
        let webview = view.webview();
        let mut token = 0i64;
        let (got, lost) = (keyboard.clone(), keyboard);
        // A click in the page gives it the keyboard.
        let got = FocusChangedEventHandler::create(Box::new(move |_, _| {
            got.set(true);
            pressed();
            Ok(())
        }));
        let lost = FocusChangedEventHandler::create(Box::new(move |_, _| {
            lost.set(false);
            Ok(())
        }));
        let failed = ProcessFailedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            // SAFETY: WebView2 calls this on the UI thread with live arguments.
            unsafe { args.ProcessFailedKind(&mut kind)? };
            if [
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
                COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
            ]
            .contains(&kind)
            {
                ended();
            }
            Ok(())
        }));
        // SAFETY: on the UI thread, with the live controller and webview wry has just built.
        unsafe {
            let _ = controller.add_GotFocus(&got, &mut token);
            let _ = controller.add_LostFocus(&lost, &mut token);
            let _ = webview.add_ProcessFailed(&failed, &mut token);
        }
        // The link under the pointer: WebView2's own status bubble is off (wry turns it
        // off), and it says what the bubble would.
        let status = StatusBarTextChangedEventHandler::create(Box::new(move |sender, _| {
            let Some(sender) = sender else { return Ok(()) };
            // SAFETY: WebView2 calls this on the UI thread with the live webview. The text
            // is its allocation, which `take_pwstr` frees.
            let text = unsafe {
                let mut text = PWSTR::null();
                sender
                    .cast::<ICoreWebView2_12>()?
                    .StatusBarText(&mut text)?;
                webview2_com::take_pwstr(text)
            };
            hovered(peeked(Some(&text)));
            Ok(())
        }));
        // SAFETY: as above.
        unsafe {
            if let Ok(webview) = webview.cast::<ICoreWebView2_12>() {
                let _ = webview.add_StatusBarTextChanged(&status, &mut token);
            }
        }
    }
}

/// The items WebView2's own menu has for a picture. Its Save image as does nothing here (the
/// view downloads nothing), so Nimbra's Save image as…, Copy image and Open image
/// (`image_menu`) take the place of its own two; the rest of its menu stays.
mod picture {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND, COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND,
        COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND_IMAGE, ICoreWebView2, ICoreWebView2_11,
        ICoreWebView2ContextMenuRequestedEventArgs, ICoreWebView2Environment9,
    };
    use webview2_com::{
        ContextMenuRequestedEventHandler, CustomItemSelectedEventHandler,
        ExecuteScriptCompletedHandler,
    };
    use windows::Win32::Foundation::POINT;
    use windows::Win32::System::Com::IStream;
    use windows::core::{BOOL, HSTRING, Interface as _, PWSTR};
    use wry::{WebView, WebViewExtWindows as _};

    use crate::app::image_menu::{ImageAct, MailImage, offered};

    /// WebView2's names for the items Nimbra's stand in for.
    const REPLACED: [&str; 2] = ["saveImageAs", "copyImage"];

    /// Which picture a menu is for.
    #[derive(Clone)]
    enum Under {
        /// The one with this address.
        At(String),
        /// The one here (the view's pixels): WebView2 leaves out an address over 2 MB, which
        /// a large picture in the mail itself has. The page is asked once an item is picked.
        Place(POINT),
    }

    /// The mail a menu's picture is in.
    #[derive(Clone)]
    struct Page {
        images: Rc<Cell<bool>>,
        account: Rc<RefCell<Option<String>>>,
        window: gpui::AnyWindowHandle,
    }

    impl Page {
        fn picked(&self, src: Option<&str>, act: ImageAct) {
            if let Some(src) = offered(src, self.images.get()) {
                let image = MailImage {
                    src,
                    alt: String::new(),
                    account: self.account.borrow().clone(),
                    window: self.window,
                };
                crate::integration::image_from_mail(image, act);
            }
        }
    }

    /// The address of the picture at `at`, asked of the page: one of Nimbra's own scripts,
    /// with two numbers in it and nothing of the mail's.
    fn address_at(at: POINT) -> String {
        format!(
            "(()=>{{const r=window.devicePixelRatio||1,\
             e=document.elementFromPoint({}/r,{}/r);\
             return e&&e.tagName==='IMG'?(e.currentSrc||e.src):'';}})()",
            at.x, at.y
        )
    }

    /// A string WebView2 hands over, which is freed.
    ///
    /// # Safety
    /// `read` fills in a string of WebView2's allocation, or fails.
    unsafe fn read(
        read: impl FnOnce(*mut PWSTR) -> windows::core::Result<()>,
    ) -> windows::core::Result<String> {
        let mut text = PWSTR::null();
        read(&mut text)?;
        Ok(webview2_com::take_pwstr(text))
    }

    /// The picture the menu is for; `None` when it is not for one that shows.
    ///
    /// # Safety
    /// The UI thread, with live arguments.
    unsafe fn under(
        args: &ICoreWebView2ContextMenuRequestedEventArgs,
        images: bool,
    ) -> windows::core::Result<Option<Under>> {
        // SAFETY: as the caller promises.
        unsafe {
            let target = args.ContextMenuTarget()?;
            let mut kind = COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND::default();
            target.Kind(&mut kind)?;
            if kind != COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND_IMAGE {
                return Ok(None);
            }
            let mut has = BOOL::default();
            target.HasSourceUri(&mut has)?;
            let src = if has.as_bool() {
                read(|text| target.SourceUri(text))?
            } else {
                String::new()
            };
            if src.is_empty() {
                let mut at = POINT::default();
                args.Location(&mut at)?;
                return Ok(Some(Under::Place(at)));
            }
            Ok(offered(Some(&src), images).map(Under::At))
        }
    }

    /// Does what an item says.
    fn pick(webview: &ICoreWebView2, page: &Page, under: &Under, act: ImageAct) {
        let at = match under {
            Under::At(src) => return page.picked(Some(src), act),
            Under::Place(at) => *at,
        };
        let page = page.clone();
        let answered = ExecuteScriptCompletedHandler::create(Box::new(move |result, answer| {
            result?;
            let src = serde_json::from_str::<String>(&answer).unwrap_or_default();
            page.picked(Some(&src), act);
            Ok(())
        }));
        // SAFETY: the UI thread, with the live webview the menu was opened in.
        let _ = unsafe { webview.ExecuteScript(&HSTRING::from(address_at(at)), &answered) };
    }

    pub(super) fn watch(
        view: &WebView,
        images: Rc<Cell<bool>>,
        account: Rc<RefCell<Option<String>>>,
        window: gpui::AnyWindowHandle,
    ) {
        // Older than these, WebView2's menu stays as it is.
        let (Ok(webview), Ok(environment)) = (
            view.webview().cast::<ICoreWebView2_11>(),
            view.environment().cast::<ICoreWebView2Environment9>(),
        ) else {
            return;
        };
        let page = Page {
            images,
            account,
            window,
        };
        let asked = ContextMenuRequestedEventHandler::create(Box::new(move |sender, args| {
            let (Some(sender), Some(args)) = (sender, args) else {
                return Ok(());
            };
            // SAFETY: WebView2 calls this on the UI thread with live arguments.
            unsafe {
                let Some(under) = under(&args, page.images.get())? else {
                    return Ok(());
                };
                let items = args.MenuItems()?;
                let mut count = 0;
                items.Count(&mut count)?;
                // Nimbra's go where the first of WebView2's own was, else on top.
                let mut first = 0;
                for at in (0..count).rev() {
                    let item = items.GetValueAtIndex(at)?;
                    let name = read(|text| item.Name(text))?;
                    if REPLACED.contains(&name.as_str()) {
                        items.RemoveValueAtIndex(at)?;
                        first = at;
                    }
                }
                for (after, act) in (0..).zip(ImageAct::ALL) {
                    let item = environment.CreateContextMenuItem(
                        &HSTRING::from(act.label().as_ref()),
                        None::<&IStream>,
                        COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                    )?;
                    let (sender, page, under) = (sender.clone(), page.clone(), under.clone());
                    let chosen = CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                        pick(&sender, &page, &under, act);
                        Ok(())
                    }));
                    let mut token = 0i64;
                    item.add_CustomItemSelected(&chosen, &mut token)?;
                    items.InsertValueAtIndex(first + after, &item)?;
                }
            }
            Ok(())
        }));
        let mut token = 0i64;
        // SAFETY: on the UI thread, with the live webview wry has just built.
        let _ = unsafe { webview.add_ContextMenuRequested(&asked, &mut token) };
    }
}

/// What of the view window shows and takes clicks.
mod region {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, RGN_DIFF, SetWindowRgn,
    };

    use super::Shown;

    /// Sets what of the window shows (`Shown`), a hole's corners rounded `round` across;
    /// with `redraw`, the window and what it uncovers are drawn again at once.
    ///
    /// Nothing showing is an empty region rather than a hidden window: WebView2 goes on
    /// drawing the page, so it is there the moment it shows again.
    ///
    /// # Safety
    /// Main thread, with a live window of the app's.
    pub(super) unsafe fn set(hwnd: HWND, shown: Shown, round: i32, redraw: bool) {
        unsafe {
            let (seen, hole) = match shown {
                Shown::All => {
                    SetWindowRgn(hwnd, None, redraw);
                    return;
                }
                Shown::Nothing => ((0, 0, 0, 0), None),
                Shown::Part(seen, hole) => (seen, hole),
            };
            let (left, top, right, bottom) = seen;
            let region = CreateRectRgn(left, top, right.max(left), bottom.max(top));
            if region.is_invalid() {
                return;
            }
            if let Some((left, top, right, bottom)) = hole {
                // No rounder than the hole is across.
                let round = round.min(right - left).min(bottom - top);
                // The rounded rectangle leaves out its right and bottom edges.
                let cut = CreateRoundRectRgn(left, top, right + 1, bottom + 1, round, round);
                if !cut.is_invalid() {
                    CombineRgn(Some(region), Some(region), Some(cut), RGN_DIFF);
                    let _ = DeleteObject(cut.into());
                }
            }
            // The window owns the region from here on.
            SetWindowRgn(hwnd, Some(region), redraw);
        }
    }
}

/// WebView2 says whether a navigation was the user's; wry does not pass that on. So this
/// is the view's only navigation handler. Each one is cancelled until shown to be a load
/// of ours, and whatever cannot be read stays cancelled.
mod click {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use webview2_com::{NavigationStartingEventHandler, NewWindowRequestedEventHandler};
    use windows::core::{BOOL, PWSTR};
    use wry::{WebView, WebViewExtWindows as _};

    use super::super::{Navigation, follow_link, navigation};

    pub(super) fn watch(
        view: &WebView,
        account: Rc<RefCell<Option<String>>>,
        window: gpui::AnyWindowHandle,
    ) -> Option<Rc<Cell<u32>>> {
        let loads = Rc::new(Cell::new(0));
        let webview = view.webview();
        let mut token = 0i64;
        let pending = loads.clone();
        let follow = Rc::new(move |link: &str| follow_link(link, account.borrow().clone(), window));
        let (followed, popped) = (follow.clone(), follow);
        let starting = NavigationStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            // SAFETY: WebView2 calls this on the UI thread with live arguments. The URI
            // is its allocation, which `take_pwstr` frees.
            unsafe {
                args.SetCancel(true)?;
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                let uri = webview2_com::take_pwstr(uri);
                let mut clicked = BOOL::default();
                args.IsUserInitiated(&mut clicked)?;
                match navigation(&uri, clicked.as_bool(), pending.get()) {
                    Navigation::Load => {
                        args.SetCancel(false)?;
                        pending.set(pending.get().saturating_sub(1));
                    }
                    Navigation::Open => followed(&uri),
                    Navigation::Stop => {}
                }
            }
            Ok(())
        }));
        let pop_up = NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            // SAFETY: as above.
            unsafe {
                args.SetHandled(true)?;
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                let uri = webview2_com::take_pwstr(uri);
                let mut clicked = BOOL::default();
                args.IsUserInitiated(&mut clicked)?;
                if navigation(&uri, clicked.as_bool(), 0) == Navigation::Open {
                    popped(&uri);
                }
            }
            Ok(())
        }));
        // SAFETY: on the UI thread, with the live webview wry has just built.
        unsafe {
            webview.add_NavigationStarting(&starting, &mut token).ok()?;
            webview.add_NewWindowRequested(&pop_up, &mut token).ok()?;
        }
        Some(loads)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_too_large_for_a_string_is_served() {
        assert!(fits_as_string(&"a".repeat(LARGEST_STRING / 2)));
        assert!(!fits_as_string(&"a".repeat(LARGEST_STRING / 2 + 1)));
        // Counted in UTF-16: a character outside the BMP is two units.
        assert!(fits_as_string(&"é".repeat(LARGEST_STRING / 2)));
        assert!(!fits_as_string(&"😀".repeat(LARGEST_STRING / 4 + 1)));
        let served: Served = Arc::new(Mutex::new(Some((3, Arc::from(&b"<p>Hi</p>"[..])))));
        let page = serve(&served, "/3");
        assert_eq!(page.status(), 200);
        assert_eq!(&page.body()[..], b"<p>Hi</p>");
        assert_eq!(page.headers()[header::REFERRER_POLICY], "no-referrer");
        // Only the page last handed over, at its own path.
        for path in ["/2", "/4", "/", "/3/x", "/03", ""] {
            assert_eq!(serve(&served, path).status(), 404, "{path}");
        }
        assert_eq!(serve(&Arc::default(), "/3").status(), 404);
    }

    #[test]
    fn the_page_scroll_becomes_wheel_units() {
        // A notch: 100 CSS pixels at three lines, down.
        assert_eq!(wheel_units("wheel 100 0", 1., 3), Some(-120));
        assert_eq!(wheel_units("wheel -100 0", 1., 3), Some(120));
        // Zoomed in, the same notch is fewer CSS pixels.
        assert_eq!(wheel_units("wheel 50 0", 2., 3), Some(-120));
        // Lines and pages.
        assert_eq!(wheel_units("wheel 3 1", 1., 3), Some(-120));
        assert_eq!(wheel_units("wheel 1 2", 1., 3), Some(-120));
        // Anything else is nothing.
        for message in [
            "wheel 0 0",
            "wheel NaN 0",
            "wheel inf 0",
            "wheel 1 3",
            "wheel 1",
            "wheel 1 0 0",
            "scroll 1 0",
            "",
        ] {
            assert_eq!(wheel_units(message, 1., 3), None, "{message}");
        }
        // Huge ones are held to what a message can carry.
        assert_eq!(wheel_units("wheel -1e12 0", 1., 3), Some(i16::MAX));
    }

    #[test]
    fn a_hidden_view_is_sized_but_not_moved() {
        let at = (0, 900, 800, 600);
        // Never put anywhere, or at another size: put there, though nothing of it shows.
        assert!(moves(None, at, Shown::Nothing));
        assert!(moves(Some((0, 0, 250, 250)), at, Shown::Nothing));
        // The same size elsewhere: left until it shows.
        assert!(!moves(Some((0, 700, 800, 600)), at, Shown::Nothing));
        assert!(moves(Some((0, 700, 800, 600)), at, Shown::All));
        assert!(!moves(Some(at), at, Shown::All));
    }

    #[test]
    fn a_view_returns_from_a_scroll_at_its_new_position() {
        let top = Cell::new(100);
        let revealed_at = Cell::new(None);
        place_window(
            Some(Shown::Nothing),
            Shown::All,
            true,
            |redraw| {
                assert!(redraw);
                revealed_at.set(Some(top.get()));
            },
            || top.set(154),
        );
        assert_eq!(revealed_at.get(), Some(154));
    }

    #[test]
    fn the_region_changes_only_when_what_shows_does() {
        let full = (10.3, 40.7, 600., 300.4);
        let clip = (0., 100., 800., 500.);
        let seen = |y: f32| visible_part((full.0, y, full.2, full.3), clip, 0.);
        let at = |y: f32| placement((full.0, y, full.2, full.3), Some(seen(y)), None, 1.5);
        // Wholly in the column: all of it shows at every step, at the same size.
        for y in [120.3, 121.1, 133.65, 150.] {
            let (place, shown) = at(y);
            assert_eq!(shown, Shown::All, "{y}");
            assert_eq!((place.2, place.3), (900, 451), "{y}");
        }
        // Cut by the column's top: only the part below it, its top where the column's is.
        let (place, shown) = at(80.);
        assert_eq!(shown, Shown::Part((0, 150 - place.1, 900, 451), None));
        // Out of the column, or aside (nothing of it inside its clip): nothing.
        assert_eq!(at(700.).1, Shown::Nothing);
        let aside = placement(full, Some((full.0, full.1, 0., 0.)), None, 1.5);
        assert_eq!(aside.1, Shown::Nothing);
        // A hole over the email moves with it; one outside what shows is none.
        let hole =
            |y: f32, hole| placement((full.0, y, full.2, full.3), Some(seen(y)), Some(hole), 1.);
        for y in [120., 140.5] {
            let (_, shown) = hole(y, (100., y + 50., 200., 80.));
            let (x, top) = ((100f32 - full.0).round() as i32, 50);
            assert_eq!(
                shown,
                Shown::Part((0, 0, 600, 300), Some((x, top, x + 200, top + 80))),
                "{y}"
            );
        }
        assert_eq!(hole(120., (100., 700., 200., 80.)).1, Shown::All);
        // Set where it is, all of it.
        assert_eq!(placement(full, None, None, 2.).1, Shown::All);
    }
}

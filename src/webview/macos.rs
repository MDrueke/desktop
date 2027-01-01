//! The email's web view on macOS: WKWebView through wry, with what wry does not offer
//! done through AppKit and WebKit directly. See `super` for what every platform's view
//! must do.

use super::{document, follow_link, leaves_app, peeked};
use wry::NewWindowResponse;
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{Rect, WebView, WebViewBuilder, WebViewBuilderExtMacos as _};

use super::Bounds;

thread_local! {
    /// The data store of every email's view: in memory only, so mail can keep nothing.
    static STORE: objc2::rc::Retained<objc2::runtime::AnyObject> = {
        use objc2::{class, msg_send};
        // SAFETY: main thread; the store is retained here for the app's life.
        unsafe {
            let store: *mut objc2::runtime::AnyObject =
                msg_send![class!(WKWebsiteDataStore), nonPersistentDataStore];
            objc2::rc::Retained::retain(store).expect("WebKit's in-memory store")
        }
    };
    /// The emails' views, while they live, the one made last at the end (`configuration`).
    static VIEWS: std::cell::RefCell<Vec<objc2::rc::Weak<objc2::runtime::AnyObject>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A new view's configuration: the shared in-memory store, and the web process of a view
/// that lives, the one made last, so one process draws every email instead of one each.
/// (WebKit shares a process only with a view named as related, which it has no public
/// setting for; without it each view gets its own process, as before.)
fn configuration() -> objc2::rc::Retained<objc2_web_kit::WKWebViewConfiguration> {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send, sel};
    // SAFETY: main thread (views are made there); every object is live, and the new
    // configuration is owned (+1) and handed to `Retained` as such.
    unsafe {
        let config: *mut AnyObject = msg_send![class!(WKWebViewConfiguration), new];
        let store = STORE.with(|store| objc2::rc::Retained::as_ptr(store).cast_mut());
        let _: () = msg_send![config, setWebsiteDataStore: store];
        let related = VIEWS.with(|views| {
            let mut views = views.borrow_mut();
            views.retain(|view| view.load().is_some());
            views.last().and_then(|view| view.load())
        });
        if let Some(related) = related {
            let shares: bool = msg_send![config, respondsToSelector: sel!(_setRelatedWebView:)];
            if shares {
                // The related view's process pool, set first: WebKit throws (and the app
                // aborts) when a related view's pool is not the configuration's, and the
                // WebKit of macOS 26 gives a new configuration a pool of its own instead
                // of taking the related view's.
                let theirs: *mut AnyObject = msg_send![&*related, configuration];
                let pool: *mut AnyObject = msg_send![theirs, processPool];
                let theirs_store: *mut AnyObject = msg_send![theirs, websiteDataStore];
                if !pool.is_null() && theirs_store == store {
                    let _: () = msg_send![config, setProcessPool: pool];
                    let _: () = msg_send![config, _setRelatedWebView: &*related];
                }
            }
        }
        objc2::rc::Retained::from_raw(config.cast()).expect("WKWebViewConfiguration")
    }
}

/// What `snapshot` answers in.
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Tiff;

/// Whether the view reaches the screen ahead of the app's frame around it while the
/// conversation scrolls (`super::moves_ahead_while_scrolling`). It does not: Core Animation
/// shows a view's new frame when the run loop commits, and a frame that moves one is
/// presented in that commit too (GPUI's `set_in_step_with_views`), so the email scrolls
/// itself, sharp, in step with the conversation around it.
pub const MOVES_AHEAD_WHILE_SCROLLING: bool = false;

/// The tallest email (points) a picture is taken of (`MailViews::take_snapshots`): as tall
/// as Metal draws one texture at one pixel per point, since it stands in while scrolling.
pub const TALLEST_PICTURE: f32 = 16384.;

pub struct HtmlView {
    view: WebView,
    /// The hole asked for (window points), and the one cut now (`apply_hole`): the size of
    /// the clipping view it is cut in and the hole in it, from its top-left corner.
    hole: std::cell::Cell<Option<Bounds>>,
    applied: std::cell::Cell<Option<((f32, f32), Bounds)>>,
    /// How far from the window's left edge the app draws over the view (`set_left`),
    /// and where the view was last placed (full, clip), to place it again when that
    /// changes.
    left: std::cell::Cell<f32>,
    last: std::cell::Cell<Option<(Bounds, Bounds)>>,
    /// Whether the view is on screen (`set_visible`), so ⌘C goes to it only then.
    shown: std::cell::Cell<bool>,
    /// Whether its column has put it in place (`place`). Until then it sits where wry
    /// made it, at the window's top-left corner, so it is not put on screen.
    placed: std::cell::Cell<bool>,
    /// The zoom last applied (`set_zoom`).
    zoom: std::cell::Cell<f32>,
    /// The account of the mail shown, for the `mailto:` links in it.
    account: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    /// Whether the mail shown may load its remote images, for its pictures' menu.
    images: std::rc::Rc<std::cell::Cell<bool>>,
    /// The view that clips it to a scrolling column (`place`), made the first time.
    clip: std::cell::Cell<Option<usize>>,
    /// Clicks on it are the app's (`set_click_through`).
    click_through: std::cell::Cell<bool>,
    /// Its id in the window's accessibility tree (`a11y_id`).
    a11y_id: gpui::SharedString,
}

impl HtmlView {
    /// Creates the (hidden) web view as a child of the app window, with `loaded` called
    /// each time a page has loaded (its images too).
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        Self::with_events(window, loaded, || {}, |_| {}, || {})
    }

    /// As `with_loaded`, with `ended` called when the process drawing the page has
    /// gone (macOS ends one under memory pressure or after sleep): the view is blank
    /// from then on, until a page is loaded in it again. `hovered` gets the link under
    /// the pointer as it moves, and `pressed` hears a click in the page as it starts.
    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        pressed: impl Fn() + 'static,
    ) -> Option<Self> {
        // In memory only, shared with the other emails' views (`configuration`).
        let builder = WebViewBuilder::new()
            .with_webview_configuration(configuration())
            .with_javascript_disabled()
            .with_devtools(false)
            .with_visible(false);
        let account = std::rc::Rc::new(std::cell::RefCell::new(None::<String>));
        let images = std::rc::Rc::new(std::cell::Cell::new(false));
        let follow = {
            let (account, window) = (account.clone(), window.window_handle());
            move |link: &str| {
                if leaves_app(link, click::followed()) {
                    follow_link(link, account.borrow().clone(), window);
                }
            }
        };
        let builder = builder
            // Not `document`: its height would be taken for the email's (`super::MEASURE`).
            .with_html("<!doctype html>")
            .with_navigation_handler({
                let follow = follow.clone();
                move |link| {
                    // The page we load ourselves arrives as about:blank; nothing else may
                    // replace it. Real links open in the browser instead.
                    if link == "about:blank" {
                        return true;
                    }
                    follow(&link);
                    false
                }
            })
            .with_new_window_req_handler(move |link, _| {
                follow(&link);
                NewWindowResponse::Deny
            });
        let builder = {
            use wry::WebViewBuilderExtDarwin as _;
            builder.with_on_web_content_process_terminate_handler(ended)
        };
        let builder = builder.with_on_page_load_handler(move |event, _| {
            if matches!(event, wry::PageLoadEvent::Finished) {
                loaded();
            }
        });
        let view = builder.build_as_child(window).ok()?;
        let a11y_id = {
            use wry::WebViewExtMacOS as _;
            let webview = view.webview();
            let webview = &*webview as *const _ as *mut objc2::runtime::AnyObject;
            // SAFETY: main thread, a live WKWebView that wry has just given its delegate.
            unsafe { click::watch(webview) };
            // SAFETY: as above.
            unsafe { hover::watch(webview, std::rc::Rc::new(hovered)) };
            press::watch(webview, std::rc::Rc::new(pressed));
            // SAFETY: as above.
            unsafe {
                picture::watch(
                    webview,
                    picture::Page {
                        images: images.clone(),
                        account: account.clone(),
                        window: window.window_handle(),
                        under: None,
                    },
                )
            };
            // SAFETY: a live object; the pointer is weak and reads as nil once it is gone.
            let weak = objc2::rc::Weak::new(unsafe { &*webview });
            VIEWS.with(|views| views.borrow_mut().push(weak));
            // SAFETY: main thread, a live WKWebView.
            unsafe { crate::appkit::name_for_a11y(webview, "email") }
        };
        Some(Self {
            a11y_id,
            view,
            shown: std::cell::Cell::new(false),
            placed: std::cell::Cell::new(false),
            zoom: std::cell::Cell::new(1.),
            hole: std::cell::Cell::new(None),
            applied: std::cell::Cell::new(None),
            left: std::cell::Cell::new(0.),
            last: std::cell::Cell::new(None),
            account,
            images,
            clip: std::cell::Cell::new(None),
            click_through: std::cell::Cell::new(false),
        })
    }

    /// The id that puts the email's page in the window's accessibility tree at the element
    /// with this `accessibility_id` (`appkit::name_for_a11y`), where VoiceOver reads it.
    pub fn a11y_id(&self) -> gpui::SharedString {
        self.a11y_id.clone()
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
    pub fn set_hole(&self, hole: Option<(f32, f32, f32, f32)>) {
        self.hole.set(hole);
        if let Some((full, clip)) = self.last.get() {
            self.apply_hole(super::visible_part(full, clip, self.left.get()));
        }
    }

    /// Something of the app's own floats over the window from its left edge to `left`
    /// (window points; 0 for nothing), such as the hidden sidebar sliding in: the view is
    /// clipped short of it, so the app shows there in full and takes the clicks. Only
    /// the clip moves, never the page, so the email is not laid out again.
    pub fn set_left(&self, left: f32) {
        if (self.left.replace(left) - left).abs() < 0.01 {
            return;
        }
        if let Some((full, clip)) = self.last.get() {
            self.place(full, clip);
        }
    }

    /// Cuts the hole in the view that clips the email to `seen` (`clip`), in that view's
    /// own coordinates. It holds what of the email is on screen, so while a tall email
    /// scrolls under a hole that stays put, neither moves and the mask is not cut again;
    /// it is only when the hole or that view's size changes. The mask is also no taller
    /// than the window, where on the web view it was as tall as the email, and a mask has
    /// its layer drawn offscreen. Nothing is cut while nothing of the email shows
    /// (scrolled away, or set aside while its picture stands in): the `place` that shows
    /// it again cuts what is wanted then.
    fn apply_hole(&self, seen: Bounds) {
        let Some(container) = self.clip.get() else {
            return;
        };
        if seen.2 <= 0. || seen.3 <= 0. {
            return;
        }
        let cut = super::hole_within(seen, self.hole.get()).map(|hole| ((seen.2, seen.3), hole));
        if self.applied.replace(cut) == cut {
            return;
        }
        let hole = cut.map(|(_, (x, y, w, h))| (x as f64, y as f64, w as f64, h as f64));
        // SAFETY: main thread, the live container `place` made; see `hole::set`.
        unsafe { hole::set(container as *mut objc2::runtime::AnyObject, hole) };
    }

    /// Loads a mail of `account` (its id; `None` for a page that is not one).
    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        self.account.replace(account.map(str::to_string));
        self.images.set(images);
        self.load(&document(body, images));
    }

    /// Loads a whole page made by the app as it is, with its own policy: the print
    /// page (`print::document`).
    pub fn show_page(&self, page: &str) {
        self.account.replace(None);
        self.images.set(false);
        self.load(page);
    }

    fn load(&self, html: &str) {
        let shown = self.view.load_html(html);
        let _ = shown;
    }

    /// Asks the print page whether it is ready (`print::READY`); `answer` gets what
    /// it says.
    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        let _ = self
            .view
            .evaluate_script_with_callback(crate::print::READY, answer);
    }

    /// Position and size in window points.
    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        let _ = self.view.set_bounds(Rect {
            position: LogicalPosition::new(x as f64, y as f64).into(),
            size: LogicalSize::new(width.max(1.) as f64, height.max(1.) as f64).into(),
        });
    }

    /// Places the whole email at `full` (window points) and shows only the part of it
    /// inside `clip`, such as the scrolling column it is in: nothing outside `clip` is
    /// drawn or takes a click. When nothing of it is inside (scrolled away, or set aside
    /// while its picture stands in, `reading::email_frame`), it is clipped to nothing but
    /// not hidden: WebKit may let a hidden page's tiles go, and the email would come back
    /// blank for a moment when a scroll ends.
    pub fn place(&self, full: (f32, f32, f32, f32), clip: (f32, f32, f32, f32)) {
        use objc2::runtime::AnyObject;
        use wry::WebViewExtMacOS as _;
        let seen = super::visible_part(full, clip, self.left.get());
        self.last.set(Some((full, clip)));
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut AnyObject;
        // SAFETY: main thread, a live WKWebView inside the app's view; see `clip`.
        unsafe {
            let container = match self.clip.get() {
                Some(container) => container as *mut AnyObject,
                None => {
                    let Some(container) = clip::wrap(webview) else {
                        return;
                    };
                    self.clip.set(Some(container as usize));
                    clip::click_through(container as usize, self.click_through.get());
                    container
                }
            };
            clip::place(container, webview, full, seen);
            clip::show(container, self.shown.get());
        }
        self.now_placed();
        self.apply_hole(seen);
    }

    /// The first time it is in place: shown now if it was asked to be meanwhile.
    fn now_placed(&self) {
        if !self.placed.replace(true) && self.shown.get() {
            let _ = self.view.set_visible(true);
        }
    }

    /// A picture of the whole email as it is drawn now (TIFF), for `answer`; `None` when
    /// WebKit made none. The app draws it in the email's place while things move
    /// (`reading::email_frame`), as the app's drawing and the web view's reach the
    /// screen at different times. Made at `per_point` pixels to each point, as the app
    /// keeps it (`mail_views::picture_scale`): WebKit draws it at that size, where a tall
    /// email's picture taken at the screen's pixels took four times the memory on its way
    /// to being shrunk.
    pub fn snapshot(&self, per_point: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut AnyObject;
        // SAFETY: main thread, a live WKWebView; the configuration is owned (+1) and
        // handed over as such.
        unsafe {
            let bounds: crate::appkit::NSRect = msg_send![webview, bounds];
            let window: *mut AnyObject = msg_send![webview, window];
            let scale: f64 = if window.is_null() {
                1.
            } else {
                msg_send![window, backingScaleFactor]
            };
            let config: *mut AnyObject = msg_send![class!(WKSnapshotConfiguration), new];
            // The picture's width in points, which WebKit draws at the screen's pixels: so
            // that it comes `per_point` pixels to each of the view's points.
            let points = bounds.size.width * f64::from(per_point.max(1.)) / scale.max(1.);
            let width: *mut AnyObject = msg_send![class!(NSNumber), numberWithDouble: points];
            let _: () = msg_send![config, setSnapshotWidth: width];
            take_snapshot(webview, config, answer);
        }
    }

    /// Clear (`false`) or as it is: a clear view still lays out and paints its page, so
    /// it shows at once, painted, when made opaque again.
    pub fn set_opaque(&self, opaque: bool) {
        use objc2::msg_send;
        use objc2::runtime::AnyObject;
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut AnyObject;
        let alpha: f64 = if opaque { 1. } else { 0. };
        // SAFETY: main thread, a live WKWebView.
        unsafe {
            let _: () = msg_send![webview, setAlphaValue: alpha];
        }
    }

    /// A picture of the page's top `height` points, at the screen's pixels (`snapshot`
    /// takes all of it).
    pub fn snapshot_top(&self, height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut AnyObject;
        // SAFETY: main thread, a live WKWebView; the configuration is owned (+1) and
        // handed over as such.
        unsafe {
            let bounds: crate::appkit::NSRect = msg_send![webview, bounds];
            let config: *mut AnyObject = msg_send![class!(WKSnapshotConfiguration), new];
            // From the page's top, whichever way the view counts.
            let flipped: bool = msg_send![webview, isFlipped];
            let height = f64::from(height).min(bounds.size.height);
            let top = if !flipped {
                bounds.size.height - height
            } else {
                0.
            };
            let rect = crate::appkit::NSRect::new(0., top, bounds.size.width, height);
            let _: () = msg_send![config, setRect: rect];
            take_snapshot(webview, config, answer);
        }
    }

    /// Where the pointer is in `window`, while a button is held down. Asked of AppKit: a
    /// press in the page is WebKit's, and GPUI is not told of its moves.
    pub fn held_at(&self, window: &gpui::Window) -> Option<gpui::Point<gpui::Pixels>> {
        use objc2::msg_send;
        if !crate::blur::mouse_down() {
            return None;
        }
        let ns_window = crate::appkit::ns_window(window)?;
        // SAFETY: main thread; a live NSWindow, which only says where the pointer is.
        let at: crate::appkit::NSPoint =
            unsafe { msg_send![ns_window, mouseLocationOutsideOfEventStream] };
        // From the window's bottom-left corner; GPUI's points are from its top-left.
        let height = window.viewport_size().height;
        Some(gpui::point(
            gpui::px(at.x as f32),
            height - gpui::px(at.y as f32),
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

    /// Whether the keyboard is in the email (it was clicked last), for ⌘C.
    pub fn focused(&self) -> bool {
        self.shown.get() && self.has_keyboard()
    }

    /// Whether the system's keyboard is in this view, shown or not: a view hidden or
    /// dropped while it has it keeps it, and typing in the app's own fields goes nowhere.
    fn has_keyboard(&self) -> bool {
        use objc2::msg_send;
        use objc2::runtime::AnyObject;
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut AnyObject;
        // SAFETY: main thread, a live WKWebView; the first responder is checked to be a
        // view before it is asked about its place.
        unsafe {
            let window: *mut AnyObject = msg_send![webview, window];
            if window.is_null() {
                return false;
            }
            let first: *mut AnyObject = msg_send![window, firstResponder];
            if first.is_null() {
                return false;
            }
            let is_view: bool = msg_send![first, isKindOfClass: objc2::class!(NSView)];
            is_view && msg_send![first, isDescendantOf: webview]
        }
    }

    /// GPUI's scale for the view's window: only Linux places views in pixels itself.
    pub fn set_scale(&self, _scale: f32) {}

    /// Sizes the email up or down with the mail text size (1 is as the sender made it).
    pub fn set_zoom(&self, zoom: f32) {
        if self.zoom.replace(zoom) != zoom {
            // Unsupported before macOS 11; the email then shows at its own size.
            let _ = self.view.zoom(f64::from(zoom));
        }
    }

    /// Gives the keyboard back to the app's own view. A click in the email gives it to
    /// the web view, and hiding the view (a panel opening over it) does not take it back.
    pub fn blur(&self) {
        let _ = self.view.focus_parent();
    }

    /// Whether clicks on the email go to the app under it: a draft's, which opens it to be
    /// written.
    pub fn set_click_through(&self, through: bool) {
        if self.click_through.replace(through) == through {
            return;
        }
        if through && self.has_keyboard() {
            self.blur();
        }
        if let Some(container) = self.clip.get() {
            clip::click_through(container, through);
        }
    }

    pub fn set_visible(&self, visible: bool) {
        if !visible && self.has_keyboard() {
            self.blur();
        }
        self.shown.set(visible);
        let _ = self.view.set_visible(visible && self.placed.get());
        if let Some(container) = self.clip.get() {
            // SAFETY: main thread, the live container `place` made. Its hole's
            // click-through view is inside it, hidden with it.
            unsafe { clip::show(container as *mut objc2::runtime::AnyObject, visible) };
        }
    }

    /// ⌘C: copies what is selected in the email, as WebKit does itself (text with its
    /// formatting). The app takes ⌘C as its own key before the view sees it, so it is
    /// handed on here. False when the view isn't on screen.
    pub fn copy(&self) -> bool {
        if !self.shown.get() {
            return false;
        }
        {
            use objc2::msg_send;
            use objc2::runtime::AnyObject;
            use wry::WebViewExtMacOS as _;
            let webview = self.view.webview();
            let webview = &*webview as *const _ as *mut AnyObject;
            let nothing: *mut AnyObject = std::ptr::null_mut();
            // SAFETY: main thread, a live WKWebView; copy: is its NSResponder action.
            unsafe {
                let _: () = msg_send![webview, copy: nothing];
            }
        }
        true
    }

    /// Opens the system print panel for what the view shows, with the paper's margins
    /// (points) around it: the page itself has none.
    pub fn print(&self) {
        {
            let options = wry::PrintOptions {
                margins: wry::PrintMargin {
                    top: 40.,
                    right: 44.,
                    bottom: 40.,
                    left: 44.,
                },
            };
            let _ = wry::WebViewExtDarwin::print_with_options(&self.view, &options);
        }
    }

    /// Makes the page see a light or dark colour scheme, following the app's theme
    /// rather than the system's. Emails that ship dark-mode styles then use them;
    /// with `darken`, light emails get a dark page too (macOS only). Takes effect at
    /// the next `show`.
    pub fn set_dark(&self, dark: bool, darken: bool) {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send, sel};
        use wry::WebViewExtMacOS as _;

        let name = if dark {
            c"NSAppearanceNameDarkAqua"
        } else {
            c"NSAppearanceNameAqua"
        };
        let webview = self.view.webview();
        // SAFETY: called on the main thread with a live WKWebView (an NSView), and the
        // appearance name is one of AppKit's two built-in constants.
        unsafe {
            let view = &*webview as *const _ as *mut AnyObject;
            let name: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: name.as_ptr()];
            let appearance: *mut AnyObject = msg_send![class!(NSAppearance), appearanceNamed: name];
            if !appearance.is_null() {
                let _: () = msg_send![view, setAppearance: appearance];
            }
            let manager = self.view.manager();
            let manager = &*manager as *const _ as *mut AnyObject;
            let darkened = restyle::install(manager, dark && darken);
            // See-through while darkening: before the page's first paint WebKit would
            // show white, and the app's dark surface is what lies under the view.
            let draws = sel!(_setDrawsBackground:);
            let can: bool = msg_send![view, respondsToSelector: draws];
            if can {
                let _: () = msg_send![view, _setDrawsBackground: !darkened];
            }
        }
    }
}

/// Whether the navigation being decided is a link someone followed. wry's handler only
/// gets the URL, so the view's navigation delegate is given a subclass that notes WebKit's
/// navigation type and then lets wry decide as before. Without it no link leaves the app.
mod click {
    use std::cell::Cell;

    use objc2::runtime::ClassBuilder;
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{msg_send, sel};

    /// WKNavigationTypeLinkActivated. A refresh, a redirect or a load is `Other` (-1).
    const LINK_ACTIVATED: isize = 0;
    const GATE: &std::ffi::CStr = c"NimbraClickGate";

    #[link(name = "objc")]
    unsafe extern "C" {
        fn object_setClass(object: *mut AnyObject, class: *const AnyClass) -> *const AnyClass;
    }

    thread_local! {
        static FOLLOWED: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn followed() -> bool {
        FOLLOWED.with(Cell::get)
    }

    extern "C" fn decide(
        this: &AnyObject,
        _: Sel,
        view: *mut AnyObject,
        action: *mut AnyObject,
        reply: *mut AnyObject,
    ) {
        let Some(wrys) = AnyClass::get(GATE).and_then(AnyClass::superclass) else {
            return;
        };
        // SAFETY: WebKit calls this on the main thread with live objects; they are passed
        // on untouched to the method this overrides, which answers before it returns.
        unsafe {
            let kind: isize = msg_send![action, navigationType];
            FOLLOWED.with(|f| f.set(kind == LINK_ACTIVATED));
            let _: () = msg_send![super(this, wrys),
                webView: view,
                decidePolicyForNavigationAction: action,
                decisionHandler: reply];
            FOLLOWED.with(|f| f.set(false));
        }
    }

    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    pub(super) unsafe fn watch(view: *mut AnyObject) {
        // SAFETY: main thread and a live WKWebView built by wry, as the caller promises.
        unsafe {
            let delegate: *mut AnyObject = msg_send![view, navigationDelegate];
            if delegate.is_null() {
                return;
            }
            let gate = match AnyClass::get(GATE) {
                Some(gate) => gate,
                None => {
                    let Some(mut decl) = ClassBuilder::new(GATE, (*delegate).class()) else {
                        return;
                    };
                    decl.add_method(
                        sel!(webView:decidePolicyForNavigationAction:decisionHandler:),
                        decide as extern "C" fn(_, _, _, _, _),
                    );
                    decl.register()
                }
            };
            // Only a delegate of the class the gate extends: it adds no fields to it.
            if gate.superclass() == Some((*delegate).class()) {
                object_setClass(delegate, gate);
            }
        }
    }
}

/// Where the link under the pointer goes. WebKit tells the view's UI delegate as the
/// pointer moves (`_webView:mouseDidMoveOverElement:withFlags:userInfo:`, as Safari's
/// status bar hears it), with the page's JavaScript off. wry's delegate has no such
/// method, so it is given a subclass with one, as `click` does.
mod hover {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use objc2::runtime::ClassBuilder;
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{msg_send, sel};

    const HOVER: &std::ffi::CStr = c"NimbraHoverGate";

    type Heard = Rc<dyn Fn(Option<String>)>;

    #[link(name = "objc")]
    unsafe extern "C" {
        fn object_setClass(object: *mut AnyObject, class: *const AnyClass) -> *const AnyClass;
    }

    thread_local! {
        /// Each view's listener, by its view.
        static HEARD: RefCell<HashMap<usize, Heard>> = RefCell::new(HashMap::new());
    }

    extern "C" fn moved(
        _: &AnyObject,
        _: Sel,
        view: *mut AnyObject,
        hit: *mut AnyObject,
        _: usize,
        _: *mut AnyObject,
    ) {
        // SAFETY: WebKit calls this on the main thread with a live _WKHitTestResult (or nil).
        unsafe { super::picture::over(view, hit) };
        let Some(heard) = HEARD.with(|map| map.borrow().get(&(view as usize)).cloned()) else {
            return;
        };
        // SAFETY: WebKit calls this on the main thread with a live _WKHitTestResult (or
        // nil); its link is an NSURL or nil, and its text is copied before it can go.
        let link = unsafe {
            let url: *mut AnyObject = if hit.is_null() {
                std::ptr::null_mut()
            } else {
                msg_send![hit, absoluteLinkURL]
            };
            let text: *mut AnyObject = if url.is_null() {
                std::ptr::null_mut()
            } else {
                msg_send![url, absoluteString]
            };
            let utf8: *const std::ffi::c_char = if text.is_null() {
                std::ptr::null()
            } else {
                msg_send![text, UTF8String]
            };
            (!utf8.is_null()).then(|| {
                std::ffi::CStr::from_ptr(utf8)
                    .to_string_lossy()
                    .into_owned()
            })
        };
        heard(super::peeked(link.as_deref()));
    }

    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    pub(super) unsafe fn watch(view: *mut AnyObject, heard: Heard) {
        // SAFETY: main thread and a live WKWebView built by wry, as the caller promises.
        unsafe {
            let delegate: *mut AnyObject = msg_send![view, UIDelegate];
            if delegate.is_null() {
                return;
            }
            let gate = match AnyClass::get(HOVER) {
                Some(gate) => gate,
                None => {
                    let Some(mut decl) = ClassBuilder::new(HOVER, (*delegate).class()) else {
                        return;
                    };
                    decl.add_method(
                        sel!(_webView:mouseDidMoveOverElement:withFlags:userInfo:),
                        moved as extern "C" fn(_, _, _, _, _, _),
                    );
                    decl.register()
                }
            };
            // Only a delegate of the class the gate extends: it adds no fields to it.
            if gate.superclass() != Some((*delegate).class()) {
                return;
            }
            object_setClass(delegate, gate);
            // WebKit notes what a delegate answers when it is set: set again, it hears.
            let none: *mut AnyObject = std::ptr::null_mut();
            let _: () = msg_send![view, setUIDelegate: none];
            let _: () = msg_send![view, setUIDelegate: delegate];
            HEARD.with(|map| map.borrow_mut().insert(view as usize, heard));
        }
    }

    pub(super) fn forget(view: *mut AnyObject) {
        HEARD.with(|map| map.borrow_mut().remove(&(view as usize)));
    }
}

/// The items WebKit's own menu has for a picture. Its Copy Image works as it is and stays;
/// Download Image and Open Image in New Window do nothing in an email's view, which neither
/// downloads nor opens windows, so Nimbra's Save image as… and Open image (`image_menu`)
/// take their places. AppKit asks the view under the pointer (`willOpenMenu:withEvent:`)
/// before it shows the menu; which picture it is for is the one `hover` last heard of.
mod picture {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::rc::Rc;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, Imp, Sel};
    use objc2::{class, msg_send, sel};

    use crate::app::image_menu::{ImageAct, MailImage, offered};

    const COPY: &[u8] = b"WKMenuItemIdentifierCopyImage";
    const DOWNLOAD: &[u8] = b"WKMenuItemIdentifierDownloadImage";
    const NEW_WINDOW: &[u8] = b"WKMenuItemIdentifierOpenImageInNewWindow";

    /// What the menu needs to know of a view.
    pub(super) struct Page {
        /// Whether its mail's remote images are loaded.
        pub(super) images: Rc<Cell<bool>>,
        pub(super) account: Rc<RefCell<Option<String>>>,
        pub(super) window: gpui::AnyWindowHandle,
        /// The address (an NSURL) of the picture under the pointer. Kept as it is: one in
        /// the mail itself holds the whole picture, and the pointer moves often.
        pub(super) under: Option<Retained<AnyObject>>,
    }

    thread_local! {
        /// Each view's, by its view.
        static PAGES: RefCell<HashMap<usize, Page>> = RefCell::new(HashMap::new());
        /// The picture the menu shown last is for.
        static PICKED: RefCell<Option<MailImage>> = const { RefCell::new(None) };
        /// Whom Nimbra's items tell: made once, never let go (a menu item does not own it).
        static TARGET: Cell<*mut AnyObject> = const { Cell::new(std::ptr::null_mut()) };
    }

    /// Notes the picture under the pointer in `view`.
    ///
    /// # Safety
    /// Main thread only, with a live _WKHitTestResult or nil.
    pub(super) unsafe fn over(view: *mut AnyObject, hit: *mut AnyObject) {
        // SAFETY: as the caller promises; the address is an NSURL or nil, retained here.
        let under = unsafe {
            let known: bool =
                !hit.is_null() && msg_send![hit, respondsToSelector: sel!(absoluteImageURL)];
            if known {
                let url: *mut AnyObject = msg_send![hit, absoluteImageURL];
                Retained::retain(url)
            } else {
                None
            }
        };
        PAGES.with(|pages| {
            if let Some(page) = pages.borrow_mut().get_mut(&(view as usize)) {
                page.under = under;
            }
        });
    }

    /// The text of an NSString; `None` for nil.
    ///
    /// # Safety
    /// A live NSString or nil.
    unsafe fn text(string: *mut AnyObject) -> Option<String> {
        if string.is_null() {
            return None;
        }
        // SAFETY: a live NSString, whose bytes are copied before it can go.
        unsafe {
            let utf8: *const std::ffi::c_char = msg_send![string, UTF8String];
            (!utf8.is_null()).then(|| {
                std::ffi::CStr::from_ptr(utf8)
                    .to_string_lossy()
                    .into_owned()
            })
        }
    }

    /// The picture a menu opening in `view` now is for, if the menu may have items for it.
    fn shown(view: *mut AnyObject) -> Option<MailImage> {
        PAGES.with(|pages| {
            let pages = pages.borrow();
            let page = pages.get(&(view as usize))?;
            let url = page.under.as_ref()?;
            // SAFETY: main thread, an NSURL this keeps.
            let src = unsafe {
                let string: *mut AnyObject = msg_send![&**url, absoluteString];
                text(string)
            };
            Some(MailImage {
                src: offered(src.as_deref(), page.images.get())?,
                alt: String::new(),
                account: page.account.borrow().clone(),
                window: page.window,
            })
        })
    }

    fn picked(act: ImageAct) {
        if let Some(image) = PICKED.with(|picked| picked.borrow_mut().take()) {
            crate::integration::image_from_mail(image, act);
        }
    }

    extern "C" fn save(_: &AnyObject, _: Sel, _: *mut AnyObject) {
        picked(ImageAct::Save);
    }

    extern "C" fn open(_: &AnyObject, _: Sel, _: *mut AnyObject) {
        picked(ImageAct::Open);
    }

    /// Whom the items tell; nil if its class can't be made.
    fn target() -> *mut AnyObject {
        TARGET.with(|target| {
            if target.get().is_null()
                && let Some(mut decl) = ClassBuilder::new(c"NimbraPictureMenu", class!(NSObject))
            {
                // SAFETY: the signatures are those of a menu item's action.
                unsafe {
                    decl.add_method(sel!(nimbraSaveImage:), save as extern "C" fn(_, _, _));
                    decl.add_method(sel!(nimbraOpenImage:), open as extern "C" fn(_, _, _));
                }
                // SAFETY: a class of NSObject's, made with `new` and never let go.
                target.set(unsafe { msg_send![decl.register(), new] });
            }
            target.get()
        })
    }

    /// One of Nimbra's items.
    ///
    /// # Safety
    /// Main thread only, with a live `target`.
    unsafe fn item(
        act: ImageAct,
        action: Sel,
        target: *mut AnyObject,
    ) -> Option<Retained<AnyObject>> {
        let title = std::ffi::CString::new(act.label().as_ref()).ok()?;
        // SAFETY: main thread; the item made is owned (+1) and handed over as such.
        unsafe {
            let title: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: title.as_ptr()];
            let none: *mut AnyObject =
                msg_send![class!(NSString), stringWithUTF8String: c"".as_ptr()];
            if title.is_null() || none.is_null() {
                return None;
            }
            let item: *mut AnyObject = msg_send![class!(NSMenuItem), alloc];
            let item: *mut AnyObject =
                msg_send![item, initWithTitle: title, action: action, keyEquivalent: none];
            let item = Retained::from_raw(item)?;
            let _: () = msg_send![&*item, setTarget: target];
            Some(item)
        }
    }

    /// Where the item WebKit calls `name` is in `menu`.
    ///
    /// # Safety
    /// Main thread only, with a live NSMenu.
    unsafe fn place(menu: *mut AnyObject, name: &[u8]) -> Option<isize> {
        // SAFETY: main thread and a live menu; an item's identifier is an NSString or nil.
        unsafe {
            let count: isize = msg_send![menu, numberOfItems];
            (0..count).find(|at| {
                let item: *mut AnyObject = msg_send![menu, itemAtIndex: *at];
                let id: *mut AnyObject = msg_send![item, identifier];
                text(id).is_some_and(|id| id.as_bytes() == name)
            })
        }
    }

    extern "C" fn will_open(this: &AnyObject, _: Sel, menu: *mut AnyObject, event: *mut AnyObject) {
        // SAFETY: AppKit calls this on the main thread with live objects.
        unsafe {
            let _: () =
                msg_send![super(this, class!(WKWebView)), willOpenMenu: menu, withEvent: event];
            PICKED.with(|picked| picked.borrow_mut().take());
            // Only a menu WebKit made for a picture, whatever the pointer was last over.
            if menu.is_null() || place(menu, COPY).is_none() {
                return;
            }
            let Some(image) = shown(this as *const AnyObject as *mut AnyObject) else {
                return;
            };
            let target = target();
            if target.is_null() {
                return;
            }
            let (Some(save), Some(open)) = (
                item(ImageAct::Save, sel!(nimbraSaveImage:), target),
                item(ImageAct::Open, sel!(nimbraOpenImage:), target),
            ) else {
                return;
            };
            for gone in [DOWNLOAD, NEW_WINDOW] {
                if let Some(at) = place(menu, gone) {
                    let _: () = msg_send![menu, removeItemAtIndex: at];
                }
            }
            let Some(copy) = place(menu, COPY) else {
                return;
            };
            let _: () = msg_send![menu, insertItem: &*open, atIndex: copy + 1];
            let _: () = msg_send![menu, insertItem: &*save, atIndex: copy];
            PICKED.with(|picked| picked.replace(Some(image)));
        }
    }

    /// Has `view`'s menu pass by here. The method is added to wry's web view class, as
    /// `clip::take_scrolls` adds its own, and does nothing in a view not watched.
    ///
    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    pub(super) unsafe fn watch(view: *mut AnyObject, page: Page) {
        // SAFETY: main thread and a live WKWebView built by wry, as the caller promises.
        unsafe {
            // What `class` answers is the class itself, also under key-value observing.
            let own: *const AnyClass = msg_send![view, class];
            if own.is_null() || std::ptr::eq(own, class!(WKWebView)) {
                return;
            }
            let will_open: extern "C" fn(&AnyObject, Sel, *mut AnyObject, *mut AnyObject) =
                will_open;
            // Refused (and harmless) when the class has the method already. The signature is
            // -[NSView willOpenMenu:withEvent:]'s.
            let _ = objc2::ffi::class_addMethod(
                own.cast_mut(),
                sel!(willOpenMenu:withEvent:),
                std::mem::transmute::<
                    extern "C" fn(&AnyObject, Sel, *mut AnyObject, *mut AnyObject),
                    Imp,
                >(will_open),
                c"v@:@@".as_ptr(),
            );
        }
        PAGES.with(|pages| pages.borrow_mut().insert(view as usize, page));
    }

    pub(super) fn forget(view: *mut AnyObject) {
        PAGES.with(|pages| pages.borrow_mut().remove(&(view as usize)));
    }
}

/// A click in an email's page, as it starts, for the app to let go of what it had picked
/// in its own text. The page keeps the click: one watch over the app's presses (AppKit's
/// local monitor) finds the view under the pointer.
mod press {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::rc::Rc;

    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    /// NSEventMaskLeftMouseDown.
    const LEFT_DOWN_MASK: u64 = 1 << 1;

    type Heard = Rc<dyn Fn()>;

    thread_local! {
        /// Each view's listener, by its view.
        static HEARD: RefCell<HashMap<usize, Heard>> = RefCell::new(HashMap::new());
        static WATCHING: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn watch(view: *mut AnyObject, heard: Heard) {
        HEARD.with(|map| map.borrow_mut().insert(view as usize, heard));
        if WATCHING.with(|w| w.replace(true)) {
            return;
        }
        let handler = block2::RcBlock::new(|event: *mut AnyObject| -> *mut AnyObject {
            // SAFETY: AppKit calls this on the main thread with a live mouse-down event.
            unsafe { pressed(event) };
            event
        });
        // SAFETY: main thread; the monitor and its block live as long as the app.
        unsafe {
            let monitor: *mut AnyObject = msg_send![
                class!(NSEvent),
                addLocalMonitorForEventsMatchingMask: LEFT_DOWN_MASK,
                handler: &*handler
            ];
            if !monitor.is_null() {
                let _: *mut AnyObject = msg_send![monitor, retain];
            }
        }
        std::mem::forget(handler);
    }

    pub(super) fn forget(view: *mut AnyObject) {
        HEARD.with(|map| map.borrow_mut().remove(&(view as usize)));
    }

    /// Tells the view under the event's pointer, if it is an email's (or inside one).
    unsafe fn pressed(event: *mut AnyObject) {
        // SAFETY: a live event on the main thread; its window, content view and the view
        // hit are checked for nil, and the listeners' views are live (dropped views go).
        unsafe {
            let window: *mut AnyObject = msg_send![event, window];
            if window.is_null() {
                return;
            }
            let content: *mut AnyObject = msg_send![window, contentView];
            if content.is_null() {
                return;
            }
            // `hitTest:` takes a point in the view's superview, the window's frame view.
            let at: crate::appkit::NSPoint = msg_send![event, locationInWindow];
            let frame: *mut AnyObject = msg_send![content, superview];
            let at: crate::appkit::NSPoint = if frame.is_null() {
                at
            } else {
                let none: *mut AnyObject = std::ptr::null_mut();
                msg_send![frame, convertPoint: at, fromView: none]
            };
            let hit: *mut AnyObject = msg_send![content, hitTest: at];
            if hit.is_null() {
                return;
            }
            let heard = HEARD.with(|map| {
                map.borrow()
                    .iter()
                    .find(|(view, _)| {
                        let view = **view as *mut AnyObject;
                        msg_send![hit, isDescendantOf: view]
                    })
                    .map(|(_, heard)| heard.clone())
            });
            if let Some(heard) = heard {
                heard();
            }
        }
    }
}

/// Puts `dark_mail.js` in, or takes it out. wry's own script calls always run in the
/// page's world, so this goes to WebKit directly for a world the mail cannot reach.
mod restyle {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};

    /// Whether the script is in.
    ///
    /// # Safety
    /// Main thread only, with the live WKUserContentController of a view that shows mail.
    pub(super) unsafe fn install(manager: *mut AnyObject, on: bool) -> bool {
        // SAFETY: main thread and a live WKUserContentController, as the caller promises.
        unsafe {
            // This also drops wry's message stub, which the mail view has no use for.
            let _: () = msg_send![manager, removeAllUserScripts];
            if !on {
                return false;
            }
            let (Some(strings), Some(worlds), Some(scripts), Ok(source)) = (
                AnyClass::get(c"NSString"),
                AnyClass::get(c"WKContentWorld"),
                AnyClass::get(c"WKUserScript"),
                std::ffi::CString::new(super::super::dark_mail()),
            ) else {
                return false;
            };
            let name: *mut AnyObject = msg_send![strings, stringWithUTF8String: c"Nimbra".as_ptr()];
            let world: *mut AnyObject = msg_send![worlds, worldWithName: name];
            let source: *mut AnyObject = msg_send![strings, stringWithUTF8String: source.as_ptr()];
            if world.is_null() || source.is_null() {
                return false;
            }
            let script: *mut AnyObject = msg_send![scripts, alloc];
            // WKUserScriptInjectionTimeAtDocumentStart = 0.
            let script: *mut AnyObject = msg_send![script,
                initWithSource: source,
                injectionTime: 0isize,
                forMainFrameOnly: true,
                inContentWorld: world];
            if script.is_null() {
                return false;
            }
            let _: () = msg_send![manager, addUserScript: script];
            let _: () = msg_send![script, release];
            true
        }
    }
}

/// A web view inside a scrolling column: it sits in a view of its own that clips it,
/// so the part of the email scrolled out of the column is neither drawn nor clicked.
mod clip {
    use crate::appkit::NSRect as Rect;
    use objc2::runtime::ClassBuilder;
    use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
    use objc2::{class, msg_send, sel};

    thread_local! {
        /// The containers whose clicks are the app's (`click_through`).
        static THROUGH: std::cell::RefCell<std::collections::HashSet<usize>> =
            std::cell::RefCell::default();
    }

    /// Whether mouse events over `container` go to the app's view under it, as if the
    /// container and its web view were not there.
    pub(super) fn click_through(container: usize, through: bool) {
        THROUGH.with(|set| {
            let mut set = set.borrow_mut();
            if through {
                set.insert(container);
            } else {
                set.remove(&container);
            }
        });
    }

    /// A plain view, flipped so that its subview's frame reads from the top; the pointer
    /// finds nothing in it while its clicks are the app's (`click_through`).
    fn class() -> &'static AnyClass {
        if let Some(class) = AnyClass::get(c"NimbraClipView") {
            return class;
        }
        extern "C" fn flipped(_: &AnyObject, _: Sel) -> Bool {
            Bool::YES
        }
        extern "C" fn hit_test(
            this: &AnyObject,
            _: Sel,
            point: crate::appkit::NSPoint,
        ) -> *mut AnyObject {
            let container = this as *const AnyObject as usize;
            if THROUGH.with(|set| set.borrow().contains(&container)) {
                return std::ptr::null_mut();
            }
            // SAFETY: AppKit calls this on the main thread with a live view.
            unsafe { msg_send![super(this, class!(NSView)), hitTest: point] }
        }
        let mut decl =
            ClassBuilder::new(c"NimbraClipView", class!(NSView)).expect("class name free");
        // SAFETY: the signatures match -[NSView isFlipped] and -[NSView hitTest:].
        unsafe {
            decl.add_method(sel!(isFlipped), flipped as extern "C" fn(_, _) -> _);
            decl.add_method(sel!(hitTest:), hit_test as extern "C" fn(_, _, _) -> _);
        }
        decl.register()
    }

    #[link(name = "objc")]
    unsafe extern "C" {
        fn class_addMethod(
            class: *const AnyClass,
            name: Sel,
            imp: extern "C" fn(&AnyObject, Sel, *mut AnyObject),
            types: *const std::ffi::c_char,
        ) -> Bool;
    }

    /// Up and down scrolling over an email in a column scrolls the column: the email is as
    /// tall as its page, so it has nothing to scroll itself. A sideways scroll stays with
    /// the email (one wider than the column), as does any scroll over another web view.
    extern "C" fn scroll_wheel(this: &AnyObject, _: Sel, event: *mut AnyObject) {
        // SAFETY: AppKit calls this on the main thread with a live view and event.
        unsafe {
            let container: *mut AnyObject = msg_send![this, superview];
            let clipped = !container.is_null() && {
                let is: bool = msg_send![container, isKindOfClass: class()];
                is
            };
            if clipped {
                let dx: f64 = msg_send![event, scrollingDeltaX];
                let dy: f64 = msg_send![event, scrollingDeltaY];
                let app: *mut AnyObject = msg_send![container, superview];
                if dy.abs() >= dx.abs() && !app.is_null() {
                    let _: () = msg_send![app, scrollWheel: event];
                    return;
                }
            }
            let _: () = msg_send![super(this, class!(WKWebView)), scrollWheel: event];
        }
    }

    /// The mouse's back and forward buttons (AppKit's buttons 3 and 4) over an email in a
    /// column go to the app, which goes back or forward as anywhere else in the window;
    /// other buttons stay with the email.
    extern "C" fn other_mouse(this: &AnyObject, cmd: Sel, event: *mut AnyObject) {
        // SAFETY: AppKit calls this on the main thread with a live view and event.
        unsafe {
            let down = cmd == sel!(otherMouseDown:);
            let container: *mut AnyObject = msg_send![this, superview];
            let button: isize = msg_send![event, buttonNumber];
            let app: *mut AnyObject = if (button == 3 || button == 4) && !container.is_null() {
                let clipped: bool = msg_send![container, isKindOfClass: class()];
                if clipped {
                    msg_send![container, superview]
                } else {
                    std::ptr::null_mut()
                }
            } else {
                std::ptr::null_mut()
            };
            match (app.is_null(), down) {
                (false, true) => msg_send![app, otherMouseDown: event],
                (false, false) => msg_send![app, otherMouseUp: event],
                (true, true) => msg_send![super(this, class!(WKWebView)), otherMouseDown: event],
                (true, false) => msg_send![super(this, class!(WKWebView)), otherMouseUp: event],
            }
        }
    }

    /// Gives wry's web view class the `scroll_wheel` above, once. The method is added to
    /// the class, never by changing a view's class: AppKit's key-value observing already
    /// replaces that, and taking its place makes removing the view throw.
    ///
    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    unsafe fn take_scrolls(webview: *mut AnyObject) {
        // SAFETY: main thread and a live WKWebView built by wry, as the caller promises.
        unsafe {
            // What `class` answers is the class itself, also under key-value observing.
            let own: *const AnyClass = msg_send![webview, class];
            if own.is_null() || std::ptr::eq(own, class!(WKWebView)) {
                return;
            }
            // Refused (and harmless) when the class has the method already.
            let _ = class_addMethod(own, sel!(scrollWheel:), scroll_wheel, c"v@:@".as_ptr());
            for name in [sel!(otherMouseDown:), sel!(otherMouseUp:)] {
                let _ = class_addMethod(own, name, other_mouse, c"v@:@".as_ptr());
            }
        }
    }

    /// Puts the web view in a clipping view where it was, and makes it hand its up and
    /// down scrolling to the app (`take_scrolls`). The container is owned by the web
    /// view's superview.
    ///
    /// # Safety
    /// Main thread only, with a live WKWebView inside the app's view.
    pub(super) unsafe fn wrap(webview: *mut AnyObject) -> Option<*mut AnyObject> {
        // SAFETY: main thread and a live WKWebView inside the app's view, as the caller promises.
        unsafe {
            let parent: *mut AnyObject = msg_send![webview, superview];
            if parent.is_null() {
                return None;
            }
            let container: *mut AnyObject = msg_send![class(), alloc];
            let frame: Rect = msg_send![webview, frame];
            let container: *mut AnyObject = msg_send![container, initWithFrame: frame];
            if container.is_null() {
                return None;
            }
            // Clipping is on by default before macOS 14, and a switch since.
            let clips = sel!(setClipsToBounds:);
            let can: bool = msg_send![container, respondsToSelector: clips];
            if can {
                let _: () = msg_send![container, setClipsToBounds: true];
            }
            // NSWindowBelow = -1, relative to none: under every other native view, such
            // as the composer's editor. An email is part of the page under them, as the
            // app's own drawing is.
            let none: *mut AnyObject = std::ptr::null_mut();
            let _: () =
                msg_send![parent, addSubview: container, positioned: -1isize, relativeTo: none];
            let _: () = msg_send![container, release];
            // wry keeps its own reference to the web view, so it lives through the move.
            let _: () = msg_send![webview, removeFromSuperview];
            let _: () = msg_send![container, addSubview: webview];
            // Its frame is set in full each time (`place`), never resized along.
            let _: () = msg_send![webview, setAutoresizingMask: 0usize];
            // Its content stays at the top of its frame. By itself a web view on a Mac moves
            // its page down by what of its frame is under the window's title bar, as worked
            // out after each move: an email scrolled up under the bar, in full screen where
            // that bar's height comes and goes, jumped up and down a little as it scrolled.
            let adjusts = sel!(_setAutomaticallyAdjustsContentInsets:);
            let can: bool = msg_send![webview, respondsToSelector: adjusts];
            if can {
                let _: () = msg_send![webview, _setAutomaticallyAdjustsContentInsets: false];
            }
            take_scrolls(webview);
            Some(container)
        }
    }

    /// The container at `seen` and the web view at `full` in it, both in window points
    /// from the top left. With nothing of it to see, the container is clipped to nothing
    /// and the web view only kept at its size (its page is laid out at its width), not
    /// moved: WebKit hears of every move, at each step of a scroll.
    ///
    /// # Safety
    /// Main thread only, with the container `wrap` made and its web view.
    pub(super) unsafe fn place(
        container: *mut AnyObject,
        webview: *mut AnyObject,
        full: (f32, f32, f32, f32),
        seen: (f32, f32, f32, f32),
    ) {
        // SAFETY: main thread, the container `wrap` made and its web view, as the caller promises.
        unsafe {
            let parent: *mut AnyObject = msg_send![container, superview];
            if parent.is_null() {
                return;
            }
            let (x, y, w, h) = (seen.0 as f64, seen.1 as f64, seen.2 as f64, seen.3 as f64);
            let parent_flipped: bool = msg_send![parent, isFlipped];
            let y_in_parent = if parent_flipped {
                y
            } else {
                let bounds: Rect = msg_send![parent, bounds];
                bounds.size.height - y - h
            };
            let outer = Rect::new(x, y_in_parent, w, h);
            let inner = Rect::new(
                full.0 as f64 - x,
                full.1 as f64 - y,
                (full.2 as f64).max(1.),
                (full.3 as f64).max(1.),
            );
            let old: Rect = msg_send![container, frame];
            if old != outer {
                let _: () = msg_send![container, setFrame: outer];
            }
            let old: Rect = msg_send![webview, frame];
            if w > 0. && h > 0. {
                if old != inner {
                    let _: () = msg_send![webview, setFrame: inner];
                }
            } else if old.size != inner.size {
                let _: () = msg_send![webview, setFrameSize: inner.size];
            }
        }
    }

    /// # Safety
    /// Main thread only, with the container `wrap` made.
    pub(super) unsafe fn show(container: *mut AnyObject, shown: bool) {
        // SAFETY: main thread and the container `wrap` made, as the caller promises.
        unsafe {
            let _: () = msg_send![container, setHidden: !shown];
        }
    }

    /// Takes the container away with the web view.
    ///
    /// # Safety
    /// Main thread only, with the container `wrap` made.
    pub(super) unsafe fn remove(container: *mut AnyObject) {
        // SAFETY: main thread and the container `wrap` made, as the caller promises.
        unsafe {
            let _: () = msg_send![container, removeFromSuperview];
        }
    }
}

/// The hole: a mask on the layer of the view that clips the web view (`clip`; even-odd, so
/// the rounded rectangle is left out), and an empty view laid over it. That view handles
/// no events itself, so AppKit passes clicks and scrolls there up to the app's own view.
mod hole {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::ffi::c_void;

    use crate::appkit::{NSPoint as Point, NSRect as CgRect};
    use objc2::runtime::ClassBuilder;
    use objc2::runtime::{AnyClass, AnyObject, Sel};
    use objc2::{class, msg_send, sel};

    /// CoreGraphics' opaque CGPath, only ever behind a pointer (`CGPathRef`).
    enum CGPath {}
    // SAFETY: `CGPathRef`'s encoding, `^{CGPath=}`, which debug builds check messages against.
    unsafe impl objc2::RefEncode for CGPath {
        const ENCODING_REF: objc2::Encoding =
            objc2::Encoding::Pointer(&objc2::Encoding::Struct("CGPath", &[]));
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPathCreateMutable() -> *mut CGPath;
        fn CGPathAddRect(path: *mut CGPath, transform: *const c_void, rect: CgRect);
        fn CGPathAddRoundedRect(
            path: *mut CGPath,
            transform: *const c_void,
            rect: CgRect,
            corner_width: f64,
            corner_height: f64,
        );
        fn CGPathRelease(path: *mut CGPath);
    }

    thread_local! {
        /// The empty view over each container's hole (retained by the container).
        static SHIELDS: RefCell<HashMap<usize, usize>> = RefCell::new(HashMap::new());
    }

    /// An empty view whose hit test answers with the app's own view (its container's
    /// superview), so every mouse event over it goes straight to the app, as if the web
    /// view under it were not there.
    fn pass_through_class() -> &'static AnyClass {
        if let Some(class) = AnyClass::get(c"NimbraPassThroughView") {
            return class;
        }
        extern "C" fn hit_test(this: &AnyObject, _: Sel, point: Point) -> *mut AnyObject {
            // SAFETY: AppKit calls this on the main thread with a live view; `point` is in
            // the superview's coordinates, like the view's frame.
            unsafe {
                let hidden: bool = msg_send![this, isHidden];
                let frame: CgRect = msg_send![this, frame];
                let inside = point.x >= frame.origin.x
                    && point.x < frame.origin.x + frame.size.width
                    && point.y >= frame.origin.y
                    && point.y < frame.origin.y + frame.size.height;
                let container: *mut AnyObject = msg_send![this, superview];
                if hidden || !inside || container.is_null() {
                    return std::ptr::null_mut();
                }
                msg_send![container, superview]
            }
        }
        let mut decl =
            ClassBuilder::new(c"NimbraPassThroughView", class!(NSView)).expect("class name free");
        // SAFETY: the signature matches -[NSView hitTest:] (NSPoint in, NSView out).
        unsafe {
            decl.add_method(sel!(hitTest:), hit_test as extern "C" fn(_, _, _) -> _);
        }
        decl.register()
    }

    fn rect(x: f64, y: f64, width: f64, height: f64) -> CgRect {
        CgRect::new(x, y, width, height)
    }

    /// Takes the container's click-through view away (when the web view goes).
    ///
    /// # Safety
    /// Main thread only.
    pub(super) unsafe fn remove(container: *mut AnyObject) {
        if let Some(shield) = SHIELDS.with(|s| s.borrow_mut().remove(&(container as usize))) {
            // SAFETY: main thread; the shield is a subview the live container retains, and
            // `Drop` takes it out before the container goes (`clip::remove`).
            unsafe {
                let _: () = msg_send![shield as *mut AnyObject, removeFromSuperview];
            }
        }
    }

    /// Opens (`Some`, from the container's top-left corner) or closes the hole.
    ///
    /// # Safety
    /// Main thread only, with the live container `clip::wrap` made.
    pub(super) unsafe fn set(container: *mut AnyObject, hole: Option<(f64, f64, f64, f64)>) {
        // SAFETY: main thread and the live container `clip::wrap` made, as the caller promises.
        unsafe {
            let key = container as usize;
            let _: () = msg_send![container, setWantsLayer: true];
            let layer: *mut AnyObject = msg_send![container, layer];
            let shield = SHIELDS
                .with(|s| s.borrow().get(&key).copied())
                .map(|p| p as *mut AnyObject);
            let Some((x, y, w, h)) = hole else {
                if !layer.is_null() {
                    let nil: *mut AnyObject = std::ptr::null_mut();
                    let _: () = msg_send![layer, setMask: nil];
                }
                if let Some(shield) = shield {
                    let _: () = msg_send![shield, setHidden: true];
                }
                return;
            };
            // The mask, in the layer's coordinates: from the top in a flipped view (the
            // container is), whatever its layer says. (On the web view, where it was cut
            // before, the layer's `isGeometryFlipped` said no, and taken at its word the
            // hole moved twice as far as the email scrolled.)
            let bounds: CgRect = msg_send![container, bounds];
            let flipped: bool = msg_send![container, isFlipped];
            if !layer.is_null() {
                let my = if flipped {
                    y
                } else {
                    bounds.size.height - y - h
                };
                let path = CGPathCreateMutable();
                CGPathAddRect(path, std::ptr::null(), bounds);
                // CoreGraphics takes no corner more than half the hole across.
                let round = 18f64.min(w / 2.).min(h / 2.);
                CGPathAddRoundedRect(path, std::ptr::null(), rect(x, my, w, h), round, round);
                let mask: *mut AnyObject = msg_send![class!(CAShapeLayer), layer];
                let _: () = msg_send![mask, setFrame: bounds];
                let _: () = msg_send![mask, setPath: path];
                let rule: *mut AnyObject =
                    msg_send![class!(NSString), stringWithUTF8String: c"even-odd".as_ptr()];
                let _: () = msg_send![mask, setFillRule: rule];
                let _: () = msg_send![layer, setMask: mask];
                CGPathRelease(path);
            }
            // The empty view over the hole, in the container over the web view, so it moves
            // and hides with it. A little wider than the hole, so whatever sits on top can
            // be grabbed at its very edge (the email still shows there; only the mouse goes
            // to the app).
            const REACH: f64 = 8.;
            let top = if flipped {
                y - REACH
            } else {
                bounds.size.height - y - h - REACH
            };
            let target = rect(x - REACH, top, w + 2. * REACH, h + 2. * REACH);
            let shield = match shield {
                Some(shield) => shield,
                None => {
                    let shield: *mut AnyObject = msg_send![pass_through_class(), alloc];
                    let shield: *mut AnyObject = msg_send![shield, initWithFrame: target];
                    // On top of the container's subviews: over the web view.
                    let _: () = msg_send![container, addSubview: shield];
                    let _: () = msg_send![shield, release];
                    SHIELDS.with(|s| s.borrow_mut().insert(key, shield as usize));
                    shield
                }
            };
            let _: () = msg_send![shield, setFrame: target];
            let _: () = msg_send![shield, setHidden: false];
        }
    }
}

impl Drop for HtmlView {
    fn drop(&mut self) {
        use wry::WebViewExtMacOS as _;
        if self.has_keyboard() {
            self.blur();
        }
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut objc2::runtime::AnyObject;
        hover::forget(webview);
        press::forget(webview);
        picture::forget(webview);
        if let Some(container) = self.clip.get() {
            let container = container as *mut objc2::runtime::AnyObject;
            // SAFETY: main thread, the container `place` made, which wry's web view
            // leaves with (its own drop takes it out of the container); see `hole::remove`.
            unsafe {
                hole::remove(container);
                clip::click_through(container as usize, false);
                clip::remove(container);
            }
        }
    }
}

/// Has WebKit take a picture of `webview` as `config` (a WKSnapshotConfiguration, owned
/// and released here once WebKit has it) says, and gives it to `answer` as TIFF.
///
/// # Safety
/// Main thread, with a live WKWebView and an owned configuration.
unsafe fn take_snapshot(
    webview: *mut objc2::runtime::AnyObject,
    config: *mut objc2::runtime::AnyObject,
    answer: impl Fn(Option<Vec<u8>>) + 'static,
) {
    use objc2::msg_send;
    let handler = block2::RcBlock::new(
        move |image: *mut objc2::runtime::AnyObject, _: *mut objc2::runtime::AnyObject| {
            // SAFETY: WebKit calls this on the main thread with an NSImage or nil.
            answer(unsafe { tiff_of(image.cast()) });
        },
    );
    // SAFETY: as the caller promises; the block is copied to the heap and kept until it is
    // called.
    unsafe {
        let _: () =
            msg_send![webview, takeSnapshotWithConfiguration: config, completionHandler: &*handler];
        let _: () = msg_send![config, release];
    }
}

/// An NSImage's pixels as TIFF (uncompressed, so quick to make and to read back).
///
/// # Safety
/// Main thread, with an NSImage or nil.
unsafe fn tiff_of(image: *mut objc2::runtime::AnyObject) -> Option<Vec<u8>> {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    if image.is_null() {
        return None;
    }
    // SAFETY: main thread and an NSImage (nil is returned above), as the caller promises.
    unsafe {
        let data: *mut AnyObject = msg_send![image, TIFFRepresentation];
        if data.is_null() {
            return None;
        }
        let length: usize = msg_send![data, length];
        let bytes: *const std::ffi::c_void = msg_send![data, bytes];
        (!bytes.is_null() && length > 0)
            .then(|| std::slice::from_raw_parts(bytes.cast::<u8>(), length).to_vec())
    }
}

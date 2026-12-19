//! An email's WPE web view, drawn by the app: its frames are pictures the app paints where
//! the email is (`paint`), in the same frame as everything around it, and the app's mouse and
//! keyboard go to it. See `super::super` for what every platform's view must do.
//!
//! As the app draws it, nothing native sits over the window: what the app draws over the
//! email (a floating reply, the hidden sidebar, notices, the link it peeks) is simply drawn
//! after it, so holes, notches and the left cut are not needed (`set_hole`, `set_left`,
//! `set_notches` do nothing), nor pictures standing in while things move (`snapshot`).
//!
//! - The view is never taller than `tallest`: a taller email is shown through a view that
//!   tall, its page scrolled to the part on screen (`anchor_for`). Each frame says where it
//!   was scrolled to (its tag), and is drawn there.
//! - Up and down scrolling over the email is the conversation's (GPUI's own scroll event,
//!   left to the column); sideways scrolling goes to the page.
//! - The page's own scripts never run (`enable-javascript-markup` off, `glue.c`); Nimbra's
//!   run: `dark_mail.js`, only in a page carrying this view's own mark (`mark`), and the
//!   measuring.

use std::cell::{Cell, RefCell};
use std::ffi::{CString, c_char, c_int, c_void};
use std::rc::Rc;

use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, FocusHandle, Hitbox, HitboxBehavior, KeyDownEvent,
    KeyUpEvent, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    ScrollDelta, ScrollEvent, Window, point, px,
};

use super::{Event, Sink, VIEWS, fns, loader, run};
use crate::webview::tiles::{Frame, PENDING};
use crate::webview::{Bounds as Rect, anchor_for, dark_script, document_with, head, mark};

/// The tallest the view is made, in points, and in device pixels: taller emails are shown
/// through it, scrolled.
const TALLEST: f32 = 3000.;
const TALLEST_PIXELS: f32 = 8192.;

/// The tallest the view is at `scale`.
fn tallest(scale: f32) -> f32 {
    TALLEST.min(TALLEST_PIXELS / scale.max(0.5))
}

/// The app's dark surface, under a darkened email before it is recoloured (as `dark_mail.js`).
fn dark_surface() -> (f64, f64, f64) {
    let [r, g, b] = crate::theme::Theme::dark_surface();
    (r as f64 / 255., g as f64 / 255., b as f64 / 255.)
}

/// The main thread's side of a view, shared with what draws it and its events (`super`).
pub(super) struct Shared {
    id: u64,
    pub(super) window: gpui::AnyWindowHandle,
    pub(super) loaded: Box<dyn Fn()>,
    pub(super) ended: Box<dyn Fn()>,
    pub(super) hovered: Box<dyn Fn(Option<String>)>,
    /// The account of the mail shown, for the `mailto:` links in it.
    pub(super) account: RefCell<Option<String>>,
    /// This view's mark, for the pages it darkens (`mark`).
    mark: String,
    darkened: Cell<bool>,
    /// The scale (device pixels a point) and zoom last given.
    scale: Cell<f32>,
    zoom: Cell<f32>,
    /// The view's size as last given, in points.
    given: Cell<(i32, i32)>,
    /// Asked to be on screen (`set_visible`), and whether WebKit was told it is.
    shown: Cell<bool>,
    visible: Cell<bool>,
    /// Where the email is and what of it shows, as its column last placed it (window
    /// points): `None` until then, and for a view that is never drawn (`set_bounds`).
    last: Cell<Option<(Rect, Rect)>>,
    /// How far down the email its page is asked to be scrolled (points; `anchor_for`).
    anchor: Cell<f32>,
    pub(super) frame: RefCell<Frame>,
    cursor: Cell<CursorStyle>,
    /// Made at its first paint (a focus handle needs the app).
    focus: RefCell<Option<FocusHandle>>,
    /// Whether the keyboard is in the email: clicked, and not given back since.
    keyboard: Cell<bool>,
    /// The mouse buttons pressed in the email, still down: their moves and release go to it
    /// wherever the pointer is.
    pressed: Cell<u32>,
    /// The pointer was over it at the last move.
    inside: Cell<bool>,
    /// Where the last right-click was, in window points, for the menu.
    right_click: Cell<gpui::Point<Pixels>>,
}

/// The email's view on Linux through WPE.
pub struct WpeView {
    shared: Rc<Shared>,
}

/// What a right-click in an email (or the message editor, `super::editor`) offers: Nimbra
/// shows it in its own menu (`menus.rs`).
pub struct EmailMenu {
    /// The window the email is in, and where in it the menu opens (window points).
    pub window: gpui::AnyWindowHandle,
    pub at: gpui::Point<Pixels>,
    pub items: Vec<EmailMenuItem>,
    /// Does what an item says, in the view it was opened in.
    picked: Picked,
}

/// What picking an item of an `EmailMenu` does.
type Picked = Box<dyn Fn(&EmailMenuItem, &mut App)>;

#[derive(Clone, Debug, PartialEq)]
pub enum EmailMenuItem {
    /// The link under the pointer, to the system's browser (or Nimbra's composer).
    OpenLink(String),
    CopyLink(String),
    /// A spelling suggestion for the word clicked in the editor: its place among the
    /// suggestions, and the word.
    Guess(usize, String),
    /// The editor's: what is selected, and the clipboard.
    Cut,
    /// What is selected in the email.
    Copy,
    Paste,
    SelectAll,
}

impl EmailMenu {
    /// A menu for the view at `window`, `at`, whose items `picked` does.
    pub(crate) fn new(
        window: gpui::AnyWindowHandle,
        at: gpui::Point<Pixels>,
        items: Vec<EmailMenuItem>,
        picked: impl Fn(&EmailMenuItem, &mut App) + 'static,
    ) -> Self {
        Self {
            window,
            at,
            items,
            picked: Box::new(picked),
        }
    }

    /// Does what `item` says, as the user picked it.
    pub fn pick(&self, item: &EmailMenuItem, cx: &mut App) {
        (self.picked)(item, cx);
    }
}

impl Shared {
    /// Does what an item of its menu says.
    fn pick(&self, item: &EmailMenuItem, cx: &mut App) {
        let view = self;
        match item {
            EmailMenuItem::OpenLink(link) => {
                // A link WebKit said is under the pointer: only one that may leave the app.
                if crate::webview::leaves_app(link, true) {
                    crate::webview::follow_link(link, view.account.borrow().clone(), view.window);
                }
            }
            EmailMenuItem::CopyLink(link) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(link.clone()))
            }
            EmailMenuItem::Copy => view.editing("Copy"),
            EmailMenuItem::SelectAll => view.editing("SelectAll"),
            // Only the editor's menu has these.
            EmailMenuItem::Guess(..) | EmailMenuItem::Cut | EmailMenuItem::Paste => {}
        }
    }
}

/// The items of an email's menu: the link's, when on one (only a link that may leave the
/// app), Copy with something selected, and Select all.
fn menu_items(link: Option<String>, flags: i32) -> Vec<EmailMenuItem> {
    const SELECTION: i32 = 1;
    let mut items = Vec::new();
    if let Some(link) = link.filter(|link| crate::webview::is_external_link(link)) {
        items.push(EmailMenuItem::OpenLink(link.clone()));
        items.push(EmailMenuItem::CopyLink(link));
    }
    if flags & SELECTION != 0 {
        items.push(EmailMenuItem::Copy);
    }
    items.push(EmailMenuItem::SelectAll);
    items
}

/// The glue's view and its sink, by id, on WebKit's thread.
type Made = (loader::View, *mut Sink);

thread_local! {
    static MADE: RefCell<std::collections::HashMap<u64, Made>> = RefCell::default();
}

/// Runs `work` with view `id`'s glue view and sink on WebKit's thread, if it is still there.
fn on_view(id: u64, work: impl FnOnce(&'static super::Fns, loader::View, &Sink) + Send + 'static) {
    run(move || {
        let Some(fns) = fns() else {
            return;
        };
        let Some((view, sink)) = MADE.with(|made| made.borrow().get(&id).copied()) else {
            return;
        };
        // SAFETY: made in `with_events`, freed only in `drop`, both on this thread.
        work(fns, view, unsafe { &*sink });
    });
}

fn c_string(text: &str) -> CString {
    // A NUL in a page is a parse error, and nothing in a script.
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

/// A script's answer, back from the glue: `data` is the boxed closure `evaluate` made.
extern "C" fn answered(data: *mut c_void, result: *const c_char) {
    // SAFETY: made by `evaluate`, handed back exactly once.
    let answer = unsafe { Box::from_raw(data.cast::<Box<dyn FnOnce(Option<String>) + Send>>()) };
    answer(super::text(result));
}

impl WpeView {
    /// Its node once its page is bound (`super::a11y::host`): the `accessibility_id` it
    /// takes, and whether a screen reader reads the page there; `None` until bound.
    pub fn a11y_host(&self) -> Option<(gpui::SharedString, bool)> {
        super::a11y::host(self.shared.id)
    }

    /// Creates the (hidden) web view, with `loaded` called each time a page has loaded.
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        Self::with_events(window, loaded, || {}, |_| {}, || {})
    }

    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        // The app draws the page: its window's own presses reach the app.
        _pressed: impl Fn() + 'static,
    ) -> Option<Self> {
        if !super::installed() {
            return None;
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let scale = super::page_scale(window.scale_factor());
        let mark = mark();
        let script = c_string(&dark_script(&mark));
        let made = run(move || {
            let Some(fns) = fns() else {
                return;
            };
            let sink = Box::into_raw(Box::new(Sink {
                id,
                editor: false,
                loads: Cell::new(0),
                size: Cell::new((0, 0)),
            }));
            // SAFETY: WebKit's thread; the sink lives until the view is freed (`drop`).
            let view = unsafe { (fns.nimbra_wpe_view_new)(sink.cast(), 1, 1, scale as f64) };
            if view.is_null() {
                // SAFETY: made just above, handed to nothing.
                drop(unsafe { Box::from_raw(sink) });
                super::tell(Event::Ended(id));
                return;
            }
            // SAFETY: a view just made; a NUL-terminated script.
            unsafe { (fns.nimbra_wpe_view_add_script)(view, script.as_ptr()) };
            MADE.with(|made| made.borrow_mut().insert(id, (view, sink)));
        });
        if !made {
            return None;
        }
        let shared = Rc::new(Shared {
            id,
            window: window.window_handle(),
            loaded: Box::new(loaded),
            ended: Box::new(ended),
            hovered: Box::new(hovered),
            account: RefCell::new(None),
            mark,
            darkened: Cell::new(false),
            scale: Cell::new(scale),
            zoom: Cell::new(1.),
            given: Cell::new((1, 1)),
            shown: Cell::new(false),
            visible: Cell::new(false),
            last: Cell::new(None),
            anchor: Cell::new(0.),
            frame: RefCell::default(),
            cursor: Cell::new(CursorStyle::Arrow),
            focus: RefCell::new(None),
            keyboard: Cell::new(false),
            pressed: Cell::new(0),
            inside: Cell::new(false),
            right_click: Cell::new(point(px(0.), px(0.))),
        });
        VIEWS.with(|views| views.borrow_mut().insert(id, Rc::downgrade(&shared)));
        Some(Self { shared })
    }

    /// The app draws over the email itself: nothing to cut out of it.
    pub fn set_hole(&self, _hole: Option<Rect>) {}
    pub fn set_left(&self, _left: f32) {}
    pub fn set_notches(&self, _notches: &[Rect]) {}

    /// Loads a mail of `account` (its id; `None` for a page that is not one).
    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        let s = &self.shared;
        s.account.replace(account.map(str::to_string));
        self.load(&document_with(
            body,
            images,
            &head(&s.mark, s.darkened.get()),
        ));
    }

    /// Loads a whole page made by the app as it is, with its own policy: the print page.
    pub fn show_page(&self, page: &str) {
        self.shared.account.replace(None);
        self.load(page);
    }

    fn load(&self, html: &str) {
        // A new page starts at its top.
        self.shared.anchor.set(0.);
        let html = c_string(html);
        on_view(self.shared.id, move |fns, view, sink| {
            sink.loads.set(sink.loads.get() + 1);
            // SAFETY: a live view, a NUL-terminated page.
            unsafe { (fns.nimbra_wpe_view_load_html)(view, html.as_ptr()) };
        });
        self.place_again();
    }

    /// Runs one of Nimbra's own scripts in the page; `answer` gets its result, if it has one.
    fn evaluate(&self, script: &str, answer: impl FnOnce(Option<String>) + Send + 'static) {
        let script = c_string(script);
        let answer: Box<dyn FnOnce(Option<String>) + Send> = Box::new(answer);
        let data = Box::into_raw(Box::new(answer)) as usize;
        on_view(self.shared.id, move |fns, view, _| {
            // SAFETY: a live view; `answered` takes the box back, once.
            unsafe {
                (fns.nimbra_wpe_view_evaluate)(view, script.as_ptr(), answered, data as *mut c_void)
            };
        });
    }

    /// Asks the print page whether it is ready (`print::READY`); `answer` gets what it says.
    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        self.evaluate(crate::print::READY, move |result| {
            answer(result.unwrap_or_default())
        });
    }

    /// Position and size in window points: laid out at that size, not drawn.
    pub fn set_bounds(&self, _x: f32, _y: f32, width: f32, height: f32) {
        self.resize(width, height);
    }

    /// Places the whole email at `full` (window points), of which `clip` shows.
    pub fn place(&self, full: Rect, clip: Rect) {
        let s = &self.shared;
        s.last.set(Some((full, clip)));
        let seen = crate::webview::visible_part(full, clip, 0.);
        let height = full.3.clamp(1., tallest(s.scale.get()));
        let anchor = anchor_for(s.anchor.get(), seen, full, height);
        if (anchor - s.anchor.get()).abs() > 0.25 {
            s.anchor.set(anchor);
            let css = (anchor / s.zoom.get().max(0.01)) as f64;
            on_view(s.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_scroll_to)(view, css, anchor as f64) };
            });
        }
        self.resize(full.2, height);
        self.update_visible();
    }

    fn place_again(&self) {
        if let Some((full, clip)) = self.shared.last.get() {
            self.place(full, clip);
        }
    }

    fn resize(&self, width: f32, height: f32) {
        let size = (width.round().max(1.) as i32, height.ceil().max(1.) as i32);
        if self.shared.given.replace(size) != size {
            on_view(self.shared.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_resize)(view, size.0, size.1) };
            });
        }
    }

    /// Only the Mac's view draws clear over a picture (`mail_views`): here it is always
    /// drawn as it is.
    pub fn set_opaque(&self, _opaque: bool) {}

    /// No picture of the page's top for the next launch (only the Mac's view makes one).
    pub fn snapshot_top(&self, _height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }

    /// No picture to stand in for the email while things move: the app draws the email
    /// itself, in step with everything else.
    pub fn snapshot(&self, _per_point: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }

    /// Runs one of the app's own fixed scripts in the page (`LINKS`, `mark_link`); `answer`
    /// gets what it returns. Never a script made from the mail.
    pub fn run_script(&self, script: &str, answer: impl Fn(String) + Send + 'static) {
        self.evaluate(script, move |result| {
            if let Some(result) = result {
                answer(result);
            }
        });
    }

    /// Asks how tall the email is (points, at the current zoom); `answer` gets it once the
    /// page has worked it out.
    pub fn measure(&self, answer: impl Fn(f32, Option<f32>) + Send + 'static) {
        let zoom = self.shared.zoom.get();
        self.evaluate(crate::webview::MEASURE, move |result| {
            if let Some((height, found)) =
                result.and_then(|result| crate::webview::measured(&result, zoom))
            {
                answer(height, found);
            }
        });
    }

    /// Whether the keyboard is in the email (it was clicked last), for Ctrl+C.
    pub fn focused(&self) -> bool {
        self.shared.shown.get() && self.shared.keyboard.get()
    }

    /// Sizes the email up or down with the mail text size (1 is as the sender made it).
    pub fn set_zoom(&self, zoom: f32) {
        if self.shared.zoom.replace(zoom) != zoom {
            on_view(self.shared.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_set_zoom)(view, zoom as f64) };
            });
        }
    }

    /// The window's scale, which follows the monitor it is on: the page is drawn at it,
    /// rounded up to a whole one (`page_scale`).
    pub fn set_scale(&self, scale: f32) {
        let scale = super::page_scale(scale);
        if scale <= 0. || self.shared.scale.replace(scale) == scale {
            return;
        }
        on_view(self.shared.id, move |fns, view, _| {
            // SAFETY: a live view.
            unsafe { (fns.nimbra_wpe_view_set_scale)(view, scale as f64) };
        });
        self.place_again();
    }

    /// Gives the keyboard back to the app: keys no longer go to the email.
    pub fn blur(&self) {
        self.shared.blur();
    }

    pub fn set_visible(&self, visible: bool) {
        if !visible {
            self.blur();
            // A hidden email holds the window's keyboard no more: an email left is kept
            // (`mail_views::KEEP_LEFT`), and with its handle alive the window would still
            // send keys to it, so the app could not take them back (`Nimbra::render`).
            // Its next paint makes another.
            self.shared.focus.borrow_mut().take();
        }
        self.shared.shown.set(visible);
        self.update_visible();
    }

    /// Tells WebKit the view is on screen once it is both shown and placed: until then it
    /// need not draw.
    fn update_visible(&self) {
        let s = &self.shared;
        let visible = s.shown.get() && s.last.get().is_some();
        if s.visible.replace(visible) != visible {
            on_view(s.id, move |fns, view, _| {
                // SAFETY: a live view.
                unsafe { (fns.nimbra_wpe_view_set_visible)(view, c_int::from(visible)) };
            });
        }
    }

    /// Ctrl+C: copies what is selected in the email (to the system's clipboard, through
    /// `super::Event::Copied`). False when it isn't on screen.
    pub fn copy(&self) -> bool {
        if !self.shared.shown.get() {
            return false;
        }
        self.shared.editing("Copy");
        true
    }

    /// Printing through WPE is not done here yet (WPE has no print dialog).
    pub fn print(&self) {
        eprintln!("nimbra: printing is not available with WPE web views yet");
    }

    /// Makes the page see a light or dark colour scheme, following the app's theme; with
    /// `darken`, light emails get a dark page too. Takes effect at the next `show`.
    pub fn set_dark(&self, dark: bool, darken: bool) {
        let darkened = dark && darken;
        self.shared.darkened.set(darkened);
        let (r, g, b) = if darkened {
            dark_surface()
        } else {
            (1., 1., 1.)
        };
        on_view(self.shared.id, move |fns, view, _| {
            // SAFETY: a live view.
            unsafe {
                (fns.nimbra_wpe_view_set_background)(view, r, g, b);
                (fns.nimbra_wpe_set_dark)(c_int::from(dark));
            }
        });
    }

    /// The app draws this view (`paint`).
    pub fn prepaint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Hitbox {
        let focus = self
            .shared
            .focus
            .borrow_mut()
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        window.set_focus_handle(&focus, cx);
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    /// Draws the email's latest frame where its column placed it, and takes the input over
    /// it (`hitbox`, from `prepaint`).
    pub fn paint(&self, hitbox: Hitbox, window: &mut Window, _cx: &mut App) {
        let s = &self.shared;
        // Its keys (ctrl-a, `main.rs`) and the keyboard's listeners below.
        if let Ok(context) = gpui::KeyContext::parse("NimbraEmail") {
            window.set_key_context(context);
        }
        // The keyboard went elsewhere in the app.
        let focused = s
            .focus
            .borrow()
            .as_ref()
            .is_some_and(|focus| focus.is_focused(window));
        if s.keyboard.get() && !focused {
            s.blur();
        }
        let Some((full, _)) = s.last.get() else {
            return;
        };
        if !s.shown.get() {
            return;
        }
        {
            let frame = s.frame.borrow();
            frame.paint(
                point(px(full.0), px(full.1 + frame.tag)),
                None,
                super::page_scale(window.scale_factor()),
                window,
            );
        }
        window.set_cursor_style(s.cursor.get(), &hitbox);
        self.listen(hitbox, window);
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window) {
        let (s, over) = (self.shared.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            // Back and forward are the app's, not a click in the email.
            if phase != DispatchPhase::Bubble
                || !over.is_hovered(window)
                || matches!(event.button, MouseButton::Navigate(_))
            {
                return;
            }
            if let Some(focus) = s.focus.borrow().as_ref() {
                window.focus(focus, cx);
            }
            if !s.keyboard.replace(true) {
                s.send(|fns, view| unsafe { (fns.nimbra_wpe_view_focus)(view, 1) });
            }
            let button = button(event.button);
            s.pressed.set(s.pressed.get() | button_bit(button));
            if event.button == MouseButton::Right {
                s.right_click.set(event.position);
            }
            let (x, y) = s.local(event.position);
            let (count, mods) = (event.click_count as u32, modifiers(&event.modifiers, 0));
            s.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_pointer)(view, 0, x, y, button, count, mods)
            });
            cx.stop_propagation();
        });
        let s = self.shared.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if matches!(event.button, MouseButton::Navigate(_)) {
                return;
            }
            let bit = button_bit(button(event.button));
            if phase != DispatchPhase::Bubble || s.pressed.get() & bit == 0 {
                return;
            }
            s.pressed.set(s.pressed.get() & !bit);
            let (x, y) = s.local(event.position);
            let (button, mods) = (
                button(event.button),
                modifiers(&event.modifiers, s.pressed.get()),
            );
            s.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_pointer)(view, 1, x, y, button, 0, mods)
            });
            cx.stop_propagation();
        });
        let (s, over) = (self.shared.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let (x, y) = s.local(event.position);
            // A release the page never saw (a menu took it): its buttons are up, and a drag
            // it was selecting by ends here.
            if event.pressed_button.is_none() && s.pressed.get() != 0 {
                let held = s.pressed.replace(0);
                if held & button_bit(1) != 0 {
                    let mods = modifiers(&event.modifiers, 0);
                    s.send(move |fns, view| unsafe {
                        (fns.nimbra_wpe_view_pointer)(view, 1, x, y, 1, 0, mods)
                    });
                }
            }
            let inside = over.is_hovered(window);
            if inside || s.pressed.get() != 0 {
                s.inside.set(inside);
                let mods = modifiers(&event.modifiers, s.pressed.get());
                s.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_pointer)(view, 2, x, y, 0, 0, mods)
                });
            } else if s.inside.replace(false) {
                s.send(move |fns, view| unsafe {
                    (fns.nimbra_wpe_view_pointer)(view, 3, x, y, 0, 0, 0)
                });
            }
        });
        // Sideways only: up and down is the conversation's, which the event goes on to.
        let (s, over) = (self.shared.clone(), hitbox);
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !over.is_hovered(window) {
                return;
            }
            let (dx, dy, precise) = match event.delta {
                ScrollDelta::Pixels(delta) => (f32::from(delta.x), f32::from(delta.y), 1),
                ScrollDelta::Lines(delta) => (delta.x, delta.y, 0),
            };
            if dx.abs() <= dy.abs() {
                return;
            }
            let (x, y) = s.local(event.position);
            let mods = modifiers(&event.modifiers, 0);
            s.send(move |fns, view| unsafe {
                (fns.nimbra_wpe_view_scroll)(view, dx as f64, 0., precise, x, y, mods)
            });
            cx.stop_propagation();
        });
        // Keys the app has no use for, while the email has the keyboard.
        let s = self.shared.clone();
        window.on_key_event(move |event: &KeyDownEvent, phase, window, _| {
            if phase == DispatchPhase::Bubble && s.keyboard.get() {
                s.key(true, &event.keystroke, window.modifiers().shift);
            }
        });
        let s = self.shared.clone();
        window.on_key_event(move |event: &KeyUpEvent, phase, window, _| {
            if phase == DispatchPhase::Bubble && s.keyboard.get() {
                s.key(false, &event.keystroke, window.modifiers().shift);
            }
        });
        // Ctrl+A in the email selects the email (`main::fixed_bindings`).
        let s = self.shared.clone();
        window.on_action(
            std::any::TypeId::of::<crate::input::SelectAll>(),
            move |_, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    s.editing("SelectAll");
                    cx.stop_propagation();
                }
            },
        );
    }
}

impl Shared {
    fn send(&self, work: impl FnOnce(&'static super::Fns, loader::View) + Send + 'static) {
        on_view(self.id, move |fns, view, _| work(fns, view));
    }

    fn editing(&self, command: &'static str) {
        let command = c_string(command);
        // SAFETY: a live view, a NUL-terminated command.
        self.send(move |fns, view| unsafe {
            (fns.nimbra_wpe_view_editing_command)(view, command.as_ptr())
        });
    }

    fn blur(&self) {
        if self.keyboard.replace(false) {
            // SAFETY: a live view.
            self.send(|fns, view| unsafe { (fns.nimbra_wpe_view_focus)(view, 0) });
        }
    }

    /// `at` (window points) in the view's own points, at the frame on screen.
    fn local(&self, at: gpui::Point<Pixels>) -> (f64, f64) {
        let Some((full, _)) = self.last.get() else {
            return (0., 0.);
        };
        let tag = self.frame.borrow().tag;
        (
            (f32::from(at.x) - full.0) as f64,
            (f32::from(at.y) - full.1 - tag) as f64,
        )
    }

    /// A key, `shift` whether Shift is held (GPUI leaves it out of symbols' keystrokes).
    fn key(&self, down: bool, keystroke: &gpui::Keystroke, shift: bool) {
        let Some(key) = super::keys::wpe_key(keystroke, shift) else {
            return;
        };
        let mods = super::keys::modifiers(keystroke, shift);
        // SAFETY: a live view.
        self.send(move |fns, view| unsafe {
            (fns.nimbra_wpe_view_key)(view, c_int::from(down), key.keycode, key.keyval, mods)
        });
    }

    /// The pointer's shape WebKit asks for; true when it changed.
    pub(super) fn set_cursor(&self, name: &str) -> bool {
        let cursor = match name {
            "pointer" => CursorStyle::PointingHand,
            "text" => CursorStyle::IBeam,
            "vertical-text" => CursorStyle::IBeamCursorForVerticalLayout,
            "crosshair" => CursorStyle::Crosshair,
            "not-allowed" | "no-drop" => CursorStyle::OperationNotAllowed,
            "col-resize" | "ew-resize" => CursorStyle::ResizeLeftRight,
            "row-resize" | "ns-resize" => CursorStyle::ResizeUpDown,
            _ => CursorStyle::Arrow,
        };
        self.cursor.replace(cursor) != cursor
    }

    pub(super) fn menu(&self, link: Option<String>, flags: i32) -> EmailMenu {
        let view = VIEWS
            .with(|views| views.borrow().get(&self.id).cloned())
            .unwrap_or_default();
        EmailMenu::new(
            self.window,
            self.right_click.get(),
            menu_items(link, flags),
            move |item, cx| {
                if let Some(view) = view.upgrade() {
                    view.pick(item, cx);
                }
            },
        )
    }
}

impl Drop for WpeView {
    fn drop(&mut self) {
        let s = &self.shared;
        VIEWS.with(|views| views.borrow_mut().remove(&s.id));
        let id = s.id;
        super::a11y::unplug(id);
        run(move || {
            let Some((view, sink)) = MADE.with(|made| made.borrow_mut().remove(&id)) else {
                return;
            };
            if let Some(fns) = fns() {
                // SAFETY: made in `with_events`, freed once, here; no callback reaches the
                // sink after.
                unsafe { (fns.nimbra_wpe_view_free)(view) };
            }
            // SAFETY: made in `with_events`, its view gone.
            drop(unsafe { Box::from_raw(sink) });
            // No frame comes after: let go of one still waiting.
            PENDING.take(id);
        });
    }
}

/// WebKit's number for a mouse button.
fn button(button: MouseButton) -> u32 {
    match button {
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
        _ => 1,
    }
}

/// A button's bit among WPE's modifiers.
fn button_bit(button: u32) -> u32 {
    1 << (7 + button)
}

/// WPE's modifiers: the keys held, and the buttons `pressed` (as `button_bit`).
fn modifiers(modifiers: &Modifiers, pressed: u32) -> u32 {
    let mut bits = pressed;
    if modifiers.control {
        bits |= 1;
    }
    if modifiers.shift {
        bits |= 1 << 1;
    }
    if modifiers.alt {
        bits |= 1 << 2;
    }
    if modifiers.platform {
        bits |= 1 << 3;
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_offers_only_links_that_may_leave_the_app() {
        let link = "https://example.com/a".to_string();
        assert_eq!(
            menu_items(Some(link.clone()), 1),
            [
                EmailMenuItem::OpenLink(link.clone()),
                EmailMenuItem::CopyLink(link),
                EmailMenuItem::Copy,
                EmailMenuItem::SelectAll
            ]
        );
        for bad in ["javascript:alert(1)", "file:///etc/passwd", "about:blank"] {
            assert_eq!(menu_items(Some(bad.into()), 0), [EmailMenuItem::SelectAll]);
        }
    }

    #[test]
    fn a_tall_email_is_shown_through_a_view_of_bounded_pixels() {
        assert_eq!(tallest(1.), TALLEST);
        assert!(tallest(4.) * 4. <= TALLEST_PIXELS);
    }

    #[test]
    fn buttons_and_keys_reach_webkit_as_its_modifiers() {
        let held = Modifiers {
            control: true,
            shift: true,
            ..Default::default()
        };
        assert_eq!(modifiers(&held, button_bit(1)), 0b11 | 1 << 8);
        assert_eq!(button_bit(3), 1 << 10);
    }
}

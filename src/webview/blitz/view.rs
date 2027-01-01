//! An email's Blitz view, drawn by the app as a WPE view is (`super::super::wpe::view`):
//! its frames are tiles the app paints where the email is (`paint`), and the app's mouse
//! goes to it. Its document is on Blitz's thread (`super::doc`).
//!
//! - Unlike a WPE view it is laid out at the email's full height and never scrolls: only
//!   the tiles near what shows are painted, so its frames have no tag.
//! - Up and down scrolling over the email is the conversation's.
//! - No scripts at all: a darkened email is darkened in Rust (`super::dark`), by the rules
//!   of `dark_mail.js`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use cursor_icon::CursorIcon;
use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, FocusHandle, Hitbox, HitboxBehavior, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollDelta, ScrollEvent, Window, point,
    px, size,
};

use super::doc::{EmailDoc, Look, Pointer, PointerAt};
use super::{FIRST_ID, Job, VIEWS, run_on, send};
use crate::app::image_menu::{ImageAct, MailImage, offered};
use crate::webview::menu::{EmailMenu, EmailMenuItem};
use crate::webview::tiles::Frame;
use crate::webview::{Bounds as Rect, document_without_fonts};

/// What of the email shows, top and bottom in its own points; `None` when nothing does.
type Seen = Option<(f32, f32)>;

/// An email as a document was made of it: its HTML, told from another's without keeping it,
/// and its colours (it is darkened once, as it is laid out).
#[derive(Clone, Copy, PartialEq)]
struct Shown(u64, Option<Look>);

impl Shown {
    fn new(body: &str, look: Option<Look>) -> Self {
        use std::hash::{DefaultHasher, Hash as _, Hasher as _};
        let mut hasher = DefaultHasher::new();
        body.hash(&mut hasher);
        Self(hasher.finish(), look)
    }
}

/// The main thread's side of a view, shared with its events (`super::handle`).
pub(super) struct Shared {
    id: u64,
    pub(super) window: gpui::AnyWindowHandle,
    /// The view the email was last drawn in: it alone is drawn again for the email's own
    /// changes (`super::redraw`).
    pub(super) drawn_in: Cell<Option<gpui::EntityId>>,
    pub(super) loaded: Box<dyn Fn()>,
    pub(super) ended: Box<dyn Fn()>,
    pub(super) hovered: Box<dyn Fn(Option<String>)>,
    /// Told of a press of the main button in the email.
    told_pressed: Box<dyn Fn()>,
    /// The account of the mail shown, for the `mailto:` links in it.
    pub(super) account: RefCell<Option<String>>,
    /// The scale (device pixels a point) and zoom last given.
    scale: Cell<f32>,
    zoom: Cell<f32>,
    /// Asked to be on screen (`set_visible`).
    shown: Cell<bool>,
    /// Blitz could not show its email (too big, or a panic): it ended for good, as it would
    /// again (`ended_for_good`).
    pub(super) failed: Cell<bool>,
    /// What of its top is painted while hidden (`paint_ahead`).
    ahead: Cell<Option<f32>>,
    /// How far an email wider than its column is scrolled sideways (points). Its tiles are
    /// as wide as it is, so scrolling only moves them.
    scroll_x: Cell<f32>,
    /// Where the email is and what of it shows, as its column last placed it (window
    /// points): `None` until then.
    last: Cell<Option<(Rect, Rect)>>,
    /// What Blitz's thread was last told: the width, and what of the email shows.
    told: Cell<Option<(f32, Seen)>>,
    pub(super) frame: RefCell<Frame>,
    cursor: Cell<CursorStyle>,
    /// Made at its first paint (a focus handle needs the app).
    focus: RefCell<Option<FocusHandle>>,
    /// Whether the keyboard is in the email: clicked, and not given back since.
    keyboard: Cell<bool>,
    /// The mouse buttons pressed in the email, still down (`MouseEventButtons`' bits):
    /// their moves and release go to it wherever the pointer is.
    pressed: Cell<u8>,
    /// Which click in a row the last press was, as the system counts them.
    clicks: Cell<usize>,
    /// The pointer was over it at the last move.
    inside: Cell<bool>,
    /// Clicks on it are the app's (`set_click_through`).
    click_through: Cell<bool>,
    /// The email's remote images are loaded (`show`): only then has one a menu.
    images: Cell<bool>,
    /// The colours last given, and the email its document was made of, as `show` was given
    /// it (`Shown`); `None` for a page that is none.
    look: Cell<Option<Look>>,
    email: Cell<Option<Shown>>,
    /// Where the last right-click was, in window points, for the menu.
    right_click: Cell<gpui::Point<Pixels>>,
}

/// The email's view on Linux through Blitz.
pub struct BlitzView {
    shared: Rc<Shared>,
}

impl BlitzView {
    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
        pressed: impl Fn() + 'static,
    ) -> Option<Self> {
        if !super::installed() {
            return None;
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FIRST_ID);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if !send(Job::Make(id)) {
            return None;
        }
        let scale = window.scale_factor();
        run_on(id, move |doc| doc.set_scale(scale));
        let shared = Rc::new(Shared {
            id,
            window: window.window_handle(),
            drawn_in: Cell::new(None),
            loaded: Box::new(loaded),
            ended: Box::new(ended),
            hovered: Box::new(hovered),
            told_pressed: Box::new(pressed),
            account: RefCell::new(None),
            scale: Cell::new(scale),
            zoom: Cell::new(1.),
            shown: Cell::new(false),
            failed: Cell::new(false),
            ahead: Cell::new(None),
            scroll_x: Cell::new(0.),
            last: Cell::new(None),
            told: Cell::new(None),
            frame: RefCell::default(),
            cursor: Cell::new(CursorStyle::Arrow),
            focus: RefCell::new(None),
            keyboard: Cell::new(false),
            pressed: Cell::new(0),
            clicks: Cell::new(0),
            inside: Cell::new(false),
            click_through: Cell::new(false),
            images: Cell::new(false),
            look: Cell::new(None),
            email: Cell::new(None),
            right_click: Cell::new(point(px(0.), px(0.))),
        });
        VIEWS.with(|views| views.borrow_mut().insert(id, Rc::downgrade(&shared)));
        Some(Self { shared })
    }

    /// The app draws over the email itself: nothing to cut out of it.
    pub fn set_hole(&self, _hole: Option<Rect>) {}
    pub fn set_left(&self, _left: f32) {}
    pub fn set_notches(&self, _notches: &[Rect]) {}

    /// Whether it ended because its email can't be shown by Blitz, which loading it again
    /// would not change: no use trying again by itself.
    pub fn ended_for_good(&self) -> bool {
        self.shared.failed.get()
    }

    /// Hidden, its top `screen` points are painted ahead, so it opens at once.
    pub fn paint_ahead(&self, screen: Option<f32>) {
        let s = &self.shared;
        if s.ahead.replace(screen) != screen {
            run_on(s.id, move |doc| doc.paint_ahead(screen));
        }
    }

    /// Loads a mail of `account` (its id; `None` for a page that is not one).
    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        let s = &self.shared;
        s.account.replace(account.map(str::to_string));
        let email = Shown::new(body, s.look.get());
        // The same email, now with its remote images (it was loaded ahead without them): the
        // document stays as it is laid out, and they are fetched into it.
        if images && !s.images.get() && !s.failed.get() && s.email.get() == Some(email) {
            s.cancel_press();
            s.scroll_x.set(0.);
            s.images.set(true);
            run_on(s.id, EmailDoc::allow_images);
            return;
        }
        s.email.set(Some(email));
        self.load(
            super::net::inert(&document_without_fonts(body, images)),
            images,
        );
    }

    /// Loads a whole page made by the app as it is.
    pub fn show_page(&self, page: &str) {
        self.shared.account.replace(None);
        self.shared.email.set(None);
        self.load(page.to_string(), false);
    }

    fn load(&self, html: String, images: bool) {
        self.shared.cancel_press();
        self.shared.failed.set(false);
        self.shared.scroll_x.set(0.);
        self.shared.images.set(images);
        run_on(self.shared.id, move |doc| doc.show(&html, images));
    }

    /// Blitz makes no print page (`linux::HtmlView::with_loaded` is always WPE's).
    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        answer(String::new());
    }

    /// Position and size in window points: laid out at that width, not drawn.
    pub fn set_bounds(&self, _x: f32, _y: f32, width: f32, _height: f32) {
        self.tell(width, None);
    }

    /// Places the whole email at `full` (window points), of which `clip` shows.
    pub fn place(&self, full: Rect, clip: Rect) {
        let s = &self.shared;
        s.last.set(Some((full, clip)));
        self.place_again();
    }

    fn place_again(&self) {
        let s = &self.shared;
        let Some((full, clip)) = s.last.get() else {
            return;
        };
        let seen = crate::webview::visible_part(full, clip, 0.);
        let seen =
            (s.shown.get() && seen.3 > 0.).then_some((seen.1 - full.1, seen.1 + seen.3 - full.1));
        self.tell(full.2, seen);
    }

    /// Tells Blitz's thread the width and what shows, when either changed.
    fn tell(&self, width: f32, seen: Option<(f32, f32)>) {
        let s = &self.shared;
        let now = Some((width, seen));
        let same = s.told.get().is_some_and(|(was, was_seen)| {
            (was - width).abs() < 0.25
                && match (was_seen, seen) {
                    (Some(a), Some(b)) => (a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() < 0.5,
                    (a, b) => a == b,
                }
        });
        if !same {
            s.told.set(now);
            run_on(s.id, move |doc| doc.place(width, seen));
        }
    }

    /// Only the Mac's view draws clear over a picture (`mail_views`).
    pub fn set_opaque(&self, _opaque: bool) {}

    /// No picture of the page's top for the next launch (only the Mac's view makes one).
    pub fn snapshot_top(&self, _height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }

    /// No picture to stand in for the email while things move: the app draws the email.
    pub fn snapshot(&self, _per_point: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }

    /// Asks how tall the email is (points, at the current zoom); `answer` gets it once it
    /// is laid out.
    pub fn measure(&self, answer: impl Fn(f32, Option<f32>) + Send + 'static) {
        run_on(self.shared.id, move |doc| doc.measure(Box::new(answer)));
    }

    /// Blitz runs no scripts. Of the app's own fixed ones it answers from its document
    /// `LINKS` (where the email's links are) and those of a selection held at the edge
    /// (`HELD`, `SELECTING`; `select_to` is `hold_at`'s), does `TO_LEFT`, and marks what the
    /// find bar looks for (`find_script`); the keyboard's ring round a link is the app's own
    /// over a Blitz email (`linux::HtmlView::drawn_by_app`). Any other answers nothing, as
    /// one that fails in a web view.
    pub fn run_script(&self, script: &str, answer: impl Fn(String) + Send + 'static) {
        use crate::webview::{HELD, LINKS, SELECTING, TO_LEFT};
        let id = self.shared.id;
        if script == LINKS {
            run_on(id, move |doc| doc.links(Box::new(answer)));
        } else if script == HELD {
            run_on(id, |doc| doc.hold());
        } else if script == SELECTING {
            run_on(id, move |doc| {
                answer(if doc.selecting() { "1" } else { "0" }.to_string())
            });
        } else if script == TO_LEFT {
            self.shared.scroll_x.set(0.);
        } else if let Some((words, lit)) = crate::webview::find_asked(script) {
            run_on(id, move |doc| doc.find(words, lit, Box::new(answer)));
        } else {
            answer(String::new());
        }
    }

    /// Where the pointer is in `window`, while the main button pressed in the email is down.
    pub fn held_at(&self, window: &Window) -> Option<gpui::Point<Pixels>> {
        (self.shared.pressed.get() & 0b1 != 0).then(|| window.mouse_position())
    }

    /// Takes the selection on to the pointer held at `at` now that the email has scrolled
    /// under it: to the nearest place that shows.
    pub fn hold_at(&self, at: gpui::Point<Pixels>) {
        let s = &self.shared;
        let Some((full, clip)) = s.last.get() else {
            return;
        };
        let at = (f32::from(at.x), f32::from(at.y));
        let (x, y) = crate::webview::held_point(at, full, clip, 1.);
        let at = point(px(full.0 + x), px(full.1 + y));
        s.pointer(Pointer::Move, at, 0, &gpui::Modifiers::default());
    }

    /// How far it is scrolled sideways (points).
    pub fn scrolled_sideways(&self) -> f32 {
        self.shared.scroll_x.get()
    }

    /// Whether the keyboard is in the email (it was clicked last), for Ctrl+C.
    pub fn focused(&self) -> bool {
        self.shared.shown.get() && self.shared.keyboard.get()
    }

    /// Sizes the email up or down with the mail text size (1 is as the sender made it).
    pub fn set_zoom(&self, zoom: f32) {
        if self.shared.zoom.replace(zoom) != zoom {
            run_on(self.shared.id, move |doc| doc.set_zoom(zoom));
        }
    }

    /// The window's scale, which follows the monitor it is on: the email is painted at it.
    pub fn set_scale(&self, scale: f32) {
        if scale <= 0. || self.shared.scale.replace(scale) == scale {
            return;
        }
        run_on(self.shared.id, move |doc| doc.set_scale(scale));
    }

    /// Gives the keyboard back to the app.
    pub fn blur(&self) {
        self.shared.keyboard.set(false);
    }

    /// Whether clicks on the email go to the app under it: a draft's, which opens it to be
    /// written.
    pub fn set_click_through(&self, through: bool) {
        self.shared.click_through.set(through);
    }

    pub fn set_visible(&self, visible: bool) {
        if !visible {
            self.shared.cancel_press();
            // Its thread is told the pointer left it, which a hidden email no longer hears:
            // shown again, it would not say when the pointer is on the same link.
            if self.shared.inside.replace(false) {
                self.shared.pointer(
                    Pointer::Leave,
                    gpui::Point::default(),
                    0,
                    &gpui::Modifiers::default(),
                );
            }
            self.blur();
            // A hidden email holds the window's keyboard no more, as WebKit's view: an
            // email left is kept (`mail_views::KEEP_LEFT`), and with its handle alive the
            // window would still send keys to it, so the app could not take them back
            // (`Nimbra::render`). Its next paint makes another.
            self.shared.focus.borrow_mut().take();
        }
        self.shared.shown.set(visible);
        self.place_again();
    }

    /// Ctrl+C: copies what is selected in the email (through `super::Event::Copied`).
    /// False when it isn't on screen.
    pub fn copy(&self) -> bool {
        if !self.shared.shown.get() {
            return false;
        }
        run_on(self.shared.id, |doc| doc.copy());
        true
    }

    pub fn print(&self) {
        eprintln!("nimbra: printing is not available with Blitz views");
    }

    /// Makes the email see a light or dark colour scheme, following the app's theme; with
    /// `darken`, light emails get a dark page too. Takes effect at the next `show`.
    pub fn set_dark(&self, dark: bool, darken: bool) {
        self.set_dark_over(dark, darken, None);
    }

    /// As `set_dark`, on `surface` where one is given.
    pub fn set_dark_over(&self, dark: bool, darken: bool, surface: Option<[u8; 3]>) {
        let surface = surface
            .unwrap_or_else(crate::theme::Theme::dark_surface)
            .map(f32::from);
        let look = Look {
            dark,
            darken,
            surface,
        };
        self.shared.look.set(Some(look));
        run_on(self.shared.id, move |doc| doc.set_look(look));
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

    /// Draws the email's tiles where its column placed it, and takes the input over it.
    pub fn paint(&self, hitbox: Hitbox, window: &mut Window, _cx: &mut App) {
        let s = &self.shared;
        s.drawn_in.set(Some(window.current_view()));
        // Its keys (ctrl-a, `main.rs`).
        if let Ok(context) = gpui::KeyContext::parse("NimbraEmail") {
            window.set_key_context(context);
        }
        let focused = s
            .focus
            .borrow()
            .as_ref()
            .is_some_and(|focus| focus.is_focused(window));
        if s.keyboard.get() && !focused {
            s.keyboard.set(false);
        }
        let Some((full, _)) = s.last.get() else {
            return;
        };
        if !s.shown.get() {
            return;
        }
        // Wider than its column: moved by how far it is scrolled, and cut to the column.
        let scroll_x = s.scroll_x.get().min(s.wider(full.2));
        s.scroll_x.set(scroll_x);
        let column = Bounds::new(point(px(full.0), px(full.1)), size(px(full.2), px(full.3)));
        // Blitz draws at the window's scale itself, fractional ones too.
        let scale = window.scale_factor();
        s.frame.borrow().paint(
            point(px(full.0 - scroll_x), px(full.1)),
            Some(column),
            scale,
            window,
        );
        if !s.click_through.get() {
            window.set_cursor_style(s.cursor.get(), &hitbox);
        }
        self.listen(hitbox, window);
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window) {
        let (s, over) = (self.shared.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            // Back and forward are the app's, not a click in the email.
            let Some((button, bit)) = button(event.button) else {
                return;
            };
            if phase != DispatchPhase::Bubble || s.click_through.get() || !over.is_hovered(window) {
                return;
            }
            if let Some(focus) = s.focus.borrow().as_ref() {
                window.focus(focus, cx);
            }
            s.keyboard.set(true);
            s.pressed.set(s.pressed.get() | bit);
            if event.button == MouseButton::Left {
                (s.told_pressed)();
            }
            if event.button == MouseButton::Right {
                s.right_click.set(event.position);
            }
            s.clicks.set(event.click_count);
            s.pointer(Pointer::Down, event.position, button, &event.modifiers);
            cx.stop_propagation();
        });
        let s = self.shared.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            let Some((button, bit)) = button(event.button) else {
                return;
            };
            if phase != DispatchPhase::Bubble || s.pressed.get() & bit == 0 {
                return;
            }
            s.pressed.set(s.pressed.get() & !bit);
            s.pointer(Pointer::Up, event.position, button, &event.modifiers);
            cx.stop_propagation();
        });
        let (s, over) = (self.shared.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            // A release the email never saw (a menu took it): its buttons are up, and a drag
            // it was selecting by ends here.
            if event.pressed_button.is_none() && s.pressed.get() != 0 {
                s.cancel_press();
            }
            let inside = !s.click_through.get() && over.is_hovered(window);
            if inside || s.pressed.get() != 0 {
                s.inside.set(inside);
                s.pointer(Pointer::Move, event.position, 0, &event.modifiers);
            } else if s.inside.replace(false) {
                s.pointer(Pointer::Leave, event.position, 0, &event.modifiers);
            }
        });
        // Sideways over an email wider than its column (a swipe, or the wheel with Shift):
        // it scrolls (up and down is the conversation's, which the event goes on to).
        let (s, over) = (self.shared.clone(), hitbox);
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !over.should_handle_scroll(window) {
                return;
            }
            let (dx, dy) = match event.delta {
                ScrollDelta::Pixels(delta) => (f32::from(delta.x), f32::from(delta.y)),
                ScrollDelta::Lines(delta) => (delta.x * LINE, delta.y * LINE),
            };
            // Shift turns the wheel sideways (GPUI): turned up, it goes on to the right, as
            // down a page goes on. A sideways swipe follows the fingers.
            let dx = if event.modifiers.shift { -dx } else { dx };
            let Some((full, _)) = s.last.get() else {
                return;
            };
            if dx.abs() <= dy.abs() {
                return;
            }
            // A box of the email's own under the pointer goes first (`Event::Sideways`).
            let x = f32::from(event.position.x) - full.0 + s.scroll_x.get();
            let y = f32::from(event.position.y) - full.1;
            run_on(s.id, move |doc| doc.scroll_sideways(x, y, dx));
            cx.stop_propagation();
        });
        // Ctrl+A in the email selects the email (`main::fixed_bindings`).
        let s = self.shared.clone();
        window.on_action(
            std::any::TypeId::of::<crate::input::SelectAll>(),
            move |_, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    run_on(s.id, |doc| doc.select_all());
                    cx.stop_propagation();
                }
            },
        );
    }
}

impl Shared {
    // A lost release has no click target. Never synthesize Up on the next link.
    fn cancel_press(&self) {
        if self.pressed.replace(0) & 0b101 != 0 {
            self.pointer(
                Pointer::Cancel,
                gpui::Point::default(),
                0,
                &gpui::Modifiers::default(),
            );
        }
    }

    /// Hands a pointer event to the email, at `at` (window points) in its own points.
    fn pointer(
        &self,
        kind: Pointer,
        at: gpui::Point<Pixels>,
        button: u8,
        modifiers: &gpui::Modifiers,
    ) {
        let Some((full, _)) = self.last.get() else {
            return;
        };
        let at = PointerAt {
            kind,
            x: f32::from(at.x) - full.0 + self.scroll_x.get(),
            y: f32::from(at.y) - full.1,
            button,
            buttons: self.pressed.get(),
            clicks: self.clicks.get(),
            shift: modifiers.shift,
            control: modifiers.control,
            alt: modifiers.alt,
        };
        if kind == Pointer::Move && at.buttons == 0 {
            send(Job::Hover(self.id, at));
        } else {
            run_on(self.id, move |doc| doc.pointer(at));
        }
    }

    /// Scrolls the whole email sideways by `dx`, if it is wider than its column; true when
    /// it moved.
    pub(super) fn scroll_sideways(&self, dx: f32) -> bool {
        let Some((full, _)) = self.last.get() else {
            return false;
        };
        let was = self.scroll_x.get();
        let now = (was - dx).clamp(0., self.wider(full.2));
        self.scroll_x.set(now);
        (now - was).abs() > 0.01
    }

    /// How much wider than `column` (points) the email is drawn: how far it scrolls.
    fn wider(&self, column: f32) -> f32 {
        let frame = self.frame.borrow();
        (frame.width as f32 / self.scale.get().max(0.5) - column).max(0.)
    }

    /// The pointer's shape Blitz asks for; true when it changed.
    pub(super) fn set_cursor(&self, icon: CursorIcon) -> bool {
        let cursor = match icon {
            CursorIcon::Pointer => CursorStyle::PointingHand,
            CursorIcon::Text => CursorStyle::IBeam,
            CursorIcon::VerticalText => CursorStyle::IBeamCursorForVerticalLayout,
            CursorIcon::Crosshair => CursorStyle::Crosshair,
            CursorIcon::NotAllowed | CursorIcon::NoDrop => CursorStyle::OperationNotAllowed,
            CursorIcon::ColResize | CursorIcon::EwResize => CursorStyle::ResizeLeftRight,
            CursorIcon::RowResize | CursorIcon::NsResize => CursorStyle::ResizeUpDown,
            _ => CursorStyle::Arrow,
        };
        self.cursor.replace(cursor) != cursor
    }

    pub(super) fn menu(
        &self,
        link: Option<String>,
        image: Option<String>,
        selected: bool,
    ) -> EmailMenu {
        let image = offered(image.as_deref(), self.images.get());
        let view = VIEWS
            .with(|views| views.borrow().get(&self.id).cloned())
            .unwrap_or_default();
        EmailMenu::new(
            self.window,
            self.right_click.get(),
            menu_items(link, image, selected),
            move |item, cx| {
                if let Some(view) = view.upgrade() {
                    view.pick(item, cx);
                }
            },
        )
    }

    /// Does what an item of its menu says.
    fn pick(&self, item: &EmailMenuItem, cx: &mut App) {
        match item {
            EmailMenuItem::OpenLink(link) => {
                if crate::webview::leaves_app(link, true) {
                    crate::webview::follow_link(link, self.account.borrow().clone(), self.window);
                }
            }
            EmailMenuItem::CopyLink(link) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(link.clone()))
            }
            EmailMenuItem::Copy => run_on(self.id, |doc| doc.copy()),
            EmailMenuItem::SelectAll => run_on(self.id, |doc| doc.select_all()),
            EmailMenuItem::Image(act, src) => crate::integration::image_from_mail(
                MailImage {
                    src: src.clone(),
                    alt: String::new(),
                    account: self.account.borrow().clone(),
                    window: self.window,
                },
                *act,
            ),
            // Only the editor's menu has these.
            EmailMenuItem::Guess(..) | EmailMenuItem::Cut | EmailMenuItem::Paste => {}
        }
    }
}

/// The items of an email's menu: the link's, when on one (only a link that may leave the
/// app), those of a picture that shows (`offered`), Copy with something selected, and
/// Select all.
fn menu_items(link: Option<String>, image: Option<String>, selected: bool) -> Vec<EmailMenuItem> {
    let mut items = Vec::new();
    if let Some(link) = link.filter(|link| crate::webview::is_external_link(link)) {
        items.push(EmailMenuItem::OpenLink(link.clone()));
        items.push(EmailMenuItem::CopyLink(link));
    }
    if let Some(src) = image {
        items.extend(ImageAct::ALL.map(|act| EmailMenuItem::Image(act, src.clone())));
    }
    if selected {
        items.push(EmailMenuItem::Copy);
    }
    items.push(EmailMenuItem::SelectAll);
    items
}

/// How far a wheel's line moves an email sideways (points).
const LINE: f32 = 40.;

/// A button as Blitz numbers it, with its bit among those held (`MouseEventButtons`'
/// bits); `None` for back and forward, which are no click in the email.
fn button(button: MouseButton) -> Option<(u8, u8)> {
    match button {
        MouseButton::Left => Some((0, 0b1)),
        MouseButton::Middle => Some((1, 0b100)),
        MouseButton::Right => Some((2, 0b10)),
        MouseButton::Navigate(_) => None,
    }
}

impl Drop for BlitzView {
    fn drop(&mut self) {
        let id = self.shared.id;
        VIEWS.with(|views| views.borrow_mut().remove(&id));
        send(Job::Forget(id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_offers_only_links_that_may_leave_the_app() {
        let link = "https://example.com/a".to_string();
        assert_eq!(
            menu_items(Some(link.clone()), None, true),
            [
                EmailMenuItem::OpenLink(link.clone()),
                EmailMenuItem::CopyLink(link),
                EmailMenuItem::Copy,
                EmailMenuItem::SelectAll
            ]
        );
        for bad in ["javascript:alert(1)", "file:///etc/passwd", "about:blank"] {
            assert_eq!(
                menu_items(Some(bad.into()), None, false),
                [EmailMenuItem::SelectAll]
            );
        }
    }

    #[test]
    fn a_picture_that_shows_has_its_items_after_the_links() {
        let link = "https://example.com/a".to_string();
        let src = "data:image/png;base64,AAAA".to_string();
        let image = |act| EmailMenuItem::Image(act, src.clone());
        assert_eq!(
            menu_items(Some(link.clone()), Some(src.clone()), false),
            [
                EmailMenuItem::OpenLink(link.clone()),
                EmailMenuItem::CopyLink(link),
                image(ImageAct::Save),
                image(ImageAct::Copy),
                image(ImageAct::Open),
                EmailMenuItem::SelectAll
            ]
        );
    }
}

//! Emails in their own formatting inside a conversation: a web view for each open message
//! that has HTML, as tall as the email, placed where that message's body is in the
//! reader's column and clipped to it (`HtmlView::place`), so the conversation scrolls as
//! one, with every message's header and actions native around the emails.
//!
//! Heights come from the page (`HtmlView::measure`) once it has loaded, and again when its
//! width or zoom changes; they arrive as `Event`s the window's owner hands to `handle`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui::RenderImage;

use crate::webview::HtmlView;

/// How the emails are shown: a change loads them again.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    /// Remote images allowed.
    pub images: bool,
    pub dark: bool,
    /// Light emails given a dark page (`dark_mail.js`), and its colour (`Theme::dark_surface`):
    /// the page is painted with it as it loads, so other colours chosen load it again.
    pub darkened: Option<[u8; 3]>,
}

/// Where a conversation was scrolled to at the last frame and when that changed, to tell
/// whether its emails are moving with it (`reading::email_frame`).
#[derive(Default)]
pub struct Scrolled {
    offset: gpui::Point<gpui::Pixels>,
    since: Option<std::time::Instant>,
}

impl Scrolled {
    /// How long after its last step a scroll is over: longer than between the steps of a
    /// slow scroll, which handed the email back and forth between its picture and its view
    /// at every step.
    const STILL_AFTER: std::time::Duration = std::time::Duration::from_millis(400);

    /// Notes where the conversation is scrolled to at this frame.
    pub fn note(&mut self, offset: gpui::Point<gpui::Pixels>) {
        if offset != self.offset {
            self.offset = offset;
            self.since = Some(std::time::Instant::now());
        }
    }

    /// Whether its emails are moving with it: only where an email's view reaches the
    /// screen ahead of the app's frame around it (`webview::moves_ahead_while_scrolling`),
    /// which its picture is drawn in step with until the scroll has stopped.
    pub fn moving(&self) -> bool {
        crate::webview::moves_ahead_while_scrolling() && self.scrolling()
    }

    /// Whether it is scrolling, its emails with it or not: no pictures are taken meanwhile
    /// (`MailViews::take_snapshots`).
    pub fn scrolling(&self) -> bool {
        self.since
            .is_some_and(|since| since.elapsed() < Self::STILL_AFTER)
    }
}

/// Something of the app's own drawn over the emails, which are native views above all the
/// app draws.
#[derive(Clone, Copy, PartialEq)]
pub enum Cover {
    /// A rounded hole (design points) where it sits on top of an email, such as a floating
    /// reply: the email shows around it.
    Hole((f32, f32, f32, f32)),
    /// It floats in from the window's left edge as far as this (design points), as the
    /// hidden sidebar does: the emails are clipped short of it.
    Left(f32),
}

impl Cover {
    /// As the views take it: the hole, and how far from the left the app draws over them,
    /// in window points (`zoom` the interface's, `ui::zoom`). The app measures in design
    /// points, which are window points only at 100%; at any other size the hole would sit
    /// up and left of what it is for, and smaller.
    fn in_window(cover: Option<Self>, zoom: f32) -> (Option<(f32, f32, f32, f32)>, f32) {
        match cover {
            Some(Cover::Hole((x, y, w, h))) => (Some((x * zoom, y * zoom, w * zoom, h * zoom)), 0.),
            Some(Cover::Left(left)) => (None, left * zoom),
            None => (None, 0.),
        }
    }
}

/// A message to show: its key (`message_key`) and its HTML, read when the view is made, its
/// look changes or it opens: only a draft's changes under its key (`outdated`).
pub struct Wanted<'a> {
    pub key: String,
    pub html: &'a str,
    /// Shown, as its message is open. A folded one is loaded and laid out hidden, at the
    /// column's width, so its message opens straight to its height.
    pub open: bool,
    /// The thread's latest message: there at once at its height, with no opening.
    pub latest: bool,
    /// The account it is in, for the `mailto:` links in it (`None`: the window's).
    pub account: Option<&'a str>,
    /// Its quoted history alone (`quoted.rs`), shown under the message's toggle; the
    /// message's own view leaves it out.
    pub history: bool,
    /// Its remote images load although the look holds them back: its sender is one whose
    /// images always load (`reading::sender_trusted`).
    pub images: bool,
    /// Shown as in the light theme whatever the app's (`Nimbra::light_shown`).
    pub light: bool,
    /// Of a conversation beside the open one, loaded ahead so that moving to it shows it at
    /// once: not opened, so the open one's images setting is not its own. Its remote images
    /// (tracking pixels among them) load only by its sender (`images`), the rest once it
    /// is opened and shown again with its own.
    pub ahead: bool,
}

impl Wanted<'_> {
    /// Its own look: the thread's, with its images let in when its sender is trusted (and
    /// left out while it is only loaded ahead), and light when asked to be.
    fn look(&self, look: Look) -> Look {
        Look {
            images: (look.images && !self.ahead) || self.images,
            dark: look.dark && !self.light,
            darkened: look.darkened.filter(|_| !self.light),
        }
    }

    /// Whether the page its view has, loaded as `page`, does for `look` (its own). One of a
    /// conversation beside the open one may have been open itself: it keeps the remote
    /// images it was shown with, rather than load again without them and once more with
    /// them on the way back. An open one matches exactly, so it loads again when images are
    /// turned off, and a page without images never counts as one with them.
    fn does(&self, page: Option<Look>, look: Look) -> bool {
        let with_images = Look {
            images: true,
            ..look
        };
        page == Some(look) || (self.ahead && !self.open && page == Some(with_images))
    }

    /// Whether it opens now (`open`: it was already) and the view kept of it shows other
    /// HTML (`content`, a `content_of`): a draft saved again, here or in another app, may
    /// keep its Message-ID, and so its key.
    fn outdated(&self, open: bool, content: u64) -> bool {
        self.open && !open && content_of(self.html) != content
    }
}

/// Tells an email's HTML from another's without keeping it (`Slot::content`).
fn content_of(html: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    html.hash(&mut hasher);
    hasher.finish()
}

pub enum Event {
    /// The page of that view has loaded.
    Loaded(u64),
    /// How tall that view's email is, in points.
    Height(u64, f32),
    /// Where in that view's email the first word a search found is, in points.
    Found(u64, f32),
    /// A picture of that view's email, read, and what it covered when taken.
    Snapshot(u64, Option<Arc<RenderImage>>, Capture),
    /// The process drawing that view's page has gone: it is blank until made again.
    Ended(u64),
    /// The reader asked for that view's email again (`Slot::retry`).
    Retry(u64),
    /// The link under the pointer in that view, or none.
    Link(u64, Option<String>),
    /// Where that view's links are, for the keyboard (`Slot::links`).
    Links(u64, Vec<crate::webview::PageLink>),
    /// The words looked for in that view's email, and how far down its page each one is
    /// (`Slot::find`).
    Finds(u64, String, Vec<f32>),
    /// A click in that view's email began: the reader lets go of what it picked, and the
    /// email's own selection may be dragged from there (`MailViews::follow_press`).
    Pressed(u64),
    /// No email has been shown for `REST`.
    Rested,
}

/// The link under the pointer in an email, for the window to show where it goes, and
/// where it shows. It is drawn by the app, over a hole in the email (`peek_hole`), and on
/// Windows in a window over the email (`link_window`).
#[derive(Default)]
pub struct Peek {
    /// The view it is in, and where it goes.
    link: Option<(u64, String)>,
    /// Where it was last drawn (window pixels), set as it is drawn.
    pub drawn: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// The window over the emails that shows it, on Windows.
    pub window: Rc<RefCell<crate::link_window::LinkWindow>>,
    /// The app heard the pointer move under an email: on the Mac it hears every move,
    /// over the emails too (`pointer_moved`).
    over_email: Rc<Cell<bool>>,
}

/// A picture of an email as drawn, and the size it was drawn at (`Slot::snapshot`).
struct Snapshot {
    image: Arc<RenderImage>,
    area: Capture,
}

/// The layout when a picture was requested. A tall Windows email is seen through a
/// shorter view, so the picture starts partway down it and is only as tall as the view.
#[derive(Clone, Copy)]
pub struct Capture {
    width: f32,
    height: f32,
    top: f32,
    version: u64,
}

impl Capture {
    #[cfg(target_os = "windows")]
    fn shown(self) -> f32 {
        self.height.min(crate::webview::TALLEST_PICTURE)
    }

    fn same_page(self, now: Self) -> bool {
        self.version == now.version
            && (self.width - now.width).abs() <= 0.5
            && (self.height - now.height).abs() <= 0.5
    }

    fn current(self, now: Self) -> bool {
        self.same_page(now) && self.top == now.top
    }

    #[cfg(target_os = "windows")]
    fn covers(self, width: f32, top: f32, bottom: f32) -> bool {
        (self.width - width).abs() <= 0.5
            && top < bottom
            && top >= self.top - 0.01
            && bottom <= self.top + self.shown() + 0.01
    }
}

/// The record a window's first look is kept in, in the account's store (`Kept`).
pub const KEPT_LOOK: &str = "first-look";

/// How much of the open email the first look keeps, from its top, in points: a screen's
/// worth, whatever is scrolled to.
const FIRST_SCREEN: f32 = 1200.;

/// A picture of the open email's first screen as it was drawn, kept in the account's
/// store (encrypted, as its mail is) when the window is left. At the next launch it is
/// drawn in the email's place until its web view has loaded the same email, at the same
/// width, zoom and look: the window opens with the email in it.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Kept {
    key: String,
    width: f32,
    height: f32,
    zoom: f32,
    images: bool,
    dark: bool,
    /// The dark page's colour (`Look::darkened`).
    surface: Option<[u8; 3]>,
    /// PNG at the screen's pixels, in base64.
    png: String,
}

/// A kept first look, read (`Kept::read`), waiting for its email's view to be made.
pub struct FirstLook {
    key: String,
    width: f32,
    height: f32,
    zoom: f32,
    look: Look,
    image: Arc<RenderImage>,
    /// How much of the email it shows, in points.
    shown: f32,
}

impl Kept {
    /// Its picture, read into what GPUI draws. Blocking: off the main thread.
    pub fn read(self) -> Option<FirstLook> {
        use base64::Engine as _;
        let png = base64::engine::general_purpose::STANDARD
            .decode(&self.png)
            .ok()?;
        let read = image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?;
        let shown = self.width * read.height() as f32 / read.width().max(1) as f32;
        let mut pixels = read.into_rgba8();
        // GPUI draws BGRA.
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Some(FirstLook {
            key: self.key,
            width: self.width,
            height: self.height,
            zoom: self.zoom,
            look: Look {
                images: self.images,
                dark: self.dark,
                darkened: self.surface,
            },
            image: Arc::new(RenderImage::new([image::Frame::new(pixels)])),
            shown,
        })
    }
}

/// One message's web view, as the column places it while it is drawn.
pub struct Slot {
    id: u64,
    pub view: Rc<HtmlView>,
    /// The email's height in points; 0 until it has been measured.
    height: Rc<Cell<f32>>,
    /// When it first got its height, and from what: it opens to it (`shown_height`).
    opening: Cell<Option<(std::time::Instant, f32)>>,
    width: Cell<f32>,
    /// Whether it has been placed in a column (`HtmlView::place`) at least once.
    placed: Cell<bool>,
    /// Where it was last placed and what of it showed (window points), for the pointer
    /// held in it (`Held`).
    last: Cell<Option<(crate::webview::Bounds, crate::webview::Bounds)>>,
    /// The latest message's: it does not open to its height, it is there.
    latest: Cell<bool>,
    /// When it was made, for how long its page's process has lived (`STEADY_LIFE`).
    made: std::time::Instant,
    /// When it was made, or opened with no height yet, for how long it may keep the reader
    /// waiting (`waiting`).
    waited_since: Cell<std::time::Instant>,
    /// The zoom its height was measured at.
    zoom: Cell<f32>,
    /// Shown as its message is open (`Wanted::open`).
    open: Cell<bool>,
    /// Its page has loaded, images and all.
    loaded: Cell<bool>,
    /// When its height last changed: a picture is taken once it holds still.
    steady_since: Cell<std::time::Instant>,
    /// A picture of it is scheduled or on its way.
    snapping: Cell<bool>,
    /// The picture the app draws in its place while things move (`take_snapshots`).
    snapshot: std::cell::RefCell<Option<Snapshot>>,
    /// A capture may finish after the page changed, even to one of exactly the same size.
    picture_version: Cell<u64>,
    /// Last time's picture of it, drawn in its place until it has loaded (`FirstLook`):
    /// the picture, the width it was taken at and how much of the email it shows.
    first_look: std::cell::RefCell<Option<(Arc<RenderImage>, f32, f32)>>,
    /// Once it has loaded, until when last time's picture stays under it: a web view
    /// shown is clear until its first paint, which comes a frame or two later.
    first_under: Cell<Option<std::time::Instant>>,
    /// Its view is clear, last time's picture showing in its place (`hold_view`).
    held: Cell<bool>,
    /// How many frames in a row its picture has been drawn under the view (`picture_ready`).
    standing: Cell<u32>,
    /// When to ask for its height once more after its width changed (`measure_again`).
    again: Cell<Option<std::time::Instant>>,
    /// Pictures let go, shared by the window's views: GPUI keeps each one drawn until it
    /// is told to drop it (`MailViews::sync`).
    dropped: Rc<std::cell::RefCell<Vec<Arc<RenderImage>>>>,
    /// The column's width as last placed, shared by the window's views.
    column: Rc<Cell<f32>>,
    page: Cell<Option<Look>>,
    /// The HTML its page was loaded from (`content_of`).
    content: Cell<u64>,
    /// Its email has quoted history to leave out.
    has_history: Cell<bool>,
    /// Its page's process went too often (`RESTARTS`): it is not made again by itself.
    gave_up: Cell<bool>,
    /// Where the first word a search found is in it, in points (`Event::Found`).
    found: Cell<Option<f32>>,
    /// What its page marks for the find bar: the words, and which one is lit (`find`).
    finding: std::cell::RefCell<(String, Option<usize>)>,
    /// Its page changed since, and may have lost the marks.
    unmarked: Cell<bool>,
    /// What the page answered: the words, and how far down it each one is (CSS pixels).
    finds: std::cell::RefCell<(String, Vec<f32>)>,
    /// Its links, for the keyboard (`reader_keys`): asked for whenever its height changes,
    /// as they move with it (`Event::Links`).
    links: std::cell::RefCell<Rc<[crate::webview::PageLink]>>,
    /// The link its page rings for the keyboard (`mark_link`).
    marked: Cell<Option<usize>>,
    /// Handed to another message (`MailViews::hand_over`): its page is loaded again, in
    /// place, if that one's HTML is other than what it shows.
    handed: Cell<bool>,
    tell: UnboundedSender<Event>,
}

/// How long an email may take to get its height before the reader stops waiting for it
/// and offers to try again (`Slot::failed`).
const LONGEST: std::time::Duration = std::time::Duration::from_secs(10);

/// How many times in a row an email's view is made again by itself after its page's
/// process went, before it is left for the reader to try again: a mail that brings the
/// process down each time does not do so forever.
const RESTARTS: u32 = 2;

/// How long a view lives before its page's process going is no longer counted against
/// its mail (`RESTARTS`).
const STEADY_LIFE: std::time::Duration = std::time::Duration::from_secs(60);

/// How long an email takes to open to its height.
const OPENING: std::time::Duration = std::time::Duration::from_millis(200);

impl Slot {
    /// Tells it from the window's other views (for element ids).
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Its email has quoted history to leave out (`quoted.rs`).
    pub fn has_history(&self) -> bool {
        self.has_history.get()
    }

    /// The email's height in points; 0 until it has been measured.
    /// Where the first word a search found is in its email, in points.
    pub fn found(&self) -> Option<f32> {
        self.found.get()
    }

    pub fn height(&self) -> f32 {
        self.height.get()
    }

    /// What its page shows changed at the same size (a selection, a ringed link): on Windows,
    /// where the picture is what scrolls, another is taken.
    fn look_changed(&self) {
        if cfg!(target_os = "windows") {
            self.drop_snapshot();
            self.steady_since.set(std::time::Instant::now());
        }
    }

    /// Whether it is on screen or a few screens away, where it was last placed.
    fn is_near(&self) -> bool {
        const NEAR: f32 = 4000.;
        self.last
            .get()
            .is_some_and(|(full, _)| full.1 < NEAR && full.1 + full.3 > -NEAR)
    }

    /// Lets its picture go.
    fn drop_snapshot(&self) {
        self.picture_version
            .set(self.picture_version.get().wrapping_add(1));
        self.standing.set(0);
        if let Some(old) = self.snapshot.borrow_mut().take() {
            self.dropped.borrow_mut().push(old.image);
        }
    }

    /// Last time's picture of the email, while it stands in for it (`FirstLook`), and how
    /// much of the email it shows, in points.
    pub fn first_look(&self) -> Option<(Arc<RenderImage>, f32)> {
        if self.first_under.get().is_some() {
            return None;
        }
        let first = self.first_look.borrow();
        let (image, width, shown) = first.as_ref()?;
        let now = self.width.get();
        (now <= 0. || (now - width).abs() <= 0.5).then(|| (image.clone(), *shown))
    }

    /// Last time's picture, kept under the email just shown until it has painted, and
    /// how much of the email it shows. Let go once that is past.
    pub fn first_under(&self) -> Option<(Arc<RenderImage>, f32)> {
        const FIRST_PAINT: std::time::Duration = std::time::Duration::from_millis(1000);
        let since = self.first_under.get()?;
        if since.elapsed() >= FIRST_PAINT {
            self.first_under.set(None);
            self.drop_first_look();
            return None;
        }
        let first = self.first_look.borrow();
        first
            .as_ref()
            .map(|(image, _, shown)| (image.clone(), *shown))
    }

    /// Keeps the view clear while last time's picture stands in for it, and for a moment
    /// once it has loaded: it paints its page's background a frame before the page.
    /// Whether it is clear now.
    pub fn hold_view(&self) -> bool {
        const FIRST_PAINT: std::time::Duration = std::time::Duration::from_millis(150);
        let hold = self.first_look.borrow().is_some()
            && self
                .first_under
                .get()
                .is_none_or(|since| since.elapsed() < FIRST_PAINT);
        if self.held.replace(hold) != hold {
            self.view.set_opaque(!hold);
        }
        hold
    }

    /// Whether the view can step aside if the email moves. The view leaves the screen
    /// at once, while a new picture underneath can take a frame or two to show.
    pub fn picture_ready(&self, drawing: bool) -> bool {
        const SHOWN_AFTER: u32 = 2;
        let frames = if drawing {
            self.standing.get().saturating_add(1)
        } else {
            0
        };
        self.standing.set(frames);
        frames > SHOWN_AFTER
    }

    /// Asks for its height once more a moment after its width changed (`place`), and says
    /// whether that is still to come, for the frame to be asked for. The view takes its new
    /// width a little after it is placed (on Linux, GTK lays it out later), so the height
    /// asked for at once can be the old width's: a window moved to a monitor with another
    /// scale, its width changing twice, cut the email's last line off.
    pub fn measure_again(&self) -> bool {
        match self.again.get() {
            Some(at) if std::time::Instant::now() >= at => {
                self.again.set(None);
                self.measure();
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    /// Pictures are waiting to be let go, at the window's next frame (`MailViews::sync`).
    pub fn letting_go(&self) -> bool {
        !self.dropped.borrow().is_empty()
    }

    /// Lets last time's picture go: the email shows itself.
    fn drop_first_look(&self) {
        if let Some((image, _, _)) = self.first_look.borrow_mut().take() {
            self.dropped.borrow_mut().push(image);
        }
        if self.held.replace(false) {
            self.view.set_opaque(true);
        }
    }

    fn capture(&self) -> Capture {
        Capture {
            width: self.width.get(),
            height: self.height.get(),
            #[cfg(target_os = "windows")]
            top: self.view.anchor(),
            #[cfg(not(target_os = "windows"))]
            top: 0.,
            version: self.picture_version.get(),
        }
    }

    /// The picture of the email as it is drawn now (its size unchanged since), if any.
    pub fn snapshot(&self) -> Option<Arc<RenderImage>> {
        let snapshot = self.snapshot.borrow();
        let snapshot = snapshot.as_ref()?;
        snapshot
            .area
            .current(self.capture())
            .then(|| snapshot.image.clone())
    }

    /// On Windows keep the picture behind the view even at rest. A neighbouring
    /// section can keep covering the scroll while the live page moves on underneath.
    #[cfg(target_os = "windows")]
    pub fn paint_snapshot(
        &self,
        bounds: gpui::Bounds<gpui::Pixels>,
        window: &mut gpui::Window,
    ) -> bool {
        let snapshot = self.snapshot.borrow();
        let Some(snapshot) = snapshot.as_ref() else {
            return false;
        };
        let area = snapshot.area;
        let clip = window.content_mask().bounds.intersect(&bounds);
        let top = f32::from(clip.top() - bounds.top());
        let bottom = f32::from(clip.bottom() - bounds.top());
        if !area.same_page(self.capture())
            || clip.size.width <= gpui::px(0.)
            || top >= bottom
            || top >= area.top + area.shown()
            || bottom <= area.top
        {
            return false;
        }
        // Keep even a partial overlap underneath, but only a complete picture
        // successfully drawn can replace the live view.
        let mut image = bounds;
        image.origin.y += gpui::px(area.top);
        image.size.height = gpui::px(area.shown());
        window
            .paint_image(
                image,
                image,
                Default::default(),
                snapshot.image.clone(),
                0,
                false,
            )
            .is_ok()
            && area.covers(bounds.size.width.into(), top, bottom)
    }

    /// Its page is still loading or being measured, for a while at most: one that never
    /// answers does not keep the reader waiting.
    pub fn waiting(&self) -> bool {
        !self.gave_up.get()
            && self.height.get() <= 0.
            && self.waited_since.get().elapsed() < LONGEST
    }

    /// Its email could not be shown: its page never answered in time, or its process
    /// kept going. The reader offers to try again (`retry`).
    pub fn failed(&self) -> bool {
        self.gave_up.get()
            || (self.height.get() <= 0. && self.waited_since.get().elapsed() >= LONGEST)
    }

    /// Makes its view again, from nothing, at the owner's next frame.
    pub fn retry(&self) {
        let _ = self.tell.unbounded_send(Event::Retry(self.id));
    }

    /// How much of the email shows now, and whether that is still growing: a message opens
    /// to its email's height (ease-out), rather than the email appearing all at once and
    /// pushing what is under it down. Later changes of height (a wider window) are at once.
    pub fn shown_height(&self) -> (f32, bool) {
        let height = self.height.get();
        let Some((start, from)) = self.opening.get() else {
            return (height, false);
        };
        let t = start.elapsed().as_secs_f32() / OPENING.as_secs_f32();
        if t >= 1. {
            self.opening.set(None);
            return (height, false);
        }
        let eased = 1. - (1. - t).powi(3);
        (from + (height - from) * eased, true)
    }

    /// Puts the email at `full` (window points), shown inside `clip`. A new width asks for
    /// its height again.
    pub fn place(
        &self,
        full: crate::webview::Bounds,
        clip: crate::webview::Bounds,
        aside: bool,
        _window: &gpui::Window,
    ) {
        #[cfg(target_os = "windows")]
        {
            let previous = self.view.anchor();
            self.view.place(full, clip, aside);
            if previous != self.view.anchor() {
                // Give WebView2 time to paint the new section before taking its picture.
                self.steady_since.set(std::time::Instant::now());
                // This placement can be the last frame of a jump. Check again
                // now that take_snapshots can see the new anchor.
                _window.on_next_frame(|window, _| window.refresh());
            }
        }
        #[cfg(not(target_os = "windows"))]
        self.view.place(
            full,
            if aside {
                (full.0, full.1, 0., 0.)
            } else {
                clip
            },
        );
        self.last.set(Some((full, clip)));
        self.placed.set(true);
        self.column.set(full.2);
        if (self.width.replace(full.2) - full.2).abs() > 0.5 {
            self.measure();
            self.again
                .set(Some(std::time::Instant::now() + MEASURE_AGAIN_AFTER));
        }
        // Laid out at another width than last time's picture of it.
        let other_width = self
            .first_look
            .borrow()
            .as_ref()
            .is_some_and(|(_, width, _)| (width - full.2).abs() > 0.5);
        if other_width {
            self.first_under.set(None);
            self.drop_first_look();
        }
    }

    /// Its conversation is left. A page wider than the column scrolls sideways by itself:
    /// it goes back to its left edge, where it opens again.
    fn leave(&self) {
        if self.open.replace(false) {
            self.view.run_script(crate::webview::TO_LEFT, |_| {});
        }
    }

    /// Its height asked for early, before its page has finished loading (its images): the
    /// text is laid out long before, so it shows then, and grows when the images come.
    /// Too small an answer is the page not there yet, and is not taken.
    fn measure_early(&self) {
        const SOME_TEXT: f32 = 40.;
        let (id, tell) = (self.id, self.tell.clone());
        self.view.measure(move |height, found| {
            if height >= SOME_TEXT {
                let _ = tell.unbounded_send(Event::Height(id, height));
                if let Some(found) = found {
                    let _ = tell.unbounded_send(Event::Found(id, found));
                }
            }
        });
    }

    /// Asks its page where its links are (`webview::LINKS`); the answer is the mail's, and
    /// is checked (`webview::page_links`).
    fn ask_links(&self) {
        let (id, tell) = (self.id, self.tell.clone());
        self.view.run_script(crate::webview::LINKS, move |answer| {
            let _ = tell.unbounded_send(Event::Links(id, crate::webview::page_links(&answer)));
        });
    }

    /// Marks `words` in its page, the `lit`th strongest, or takes the marks away (no words):
    /// the find bar's (`find_bar.rs`). The page answers where they are (`finds`).
    pub fn find(&self, words: &str, lit: Option<usize>) {
        let unmarked = self.unmarked.take();
        {
            let mut now = self.finding.borrow_mut();
            let same = now.0 == words && now.1 == lit;
            if same && (words.is_empty() || !unmarked) {
                return;
            }
            *now = (words.to_string(), lit);
        }
        self.look_changed();
        let (id, tell, asked) = (self.id, self.tell.clone(), words.to_string());
        self.view
            .run_script(&crate::webview::find_script(words, lit), move |answer| {
                let at = crate::webview::finds(&answer);
                let _ = tell.unbounded_send(Event::Finds(id, asked.clone(), at));
            });
    }

    /// How many times its page has `words`; `None` until it has answered.
    pub fn finds(&self, words: &str) -> Option<usize> {
        let finds = self.finds.borrow();
        (finds.0 == words).then_some(finds.1.len())
    }

    /// How far down the email its `nth` find is, in points.
    pub fn find_at(&self, nth: usize) -> Option<f32> {
        self.finds.borrow().1.get(nth).map(|y| y * self.zoom.get())
    }

    /// Its links, where they are in its page (CSS pixels; `zoom` makes them points).
    pub fn links(&self) -> Rc<[crate::webview::PageLink]> {
        self.links.borrow().clone()
    }

    /// The zoom its page is shown at: CSS pixels to points.
    pub fn zoom(&self) -> f32 {
        self.zoom.get()
    }

    /// Rings its link `index` (`PageLink::index`) for the keyboard, in `color`, or none.
    pub fn mark_link(&self, index: Option<usize>, color: (u8, u8, u8)) {
        if self.marked.replace(index) != index {
            self.look_changed();
            self.view
                .run_script(&crate::webview::mark_link(index, color), |_| {});
        }
    }

    /// Whether the app draws its email itself (Blitz's), and so can draw over it.
    pub fn drawn_by_app(&self) -> bool {
        #[cfg(target_os = "linux")]
        return self.view.drawn_by_app();
        #[cfg(not(target_os = "linux"))]
        false
    }

    /// How far the app has it scrolled sideways (points), when it draws it itself.
    pub fn scrolled_sideways(&self) -> f32 {
        #[cfg(target_os = "linux")]
        return self.view.scrolled_sideways();
        #[cfg(not(target_os = "linux"))]
        0.
    }

    /// The link its page rings (`mark_link`).
    pub fn marked_link(&self) -> Option<usize> {
        self.marked.get()
    }

    fn measure(&self) {
        let (id, tell) = (self.id, self.tell.clone());
        self.view.measure(move |height, found| {
            let _ = tell.unbounded_send(Event::Height(id, height));
            if let Some(found) = found {
                let _ = tell.unbounded_send(Event::Found(id, found));
            }
        });
    }
}

/// How long after an email's width changed its height is asked for once more
/// (`Slot::measure_again`).
const MEASURE_AGAIN_AFTER: std::time::Duration = std::time::Duration::from_millis(200);

/// How many emails no longer wanted stay loaded, hidden, so that going back to them is
/// instant. Each is a page of its own in the emails' web process (on a Mac, some 16 MB
/// for a newsletter), so only one: of the conversation left last, its open message (the
/// latest message when that was open), or its latest when none was.
const KEEP_LEFT: usize = 1;

/// How long the view kept (`KEEP_LEFT`) stays while no email is shown (`MailViews::rest`):
/// its web process holds tens of megabytes.
const REST: std::time::Duration = std::time::Duration::from_secs(120);

/// The web views of the conversation a window shows.
pub struct MailViews {
    /// The words a search found, marked in the emails (`lit_html`).
    lit: Vec<String>,
    slots: HashMap<String, Rc<Slot>>,
    /// The slots not wanted now, kept for a return (`KEEP_LEFT`), most recently left first.
    left: std::collections::VecDeque<String>,
    /// Counts down to letting the view kept go, while no email is shown (`rest`).
    resting: Option<gpui::Task<()>>,
    next: u64,
    tell: UnboundedSender<Event>,
    zoom: f32,
    shown: bool,
    /// The column's width as last placed (`Slot::column`).
    column: Rc<Cell<f32>>,
    /// How many times in a row each email's view was made again after its page's
    /// process went (`RESTARTS`), by key.
    restarts: HashMap<String, u32>,
    /// Pictures let go (`Slot::dropped`).
    dropped: Rc<std::cell::RefCell<Vec<Arc<RenderImage>>>>,
    /// Last time's first look, until the open email's view is made (`FirstLook`).
    first_look: Option<FirstLook>,
    /// How many of the window's first frames were drawn with the first look alone, its
    /// view not made yet (`defer_first`).
    first_deferred: u8,
    /// What the first look kept now is of (`keep_first_look`): not taken again until the
    /// open email or how it shows changes.
    kept: Option<(String, f32, f32, f32, Look)>,
    /// Hidden emails not made yet, waiting for an open one to load (`sync`).
    deferred: bool,
    pub peek: Peek,
    /// Where the app's notices sit over the emails (design points), cut out of every open
    /// one (`set_notches`).
    notches: Vec<(f32, f32, f32, f32)>,
    /// The engine the views were made by (Linux): another one chosen lets them all go, in
    /// every window, so they are made again by it (`sync`).
    #[cfg(target_os = "linux")]
    engine: Option<crate::webview::linux::Engine>,
    /// The view a press has just begun in, until it is followed (`follow_press`).
    pressed: Option<u64>,
    /// Counts the presses followed: a newer one ends the frames of the one before.
    press: Rc<Cell<u64>>,
    /// When an email's selection last scrolled its conversation (`selecting`).
    selected: Rc<Cell<Option<std::time::Instant>>>,
}

/// The button held down in an email (`MailViews::follow_press`): with text being selected
/// and the pointer at the top or bottom of the conversation, that scrolls and the selection
/// goes on to what comes into view, whether the pointer moves or not.
struct Held {
    slot: Rc<Slot>,
    scroll: gpui::ScrollHandle,
    /// From the first frame, which says where the pointer is.
    drag: Option<crate::edge_scroll::TextDrag>,
    /// The last frame scrolled: the selection is still to be taken on.
    scrolled: bool,
    /// Its page has said that text is being selected (`webview::SELECTING`), and when it was
    /// last asked.
    selecting: Arc<std::sync::atomic::AtomicBool>,
    asked: Option<std::time::Instant>,
    /// `MailViews::press`, and this one's count.
    press: (Rc<Cell<u64>>, u64),
    selected: Rc<Cell<Option<std::time::Instant>>>,
}

impl Held {
    /// Its frames, until it is over. They draw nothing but where the conversation scrolls.
    fn follow(mut self, window: &gpui::Window) {
        window.on_next_frame(move |window, _| {
            if self.frame(window) {
                self.follow(window);
            }
        });
    }

    /// One frame: whether the button is still down in the email.
    fn frame(&mut self, window: &mut gpui::Window) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        /// How often the page is asked, while the pointer is at an edge.
        const ASK_EVERY: std::time::Duration = std::time::Duration::from_millis(50);
        if self.press.0.get() != self.press.1 || !self.slot.open.get() {
            return false;
        }
        let at = self.slot.view.held_at(window);
        // Where the last step brought the email, now that it is drawn there.
        if std::mem::take(&mut self.scrolled)
            && let (Some(at), Some((full, clip))) = (at, self.slot.last.get())
        {
            #[cfg(target_os = "linux")]
            self.slot.view.hold_at(at);
            let at = (f32::from(at.x), f32::from(at.y));
            let (x, y) = crate::webview::held_point(at, full, clip, self.slot.zoom.get());
            self.slot
                .view
                .run_script(&crate::webview::select_to(x, y), |_| {});
        }
        let Some(at) = at else {
            return false;
        };
        let zoom = crate::ui::zoom();
        let drag = self
            .drag
            .get_or_insert_with(|| crate::edge_scroll::TextDrag::from(at.y));
        if self.selecting.load(Relaxed) {
            if drag.step(&self.scroll, at.y, zoom) != gpui::px(0.) {
                self.selected.set(Some(std::time::Instant::now()));
                self.scrolled = true;
                window.refresh();
            }
        } else if drag.scrolls(&self.scroll, at.y, zoom)
            && self.asked.is_none_or(|asked| asked.elapsed() >= ASK_EVERY)
        {
            self.asked = Some(std::time::Instant::now());
            let selecting = self.selecting.clone();
            // Handed back as it is, or quoted.
            let heard = move |answer: String| {
                if answer.trim_matches(['"', ' ']) == "1" {
                    selecting.store(true, Relaxed);
                }
            };
            self.slot.view.run_script(crate::webview::SELECTING, heard);
        }
        true
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.drop_snapshot();
        self.drop_first_look();
    }
}

/// A picture as the web view answers it, read into what GPUI draws, off the main thread.
/// Kept at most `width` pixels wide: the email's width at the scale it was taken at
/// (`picture_scale`), which a platform that pictures at the screen's pixels anyway is
/// shrunk to.
fn picture(bytes: &[u8], width: f32) -> Option<Arc<RenderImage>> {
    let read = image::load_from_memory_with_format(bytes, crate::webview::SNAPSHOT_FORMAT).ok()?;
    let mut wanted = width.round().max(1.) as u32;
    // The actual pixels can differ from the layout at a fractional display scale.
    if cfg!(target_os = "windows") {
        let limit = (MOST_PIXELS * read.width() as f32 / read.height() as f32).sqrt();
        wanted = wanted.min(limit.floor().max(1.) as u32);
    }
    let read = if read.width() > wanted {
        let height = (read.height() as f32 * wanted as f32 / read.width() as f32)
            .round()
            .max(1.) as u32;
        #[cfg(target_os = "windows")]
        let height = height.min((MOST_PIXELS as u32 / wanted).max(1));
        // In whole pixels, with no buffer of floats the size of the picture beside it.
        read.thumbnail_exact(wanted, height)
    } else {
        read
    };
    let mut pixels = read.into_rgba8();
    // GPUI draws BGRA.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new([image::Frame::new(pixels)])))
}

impl MailViews {
    /// The views, and where their events arrive (for the owner to `handle`).
    pub fn new() -> (Self, UnboundedReceiver<Event>) {
        let (tell, events) = unbounded();
        (
            MailViews {
                slots: HashMap::new(),
                left: std::collections::VecDeque::new(),
                resting: None,
                next: 0,
                tell,
                zoom: 1.,
                shown: false,
                column: Rc::new(Cell::new(0.)),
                restarts: HashMap::new(),
                dropped: Rc::default(),
                first_look: None,
                first_deferred: 0,
                kept: None,
                deferred: false,
                lit: Vec::new(),
                peek: Peek::default(),
                notches: Vec::new(),
                #[cfg(target_os = "linux")]
                engine: None,
                pressed: None,
                press: Rc::default(),
                selected: Rc::default(),
            },
            events,
        )
    }

    /// The app's notices drawn in the window over the emails, in design points, cut out of
    /// the open ones at the next `sync` (`menus::NOTICES_IN_WINDOW`).
    pub fn set_notches(&mut self, notches: Vec<(f32, f32, f32, f32)>) {
        self.notches = notches;
    }

    /// Marks `words` in the emails (a search's), loading those shown again when they change.
    pub fn set_lit(&mut self, words: &[String]) {
        if self.lit != words {
            self.lit = words.to_vec();
            for slot in self.slots.values() {
                slot.page.set(None);
            }
        }
    }

    /// Makes the views match `wanted`: new ones are made and loaded; the others are
    /// hidden, the last `KEEP_LEFT` of them kept loaded for a return. While `shown` is
    /// false they are all hidden but kept, so they need not load again. False when there
    /// is no web view on this system.
    #[allow(clippy::too_many_arguments)]
    pub fn sync(
        &mut self,
        wanted: Vec<Wanted<'_>>,
        look: Look,
        account: &str,
        zoom: f32,
        shown: bool,
        cover: Option<Cover>,
        window: &mut gpui::Window,
    ) -> bool {
        for image in self.dropped.borrow_mut().drain(..) {
            let _ = window.drop_image(image);
        }
        if !wanted.is_empty() {
            self.resting = None;
        }
        // A view kept of a draft's old text goes: it opens in a new one, which shows once it
        // has the new text.
        for want in &wanted {
            let kept = self.slots.get(&want.key);
            if kept.is_some_and(|slot| want.outdated(slot.open.get(), slot.content.get())) {
                self.forget(&want.key);
            }
        }
        // The link under the pointer goes with its email: when that one is opened again, the
        // pointer may be elsewhere.
        let slots = &self.slots;
        self.peek.link.take_if(|(id, _)| {
            !wanted
                .iter()
                .any(|w| w.open && slots.get(&w.key).is_some_and(|slot| slot.id == *id))
        });
        #[cfg(target_os = "linux")]
        {
            let engine = crate::webview::linux::engine();
            if self.engine.replace(engine).is_some_and(|was| was != engine) {
                self.clear();
            }
        }
        // Nothing else of the app's over the emails: a hole where the link shows, unless a
        // window over them shows it.
        let over = self.peek.window.borrow().takes(window);
        let cover = cover.or_else(|| self.peek_hole().filter(|_| !over));
        // Left now: hidden, and kept if among the last `KEEP_LEFT` left; older ones go.
        // Of those left together, an open message goes in last (the latest message before
        // other open ones; the latest when none was open), so it is the one kept.
        let mut gone: Vec<String> = self
            .slots
            .keys()
            .filter(|key| !wanted.iter().any(|w| w.key == **key) && !self.left.contains(key))
            .cloned()
            .collect();
        gone.sort_by_cached_key(|key| {
            let slot = &self.slots[key];
            (slot.open.get(), slot.latest.get(), key.clone())
        });
        for key in gone {
            if let Some(slot) = self.slots.get(&key) {
                slot.leave();
                slot.view.set_visible(false);
                // Pictures are for the conversation on screen only (they are large).
                slot.drop_snapshot();
            }
            self.left.push_front(key);
        }
        self.left
            .retain(|key| !wanted.iter().any(|w| w.key == *key));
        while self.left.len() > KEEP_LEFT {
            if let Some(oldest) = self.left.pop_back() {
                self.slots.remove(&oldest);
                crate::memory::settle();
            }
        }
        self.zoom = zoom;
        self.shown = shown;
        // How much of an email shows at most, in window points as views are placed: what of
        // a hidden one is painted ahead.
        let screen = f32::from(window.viewport_size().height);
        // While an open email is still loading, the hidden ones (loaded ahead, for a fold
        // to open at once) wait: they share its web process and would hold it up.
        let open_loading = wanted
            .iter()
            .any(|w| w.open && !self.slots.get(&w.key).is_some_and(|slot| slot.loaded.get()))
            // Nor while last time's picture is still under the open one (its first paint).
            || self.slots.values().any(|slot| slot.first_look.borrow().is_some());
        for want in wanted {
            let look = want.look(look);
            let page = self.slots.get(&want.key).and_then(|slot| slot.page.get());
            // Handed over from another message (`hand_over`): its HTML is loaded in place,
            // over what that one showed, when it is other.
            let handed = self.slots.get(&want.key).is_some_and(|slot| {
                slot.handed.take() && slot.content.get() != content_of(want.html)
            });
            let does = want.does(page, look) && !handed;
            let Wanted {
                key,
                html,
                open,
                latest,
                account: own,
                history,
                ahead,
                ..
            } = want;
            let slot = match self.slots.get(&key) {
                Some(slot) => slot.clone(),
                None if !open && open_loading => {
                    self.deferred = true;
                    continue;
                }
                None => {
                    let id = self.next;
                    self.next += 1;
                    let tell = self.tell.clone();
                    let (loaded, ended, hovered, pressed) =
                        (tell.clone(), tell.clone(), tell.clone(), tell.clone());
                    let Some(view) = HtmlView::with_events(
                        window,
                        move || {
                            let _ = loaded.unbounded_send(Event::Loaded(id));
                        },
                        move || {
                            let _ = ended.unbounded_send(Event::Ended(id));
                        },
                        move |link| {
                            let _ = hovered.unbounded_send(Event::Link(id, link));
                        },
                        move || {
                            let _ = pressed.unbounded_send(Event::Pressed(id));
                        },
                    ) else {
                        return false;
                    };
                    let slot = Rc::new(Slot {
                        id,
                        view: Rc::new(view),
                        height: Rc::new(Cell::new(0.)),
                        opening: Cell::new(None),
                        width: Cell::new(0.),
                        placed: Cell::new(false),
                        last: Cell::new(None),
                        latest: Cell::new(latest),
                        made: std::time::Instant::now(),
                        waited_since: Cell::new(std::time::Instant::now()),
                        zoom: Cell::new(zoom),
                        open: Cell::new(open),
                        loaded: Cell::new(false),
                        steady_since: Cell::new(std::time::Instant::now()),
                        snapping: Cell::new(false),
                        snapshot: std::cell::RefCell::new(None),
                        picture_version: Cell::new(0),
                        first_look: std::cell::RefCell::new(None),
                        first_under: Cell::new(None),
                        held: Cell::new(false),
                        standing: Cell::new(0),
                        again: Cell::new(None),
                        dropped: self.dropped.clone(),
                        column: self.column.clone(),
                        page: Cell::new(None),
                        content: Cell::new(0),
                        has_history: Cell::new(false),
                        gave_up: Cell::new(false),
                        found: Cell::new(None),
                        finding: Default::default(),
                        unmarked: Cell::new(false),
                        finds: Default::default(),
                        links: Default::default(),
                        marked: Cell::new(None),
                        handed: Cell::new(false),
                        tell,
                    });
                    // The open email's view, made at launch: last time's picture of it, as
                    // tall as it was, until it has loaded (once: any other lets it go).
                    if open
                        && latest
                        && let Some(first) = self.first_look.take().filter(|first| {
                            first.key == key
                                && first.look == look
                                && (first.zoom - zoom).abs() <= f32::EPSILON
                        })
                    {
                        slot.height.set(first.height);
                        *slot.first_look.borrow_mut() =
                            Some((first.image, first.width, first.shown));
                    }
                    self.slots.insert(key, slot.clone());
                    slot
                }
            };
            if ahead && !open {
                slot.leave();
            }
            // Loaded ahead, it has no height while its pictures are on their way: the reader
            // waits for it only from now.
            if !slot.open.replace(open) && open && slot.height.get() <= 0. {
                slot.waited_since.set(std::time::Instant::now());
            }
            // Left blank (`RESTARTS`): nothing is loaded or shown until it is tried again.
            if slot.gave_up.get() {
                slot.view.set_visible(false);
                continue;
            }
            if !does {
                // Another page: its picture is of the old one.
                slot.loaded.set(false);
                slot.drop_snapshot();
                slot.view.set_dark(look.dark, look.darkened.is_some());
                let parts = crate::quoted::split(html);
                slot.has_history.set(!history && parts.is_some());
                let page = parts.map(|(own, old)| if history { old } else { own });
                slot.view.show(
                    &lit_html(page.as_deref().unwrap_or(html), &self.lit),
                    look.images,
                    Some(own.unwrap_or(account)),
                );
                slot.page.set(Some(look));
                slot.content.set(content_of(html));
            } else if ahead {
                // Pictures are for the conversation on screen only.
                slot.drop_snapshot();
            }
            slot.view.set_zoom(zoom);
            // Measured at another zoom (or kept while the zoom changed): measured again.
            if (slot.zoom.replace(zoom) - zoom).abs() > f32::EPSILON {
                slot.drop_snapshot();
                slot.measure();
            }
            if open {
                slot.view.paint_ahead(None);
                let (hole, left) = Cover::in_window(cover, crate::ui::zoom());
                slot.view.set_hole(hole);
                slot.view.set_left(left);
                let zoom = crate::ui::zoom();
                let notches: Vec<_> = self
                    .notches
                    .iter()
                    .map(|&(x, y, w, h)| (x * zoom, y * zoom, w * zoom, h * zoom))
                    .collect();
                slot.view.set_notches(&notches);
                // One that never answered stays out of the way of the reader's offer to try
                // again; a late answer still gives it its height, and it shows then.
                slot.view.set_visible(shown && !slot.failed());
                continue;
            }
            slot.view.set_visible(false);
            // The latest email of a conversation beside it is painted ahead too, to open at
            // once; a folded one only laid out.
            // At the window's scale, as when it shows (the open one's is given as it is
            // drawn), so it opens without being laid out again.
            slot.view.set_scale(window.scale_factor());
            slot.view.paint_ahead(latest.then_some(screen));
            // Laid out where it will show, so its height is known before it opens. (Once
            // placed, it keeps the frame its column gave it.)
            let column = self.column.get();
            if !slot.placed.get() && column > 0. && (slot.width.get() - column).abs() > 0.5 {
                slot.view.set_bounds(0., 0., column, 1.);
                slot.width.set(column);
                slot.measure();
            }
        }
        true
    }

    /// The open mail has no email to show: it is plain text, or not read yet. The next one
    /// may, so the view left last is kept, hidden, as `sync` keeps it, and with it the
    /// emails' web process, which takes longer to start than an email to show. Only for a
    /// while (`REST`).
    pub fn rest(&mut self, window: &mut gpui::Window, cx: &gpui::App) {
        let look = Look {
            images: false,
            dark: false,
            darkened: None,
        };
        self.sync(Vec::new(), look, "", self.zoom, false, None, window);
        if self.resting.is_none() && !self.slots.is_empty() {
            let (timer, tell) = (cx.background_executor(), self.tell.clone());
            let rest = timer.timer(REST);
            self.resting = Some(timer.spawn(async move {
                rest.await;
                let _ = tell.unbounded_send(Event::Rested);
            }));
        }
    }

    /// Lets the view kept for a return go when its account has (signed out, removed or
    /// turned off): `here` says, by the account's id, whether it is still shown.
    pub fn keep_left_of(&mut self, here: impl Fn(&str) -> bool) {
        let gone = self
            .left
            .iter()
            .find(|key| !key.split_once(':').is_some_and(|(id, _)| here(id)))
            .cloned();
        if let Some(key) = gone {
            self.forget(&key);
        }
    }

    /// A reply shown from Send gives way to its own copy (`sent`: the Message-ID it showed
    /// with, and its copy's): the copy takes over its view, which keeps its height and what
    /// it shows until the copy's page has loaded, instead of a new one that starts blank.
    /// Before `sync`.
    pub fn take_over(&mut self, sent: &[(String, String)]) {
        for (shown, copy) in sent {
            let Some((old, new)) = self
                .slots
                .keys()
                .find_map(|key| Some((key.clone(), taken_over(key, shown, copy)?)))
            else {
                continue;
            };
            // Its copy has a view already: that one shows.
            if self.slots.contains_key(&new) {
                continue;
            }
            if let Some(slot) = self.slots.remove(&old) {
                self.left.retain(|left| *left != old);
                self.restarts.remove(&old);
                self.slots.insert(new, slot);
            }
        }
    }

    /// Messages that took another's place in the reader (`moved`: the key it showed under,
    /// and the one it shows under now, in order): each takes over the view of the one
    /// before, which keeps its height and what it shows until its own page has loaded in
    /// it, instead of a new view that starts blank. Before `sync`.
    pub fn hand_over(&mut self, moved: &[(String, String)]) {
        let keys: Vec<String> = self.slots.keys().cloned().collect();
        for (old, new) in handed_over(keys, moved) {
            if let Some(slot) = self.slots.remove(&old) {
                self.left.retain(|left| *left != old);
                self.restarts.remove(&old);
                slot.handed.set(true);
                self.slots.insert(new, slot);
            }
        }
    }

    /// The key of the view `id`, while there is one.
    fn key_of(&self, id: u64) -> Option<String> {
        self.slots
            .iter()
            .find(|(_, slot)| slot.id == id)
            .map(|(key, _)| key.clone())
    }

    /// Drops a view, so the next `sync` that wants it makes a new one.
    fn forget(&mut self, key: &str) {
        if let Some(slot) = self.slots.remove(key) {
            slot.view.set_visible(false);
            crate::memory::settle();
        }
        self.left.retain(|left| left != key);
    }

    /// The view of a message, while it is wanted.
    pub fn slot(&self, key: &str) -> Option<Rc<Slot>> {
        self.slots.get(key).cloned()
    }

    /// The link under the pointer in an email on screen.
    pub fn link(&self) -> Option<&str> {
        let (id, link) = self.peek.link.as_ref()?;
        let open = self
            .slots
            .values()
            .any(|slot| slot.id == *id && slot.open.get());
        (self.shown && open).then_some(link.as_str())
    }

    /// With no link to show, the window that showed one shows nothing (`link_window`): each
    /// frame, as what draws the address may not be drawn any more.
    pub fn settle_link(&self, window: &gpui::Window, cx: &mut gpui::App) {
        if self.link().is_none() {
            crate::link_window::show(&self.peek.window, None, window, cx);
        }
    }

    /// Where the link shows, as a hole in the emails (design points).
    fn peek_hole(&self) -> Option<Cover> {
        let bounds = self.peek.drawn.get().filter(|_| self.link().is_some())?;
        // A little wider than the pill all round: the hole's soft edge would otherwise
        // fall on the pill's border and hide it.
        const MARGIN: f32 = 2.;
        let (x, y) = (bounds.origin.x, bounds.origin.y);
        let (w, h) = (bounds.size.width, bounds.size.height);
        Some(Cover::Hole((
            crate::ui::from_screen(x) - MARGIN,
            crate::ui::from_screen(y) - MARGIN,
            crate::ui::from_screen(w) + 2. * MARGIN,
            crate::ui::from_screen(h) + 2. * MARGIN,
        )))
    }

    /// The app's place for an email (`frame`), told when the pointer moves over it, and
    /// with the hand over a link in it, which the app's cursor would otherwise replace.
    pub fn under_emails(&self, frame: gpui::Div) -> gpui::Div {
        use gpui::prelude::*;
        let over = self.peek.over_email.clone();
        frame
            .on_mouse_move(move |_, _, _| over.set(true))
            .when(self.link().is_some(), |d| d.cursor_pointer())
    }

    /// The pointer moved over the app's window, after the emails' places heard it: off
    /// every email (not every view says when it leaves), the link goes, unless the
    /// pointer is on it. True when it went.
    pub fn pointer_moved(&mut self, at: gpui::Point<gpui::Pixels>) -> bool {
        let on_it = self
            .peek
            .drawn
            .get()
            .is_some_and(|drawn| drawn.contains(&at));
        let over_email = self.peek.over_email.replace(false);
        !on_it && !over_email && self.peek.link.take().is_some()
    }

    /// Takes an event in; true when a height changed, so the column is laid out again.
    pub fn handle(&mut self, event: Event) -> bool {
        match event {
            // Followed from the next frame, which has the window. (What the reader picked is
            // its own to let go of: `Nimbra::clear_reader_selection`.)
            Event::Pressed(id) => {
                self.pressed = Some(id);
                if let Some(slot) = self.slots.values().find(|s| s.id == id) {
                    slot.look_changed();
                }
                true
            }
            Event::Rested => {
                // Not when an email was shown meanwhile.
                if self.resting.is_some() {
                    self.clear();
                }
                false
            }
            Event::Loaded(id) => {
                // The hidden ones that waited for it are made at the next frame (`sync`).
                let mut draw = std::mem::take(&mut self.deferred);
                if let Some(slot) = self.slots.values().find(|s| s.id == id) {
                    slot.loaded.set(true);
                    slot.unmarked.set(true);
                    slot.look_changed();
                    slot.measure();
                    // Its text may already have been measured. Even if its height stays
                    // the same, Windows needs a frame to arrange its scroll picture.
                    draw |= (crate::webview::moves_ahead_while_scrolling()
                        || !slot.finding.borrow().0.is_empty())
                        && slot.open.get();
                }
                draw
            }
            Event::Ended(id) => {
                let Some(key) = self.key_of(id) else {
                    return false;
                };
                // One that lived a while went with the others (sleep, memory pressure),
                // not because of its mail: the count starts again.
                if self
                    .slots
                    .get(&key)
                    .is_some_and(|s| s.made.elapsed() >= STEADY_LIFE)
                {
                    self.restarts.remove(&key);
                }
                // One that can never show its email (Blitz's, too big or failing) is not tried
                // again: it would end the same way.
                let for_good = self
                    .slots
                    .get(&key)
                    .is_some_and(|slot| slot.view.ended_for_good());
                let restarts = self.restarts.entry(key.clone()).or_default();
                *restarts += 1;
                if for_good || *restarts > RESTARTS {
                    if let Some(slot) = self.slots.get(&key) {
                        slot.gave_up.set(true);
                        slot.view.set_visible(false);
                    }
                } else {
                    // Made again, from nothing, at the next frame (`sync`).
                    self.forget(&key);
                }
                true
            }
            Event::Retry(id) => {
                let Some(key) = self.key_of(id) else {
                    return false;
                };
                self.restarts.remove(&key);
                self.forget(&key);
                true
            }
            Event::Snapshot(id, picture, area) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                slot.snapping.set(false);
                if !area.current(slot.capture()) {
                    // Try again for the new page, size or section.
                    return slot.open.get() && self.shown;
                }
                let Some(picture) = picture else {
                    return false;
                };
                slot.drop_snapshot();
                *slot.snapshot.borrow_mut() = Some(Snapshot {
                    image: picture,
                    area: slot.capture(),
                });
                true
            }
            Event::Link(id, link) => {
                // Only its own view takes it away: the next one may have said first.
                let ours = self.peek.link.as_ref().is_none_or(|(at, _)| *at == id);
                let next = link.map(|link| (id, link));
                let changed = (next.is_some() || ours) && self.peek.link != next;
                if changed {
                    self.peek.link = next;
                }
                changed
            }
            Event::Links(id, links) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                let changed = **slot.links.borrow() != *links;
                *slot.links.borrow_mut() = links.into();
                changed
            }
            Event::Found(id, found) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                slot.found.replace(Some(found)) != Some(found)
            }
            Event::Finds(id, words, at) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                // Of what was typed before: the answer for what is typed now follows.
                if slot.finding.borrow().0 != words {
                    return false;
                }
                let now = (words, at);
                slot.finds.replace(now.clone()) != now
            }
            Event::Height(id, height) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                // Until it has loaded, its page is not all there: last time's picture of it
                // stays, at last time's height.
                if slot.first_look.borrow().is_some() && slot.first_under.get().is_none() {
                    if !slot.loaded.get() {
                        return false;
                    }
                    slot.first_under.set(Some(std::time::Instant::now()));
                    slot.height.set(height);
                    slot.steady_since.set(std::time::Instant::now());
                    return true;
                }
                let old = slot.height.replace(height);
                if (old - height).abs() > 0.5 {
                    slot.steady_since.set(std::time::Instant::now());
                    // Its links moved with its text, and what is found in it.
                    slot.ask_links();
                    slot.unmarked.set(true);
                }
                // Its first height: a message opened opens to it (unless motion is reduced);
                // the latest, which the conversation opens on, is there at once.
                if old <= 0.
                    && !slot.latest.get()
                    && !crate::integration::display_options().reduce_motion
                {
                    slot.opening.set(Some((std::time::Instant::now(), 0.)));
                }
                (old - height).abs() > 0.5
            }
        }
    }

    /// Each frame: a press that has begun in an email since the last is followed until it is
    /// let go. An email is as tall as its page, so selecting text in it, its web view has
    /// nothing to scroll at the edge of the pane: the conversation (`scroll`) scrolls
    /// instead (`Held`).
    pub fn follow_press(&mut self, scroll: &gpui::ScrollHandle, window: &mut gpui::Window) {
        let Some(id) = self.pressed.take() else {
            return;
        };
        let Some(slot) = self.slots.values().find(|slot| slot.id == id) else {
            return;
        };
        let turn = self.press.get().wrapping_add(1);
        self.press.set(turn);
        slot.view.run_script(crate::webview::HELD, |_| {});
        Held {
            slot: slot.clone(),
            scroll: scroll.clone(),
            drag: None,
            scrolled: false,
            selecting: Arc::default(),
            asked: None,
            press: (self.press.clone(), turn),
            selected: self.selected.clone(),
        }
        .follow(window);
    }

    /// Whether an email's selection is scrolling its conversation, or did a moment ago: its
    /// view stays, where another scroll has its picture stand in (`Scrolled::moving`),
    /// which has no selection to see grow. Until that scroll is over too.
    pub fn selecting(&self) -> bool {
        self.selected
            .get()
            .is_some_and(|at| at.elapsed() < Scrolled::STILL_AFTER * 2)
    }

    /// Asks the shown emails that have no height yet for one, each frame, so they show as
    /// soon as their text is laid out. Until then the answer costs nothing (`MEASURE`).
    pub fn measure_waiting(&self) {
        if !self.shown {
            return;
        }
        for slot in self.slots.values() {
            if slot.height.get() <= 0. && slot.placed.get() {
                slot.measure_early();
            }
        }
    }

    /// Takes a picture of each open email that has loaded and holds still, unless it has
    /// one of the section now in view. The app draws it in the email's place while
    /// things move (`reading::email_frame`).
    pub fn take_snapshots<T: 'static>(&self, moving: bool, scale: f32, cx: &gpui::Context<T>) {
        const STEADY: std::time::Duration = std::time::Duration::from_millis(250);
        if moving || !self.shown {
            return;
        }
        for slot in self.slots.values() {
            // On Windows long emails have pictures too: only those a scroll can soon reach,
            // or a conversation of many would keep some 24 MB for each.
            if cfg!(target_os = "windows") && !slot.is_near() {
                if slot.snapshot.borrow().is_some() {
                    slot.drop_snapshot();
                }
                continue;
            }
            let area = slot.capture();
            if !slot.open.get()
                || !slot.placed.get()
                || !slot.loaded.get()
                || slot.snapping.get()
                || area.height <= 0.
                || area.width <= 0.
                || slot.snapshot().is_some()
            {
                continue;
            }
            let Some(per_point) = picture_scale(area.width, area.height, scale) else {
                continue;
            };
            if let Some(wait) = STEADY.checked_sub(slot.steady_since.get().elapsed()) {
                // An idle window may not draw again until the first wheel step. Wake
                // it once to check the size and take the picture before that happens.
                if crate::webview::moves_ahead_while_scrolling() {
                    slot.snapping.set(true);
                    let slot = Rc::downgrade(slot);
                    let timer = cx.background_executor().timer(wait);
                    cx.spawn(async move |this, cx| {
                        timer.await;
                        if let Some(slot) = slot.upgrade() {
                            slot.snapping.set(false);
                            if slot.open.get() {
                                this.update(cx, |_, cx| cx.notify()).ok();
                            }
                        }
                    })
                    .detach();
                }
                continue;
            }
            slot.snapping.set(true);
            let (id, tell) = (slot.id, slot.tell.clone());
            slot.view.snapshot(per_point, move |bytes| {
                let tell = tell.clone();
                std::thread::spawn(move || {
                    let image = bytes
                        .as_deref()
                        .and_then(|bytes| picture(bytes, area.width * per_point));
                    // The full-size picture it was read from is let go: tens of megabytes.
                    drop(bytes);
                    crate::memory::settle();
                    let _ = tell.unbounded_send(Event::Snapshot(id, image, area));
                });
            });
        }
    }

    /// Last time's first look, for the open email's view when it is made (`FirstLook`).
    pub fn set_first_look(&mut self, first: FirstLook) {
        self.kept = Some((
            first.key.clone(),
            first.width,
            first.height,
            first.zoom,
            first.look,
        ));
        self.first_look = Some(first);
    }

    /// Whether to leave the views unmade for this frame: one of the window's first two
    /// (the one drawn as it opens and the first shown), with last time's picture of the
    /// open email to draw (`first_look_for`), so the window shows without waiting for a
    /// web view to be made. A picture of another look or zoom is let go.
    pub fn defer_first(&mut self, look: Look, zoom: f32) -> bool {
        if self
            .first_look
            .as_ref()
            .is_some_and(|first| first.look != look || (first.zoom - zoom).abs() > f32::EPSILON)
        {
            self.first_look = None;
        }
        const FIRST_FRAMES: u8 = 2;
        if self.first_look.is_none() || self.first_deferred >= FIRST_FRAMES {
            return false;
        }
        self.first_deferred += 1;
        true
    }

    /// Last time's picture of the email `key`, before its view is made: the picture, how
    /// much of the email it shows and the email's height, in points.
    pub fn first_look_for(&self, key: &str) -> Option<(Arc<RenderImage>, f32, f32)> {
        self.first_look
            .as_ref()
            .filter(|first| first.key == key)
            .map(|first| (first.image.clone(), first.shown, first.height))
    }

    /// Takes a picture of the open email's first screen, for the next launch (`Kept`),
    /// and hands it to `keep` off the main thread. Only when it is loaded and shown, and
    /// is not what was kept last.
    pub fn keep_first_look(&mut self, keep: impl FnOnce(Kept) + Send + 'static) {
        if !self.shown {
            return;
        }
        let Some((key, slot)) = self.slots.iter().find(|(_, slot)| {
            slot.open.get()
                && slot.latest.get()
                && slot.loaded.get()
                && slot.placed.get()
                && slot.height.get() > 0.
                && slot.first_look.borrow().is_none()
        }) else {
            return;
        };
        let Some(look) = slot.page.get() else {
            return;
        };
        let (width, height, zoom) = (slot.width.get(), slot.height.get(), slot.zoom.get());
        let now = (key.clone(), width, height, zoom, look);
        if self.kept.as_ref() == Some(&now) {
            return;
        }
        self.kept = Some(now);
        let key = key.clone();
        let keep = std::sync::Mutex::new(Some(keep));
        slot.view
            .snapshot_top(height.min(FIRST_SCREEN), move |bytes| {
                let Some(keep) = keep.lock().ok().and_then(|mut keep| keep.take()) else {
                    return;
                };
                let key = key.clone();
                std::thread::spawn(move || {
                    use base64::Engine as _;
                    let Some(read) = bytes.and_then(|bytes| {
                        image::load_from_memory_with_format(&bytes, crate::webview::SNAPSHOT_FORMAT)
                            .ok()
                    }) else {
                        return;
                    };
                    // Quick to make (it is read once, at the next launch) over small.
                    let mut png = Vec::new();
                    let encoder = image::codecs::png::PngEncoder::new_with_quality(
                        &mut png,
                        image::codecs::png::CompressionType::Fast,
                        image::codecs::png::FilterType::Adaptive,
                    );
                    if read.write_with_encoder(encoder).is_err() {
                        return;
                    }
                    drop(read);
                    keep(Kept {
                        key,
                        width,
                        height,
                        zoom,
                        images: look.images,
                        dark: look.dark,
                        surface: look.darkened,
                        png: base64::engine::general_purpose::STANDARD.encode(&png),
                    });
                    crate::memory::settle();
                });
            });
    }

    /// Something of the app's opens over the emails: they go at once, before the next draw,
    /// where they would sit over it (`webview::OVER_THE_APP`). Elsewhere they stay, and only
    /// give the keyboard back.
    pub fn hide(&mut self) {
        if !crate::webview::OVER_THE_APP {
            self.release_keyboard();
            return;
        }
        self.shown = false;
        for slot in self.slots.values() {
            slot.view.set_visible(false);
        }
    }

    pub fn clear(&mut self) {
        if !self.slots.is_empty() {
            crate::memory::settle();
        }
        self.slots.clear();
        self.left.clear();
        self.resting = None;
        self.restarts.clear();
    }

    /// Takes the keyboard from the email that has it, for the app's own view.
    pub fn release_keyboard(&self) {
        for slot in self.slots.values().filter(|slot| slot.view.focused()) {
            slot.view.blur();
        }
    }

    /// ⌘C in the email the keyboard is in. False when it is in none.
    pub fn copy(&self) -> bool {
        self.slots
            .values()
            .find(|slot| slot.view.focused())
            .is_some_and(|slot| slot.view.copy())
    }
}

/// How many of a thread's folded messages (the latest of them) have their emails loaded
/// ahead, hidden, so they open at once to their height.
const AHEAD: usize = 4;

/// The messages of `mail` with HTML to have as emails: the open ones, shown, and the
/// latest folded ones, hidden (`all`: every message open, as a message window shows them;
/// `history`: the keys of the messages
/// whose quoted history is shown, which have a view for it too, `history_key`). `trusted`
/// says by a message's header whether its remote images load whatever the look says
/// (`reading::sender_trusted`).
pub fn wanted<'a>(
    mail: &'a crate::data::Mail,
    thread: &str,
    all: bool,
    history: &std::collections::HashSet<String>,
    light: &std::collections::HashSet<String>,
    trusted: impl Fn(&crate::data::Header) -> bool,
) -> Vec<Wanted<'a>> {
    let latest = mail
        .html
        .as_deref()
        .map(|html| (0, &mail.header, html, true));
    // Newest first, so the ones loaded ahead are the latest.
    let earlier = mail.earlier.iter().enumerate().filter_map(|(k, e)| {
        let open = all || e.expanded;
        let html = e.html.as_deref().filter(|_| open || k < AHEAD)?;
        Some((k + 1, &e.header, html, open))
    });
    latest
        .into_iter()
        .chain(earlier)
        .flat_map(|(index, header, html, open)| {
            let key = message_key(thread, mail, index);
            let images = trusted(header);
            let light = light.contains(&key);
            let old = history.contains(&key).then(|| (history_key(&key), true));
            std::iter::once((key, false))
                .chain(old)
                .map(move |(key, history)| Wanted {
                    history,
                    key,
                    html,
                    open,
                    // In a window of its own every message is open at once: none grows into place.
                    latest: index == 0 || all,
                    account: None,
                    images,
                    light,
                    ahead: false,
                })
        })
        .collect()
}

/// `html` with `words` (lower case) marked where they start a word, as the reader lights
/// them: in its text only, never in a tag or a script, style or title.
pub fn lit_html<'a>(html: &'a str, words: &[String]) -> std::borrow::Cow<'a, str> {
    if words.is_empty() {
        return html.into();
    }
    // The same bytes, so its positions are the html's.
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() + 256);
    let mut marked = false;
    let mut at = 0;
    while let Some(lt) = html[at..]
        .find('<')
        .map(|i| at + i)
        .or((at < html.len()).then_some(html.len()))
    {
        let text = &html[at..lt];
        let mut done = 0;
        for range in crate::app::finder_ranges(text, words) {
            out.push_str(&text[done..range.start]);
            let first = if marked { "" } else { " id=\"nimbra-found\"" };
            marked = true;
            out.push_str(&format!(
                "<mark{first} style=\"background:#f5b84a80;color:inherit\">"
            ));
            out.push_str(&text[range.clone()]);
            out.push_str("</mark>");
            done = range.end;
        }
        out.push_str(&text[done..]);
        if lt >= html.len() {
            break;
        }
        let mut end = html[lt..].find('>').map_or(html.len(), |i| lt + i + 1);
        // What is never text: up to its own end tag.
        for name in ["script", "style", "title", "textarea"] {
            let open = &lower[lt + 1..];
            if open.starts_with(name)
                && !open[name.len()..].starts_with(|c: char| c.is_alphanumeric())
            {
                end = lower[end..]
                    .find(&format!("</{name}"))
                    .map_or(html.len(), |i| end + i);
            }
        }
        out.push_str(&html[lt..end]);
        at = end;
    }
    out.into()
}

/// The key of the view of a message's quoted history, by the message's own key.
pub fn history_key(key: &str) -> String {
    format!("{key} history")
}

/// About 24 MB for a decoded picture.
const MOST_PIXELS: f32 = 6_000_000.;

/// Prefer the screen's scale, then one pixel per point. WebView2 captures only the
/// section in its view, at the most pixels the same budget has for it.
fn picture_scale(width: f32, height: f32, scale: f32) -> Option<f32> {
    #[cfg(target_os = "windows")]
    let height = height.min(crate::webview::TALLEST_PICTURE);
    let scale = scale.max(1.);
    let pixels = width * height;
    if cfg!(target_os = "windows") {
        // As sharp as the budget allows: long emails scroll as their pictures too.
        Some(scale.min((MOST_PIXELS / pixels).sqrt()))
    } else if height > crate::webview::TALLEST_PICTURE || pixels > MOST_PIXELS {
        None
    } else if pixels * scale * scale <= MOST_PIXELS {
        Some(scale)
    } else {
        Some(1.)
    }
}

/// The key among the views of the message at `index` in `mail` (0 the latest, k + 1 is
/// `earlier[k]`): its thread's and its own Message-ID, or else its place in the thread
/// (sample mail has no ids). A Message-ID another message of the thread also has (GitHub
/// sends a pull request's email again, the same id and all, when you're mentioned) is
/// followed by its place too: two messages sharing one view would each place it where
/// they are, and it would show in neither.
pub fn message_key(thread: &str, mail: &crate::data::Row, index: usize) -> String {
    let headers = || std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header));
    let id = headers()
        .nth(index)
        .map_or("", |header| header.message_id.as_str());
    if id.is_empty() {
        format!("{thread}#{index}")
    } else if headers().filter(|h| h.message_id == id).nth(1).is_some() {
        format!("{thread}<{id}>#{index}")
    } else {
        format!("{thread}<{id}>")
    }
}

/// Which views move to which keys for `MailViews::hand_over`, in order, given the keys of
/// the views there are: a message's view goes to the one that took its place, unless that
/// one has a view already; one moved can move on, by a later step.
fn handed_over(mut keys: Vec<String>, moved: &[(String, String)]) -> Vec<(String, String)> {
    let mut steps = Vec::new();
    for (old, new) in moved {
        if old == new || keys.contains(new) {
            continue;
        }
        if let Some(at) = keys.iter().position(|key| key == old) {
            keys[at] = new.clone();
            steps.push((old.clone(), new.clone()));
        }
    }
    steps
}

/// The key (`message_key`) of a reply's own copy, `copy`, when `key` is the one of the
/// reply as it showed from Send, `shown`.
fn taken_over(key: &str, shown: &str, copy: &str) -> Option<String> {
    let thread = key.strip_suffix(&format!("<{shown}>"))?;
    Some(format!("{thread}<{copy}>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_s_own_copy_takes_over_its_view() {
        let mut row = crate::data::Row::default();
        row.header.message_id = "on-its-way:7".into();
        let shown = message_key("a/t1", &row, 0);
        row.header.message_id = "<sent@example.com>".into();
        let copy = message_key("a/t1", &row, 0);
        assert_eq!(
            taken_over(&shown, "on-its-way:7", "<sent@example.com>"),
            Some(copy)
        );
        assert_eq!(taken_over(&shown, "on-its-way:77", "<x@y>"), None);
    }

    #[test]
    fn a_draft_s_server_copy_takes_over_the_view_of_what_stood_in_for_it() {
        let mut row = crate::data::Row::default();
        row.header.message_id = "nimbra-stands-in:3".into();
        let stood = message_key("a:dt1", &row, 0);
        // Saved as a new thread on IMAP: the row is listed under it, still standing in.
        let moved = message_key("a:dt2", &row, 0);
        row.header.message_id = "<saved@example.com>".into();
        let copy = message_key("a:dt2", &row, 0);
        let pairs = [
            (stood.clone(), moved.clone()),
            (moved.clone(), copy.clone()),
        ];
        // One view, from what stood in to the copy, through the new thread.
        assert_eq!(
            handed_over(vec![stood.clone(), "a:x<y>".into()], &pairs),
            vec![
                (stood.clone(), moved.clone()),
                (moved.clone(), copy.clone())
            ]
        );
        // Already there: the copy's own view shows.
        assert_eq!(
            handed_over(vec![stood.clone(), copy.clone()], &pairs),
            vec![(stood.clone(), moved.clone())]
        );
        // None stood in: nothing moves.
        assert!(handed_over(vec!["a:x<y>".into()], &pairs).is_empty());
    }

    #[test]
    fn pictures_are_kept_within_the_platforms_limit_and_memory() {
        let tallest = crate::webview::TALLEST_PICTURE;
        assert!(picture_scale(300., tallest, 1.).is_some());
        assert!(picture_scale(760., 1500., 1.).is_some());
        if cfg!(target_os = "windows") {
            // WebView2 captures the same number of rows however long the email is.
            assert_eq!(picture_scale(300., tallest * 20., 2.), Some(2.));
            let scale = picture_scale(3000., 50_000., 2.).unwrap();
            assert!(scale > 0. && scale < 1.);
            assert!(3000. * tallest * scale * scale <= MOST_PIXELS * 1.001);
        } else {
            assert_eq!(picture_scale(300., tallest + 1., 2.), None);
            assert_eq!(picture_scale(4100., 1500., 2.), None);
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn a_picture_must_cover_the_whole_visible_part_of_a_long_email() {
        let middle = Capture {
            width: 800.,
            height: 12_000.,
            top: 3200.,
            version: 7,
        };
        assert!(middle.covers(800., 3200., 4100.));
        assert!(middle.covers(800., 6300., 7200.));
        assert!(!middle.covers(800., 3199., 4100.));
        assert!(!middle.covers(800., 6300., 7201.));
        assert!(!middle.covers(800., 7200., 7200.));
        assert!(!middle.covers(900., 3200., 4100.));
        let end = Capture {
            top: 8000.,
            ..middle
        };
        assert!(end.covers(800., 11_100., 12_000.));
        assert!(!middle.current(end));
        assert!(!middle.current(Capture {
            version: 8,
            ..middle
        }));
        assert!(!middle.current(Capture {
            height: 9500.,
            ..middle
        }));
    }

    #[test]
    fn pictures_are_as_sharp_as_the_screen_when_they_fit() {
        // A short email on a 2x screen: at the screen's pixels.
        assert_eq!(picture_scale(1230., 1200., 2.), Some(2.));
        // Too large at 2x but within the budget at 1x: one pixel per point, as before
        // (no taller than any platform pictures).
        if cfg!(target_os = "windows") {
            let scale = picture_scale(1230., 1300., 2.).unwrap();
            assert!(scale > 1.9 && scale < 2., "{scale}");
        } else {
            assert_eq!(picture_scale(1230., 1300., 2.), Some(1.));
        }
        // A 1x screen, or a scale below it, is one pixel per point.
        assert_eq!(picture_scale(760., 1000., 1.), Some(1.));
        assert_eq!(picture_scale(760., 1000., 0.), Some(1.));
        // Never more pixels than the budget.
        for (width, height) in [(1230., 1200.), (1230., 1300.), (300., 16384.)] {
            if let Some(scale) = picture_scale(width, height, 2.) {
                let shown = height.min(crate::webview::TALLEST_PICTURE);
                assert!(width * shown * scale * scale <= MOST_PIXELS * 1.001);
            }
        }
    }

    #[test]
    fn found_words_are_marked_in_an_emails_text_only() {
        let words = vec!["wed".to_string()];
        let html = "<title>Wed</title><style>.wed{}</style><p class=wed>Our <b>Wedding</b>, a bywedding</p>";
        assert_eq!(
            lit_html(html, &words),
            "<title>Wed</title><style>.wed{}</style><p class=wed>Our <b><mark id=\"nimbra-found\" style=\"background:#f5b84a80;color:inherit\">Wed</mark>ding</b>, a bywedding</p>"
        );
        assert_eq!(lit_html(html, &[]), html);
    }

    #[test]
    fn covers_reach_the_views_in_window_points_at_any_interface_size() {
        let hole = Some(Cover::Hole((100., 200., 300., 40.)));
        assert_eq!(
            Cover::in_window(hole, 1.),
            (Some((100., 200., 300., 40.)), 0.)
        );
        // At 125% the pill or reply is drawn 1.25 times as far and as large.
        assert_eq!(
            Cover::in_window(hole, 1.25),
            (Some((125., 250., 375., 50.)), 0.)
        );
        assert_eq!(Cover::in_window(Some(Cover::Left(240.)), 0.9), (None, 216.));
        assert_eq!(Cover::in_window(None, 1.25), (None, 0.));
    }

    #[test]
    fn a_kept_first_look_reads_back_at_its_size() {
        use base64::Engine as _;
        // A picture 4 by 2 pixels of an email 2 points wide: 1 point of it shown.
        let picture = image::RgbaImage::from_pixel(4, 2, image::Rgba([10, 20, 30, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(picture)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let kept = Kept {
            key: "a:t1<<m@x>>".into(),
            width: 2.,
            height: 40.,
            zoom: 1.,
            images: true,
            dark: false,
            surface: None,
            png: base64::engine::general_purpose::STANDARD.encode(&png),
        };
        let kept: Kept = serde_json::from_slice(&serde_json::to_vec(&kept).unwrap()).unwrap();
        let first = kept.read().unwrap();
        assert_eq!(first.key, "a:t1<<m@x>>");
        assert_eq!(first.height, 40.);
        assert_eq!(first.shown, 1.);
        assert!(first.look.images && !first.look.dark);
        // Drawn as GPUI draws, blue first.
        assert_eq!(&first.image.as_bytes(0).unwrap()[..4], &[30, 20, 10, 255]);
    }

    #[test]
    fn a_first_look_that_is_not_a_png_is_not_shown() {
        let kept = Kept {
            key: "k".into(),
            width: 2.,
            height: 4.,
            zoom: 1.,
            images: false,
            dark: false,
            surface: None,
            png: "bm90IGEgcGljdHVyZQ==".into(),
        };
        assert!(kept.read().is_none());
    }

    #[test]
    fn a_message_is_known_by_its_id_else_its_place() {
        use nimbra_core::listing::{Earlier, Header, Row};
        let header = |id: &str| Header {
            message_id: id.into(),
            ..Default::default()
        };
        let thread = |ids: &[&str]| Row {
            header: header(ids[0]),
            earlier: ids[1..]
                .iter()
                .map(|id| Earlier {
                    header: header(id),
                    ..Default::default()
                })
                .collect::<Vec<_>>()
                .into(),
            ..Default::default()
        };
        let mail = thread(&["<n@x>", "", "<m@x>"]);
        assert_eq!(message_key("a:t1", &mail, 2), "a:t1<<m@x>>");
        assert_eq!(message_key("a:t1", &mail, 1), "a:t1#1");
        assert_ne!(message_key("a:t1", &mail, 1), message_key("a:t2", &mail, 1));
        // GitHub's email sent again when you're mentioned, with the same Message-ID: each
        // has a view of its own.
        let again = thread(&["<pr@github.com>", "<pr@github.com>"]);
        assert_eq!(message_key("a:t1", &again, 0), "a:t1<<pr@github.com>>#0");
        assert_eq!(message_key("a:t1", &again, 1), "a:t1<<pr@github.com>>#1");
    }

    #[test]
    fn the_open_messages_with_html_are_shown_as_emails() {
        let mut m = crate::data::inbox().remove(0);
        let keys = |m: &crate::data::Mail, all: bool| -> Vec<String> {
            wanted(
                m,
                "t",
                all,
                &Default::default(),
                &Default::default(),
                |_| false,
            )
            .into_iter()
            .map(|w| w.key)
            .collect()
        };
        let open = |m: &crate::data::Mail, all: bool| -> Vec<String> {
            wanted(
                m,
                "t",
                all,
                &Default::default(),
                &Default::default(),
                |_| false,
            )
            .into_iter()
            .filter(|w| w.open)
            .map(|w| w.key)
            .collect()
        };
        // The latest is always open; the earlier ones once opened, and loaded ahead till then.
        assert_eq!(keys(&m, false), ["t#0", "t#1", "t#2"]);
        assert_eq!(open(&m, false), ["t#0"]);
        m.earlier[1].expanded = true;
        assert_eq!(open(&m, false), ["t#0", "t#2"]);
        // A message window shows every message.
        assert_eq!(keys(&m, true), ["t#0", "t#1", "t#2"]);
        // One without HTML is drawn by the reader instead.
        m.earlier[0].html = None;
        assert_eq!(keys(&m, true), ["t#0", "t#2"]);
        assert!(
            wanted(
                &m,
                "t",
                false,
                &Default::default(),
                &Default::default(),
                |_| false
            )[1]
            .html
            .contains("first pass")
        );
    }

    #[test]
    fn each_message_says_whether_its_own_images_load() {
        let mut m = crate::data::inbox().remove(0);
        m.earlier[0].header.from.address = "news@shop.com".into();
        let images: Vec<bool> = wanted(
            &m,
            "t",
            true,
            &Default::default(),
            &Default::default(),
            |h| h.from.address == "news@shop.com",
        )
        .into_iter()
        .map(|w| w.images)
        .collect();
        assert_eq!(images, [false, true, false]);
    }

    #[test]
    fn a_conversation_loaded_ahead_loads_no_images_its_sender_does_not_allow() {
        let thread = Look {
            images: true,
            dark: false,
            darkened: None,
        };
        let want = |ahead, images| Wanted {
            key: "k".into(),
            html: "",
            open: false,
            latest: true,
            account: None,
            history: false,
            images,
            light: false,
            ahead,
        };
        // Beside the open one: the open one's images setting is not its own.
        assert!(!want(true, false).look(thread).images);
        // Its sender's images always load, opened or not.
        assert!(want(true, true).look(thread).images);
        // In the open conversation, the thread's setting holds.
        assert!(want(false, false).look(thread).images);
        let held = Look {
            images: false,
            ..thread
        };
        assert!(!want(false, false).look(held).images);
    }

    #[test]
    fn an_email_left_keeps_its_images_until_it_is_opened_without_them() {
        let with = Look {
            images: true,
            dark: false,
            darkened: None,
        };
        let without = Look {
            images: false,
            ..with
        };
        let want = |open, ahead| Wanted {
            key: "k".into(),
            html: "",
            open,
            latest: true,
            account: None,
            history: false,
            images: false,
            light: false,
            ahead,
        };
        // Moved off, beside the open one: as it was shown, not loaded again.
        assert!(want(false, true).does(Some(with), without));
        assert!(want(false, true).does(Some(without), without));
        // Images turned off: the open one loads again, and the folded ones with it.
        assert!(!want(true, false).does(Some(with), without));
        assert!(!want(false, false).does(Some(with), without));
        // Loaded without images, it never counts as having them.
        assert!(!want(false, true).does(Some(without), with));
        assert!(!want(true, false).does(Some(without), with));
        // Another theme, or nothing loaded yet: loaded.
        let dark = Look {
            dark: true,
            ..without
        };
        assert!(!want(false, true).does(Some(with), dark));
        // Darkened in the colours chosen before: painted again in the new ones, unless it is
        // shown as in the light theme.
        let darkened = |surface| Look {
            darkened: Some(surface),
            ..dark
        };
        let (was, now) = (darkened([14, 14, 20]), darkened([40, 42, 54]));
        assert!(want(true, false).does(Some(was), was));
        assert!(!want(true, false).does(Some(was), now));
        let light = Wanted {
            light: true,
            ..want(true, false)
        };
        assert!(light.does(Some(light.look(was)), light.look(now)));
        assert!(!want(false, true).does(None, without));
    }

    #[test]
    fn a_draft_saved_again_does_not_open_in_the_view_of_its_old_text() {
        let want = |html, open| Wanted {
            key: "k".into(),
            html,
            open,
            latest: true,
            account: None,
            history: false,
            images: false,
            light: false,
            ahead: !open,
        };
        let old = content_of("<p>Old</p>");
        // Opened again, from beside the open one or after a plain mail.
        assert!(want("<p>New</p>", true).outdated(false, old));
        assert!(!want("<p>Old</p>", true).outdated(false, old));
        // Not looked at again at every frame, nor while hidden.
        assert!(!want("<p>New</p>", true).outdated(true, old));
        assert!(!want("<p>New</p>", false).outdated(false, old));
    }

    #[test]
    fn an_email_kept_goes_with_its_account() {
        let (mut views, _events) = MailViews::new();
        // The first account's id is "".
        for (key, account) in [("b2:t1#0", "b2"), (":t1#0", "")] {
            views.left.push_front(key.into());
            views.keep_left_of(|id| id == account);
            assert_eq!(views.left, [key]);
            views.keep_left_of(|id| id == "c3");
            assert!(views.left.is_empty());
        }
    }

    #[gpui::test]
    fn the_link_under_the_pointer_goes_with_its_email(cx: &mut gpui::TestAppContext) {
        let (mut views, _events) = MailViews::new();
        views.handle(Event::Link(7, Some("https://example.com/".into())));
        assert!(views.peek.link.is_some());
        // A plain mail opened: the next email starts with no link.
        cx.add_empty_window()
            .update(|window, cx| views.rest(window, cx));
        assert!(views.peek.link.is_none());
    }

    #[test]
    fn a_message_asked_to_be_light_is_light_with_its_history() {
        let m = crate::data::inbox().remove(0);
        let light = std::collections::HashSet::from(["t#1".to_string()]);
        let history = std::collections::HashSet::from(["t#1".to_string()]);
        let shown: Vec<(String, bool)> = wanted(&m, "t", true, &history, &light, |_| false)
            .into_iter()
            .map(|w| (w.key, w.light))
            .collect();
        assert_eq!(
            shown,
            [
                ("t#0".into(), false),
                ("t#1".into(), true),
                (history_key("t#1"), true),
                ("t#2".into(), false),
            ]
        );
    }
}

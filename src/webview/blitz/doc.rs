//! One email on Blitz's thread: its document, laid out at the width and scale its column
//! gives it, measured as `MEASURE` measures a web view's page, and painted in tiles of
//! `TILE` device pixels, only those near what shows, as the WPE view's frames are
//! (`crate::webview::tiles`).
//!
//! Nothing is done twice for nothing:
//! - What the app hands over in a burst (width, scale, zoom, a page, the pointer) is only
//!   noted; the document is laid out once after it (`settle`), and not before it has the
//!   width of its column.
//! - Each tile's drawing is recorded first, which is cheap, and only a tile whose
//!   recording changed is painted again (the expensive part) and handed over: hovering a
//!   link paints the tile it is in, and pictures coming in paint only theirs.
//! - The tiles that show are painted before those ahead of them (`work`), and one renderer
//!   paints them all, keeping the pictures it has already converted.
//!
//! The document's own viewport is one device pixel tall and never scrolls, except for a
//! moment while a tile further down is recorded: so pointer positions are the email's own
//! points, and an email whose page is `height: 100%` is as tall as its content, as in the
//! web views, whose view is no taller than what they measured.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use anyrender::{AntiAliasing, ImageRenderer as _, PaintScene as _, Scene};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{BaseDocument, Document as _, DocumentConfig, NodeId, local_name};
use blitz_html::HtmlDocument;
use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
    PointerDetails, UiEvent, UiEventData,
};
use blitz_traits::shell::{ColorScheme, Viewport};
use blitz_traits::time::Timestamp;
use kurbo::{Affine, Rect};
use peniko::{Color, Fill};

use super::dark::{self, Darkened, Rgb};
use super::find::Finding;
use super::gifs::Gifs;
use super::net::{MailNavigation, MailNet, MailShell};
use super::{Event, PENDING, tell};
use crate::webview::tiles::Drawn;

/// How tall a tile is, in device pixels (as WPE's frames).
pub(super) const TILE: u32 = crate::webview::tiles::TILE as u32;

/// Tiles painted ahead of what shows, above and below it.
const AHEAD: u32 = 2;

/// The most tiles one email keeps painted: past them, those furthest from what shows are
/// let go of.
const KEPT: usize = 24;

/// The most bytes of painted tiles one email keeps (`KEPT` tiles up to 2048 pixels wide):
/// a wider email keeps fewer.
const KEPT_BYTES: usize = 48 << 20;

/// How many painted tiles an email `width` device pixels wide keeps, with `shown` of them
/// on screen: never fewer than show and are painted ahead of them.
fn tiles_kept(width: u32, shown: usize) -> usize {
    let tile = (width.max(1) * TILE * 4) as usize;
    (KEPT_BYTES / tile)
        .min(KEPT)
        .max(shown + 2 * AHEAD as usize)
}

/// The biggest email Blitz is given, in bytes of HTML, and the most elements and the
/// deepest nesting it lays out. Past them the email shows in Nimbra's own reader.
const LARGEST: usize = 8 << 20;
const MOST_NODES: usize = 60_000;
const DEEPEST: usize = 256;

/// How long an animation that never ends is played.
const ANIMATES_FOR: Duration = Duration::from_secs(30);

/// How often a CSS animation is drawn: 30 times a second.
const FRAME: Duration = Duration::from_millis(33);

/// Whether to say in the log how long each email took (`NIMBRA_BLITZ_DEBUG=1`).
fn debug() -> bool {
    static DEBUG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DEBUG.get_or_init(|| std::env::var_os("NIMBRA_BLITZ_DEBUG").is_some_and(|v| v == "1"))
}

/// What the pointer did, as the view hands it on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Pointer {
    Down,
    Up,
    Move,
    Cancel,
    Leave,
}

/// A pointer event in the email's own points.
#[derive(Clone, Copy, Debug)]
pub(super) struct PointerAt {
    pub kind: Pointer,
    pub x: f32,
    pub y: f32,
    /// 0 main, 1 middle, 2 secondary (as `MouseEventButton`).
    pub button: u8,
    /// Buttons held, as `MouseEventButtons`' bits.
    pub buttons: u8,
    /// Which click in a row the last press was (2: a double-click).
    pub clicks: usize,
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

/// What a double-click (the word) or a triple-click (the paragraph) picked, while its button
/// is held: a drag goes on from it by whole words or paragraphs.
struct Picked {
    root: NodeId,
    range: Range<usize>,
    words: bool,
}

/// An answer to `measure`: the email's height and where the first found word is (points).
pub(super) type Measured = Box<dyn FnOnce(f32, Option<f32>) + Send>;

/// An answer to `links`: the email's links, as `webview::LINKS` answers in a web view.
pub(super) type Listed = Box<dyn FnOnce(String) + Send>;

/// A tile on screen: its rows, what was drawn in it, and whether that is known to be
/// what the email looks like now.
struct Kept {
    rows: u32,
    scene: Scene,
    checked: bool,
}

/// How the email is coloured: as the app's theme has it, and whether a light one is
/// darkened, around which surface.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Look {
    pub dark: bool,
    pub darken: bool,
    pub surface: Rgb,
}

pub(super) struct EmailDoc {
    id: u64,
    doc: Option<HtmlDocument>,
    /// Tells the email's remote fetches it is gone.
    gone: Arc<AtomicBool>,
    /// Its remote fetches not answered yet (`MailNet`).
    loading: Arc<AtomicUsize>,
    /// What answers its requests, once shown.
    net: Option<Arc<MailNet>>,
    started: Instant,
    /// As the view gives them: width (points; `None` until known), scale (device pixels a
    /// point), zoom, and colours.
    width: Option<f32>,
    scale: f32,
    zoom: f32,
    look: Look,
    /// To be laid out before the next paint: the viewport or the document changed. And
    /// whether the viewport has to be given to the document first.
    relayout: bool,
    new_viewport: bool,
    /// Set while a redraw it asked for (`MailShell`) waits on Blitz's thread.
    woken: Arc<AtomicBool>,
    /// What of the email shows, in its own points (top, bottom); `None` when nothing does.
    seen: Option<(f32, f32)>,
    /// Hidden, loaded ahead to be opened next: how much of its top (points) is painted
    /// ahead while nothing of it shows, so it shows at once when it opens.
    first_screen: Option<f32>,
    /// Its size in device pixels and its height in CSS pixels, as last laid out.
    device: (u32, u32),
    css_height: f32,
    found: Option<f32>,
    laid_out: bool,
    /// When the page was given, for the log.
    shown_at: Option<Instant>,
    /// Darkened: its page's colour and its pictures to check.
    darkened: Option<Darkened>,
    /// Not darkened, but dark by its own wish (`asks_dark`): drawn on the dark surface,
    /// its text light unless it says otherwise, as WebKit draws such a page.
    own_dark: bool,
    /// The tiles on screen, by index, at the frame's size (device pixels); the next frame
    /// replaces them all (`full`); something may look different (`changed`): every tile is
    /// recorded again before it shows.
    tiles: HashMap<u32, Kept>,
    frame: (u32, u32),
    full: bool,
    changed: bool,
    /// Measures asked for before the next layout.
    waiting: Vec<Measured>,
    /// Lists of the links asked for before the next layout.
    listing: Vec<Listed>,
    /// What the find bar looks for, and who asked where it is before the next layout.
    finding: Finding,
    finds: Vec<Listed>,
    /// The link under the pointer, as last told.
    link: Option<String>,
    picked: Option<Picked>,
    /// The press under way goes on with the selection there was (Shift): Blitz, which starts
    /// a new one at every press, is not told of it.
    extending: bool,
    /// A press or Select all has said where the selection starts, for Shift to go on from.
    anchored: bool,
    /// Where the main button went down (CSS pixels), while it is held.
    pressed_at: Option<(f32, f32)>,
    /// The link the middle button, or a press in an image map, went down on.
    pressed_link: Option<String>,
    /// What was selected as the button went down (`webview::HELD`).
    held: Vec<(NodeId, usize, usize)>,
    /// Since when a CSS animation is played, and its last frame (`due`).
    animating_since: Option<Instant>,
    ticked: Instant,
    gifs: Gifs,
}

impl EmailDoc {
    pub(super) fn new(id: u64) -> Self {
        Self {
            id,
            doc: None,
            gone: Arc::new(AtomicBool::new(false)),
            loading: Arc::default(),
            net: None,
            started: Instant::now(),
            width: None,
            scale: 1.,
            zoom: 1.,
            look: Look {
                dark: false,
                darken: false,
                surface: [0.; 3],
            },
            relayout: false,
            new_viewport: false,
            woken: Arc::new(AtomicBool::new(false)),
            seen: None,
            first_screen: None,
            device: (0, 0),
            css_height: 0.,
            found: None,
            laid_out: false,
            shown_at: None,
            darkened: None,
            own_dark: false,
            tiles: HashMap::new(),
            frame: (0, 0),
            full: true,
            changed: true,
            waiting: Vec::new(),
            listing: Vec::new(),
            finding: Finding::default(),
            finds: Vec::new(),
            link: None,
            picked: None,
            extending: false,
            anchored: false,
            pressed_at: None,
            pressed_link: None,
            held: Vec::new(),
            animating_since: None,
            ticked: Instant::now(),
            gifs: Gifs::default(),
        }
    }

    fn now(&self) -> Timestamp {
        Timestamp::from_duration(self.started.elapsed())
    }

    fn viewport(&self) -> Viewport {
        let mut viewport = Viewport::new(
            self.device_width(),
            1,
            self.scale,
            if self.look.dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            },
        );
        viewport.zoom = self.zoom;
        viewport
    }

    fn device_width(&self) -> u32 {
        (self.width.unwrap_or(1.) * self.scale).round().max(1.) as u32
    }

    /// Notes that the viewport changed: given to the document at the next `settle`.
    fn viewport_changed(&mut self) {
        self.new_viewport = true;
        self.relayout = self.doc.is_some();
    }

    /// Loads a page: the email's HTML, already wrapped (`webview::document_with`). It is
    /// laid out (and darkened) at the next `settle`.
    pub(super) fn show(&mut self, html: &str, images: bool) {
        // The fetches of the page before have nothing to go back to.
        self.gone.store(true, Ordering::Relaxed);
        self.gone = Arc::new(AtomicBool::new(false));
        self.loading = Arc::default();
        self.doc = None;
        self.net = None;
        self.darkened = None;
        self.own_dark = false;
        self.laid_out = false;
        self.link = None;
        self.picked = None;
        self.extending = false;
        self.anchored = false;
        self.pressed_at = None;
        self.pressed_link = None;
        self.held.clear();
        self.animating_since = None;
        self.gifs = Gifs::default();
        self.full = true;
        self.tiles.clear();
        if html.len() > LARGEST {
            tell(Event::Failed(self.id));
            return;
        }
        let parsing = Instant::now();
        let net = Arc::new(MailNet::new(
            images,
            self.gone.clone(),
            self.loading.clone(),
            self.gifs.brought.clone(),
        ));
        let doc = HtmlDocument::from_html(
            html,
            DocumentConfig {
                viewport: Some(self.viewport()),
                net_provider: Some(net.clone()),
                navigation_provider: Some(Arc::new(MailNavigation { id: self.id })),
                shell_provider: Some(Arc::new(MailShell {
                    id: self.id,
                    woken: self.woken.clone(),
                })),
                font_ctx: Some(super::fonts()),
                ..Default::default()
            },
        );
        if too_big(&doc) {
            net.refuse_held();
            tell(Event::Failed(self.id));
            return;
        }
        net.release(&super::net::web_fonts(&doc));
        self.net = Some(net);
        if debug() {
            eprintln!(
                "nimbra: blitz {}: {} bytes parsed in {:.1?}",
                self.id,
                html.len(),
                parsing.elapsed()
            );
        }
        self.doc = Some(doc);
        self.shown_at = Some(parsing);
        self.new_viewport = false;
        self.relayout = true;
    }

    /// Loads the remote pictures of the email shown, which was without them: each comes in as
    /// one of an email just opened does, and the rest stays as it is laid out.
    pub(super) fn allow_images(&mut self) {
        let Some(net) = self.net.as_ref() else {
            return;
        };
        net.allow();
        // The app waits for it as for any email shown. Not laid out yet, `settle` says so.
        if self.laid_out && !self.relayout {
            tell(Event::Loaded(self.id));
        }
    }

    /// Lays the document out if anything asked for it since the last time, darkens it the
    /// first time when asked, and tells the app when its height changed.
    pub(super) fn settle(&mut self) {
        if !self.relayout || self.width.is_none() || self.doc.is_none() {
            return;
        }
        self.relayout = false;
        let viewport = self.new_viewport.then(|| self.viewport());
        self.new_viewport = false;
        let first = !self.laid_out;
        let laying = Instant::now();
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        if let Some(viewport) = viewport {
            doc.set_viewport(viewport);
        }
        // Read before the layout takes in what came: every answer is in it then. Pictures
        // withheld may still come.
        let settled = self.loading.load(Ordering::Relaxed) == 0
            && !self.net.as_ref().is_some_and(|net| net.withholds());
        doc.resolve_frame(Timestamp::from_duration(self.started.elapsed()));
        let mut recoloured = false;
        if first && self.look.dark && self.look.darken {
            let darkening = Instant::now();
            let asks = asks_dark(doc, true);
            self.darkened = dark::darken(doc, self.look.surface, asks);
            recoloured = self.darkened.is_some();
            if debug() {
                eprintln!(
                    "nimbra: blitz {}: darkened in {:.1?}{}",
                    self.id,
                    darkening.elapsed(),
                    if recoloured { "" } else { " (shown as sent)" }
                );
            }
        }
        // One that asks to be dark, where darkening is not chosen: what WebKit's dark canvas
        // and text give it (Blitz paints neither). One darkening gave up on is shown as sent.
        if first && !(self.look.dark && self.look.darken) && asks_dark(doc, self.look.dark) {
            doc.add_user_agent_stylesheet(blitz_dom::UserAgentStylesheet::parse(OWN_DARK));
            self.own_dark = true;
            recoloured = true;
        }
        if let Some(darkened) = self.darkened.as_mut() {
            recoloured |= darkened.pictures(doc, settled);
        }
        if recoloured {
            doc.resolve_frame(Timestamp::from_duration(self.started.elapsed()));
        }
        self.gifs.start(doc);
        let grew = self.measured();
        if first && debug() {
            eprintln!(
                "nimbra: blitz {}: laid out in {:.1?}, {} points tall, {:.1?} after its page came",
                self.id,
                laying.elapsed(),
                self.height_points(),
                self.shown_at.map_or(Duration::ZERO, |at| at.elapsed()),
            );
        }
        if first || grew {
            tell(Event::Loaded(self.id));
        }
    }

    /// Takes the layout's measures; true when the email's height changed.
    fn measured(&mut self) -> bool {
        let Some(doc) = self.doc.as_ref() else {
            return false;
        };
        let css_height = measure(doc);
        let found = doc
            .get_element_by_id("nimbra-found")
            .and_then(|id| doc.get_client_bounding_rect(id))
            .map(|rect| rect.y as f32);
        let scale = doc.viewport().scale();
        // As wide as its column, or as its content when that is wider (a table of fixed
        // width in a narrow column), to be scrolled sideways: up to `WIDEST`.
        let wide = ((content_width(doc) * scale).ceil() as u32).min(WIDEST);
        self.device = (
            self.device_width().max(wide),
            ((css_height * scale).ceil() as u32).max(1),
        );
        let grew = (css_height - self.css_height).abs() > 0.25;
        self.css_height = css_height;
        self.found = found;
        self.laid_out = true;
        self.changed = true;
        for answer in std::mem::take(&mut self.waiting) {
            answer(self.height_points(), self.found_points());
        }
        if !self.listing.is_empty() {
            let listed = links(doc);
            for answer in std::mem::take(&mut self.listing) {
                answer(listed.clone());
            }
        }
        if !self.finding.words.is_empty() {
            self.finding.look(doc);
        }
        for answer in std::mem::take(&mut self.finds) {
            answer(self.finding.answer());
        }
        grew
    }

    fn height_points(&self) -> f32 {
        (self.css_height * self.zoom).ceil()
    }

    fn found_points(&self) -> Option<f32> {
        self.found.map(|y| y * self.zoom)
    }

    /// A resource came in, or something else asks for a new frame.
    pub(super) fn wake(&mut self) {
        self.woken.store(false, Ordering::Relaxed);
        self.relayout = self.doc.is_some();
    }

    pub(super) fn measure(&mut self, answer: Measured) {
        if self.laid_out && !self.relayout {
            answer(self.height_points(), self.found_points());
        } else {
            self.waiting.push(answer);
        }
    }

    /// The email's links where they are laid out (`links`), once it is.
    pub(super) fn links(&mut self, answer: Listed) {
        match self.doc.as_ref() {
            Some(doc) if self.laid_out && !self.relayout => answer(links(doc)),
            _ => self.listing.push(answer),
        }
    }

    /// Marks `words`, the `lit`th strongest, and answers where they are (`find::Finding`),
    /// once the email is laid out. No words takes the marks away.
    pub(super) fn find(&mut self, words: String, lit: Option<usize>, answer: Listed) {
        self.finding.lit = lit;
        self.changed = true;
        let before = std::mem::replace(&mut self.finding.words, words);
        match self.doc.as_ref() {
            Some(doc) if self.laid_out && !self.relayout => {
                if before != self.finding.words {
                    self.finding.look(doc);
                }
                answer(self.finding.answer());
            }
            _ => self.finds.push(answer),
        }
    }

    /// The column's width (points) and what of the email shows.
    pub(super) fn place(&mut self, width: f32, seen: Option<(f32, f32)>) {
        self.seen = seen;
        if self.width.is_none_or(|was| (width - was).abs() > 0.25) {
            self.width = Some(width);
            self.viewport_changed();
        }
    }

    /// Hidden, its top `screen` points are painted ahead, when no other work waits
    /// (`None`: nothing is while it is hidden).
    pub(super) fn paint_ahead(&mut self, screen: Option<f32>) {
        self.first_screen = screen.filter(|screen| *screen > 0.);
    }

    /// When it is to be drawn again by itself, while it shows: for a CSS animation (or a
    /// scrollbar fading) every `FRAME`, and for a GIF's next frame. A CSS animation that
    /// never ends stops after `ANIMATES_FOR`, as every element of the email is styled again
    /// for each of its frames.
    pub(super) fn due(&mut self) -> Option<Instant> {
        let (Some(seen), true, Some(doc)) = (self.seen, self.laid_out, self.doc.as_ref()) else {
            self.animating_since = None;
            return None;
        };
        let zoom = self.zoom.max(0.01);
        let gif = self.gifs.due(doc, (seen.0 / zoom, seen.1 / zoom));
        if !doc.is_animating() {
            self.animating_since = None;
            return gif;
        }
        let since = *self.animating_since.get_or_insert_with(Instant::now);
        let styles = (since.elapsed() < ANIMATES_FOR).then(|| self.ticked + FRAME);
        styles.into_iter().chain(gif).min()
    }

    /// Takes what is due by itself (`due`); true when it is to be painted.
    pub(super) fn tick(&mut self) -> bool {
        let zoom = self.zoom.max(0.01);
        let (Some(seen), Some(doc)) = (self.seen, self.doc.as_mut()) else {
            return false;
        };
        let mut paint = self.gifs.tick(doc, (seen.0 / zoom, seen.1 / zoom));
        self.changed |= paint;
        if self.animating_since.is_some() && self.ticked.elapsed() >= FRAME {
            self.ticked = Instant::now();
            self.relayout = true;
            paint = true;
        }
        paint
    }

    /// Whether some of it is on screen.
    pub(super) fn shows(&self) -> bool {
        self.seen.is_some()
    }

    pub(super) fn set_scale(&mut self, scale: f32) {
        if scale > 0. && scale != self.scale {
            self.scale = scale;
            self.viewport_changed();
        }
    }

    pub(super) fn set_zoom(&mut self, zoom: f32) {
        if zoom > 0. && zoom != self.zoom {
            self.zoom = zoom;
            self.viewport_changed();
        }
    }

    /// The colours for the next page shown (the app shows it again after).
    pub(super) fn set_look(&mut self, look: Look) {
        if look.dark != self.look.dark {
            self.viewport_changed();
        }
        self.look = look;
    }

    /// Paints the tiles that show (or, `ahead`, those around them) whose drawing changed,
    /// and hands them over. True when tiles ahead are left to paint. Hidden, only its first
    /// screen is painted, and ahead (`paint_ahead`); the others are let go of.
    pub(super) fn paint(&mut self, ahead: bool) -> bool {
        let (seen, hidden) = match (self.seen, self.first_screen) {
            (Some(seen), _) => (seen, false),
            (None, Some(screen)) => ((0., screen), true),
            (None, None) => return false,
        };
        let ((top, bottom), true, false) = (seen, self.laid_out, self.relayout) else {
            return false;
        };
        let (width, height) = self.device;
        if width == 0 || height == 0 || bottom <= top {
            return false;
        }
        let Some(doc) = self.doc.as_mut() else {
            return false;
        };
        let scale = doc.viewport().scale_f64();
        let count = height.div_ceil(TILE);
        let last_tile = count - 1;
        let shown = ((top * self.scale) as u32 / TILE).min(last_tile)
            ..=(((bottom * self.scale).ceil() as u32).saturating_sub(1) / TILE).min(last_tile);
        let near = if hidden {
            shown.clone()
        } else {
            shown.start().saturating_sub(AHEAD)..=(shown.end() + AHEAD).min(last_tile)
        };
        let rows_of = |tile: u32| TILE.min(height - tile * TILE);

        let mut dropped = Vec::new();
        let full = self.full || self.frame.0 != width;
        if full {
            self.full = false;
            self.tiles.clear();
        }
        if std::mem::take(&mut self.changed) {
            for tile in self.tiles.values_mut() {
                tile.checked = false;
            }
        }
        let resized = self.frame != (width, height);
        if resized && !full {
            // Past the end, cut short, or far off and maybe moved: let go of.
            self.tiles.retain(|&tile, kept| {
                let keep = tile < count
                    && kept.rows == rows_of(tile)
                    && (kept.checked || near.contains(&tile));
                if !keep {
                    dropped.push(tile as usize);
                }
                keep
            });
        }
        if hidden {
            // Only its first screen is kept for when it shows again.
            self.tiles.retain(|&tile, _| {
                let keep = shown.contains(&tile);
                if !keep {
                    dropped.push(tile as usize);
                }
                keep
            });
        }
        self.frame = (width, height);

        let todo: Vec<u32> = match (hidden, ahead) {
            (true, false) => Vec::new(),
            (true, true) | (false, false) => shown.clone().collect(),
            (false, true) => near.clone().filter(|tile| !shown.contains(tile)).collect(),
        };
        let page = match &self.darkened {
            Some(dark) => Some(dark.page),
            None => self.own_dark.then_some(self.look.surface),
        };
        let canvas = page.map_or(Color::WHITE, |page| {
            let [r, g, b] = page.map(|v| v.round() as u8);
            Color::from_rgb8(r, g, b)
        });
        let started = Instant::now();
        let (mut recorded, mut painted) = (0, Duration::ZERO);
        let mut tiles = Vec::new();
        for tile in todo {
            if self.tiles.get(&tile).is_some_and(|kept| kept.checked) {
                continue;
            }
            let rows = rows_of(tile);
            let from = tile * TILE;
            let mut scene = record(doc, width, rows, from, scale, canvas, page.is_some());
            self.finding
                .draw(&mut scene, from, rows, scale, page.is_some());
            recorded += 1;
            if let Some(kept) = self.tiles.get_mut(&tile)
                && kept.rows == rows
                && kept.scene == scene
            {
                kept.checked = true;
                continue;
            }
            let painting = Instant::now();
            let mut pixels = raster(&scene, width, rows);
            painted += painting.elapsed();
            // BGRA, as GPUI draws.
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            tiles.push((tile as usize, rows, pixels));
            self.tiles.insert(
                tile,
                Kept {
                    rows,
                    scene,
                    checked: true,
                },
            );
        }
        // At most `tiles_kept`: the furthest from what shows go, never one that shows.
        let most = tiles_kept(width, shown.clone().count());
        if self.tiles.len() > most {
            let distance = |tile: u32| {
                tile.abs_diff(*shown.start())
                    .min(tile.abs_diff(*shown.end()))
            };
            let mut far: Vec<u32> = self
                .tiles
                .keys()
                .copied()
                .filter(|tile| !shown.contains(tile))
                .collect();
            far.sort_by_key(|&tile| std::cmp::Reverse(distance(tile)));
            let over = self.tiles.len() - most;
            for tile in far.into_iter().take(over) {
                self.tiles.remove(&tile);
                dropped.push(tile as usize);
            }
        }
        if debug() && recorded > 0 {
            eprintln!(
                "nimbra: blitz {}: {} of {recorded} tiles recorded painted ({:?}) in {:.1?}, \
                 painting {painted:.1?}, at {width}x{height}{}",
                self.id,
                tiles.len(),
                tiles.iter().map(|(tile, ..)| *tile).collect::<Vec<_>>(),
                started.elapsed(),
                if full { ", all anew" } else { "" },
            );
        }
        if full || resized || !tiles.is_empty() || !dropped.is_empty() {
            let drawn = Drawn {
                width,
                height,
                tag: 0.,
                full,
                tiles,
                dropped,
            };
            if PENDING.post(self.id, drawn) {
                tell(Event::Frame(self.id));
            }
        }
        !ahead
            && near.into_iter().any(|tile| {
                (hidden || !shown.contains(&tile))
                    && !self.tiles.get(&tile).is_some_and(|kept| kept.checked)
            })
    }

    /// The pointer, in the email's own points.
    pub(super) fn pointer(&mut self, at: PointerAt) {
        let now = self.now();
        let zoom = self.zoom.max(0.01);
        let (x, y) = (at.x / zoom, at.y / zoom);
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        // A right-click opens the app's menu, and leaves the selection as it is.
        if at.button == 2 {
            if at.kind == Pointer::Down {
                let link = link_at(doc, x, y);
                let image = image_at(doc, x, y);
                let selected = doc.has_text_selection();
                tell(Event::Menu(self.id, link, image, selected));
            }
            return;
        }
        // The middle button only opens a link in the browser: to Blitz it would be a press,
        // which lets go of the selection.
        if at.button == 1 {
            match at.kind {
                Pointer::Down => self.pressed_link = link_at(doc, x, y),
                Pointer::Up => self.open_pressed(x, y),
                _ => {}
            }
            return;
        }
        // Shift goes on with the selection there is, to here and on with the drag.
        if at.kind == Pointer::Down && at.shift && !in_field(doc, x, y) {
            self.extending = self.anchored && select_near(doc, x, y);
        }
        if self.extending {
            match at.kind {
                Pointer::Move => {
                    select_near(doc, x, y);
                }
                Pointer::Up | Pointer::Cancel => self.extending = false,
                _ => {}
            }
            self.relayout = true;
            return;
        }
        let hovered = doc.get_hover_node_id();
        let dragging = at.kind == Pointer::Move && at.buttons != 0;
        let selected = dragging.then(|| doc.get_text_selection_ranges());
        let event = BlitzPointerEvent {
            id: BlitzPointerId::MOUSE,
            is_primary: true,
            coords: PointerCoords {
                page_x: x,
                page_y: y,
                screen_x: x,
                screen_y: y,
                client_x: x,
                client_y: y,
            },
            button: match at.button {
                1 => MouseEventButton::Auxiliary,
                _ => MouseEventButton::Main,
            },
            buttons: MouseEventButtons::from_bits_truncate(at.buttons),
            mods: modifiers(at),
            details: PointerDetails::default(),
            element: Default::default(),
            active_pointers: Default::default(),
        };
        let data = match at.kind {
            Pointer::Down => UiEventData::PointerDown(event),
            Pointer::Up => UiEventData::PointerUp(event),
            Pointer::Cancel => UiEventData::PointerCancel(event),
            Pointer::Move => UiEventData::PointerMove(event),
            Pointer::Leave => UiEventData::PointerLeave(event),
        };
        doc.handle_ui_event(UiEvent::new(data, now));
        // Off the text (a margin, between two paragraphs) Blitz starts no selection and
        // leaves one as it was: it goes to the text nearest, as in a web view.
        match at.kind {
            Pointer::Down => {
                self.pressed_at = (!in_field(doc, x, y)).then_some((x, y));
                self.pressed_link = map_link_at(doc, x, y);
                if self.pressed_at.is_some()
                    && doc.find_text_position(x, y).is_none()
                    && let Some((root, offset)) = nearest_text(doc, x, y)
                {
                    doc.set_text_selection(root, offset, root, offset);
                }
                self.anchored = self.pressed_at.is_some() && nearest_text(doc, x, y).is_some();
            }
            Pointer::Move if at.buttons & 1 != 0 && self.picked.is_none() => {
                if let Some((from_x, from_y)) = self.pressed_at
                    && ((x - from_x).abs() > 2. || (y - from_y).abs() > 2.)
                    && doc.find_text_position(x, y).is_none()
                {
                    select_near(doc, x, y);
                }
            }
            Pointer::Up | Pointer::Cancel => self.pressed_at = None,
            _ => {}
        }
        // Blitz selects by characters only: words and paragraphs are picked over it.
        match at.kind {
            Pointer::Down if at.button == 0 && at.clicks >= 2 && !at.shift => {
                self.picked = pick(doc, x, y, at.clicks == 2);
                if let Some(picked) = &self.picked {
                    extend(doc, picked, x, y);
                }
            }
            Pointer::Move if at.buttons & 1 != 0 => {
                if let Some(picked) = &self.picked {
                    extend(doc, picked, x, y);
                }
            }
            Pointer::Leave => {}
            _ => self.picked = None,
        }
        // Hovering restyles (`:hover`), and pressing and dragging select: laid out again
        // (only what changed, and only the tiles whose drawing changed are painted).
        if hovered != doc.get_hover_node_id()
            || at.kind != Pointer::Move
            || selected.is_some_and(|before| before != doc.get_text_selection_ranges())
        {
            self.relayout = true;
        }
        let link = if matches!(at.kind, Pointer::Leave | Pointer::Cancel) {
            None
        } else {
            link_at(doc, x, y)
        };
        if link != self.link {
            self.link = link.clone();
            tell(Event::Hovered(self.id, link));
        }
        if matches!(at.kind, Pointer::Up)
            && at.button == 0
            && let Some((text, _)) = super::copy::selected(doc)
        {
            tell(Event::Selected(text));
        }
        // An image map's link, which Blitz knows nothing of.
        match at.kind {
            Pointer::Up => self.open_pressed(x, y),
            Pointer::Cancel => self.pressed_link = None,
            _ => {}
        }
    }

    /// Opens the link pressed (`pressed_link`) when the button came up on it too.
    fn open_pressed(&mut self, x: f32, y: f32) {
        if let Some(link) = self.pressed_link.take()
            && self
                .doc
                .as_ref()
                .and_then(|doc| link_at(doc, x, y))
                .as_ref()
                == Some(&link)
            && crate::webview::leaves_app(&link, true)
        {
            tell(Event::Open(self.id, link));
        }
    }

    /// Notes what is selected as the button goes down (`webview::HELD`).
    pub(super) fn hold(&mut self) {
        self.held = self
            .doc
            .as_ref()
            .map(|doc| doc.get_text_selection_ranges())
            .unwrap_or_default();
    }

    /// Whether the button held since `hold` is selecting text (`webview::SELECTING`).
    pub(super) fn selecting(&self) -> bool {
        self.doc.as_ref().is_some_and(|doc| {
            let now = doc.get_text_selection_ranges();
            doc.has_text_selection() && !now.is_empty() && now != self.held
        })
    }

    /// Scrolls what is under (`x`, `y`) (the email's points) sideways by `dx`: a box of the
    /// email's own that scrolls (`overflow-x: auto`), or else the whole email, by the view.
    pub(super) fn scroll_sideways(&mut self, x: f32, y: f32, dx: f32) {
        let zoom = self.zoom.max(0.01);
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        match sideways_box(doc, x / zoom, y / zoom, dx / zoom) {
            Some((id, dx)) => {
                doc.scroll_node_by(id, dx, 0.);
                self.relayout = true;
            }
            None => tell(Event::Sideways(self.id, dx)),
        }
    }

    pub(super) fn copy(&self) {
        if let Some((text, html)) = self.doc.as_ref().and_then(|doc| super::copy::selected(doc)) {
            tell(Event::Copied(text, html));
        }
    }

    pub(super) fn select_all(&mut self) {
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        let roots = inline_roots(doc);
        if let (Some(&(first, _)), Some(&(last, length))) = (roots.first(), roots.last()) {
            doc.set_text_selection(first, 0, last, length);
            self.anchored = true;
            self.changed = true;
        }
    }
}

thread_local! {
    /// The one renderer of Blitz's thread, and the width it is for: kept, with the
    /// pictures it has converted, from tile to tile.
    static RENDERER: RefCell<Option<(u32, VelloCpuImageRenderer)>> = const { RefCell::new(None) };
}

/// Records what a tile `rows` device pixels tall from row `from` down shows, on `canvas`.
fn record(
    doc: &mut BaseDocument,
    width: u32,
    rows: u32,
    from: u32,
    scale: f64,
    canvas: Color,
    dark: bool,
) -> Scene {
    // `paint_scene`'s offsets place the page in the surface: the part drawn is the one the
    // viewport is scrolled to (CSS pixels), for this tile only.
    doc.set_viewport_scroll(blitz_dom::Point {
        x: 0.,
        y: from as f64 / scale,
    });
    let bounds = Rect::new(0., 0., width as f64, rows as f64);
    let mut scene = Scene::new();
    scene.fill(
        Fill::NonZero,
        Affine::IDENTITY,
        canvas,
        None,
        &bounds,
        AntiAliasing::Enabled,
    );
    let mut tile = InTile {
        scene: &mut scene,
        bounds: bounds.inflate(2., 2.),
        layers: Vec::new(),
        filters: Vec::new(),
        dark_selection: dark && doc.has_text_selection(),
    };
    blitz_paint::paint_scene(&mut tile, doc, 1., width, rows, 0, 0);
    doc.set_viewport_scroll(blitz_dom::Point { x: 0., y: 0. });
    scene
}

/// A tile's recording, kept to what shows in it: a rectangle reaching past the tile (a
/// page's background, as tall as the page) is cut to it, and what is drawn see-through is
/// left out. So a tile's recording changes only when what shows in it does: the page
/// growing below it does not.
struct InTile<'a> {
    scene: &'a mut Scene,
    /// The tile, and a little more for the edges' smoothing (device pixels).
    bounds: Rect,
    /// For each layer pushed, whether in it drawing nothing and drawing see-through differ
    /// (another blend than painting over, or a mask).
    layers: Vec<bool>,
    /// For each layer pushed, whether it filters what is drawn in it (a blur, a shadow of
    /// text): in one, what lies outside the tile shows in the tile, so nothing is cut, its
    /// own clip neither.
    filters: Vec<bool>,
    /// The page is dark and some of it is selected: Blitz's pale highlight, on which its
    /// light text can't be read, is made a dark one.
    dark_selection: bool,
}

/// Blitz's highlight behind selected text (`blitz_paint`'s `SELECTION_COLOR`), and the one
/// drawn for it on a dark page.
const SELECTION: Color = Color::from_rgb8(180, 213, 255);
const DARK_SELECTION: Color = Color::from_rgb8(38, 79, 130);

/// What of a rectangle to draw.
enum Cut {
    /// It is not a plain rectangle, or not drawn plainly: as it is.
    Whole,
    Part(Rect),
    Nothing,
}

impl InTile<'_> {
    fn cut(&self, transform: Affine, shape: &impl kurbo::Shape) -> Cut {
        if self.filters.iter().any(|&filter| filter) {
            return Cut::Whole;
        }
        let Some(rect) = shape.as_rect() else {
            return Cut::Whole;
        };
        let [a, b, c, d, e, f] = transform.as_coeffs();
        if b != 0. || c != 0. || a <= 0. || d <= 0. {
            return Cut::Whole;
        }
        let tile = self.bounds;
        let local = Rect::new(
            (tile.x0 - e) / a,
            (tile.y0 - f) / d,
            (tile.x1 - e) / a,
            (tile.y1 - f) / d,
        );
        let part = rect.intersect(local);
        if part.width() <= 0. || part.height() <= 0. {
            Cut::Nothing
        } else if part == rect {
            Cut::Whole
        } else {
            Cut::Part(part)
        }
    }

    /// Whether drawing `brush` changes nothing here.
    fn unseen(&self, brush: &anyrender::PaintRef<'_>) -> bool {
        !self.layers.iter().any(|&special| special)
            && matches!(brush, anyrender::Paint::Solid(color) if color.components[3] == 0.)
    }
}

impl anyrender::RenderContext for InTile<'_> {}

impl anyrender::PaintScene for InTile<'_> {
    fn reset(&mut self) {
        self.scene.reset();
        self.layers.clear();
        self.filters.clear();
    }

    fn push_layer(
        &mut self,
        fill: Fill,
        blend: impl Into<peniko::BlendMode>,
        alpha: f32,
        transform: Affine,
        clip: &impl kurbo::Shape,
        filter: Option<Arc<anyrender::Filter>>,
        backdrop_filter: Option<Arc<anyrender::Filter>>,
    ) {
        let blend = blend.into();
        self.layers
            .push(blend.compose != peniko::Compose::SrcOver || backdrop_filter.is_some());
        self.filters.push(filter.is_some());
        match self.cut(transform, clip) {
            Cut::Part(rect) => self.scene.push_layer(
                fill,
                blend,
                alpha,
                transform,
                &rect,
                filter,
                backdrop_filter,
            ),
            _ => {
                self.scene
                    .push_layer(fill, blend, alpha, transform, clip, filter, backdrop_filter)
            }
        }
    }

    fn push_clip_layer(&mut self, fill: Fill, transform: Affine, clip: &impl kurbo::Shape) {
        self.layers.push(false);
        self.filters.push(false);
        match self.cut(transform, clip) {
            Cut::Part(rect) => self.scene.push_clip_layer(fill, transform, &rect),
            _ => self.scene.push_clip_layer(fill, transform, clip),
        }
    }

    fn push_mask_layer(
        &mut self,
        fill: Fill,
        mode: anyrender::MaskMode,
        transform: Affine,
        clip: &impl kurbo::Shape,
    ) {
        self.layers.push(true);
        self.filters.push(false);
        self.scene.push_mask_layer(fill, mode, transform, clip);
    }

    fn pop_layer(&mut self) {
        self.layers.pop();
        self.filters.pop();
        self.scene.pop_layer();
    }

    fn stroke<'b>(
        &mut self,
        style: &kurbo::Stroke,
        transform: Affine,
        brush: impl Into<anyrender::PaintRef<'b>>,
        brush_transform: Option<Affine>,
        shape: &impl kurbo::Shape,
        anti_aliasing: AntiAliasing,
    ) {
        let brush = brush.into();
        if !self.unseen(&brush) {
            self.scene.stroke(
                style,
                transform,
                brush,
                brush_transform,
                shape,
                anti_aliasing,
            );
        }
    }

    fn fill<'b>(
        &mut self,
        style: Fill,
        transform: Affine,
        brush: impl Into<anyrender::PaintRef<'b>>,
        brush_transform: Option<Affine>,
        shape: &impl kurbo::Shape,
        anti_aliasing: AntiAliasing,
    ) {
        let mut brush = brush.into();
        if self.unseen(&brush) {
            return;
        }
        if self.dark_selection && matches!(&brush, anyrender::Paint::Solid(c) if *c == SELECTION) {
            brush = anyrender::Paint::Solid(DARK_SELECTION);
        }
        match self.cut(transform, shape) {
            Cut::Whole => self.scene.fill(
                style,
                transform,
                brush,
                brush_transform,
                shape,
                anti_aliasing,
            ),
            Cut::Part(rect) => self.scene.fill(
                style,
                transform,
                brush,
                brush_transform,
                &rect,
                anti_aliasing,
            ),
            Cut::Nothing => {}
        }
    }

    fn draw_glyphs<'b, 's: 'b>(
        &'s mut self,
        font: &'b peniko::FontData,
        font_size: f32,
        pixel_snap: anyrender::GlyphPixelSnap,
        normalized_coords: &'b [anyrender::NormalizedCoord],
        embolden: kurbo::Vec2,
        style: impl Into<peniko::StyleRef<'b>>,
        brush: impl Into<anyrender::PaintRef<'b>>,
        brush_alpha: f32,
        transform: Affine,
        glyph_transform: Option<Affine>,
        glyphs: impl Iterator<Item = anyrender::Glyph> + Clone,
        anti_aliasing: AntiAliasing,
    ) {
        let brush = brush.into();
        if self.unseen(&brush) {
            return;
        }
        self.scene.draw_glyphs(
            font,
            font_size,
            pixel_snap,
            normalized_coords,
            embolden,
            style,
            brush,
            brush_alpha,
            transform,
            glyph_transform,
            glyphs,
            anti_aliasing,
        );
    }

    fn draw_box_shadow(
        &mut self,
        transform: Affine,
        box_shape: &anyrender::NonUniformRoundedRect,
        offset: kurbo::Vec2,
        spread: f64,
        std_dev: f64,
        color: Color,
        kind: anyrender::BoxShadowKind,
    ) {
        self.scene
            .draw_box_shadow(transform, box_shape, offset, spread, std_dev, color, kind);
    }
}

/// Readies Blitz's thread for the first email: lays out and paints a little page in the
/// families emails ask for most, so the system's fonts are found, Stylo's and the
/// renderer's first use is behind it, and the fallback fonts are loaded.
pub(super) fn warm() {
    const PAGE: &str = "<div style=\"font-family:Arial,Helvetica,sans-serif\">Hi <b>there</b>, \
        <i>welcome</i></div><p style=\"font-family:Georgia,'Times New Roman',serif\">Thanks</p>\
        <table><tr><td style=\"font-family:'Segoe UI',Roboto,Verdana\">Total</td>\
        <td><code>12,00 €</code></td></tr></table>";
    let started = Instant::now();
    let mut doc = HtmlDocument::from_html(
        &crate::webview::document_without_fonts(PAGE, false),
        DocumentConfig {
            viewport: Some(Viewport::new(600, 1, 1., ColorScheme::Light)),
            net_provider: Some(Arc::new(MailNet::new(
                false,
                Arc::default(),
                Arc::default(),
                Default::default(),
            ))),
            font_ctx: Some(super::fonts()),
            ..Default::default()
        },
    );
    doc.resolve_frame(Timestamp::from_duration(Duration::ZERO));
    let scene = record(&mut doc, 600, 64, 0, 1., Color::WHITE, false);
    let _ = raster(&scene, 600, 64);
    if debug() {
        eprintln!("nimbra: blitz warmed in {:.1?}", started.elapsed());
    }
}

/// Paints a recorded tile: RGBA, `width` by `rows`.
fn raster(scene: &Scene, width: u32, rows: u32) -> Vec<u8> {
    RENDERER.with_borrow_mut(|renderer| {
        let renderer = match renderer {
            Some((was, renderer)) if *was == width => renderer,
            Some((was, renderer)) => {
                renderer.resize(width, TILE);
                *was = width;
                renderer
            }
            None => {
                &mut renderer
                    .insert((width, VelloCpuImageRenderer::new(width, TILE)))
                    .1
            }
        };
        renderer.reset();
        let mut pixels = Vec::with_capacity((width * TILE * 4) as usize);
        renderer.render_to_vec(
            |painter| scene.replay(painter, Affine::IDENTITY),
            &mut pixels,
        );
        pixels.truncate((width * rows * 4) as usize);
        pixels
    })
}

impl Drop for EmailDoc {
    fn drop(&mut self) {
        self.gone.store(true, Ordering::Relaxed);
        PENDING.take(self.id);
    }
}

/// The widest an email is drawn (device pixels): wider content stays cut off at its right.
/// A tile this wide is 4 MB.
const WIDEST: u32 = 4096;

/// How wide the email's content is (CSS pixels): its root's box and what overflows it, as
/// taffy finds it (what is clipped, `overflow: hidden`, counts only as wide as its box).
pub(super) fn content_width(doc: &BaseDocument) -> f32 {
    let Some(root) = doc.try_root_element() else {
        return 0.;
    };
    let html = root.final_layout();
    html.size.width + html.scroll_width()
}

/// What a page dark by its own wish is given under its own styles: light text and links,
/// as the dark canvas's (`CanvasText`, `LinkText`) are in WebKit.
const OWN_DARK: &str = ":root{color:#e8e8ea}:link{color:#8ab4f8}:visited{color:#c58af9}";

/// Whether the email asks to be shown dark: its root's `color-scheme`, or its first
/// `<meta name="color-scheme">` (or `supported-color-schemes`), names dark, and the app is
/// dark or it names dark alone. An email that names dark alone is dark in a light look too
/// (an email shown Light included): CSS gives such a page the dark scheme whatever the
/// reader prefers, and WebKit's view shows it so.
fn asks_dark(doc: &BaseDocument, dark: bool) -> bool {
    use style::values::specified::color::ColorSchemeFlags;
    let mut schemes = doc
        .try_root_element()
        .and_then(|root| root.primary_styles())
        .map_or(ColorSchemeFlags::empty(), |style| {
            style.get_inherited_ui().color_scheme.bits
        });
    // The first of each name counts, as for the page's (HTML) `color-scheme`; Apple Mail's
    // older name stands beside it in many emails.
    for content in ["color-scheme", "supported-color-schemes"]
        .into_iter()
        .filter_map(|name| {
            doc.query_selector(&format!("meta[name=\"{name}\" i]"))
                .ok()?
        })
        .filter_map(|meta| doc.get_node(meta)?.attr(local_name!("content")))
    {
        for word in content.split_ascii_whitespace() {
            match word.to_ascii_lowercase().as_str() {
                "dark" => schemes |= ColorSchemeFlags::DARK,
                "light" => schemes |= ColorSchemeFlags::LIGHT,
                _ => {}
            }
        }
    }
    schemes.contains(ColorSchemeFlags::DARK) && (dark || !schemes.contains(ColorSchemeFlags::LIGHT))
}

/// Whether a document is past what is laid out (`MOST_NODES`, `DEEPEST`).
fn too_big(doc: &BaseDocument) -> bool {
    let mut stack = vec![(doc.root_node().id, 0usize)];
    let mut count = 0usize;
    while let Some((id, depth)) = stack.pop() {
        count += 1;
        if count > MOST_NODES || depth > DEEPEST {
            return true;
        }
        if let Some(node) = doc.get_node(id) {
            stack.extend(node.children.iter().map(|&child| (child, depth + 1)));
        }
    }
    false
}

/// How tall the email is in CSS pixels, as `webview::MEASURE` asks a web view's page: the
/// body's bottom and the page's own padding below it, or, where the page runs past its
/// body (`html, body { height: 100% }` and more content), its lowest box.
pub(super) fn measure(doc: &BaseDocument) -> f32 {
    let Some(root) = doc.try_root_element() else {
        return 0.;
    };
    let html = root.final_layout();
    let body_bottom = root
        .children
        .iter()
        .filter_map(|&id| doc.get_node(id))
        .find(|node| node.data.is_element_with_tag_name(&local_name!("body")))
        .map_or(0., |body| {
            let layout = body.final_layout();
            layout.location.y + layout.size.height.max(layout.scroll_height())
        });
    let mut lowest = 0f64;
    let mut stack = vec![root.id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        if id != root.id
            && node.is_element()
            && let Some(rect) = doc.get_client_bounding_rect(id)
        {
            lowest = lowest.max(rect.y + rect.height);
        }
        stack.extend(node.children.iter().copied());
    }
    (body_bottom + html.padding.bottom + html.border.bottom)
        .max(lowest as f32 + html.padding.bottom)
        .max(html.scroll_height())
}

/// The email's links in `document.links`' order: each `<a>` and `<area>` with an `href`,
/// in the order of the document.
fn link_nodes(doc: &BaseDocument) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut stack = vec![doc.root_node().id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        if (node.data.is_element_with_tag_name(&local_name!("a"))
            || node.data.is_element_with_tag_name(&local_name!("area")))
            && node.attr(local_name!("href")).is_some()
        {
            found.push(id);
        }
        stack.extend(node.children.iter().rev().copied());
    }
    found
}

/// The email's links that have a box, as `webview::LINKS` answers in a web view's page:
/// JSON `[href, words, x, y, width, height, index]` each (CSS pixels from the email's top
/// left), with `index` in `document.links`' order, cut to the same limits. The app checks
/// the answer as it checks a page's (`webview::page_links`).
fn links(doc: &BaseDocument) -> String {
    let mut out = Vec::new();
    for (index, id) in link_nodes(doc).into_iter().enumerate() {
        if out.len() >= 500 {
            break;
        }
        let (Some(node), Some(rect)) = (doc.get_node(id), doc.get_client_bounding_rect(id)) else {
            continue;
        };
        if !(rect.width > 0. && rect.height > 0.) {
            continue;
        }
        let href = node.attr(local_name!("href")).unwrap_or_default().trim();
        // As a page's `a.href` gives it: a whole URL in its usual form.
        let href = url::Url::parse(href).map_or_else(|_| href.to_string(), String::from);
        let words: String = node
            .text_content()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        out.push(serde_json::json!([
            href.chars().take(2048).collect::<String>(),
            words.chars().take(300).collect::<String>(),
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            index
        ]));
    }
    serde_json::Value::Array(out).to_string()
}

/// The link at (`x`, `y`) in CSS pixels: the `href` of the nearest `<a>` around what is
/// there, when it is a whole URL (mail has no base for a relative one).
fn link_at(doc: &BaseDocument, x: f32, y: f32) -> Option<String> {
    let mut id = doc.hit(x, y)?.node_id;
    loop {
        let node = doc.get_node(id)?;
        if node.data.is_element_with_tag_name(&local_name!("a"))
            && let Some(href) = node.attr(local_name!("href"))
        {
            return url::Url::parse(href.trim()).ok().map(String::from);
        }
        let Some(parent) = node.parent else {
            return map_link_at(doc, x, y);
        };
        id = parent;
    }
}

/// The address of the picture (`<img>`) at (`x`, `y`) in CSS pixels, as the email gives it,
/// once it is there to see: one held back or broken has none.
fn image_at(doc: &BaseDocument, x: f32, y: f32) -> Option<String> {
    let node = doc.get_node(doc.hit(x, y)?.node_id)?;
    if !node.data.is_element_with_tag_name(&local_name!("img")) {
        return None;
    }
    node.element_data()?.raster_image_data()?;
    Some(node.attr(local_name!("src"))?.trim().to_string())
}

/// The link of an image map (`<img usemap>`) at (`x`, `y`) in CSS pixels: that of the first
/// `<area>` there. Blitz draws the picture and knows nothing of its map.
fn map_link_at(doc: &BaseDocument, x: f32, y: f32) -> Option<String> {
    let id = doc.hit(x, y)?.node_id;
    let image = doc.get_node(id)?;
    let name = image
        .attr(local_name!("usemap"))?
        .trim()
        .strip_prefix('#')?;
    let rect = doc.get_client_bounding_rect(id)?;
    let at = (x - rect.x as f32, y - rect.y as f32);
    let mut stack = vec![doc.root_node().id];
    let mut map = None;
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        if node.data.is_element_with_tag_name(&local_name!("map"))
            && node
                .attr(local_name!("name"))
                .is_some_and(|its| its.eq_ignore_ascii_case(name))
        {
            map = Some(id);
            break;
        }
        stack.extend(node.children.iter().rev().copied());
    }
    let mut stack = vec![map?];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        if node.data.is_element_with_tag_name(&local_name!("area"))
            && in_area(
                node.attr(local_name!("shape")).unwrap_or("rect"),
                node.attr(local_name!("coords")).unwrap_or_default(),
                at,
            )
        {
            let href = node.attr(local_name!("href"))?;
            return url::Url::parse(href.trim()).ok().map(String::from);
        }
        stack.extend(node.children.iter().rev().copied());
    }
    None
}

/// Whether a point of a picture is in an `<area>` of `shape` at `coords`.
fn in_area(shape: &str, coords: &str, (x, y): (f32, f32)) -> bool {
    let at: Vec<f32> = coords
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map_while(|part| part.parse().ok())
        .collect();
    match shape.trim().to_ascii_lowercase().as_str() {
        "default" => true,
        "circle" | "circ" => {
            matches!(at[..], [cx, cy, r, ..] if (x - cx).powi(2) + (y - cy).powi(2) <= r * r)
        }
        "poly" | "polygon" => {
            let points = at.as_chunks::<2>().0;
            let Some(&last) = points.last() else {
                return false;
            };
            let mut inside = false;
            let mut before = last;
            for &[px, py] in points {
                let [bx, by] = before;
                if (py > y) != (by > y) && x < (bx - px) * (y - py) / (by - py) + px {
                    inside = !inside;
                }
                before = [px, py];
            }
            inside
        }
        _ => matches!(at[..], [a, b, c, d, ..]
            if x >= a.min(c) && x <= a.max(c) && y >= b.min(d) && y <= b.max(d)),
    }
}

/// Whether a field to type in is at a point: it does its own selecting.
fn in_field(doc: &BaseDocument, x: f32, y: f32) -> bool {
    doc.hit(x, y)
        .and_then(|hit| doc.get_node(hit.node_id))
        .and_then(|node| node.element_data())
        .is_some_and(|element| element.text_input_data().is_some())
}

/// The text at a point, or that nearest to it: first by height, then across, so beside a
/// line it is the line's.
fn nearest_text(doc: &BaseDocument, x: f32, y: f32) -> Option<(NodeId, usize)> {
    if let Some(found) = doc.find_text_position(x, y) {
        return Some(found);
    }
    let off = |v: f64, from: f64, size: f64| (from - v).max(v - from - size).max(0.);
    let (px, py) = (x as f64, y as f64);
    let (root, rect) = inline_roots(doc)
        .into_iter()
        .filter_map(|(id, _)| Some((id, doc.get_client_bounding_rect(id)?)))
        .filter(|(_, rect)| rect.width > 0. && rect.height > 0.)
        .min_by(|(_, a), (_, b)| {
            let far = |r: &blitz_dom::BoundingRect| (off(py, r.y, r.height), off(px, r.x, r.width));
            let (a, b) = (far(a), far(b));
            a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
        })?;
    let inside = |v: f64, from: f64, size: f64| v.min(from + size - 0.5).max(from + 0.5);
    let offset = doc.get_node(root)?.text_offset_at_point(
        (inside(px, rect.x, rect.width) - rect.x) as f32,
        (inside(py, rect.y, rect.height) - rect.y) as f32,
    )?;
    Some((root, offset))
}

/// Takes the selection on to the text nearest a point; false when there is none.
fn select_near(doc: &mut BaseDocument, x: f32, y: f32) -> bool {
    let Some((root, offset)) = nearest_text(doc, x, y) else {
        return false;
    };
    doc.update_selection_focus(root, offset);
    true
}

/// The nearest box around a point that scrolls sideways and has room to go by `dx` (to the
/// right when it is negative, as a wheel's), with how much of it.
fn sideways_box(doc: &BaseDocument, x: f32, y: f32, dx: f32) -> Option<(NodeId, f64)> {
    let mut id = doc.hit(x, y)?.node_id;
    loop {
        let node = doc.get_node(id)?;
        let parent = node.parent?;
        // Not the page itself (`<html>`), which never scrolls.
        if doc.get_node(parent)?.is_element()
            && node
                .primary_styles()
                .is_some_and(|style| style.get_box().overflow_x.is_scrollable())
        {
            let at = node.scroll_offset().x;
            let most = node.final_layout().scroll_width() as f64;
            let to = (at - dx as f64).clamp(0., most.max(0.));
            if (to - at).abs() > 0.01 {
                return Some((id, at - to));
            }
        }
        id = parent;
    }
}

/// The document's runs of text (its inline roots), in layout order, and how long each is
/// (bytes): what Select all selects from the first to the last.
pub(super) fn inline_roots(doc: &BaseDocument) -> Vec<(NodeId, usize)> {
    let mut roots = Vec::new();
    let mut stack = vec![doc.root_node().id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        if node.flags.is_inline_root()
            && let Some(layout) = node
                .element_data()
                .and_then(|element| element.inline_layout_data.as_ref())
            && !layout.text.trim().is_empty()
        {
            roots.push((id, layout.text.len()));
        }
        let children = node.layout_children.borrow();
        let children = children.as_deref().unwrap_or(&node.children);
        stack.extend(children.iter().rev().copied());
    }
    roots
}

/// The word at `offset` of `text`, or the paragraph (up to a line break).
fn piece_at(text: &str, offset: usize, words: bool) -> Range<usize> {
    if words {
        return crate::app::word_at(text, offset);
    }
    let start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let end = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    start..end
}

/// The word or paragraph at a point of the document: the run of text it is in, and where
/// in that. None off the text, and in a field, which picks its own.
fn piece_under(doc: &BaseDocument, x: f32, y: f32, words: bool) -> Option<(NodeId, Range<usize>)> {
    let hit = doc.get_node(doc.hit(x, y)?.node_id)?;
    if hit
        .element_data()
        .is_some_and(|element| element.text_input_data().is_some())
    {
        return None;
    }
    let (root, offset) = nearest_text(doc, x, y)?;
    let layout = doc
        .get_node(root)?
        .element_data()?
        .inline_layout_data
        .as_ref()?;
    // Never inside a character, whatever Blitz says.
    let text = &layout.text;
    let offset = (0..=offset.min(text.len())).rfind(|&at| text.is_char_boundary(at))?;
    Some((root, piece_at(text, offset, words)))
}

/// What a double-click (`words`) or a triple-click picks at a point: nothing on a space.
fn pick(doc: &BaseDocument, x: f32, y: f32, words: bool) -> Option<Picked> {
    let (root, range) = piece_under(doc, x, y, words)?;
    (!range.is_empty()).then_some(Picked { root, range, words })
}

/// Selects from what was `picked` to the word or paragraph at a point, all of both.
fn extend(doc: &mut BaseDocument, picked: &Picked, x: f32, y: f32) {
    let Some((root, range)) = piece_under(doc, x, y, picked.words) else {
        return;
    };
    let origin = &picked.range;
    let before = if root == picked.root {
        range.start < origin.start
    } else {
        // Which comes first in the email.
        inline_roots(doc)
            .iter()
            .find_map(|&(id, _)| (id == root || id == picked.root).then_some(id == root))
            .unwrap_or(false)
    };
    if before {
        doc.set_text_selection(picked.root, origin.end, root, range.start);
    } else {
        let end = if root == picked.root {
            range.end.max(origin.end)
        } else {
            range.end
        };
        doc.set_text_selection(picked.root, origin.start, root, end);
    }
}

fn modifiers(at: PointerAt) -> keyboard_types::Modifiers {
    let mut mods = keyboard_types::Modifiers::empty();
    mods.set(keyboard_types::Modifiers::SHIFT, at.shift);
    mods.set(keyboard_types::Modifiers::CONTROL, at.control);
    mods.set(keyboard_types::Modifiers::ALT, at.alt);
    mods
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_email_keeps_fewer_tiles_but_never_those_it_shows() {
        assert_eq!(tiles_kept(1440, 4), KEPT);
        assert_eq!(tiles_kept(2048, 4), KEPT);
        assert_eq!(tiles_kept(WIDEST, 4), 12);
        // A tall screen: what shows and what is painted ahead stay, whatever it costs.
        assert_eq!(tiles_kept(WIDEST, 20), 24);
        assert_eq!(tiles_kept(1440, 30), 34);
    }

    /// A document laid out at 400 points, scale 1, from `html`.
    fn shown(id: u64, html: &str) -> EmailDoc {
        let mut doc = EmailDoc::new(id);
        doc.place(400., None);
        doc.show(html, false);
        doc.settle();
        doc
    }

    #[test]
    fn links_are_listed_as_in_a_web_views_page() {
        let mut doc = shown(
            21,
            "<body style=\"margin:0\"><p><a href=\"https://Example.com\">An   example</a></p>\
             <a href=\"https://example.com/hidden\" style=\"display:none\">hidden</a>\
             <a name=\"no-href\">anchor</a>\
             <p style=\"margin-top:200px\"><a href=\"mailto:a@example.com\" \
             style=\"color:blue\">mail</a></p></body>",
        );
        let answer = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let into = answer.clone();
        doc.links(Box::new(move |listed| *into.lock().unwrap() = listed));
        let links = crate::webview::page_links(&answer.lock().unwrap());
        // `document.links`' order counts the hidden one, not the anchor without an href.
        let found: Vec<_> = links
            .iter()
            .map(|link| (link.index, link.href.to_string(), link.text.to_string()))
            .collect();
        assert_eq!(
            found,
            [
                (
                    0,
                    "https://example.com/".to_string(),
                    "An example".to_string()
                ),
                (2, "mailto:a@example.com".to_string(), "mail".to_string()),
            ]
        );
        assert!(links[1].y > links[0].y + 150., "{:?}", links[1]);
        assert!(links[0].width > 0. && links[0].height > 0.);
    }

    /// The indices of the tiles a frame has.
    fn painted(drawn: &Drawn) -> Vec<usize> {
        drawn.tiles.iter().map(|(index, ..)| *index).collect()
    }

    #[test]
    fn nothing_is_laid_out_before_the_width_is_known_and_then_once() {
        let mut doc = EmailDoc::new(8);
        doc.set_scale(2.);
        doc.show("<body><p>Words</p></body>", false);
        doc.set_zoom(1.5);
        doc.settle();
        assert!(!doc.laid_out);
        let answer = Arc::new(std::sync::Mutex::new(None));
        let to = answer.clone();
        doc.measure(Box::new(move |height, _| {
            *to.lock().unwrap() = Some(height)
        }));
        assert!(answer.lock().unwrap().is_none());
        doc.place(300., None);
        doc.settle();
        assert!(doc.laid_out && !doc.relayout);
        assert_eq!(doc.device.0, 600);
        assert!(answer.lock().unwrap().is_some());
    }

    #[test]
    fn an_email_is_as_tall_as_its_content() {
        let doc = shown(
            1,
            "<html><body style=\"margin:0\"><div style=\"height:300px\"></div></body></html>",
        );
        assert_eq!(doc.height_points(), 300.);
        // `html, body { height: 100% }` does not make it as tall as a window.
        let doc = shown(
            2,
            "<html style=\"height:100%\"><body style=\"margin:0;height:100%\">\
             <div style=\"height:120px\"></div></body></html>",
        );
        assert_eq!(doc.height_points(), 120.);
    }

    #[test]
    fn the_found_word_is_where_it_is_laid_out() {
        let doc = shown(
            3,
            "<body style=\"margin:0\"><div style=\"height:200px\"></div>\
             <mark id=\"nimbra-found\">word</mark></body>",
        );
        assert_eq!(doc.found_points(), Some(200.));
    }

    /// Where the find bar's `words` are in an email, as its page answers.
    fn finds(doc: &mut EmailDoc, words: &str, lit: Option<usize>) -> Vec<f32> {
        let answer = Arc::new(std::sync::Mutex::new(String::new()));
        let into = answer.clone();
        doc.find(
            words.into(),
            lit,
            Box::new(move |found| *into.lock().unwrap() = found),
        );
        doc.settle();
        let answer = answer.lock().unwrap();
        crate::webview::finds(&answer)
    }

    #[test]
    fn the_find_bar_finds_what_shows_and_marks_it() {
        let mut doc = shown(
            41,
            "<body style=\"margin:0;font:16px/20px sans-serif\">\
             <div style=\"display:none\">lunch</div>\
             <div style=\"max-height:0;overflow:hidden\">lunch</div>\
             <div style=\"opacity:0\">lunch</div>\
             <div style=\"padding-top:100px\">Our <b>Lun</b>ch, then</div>\
             <table><tr><td>lunch</td></tr></table></body>",
        );
        let found = finds(&mut doc, "lunch", Some(0));
        // In two elements, in any case; in a table once; nothing of what is hidden.
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0] >= 100. && found[1] > found[0], "{found:?}");
        // The marks are in the picture, and go with the words.
        let amber = |doc: &mut EmailDoc| {
            let scale = doc.doc.as_ref().unwrap().viewport().scale_f64();
            let (width, rows) = doc.device;
            let blitz = doc.doc.as_mut().unwrap();
            let mut scene = record(blitz, width, rows, 0, scale, Color::WHITE, false);
            doc.finding.draw(&mut scene, 0, rows, scale, false);
            raster(&scene, width, rows)
                .chunks(4)
                .filter(|p| p[1].abs_diff(166) < 12 && p[0].abs_diff(p[2]) > 180)
                .count()
        };
        let marked = amber(&mut doc);
        assert!(marked > 200, "{marked}");
        assert!(finds(&mut doc, "", None).is_empty());
        assert_eq!(amber(&mut doc), 0);
    }

    #[test]
    fn a_link_is_found_under_the_pointer_and_only_a_whole_url() {
        let doc = shown(
            4,
            "<body style=\"margin:0\"><a href=\"https://example.com/a\" \
             style=\"display:block;height:50px\">a</a>\
             <a href=\"relative\" style=\"display:block;height:50px\">b</a></body>",
        );
        let blitz = doc.doc.as_ref().unwrap();
        assert_eq!(
            link_at(blitz, 10., 10.).as_deref(),
            Some("https://example.com/a")
        );
        assert_eq!(link_at(blitz, 10., 60.), None);
        assert_eq!(link_at(blitz, 10., 200.), None);
    }

    #[test]
    fn a_picture_is_found_under_the_pointer_once_it_shows() {
        use base64::Engine as _;
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(3, 2, image::Rgb([9, 80, 200])))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let src = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        );
        let look = "style=\"display:block;width:100px;height:50px\"";
        let doc = shown(
            31,
            &format!(
                "<body style=\"margin:0\"><a href=\"https://example.com/a\"><img src=\"{src}\" \
                 {look}></a><img src=\"https://example.com/held.png\" {look}><p>Words</p></body>"
            ),
        );
        let blitz = doc.doc.as_ref().unwrap();
        // In a link too: the menu has both.
        assert_eq!(image_at(blitz, 10., 10.), Some(src));
        assert!(link_at(blitz, 10., 10.).is_some());
        // Held back (the mail's images are not loaded), beside a picture, and on text.
        assert_eq!(image_at(blitz, 10., 60.), None);
        assert_eq!(image_at(blitz, 300., 10.), None);
        assert_eq!(image_at(blitz, 10., 125.), None);
    }

    /// Answers the pictures withheld with `png`, as if they were fetched.
    fn fetched(doc: &mut EmailDoc, png: &[u8]) {
        // A style's pictures are asked for only as the email is laid out.
        while doc.net.as_ref().unwrap().withholds() {
            for (_, named, handler) in doc.net.as_ref().unwrap().take_withheld() {
                handler.bytes(named, png.to_vec().into());
            }
            doc.wake();
            doc.settle();
        }
    }

    #[test]
    fn pictures_let_in_later_show_as_in_an_email_opened_with_them() {
        // Dark on nothing: darkened, each picture needs the backdrop it was sent on.
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(30, 20, |x, _| {
            image::Rgba([0, 0, 0, if x < 15 { 255 } else { 0 }])
        }))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
        let html = "<body style=\"margin:0;background:#fff\"><p>Before</p>\
            <img src=\"https://example.com/a.png\"><p>After</p>\
            <div style=\"height:40px;background:url(https://example.com/b.png)\"></div></body>";
        for darken in [false, true] {
            let open = |id: u64| {
                let mut doc = EmailDoc::new(id);
                doc.set_look(Look {
                    dark: darken,
                    darken,
                    surface: [14., 14., 20.],
                });
                doc.place(400., Some((0., 400.)));
                doc.show(html, false);
                doc
            };
            let drawn = |doc: &mut EmailDoc| {
                let (width, height) = doc.device;
                let blitz = doc.doc.as_mut().unwrap();
                let scene = record(blitz, width, height.min(TILE), 0, 1., Color::WHITE, false);
                (height, raster(&scene, width, height.min(TILE)))
            };
            // Its pictures there from the start.
            let mut whole = open(61);
            fetched(&mut whole, &png);
            // Laid out without them, more than once, and let in when it opens.
            let mut later = open(62);
            later.settle();
            later.wake();
            later.settle();
            let without = drawn(&mut later);
            assert!(later.net.as_ref().unwrap().withholds());
            fetched(&mut later, &png);
            assert!(later.doc.is_some() && later.laid_out);
            let (with, whole) = (drawn(&mut later), drawn(&mut whole));
            assert!(with.0 > without.0, "the picture takes its place");
            assert!(with == whole, "as opened with them, darkened: {darken}");
        }
    }

    #[test]
    fn letting_pictures_in_keeps_the_document() {
        let mut doc = shown(63, "<p>Words</p><img src=\"https://example.com/a.png\">");
        // Gone, so that nothing is fetched.
        doc.gone.store(true, Ordering::Relaxed);
        let (laid_out, before) = (doc.shown_at, doc.device);
        doc.allow_images();
        assert!(!doc.net.as_ref().unwrap().withholds());
        assert_eq!((doc.shown_at, doc.device), (laid_out, before));
        // Before there is an email, there is nothing to do.
        EmailDoc::new(64).allow_images();
    }

    fn press(kind: Pointer, x: f32, y: f32) -> PointerAt {
        PointerAt {
            kind,
            x,
            y,
            button: 0,
            buttons: u8::from(kind == Pointer::Down || kind == Pointer::Move),
            clicks: 1,
            shift: false,
            control: false,
            alt: false,
        }
    }

    const TWO: &str = "<body style=\"margin:40px;font:16px/20px Geist\"><p style=\"margin:0\">\
        First words</p><p style=\"margin:60px 0 0\">Second words</p></body>";

    fn copied(doc: &EmailDoc) -> String {
        super::super::copy::selected(doc.doc.as_ref().unwrap())
            .map(|(text, _)| text)
            .unwrap_or_default()
    }

    #[test]
    fn a_drag_from_and_to_the_margins_selects_the_text_nearest() {
        let mut doc = shown(81, TWO);
        doc.pointer(press(Pointer::Down, 5., 50.));
        doc.hold();
        assert!(!doc.selecting());
        // Between the two, then past the end of the second, in the margin.
        doc.pointer(press(Pointer::Move, 390., 75.));
        assert_eq!(copied(&doc), "First words");
        assert!(doc.selecting());
        doc.pointer(press(Pointer::Move, 395., 130.));
        doc.pointer(press(Pointer::Up, 395., 130.));
        assert_eq!(copied(&doc), "First words\n\nSecond words");
        // What was selected before a press is not being selected by it.
        doc.hold();
        assert!(!doc.selecting());
    }

    #[test]
    fn shift_goes_on_with_the_selection_there_is() {
        let mut doc = shown(82, TWO);
        doc.pointer(press(Pointer::Down, 41., 50.));
        doc.pointer(press(Pointer::Up, 41., 50.));
        assert_eq!(copied(&doc), "");
        let shift = |kind, x, y| PointerAt {
            shift: true,
            ..press(kind, x, y)
        };
        doc.pointer(shift(Pointer::Down, 390., 50.));
        assert_eq!(copied(&doc), "First words");
        doc.pointer(shift(Pointer::Move, 390., 130.));
        doc.pointer(shift(Pointer::Up, 390., 130.));
        assert_eq!(copied(&doc), "First words\n\nSecond words");
    }

    #[test]
    fn a_copy_keeps_its_lines_cells_links_and_weight() {
        let mut doc = shown(
            83,
            "<body><div>One <b>two</b> &lt;three&gt;</div><div>\
             <a href=\"https://example.com/?a=1&amp;b=2\">four</a>\
             <a href=\"javascript:x()\">five</a></div>\
             <table><tr><td>six</td><td>seven</td></tr></table></body>",
        );
        doc.select_all();
        let (text, html) = super::super::copy::selected(doc.doc.as_ref().unwrap()).unwrap();
        assert_eq!(text, "One two <three>\nfourfive\nsix\tseven");
        assert_eq!(
            html,
            "<div>One <b>two</b> &lt;three&gt;<br>\
             <a href=\"https://example.com/?a=1&amp;b=2\">four</a>five<br>six seven</div>"
        );
        // From above a table to below it: each cell once.
        let mut doc = shown(
            85,
            "<body><p>one</p><table><tr><td>two</td><td>three</td></tr></table><p>four</p></body>",
        );
        doc.select_all();
        let copied = copied(&doc);
        for word in ["one", "two", "three", "four"] {
            assert_eq!(copied.matches(word).count(), 1, "{copied:?}");
        }
    }

    #[test]
    fn selected_text_on_a_dark_page_gets_a_dark_highlight() {
        let mut doc = EmailDoc::new(84);
        doc.set_look(Look {
            dark: true,
            darken: true,
            surface: [30., 30., 34.],
        });
        doc.place(400., Some((0., 100.)));
        doc.show(TWO, false);
        doc.settle();
        doc.select_all();
        doc.paint(false);
        let drawn = PENDING.take(84).expect("a frame");
        let has = |rgb: [u8; 3]| {
            let bgr = [rgb[2], rgb[1], rgb[0]];
            let pixels = drawn.tiles[0].2.as_chunks::<4>().0;
            pixels.iter().any(|pixel| pixel[..3] == bgr)
        };
        assert!(has([38, 79, 130]) && !has([180, 213, 255]));
    }

    #[test]
    fn an_image_maps_links_are_found() {
        let doc = shown(
            85,
            "<body style=\"margin:0\"><img usemap=\"#M\" style=\"display:block;width:100px;height:100px\" \
             src=\"data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7\">\
             <map name=\"m\"><area shape=\"rect\" coords=\"0,0,40,40\" href=\"https://a.example/\">\
             <area shape=\"circle\" coords=\"80,80,10\" href=\"https://b.example/\"></map></body>",
        );
        let doc = doc.doc.as_ref().unwrap();
        assert_eq!(
            link_at(doc, 20., 20.).as_deref(),
            Some("https://a.example/")
        );
        assert_eq!(
            link_at(doc, 80., 75.).as_deref(),
            Some("https://b.example/")
        );
        assert_eq!(link_at(doc, 60., 20.), None);
        assert!(in_area("poly", "0,0, 10,0, 0,10", (2., 2.)));
        assert!(!in_area("poly", "0,0, 10,0, 0,10", (8., 8.)));
        assert!(!in_area("poly", "", (0., 0.)) && !in_area("rect", "1,x", (0., 0.)));
    }

    #[test]
    fn only_a_box_with_room_scrolls_sideways_by_itself() {
        let doc = shown(
            86,
            "<body style=\"margin:0\"><div id=\"box\" style=\"overflow-x:auto;width:200px\">\
             <div style=\"width:500px;height:40px\"></div></div>\
             <div style=\"height:40px\"></div></body>",
        );
        let doc = doc.doc.as_ref().unwrap();
        let id = doc.get_element_by_id("box").unwrap();
        assert_eq!(sideways_box(doc, 20., 20., -30.), Some((id, -30.)));
        // Already at its left, and off it.
        assert_eq!(sideways_box(doc, 20., 20., 30.), None);
        assert_eq!(sideways_box(doc, 20., 60., -30.), None);
    }

    #[test]
    fn a_gif_goes_on_to_its_next_frame_only_while_it_shows() {
        use base64::Engine as _;
        let mut file = Vec::new();
        {
            let mut gif = image::codecs::gif::GifEncoder::new(&mut file);
            for red in [255u8, 0] {
                gif.encode_frame(image::Frame::from_parts(
                    image::RgbaImage::from_pixel(10, 10, image::Rgba([red, 0, 0, 255])),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(50, 1),
                ))
                .unwrap();
            }
        }
        let src = base64::engine::general_purpose::STANDARD.encode(file);
        let mut doc = shown(
            87,
            &format!(
                "<body style=\"margin:0\"><img src=\"data:image/gif;base64,{src}\" \
                 style=\"display:block\"></body>"
            ),
        );
        // Its picture is decoded with the page or soon after.
        doc.wake();
        doc.settle();
        assert!(doc.due().is_none());
        doc.place(400., Some((0., 10.)));
        doc.paint(false);
        assert_eq!(
            PENDING.take(87).expect("a frame").tiles[0].2[..3],
            [0, 0, 255]
        );
        let due = doc.due().expect("a frame due");
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        assert!(doc.tick());
        doc.paint(false);
        assert_eq!(
            PENDING.take(87).expect("a frame").tiles[0].2[..3],
            [0, 0, 0]
        );
    }

    #[test]
    fn only_the_tiles_near_what_shows_are_painted() {
        let id = 5;
        let mut doc = shown(
            id,
            "<body style=\"margin:0\"><div style=\"height:4000px;background:#123456\"></div></body>",
        );
        doc.place(400., Some((0., 100.)));
        // What shows first, then what is ahead of it.
        assert!(doc.paint(false));
        let drawn = PENDING.take(id).expect("a frame");
        assert_eq!((drawn.width, drawn.height), (400, 4000));
        assert!(drawn.full);
        assert_eq!(painted(&drawn), [0]);
        // BGRA, the email's own colour.
        assert_eq!(&drawn.tiles[0].2[..4], &[0x56, 0x34, 0x12, 0xff]);
        assert!(!doc.paint(true));
        assert_eq!(painted(&PENDING.take(id).expect("a frame")), [1, 2]);
        // Further down, only the new ones.
        doc.place(400., Some((1000., 1100.)));
        doc.paint(false);
        doc.paint(true);
        let drawn = PENDING.take(id).expect("a frame");
        assert!(!drawn.full);
        assert_eq!(painted(&drawn), [3, 4, 5, 6]);
        // Nothing new: nothing painted.
        doc.paint(false);
        doc.paint(true);
        assert!(PENDING.take(id).is_none());
        // Laid out again with nothing changed: recorded again, painted not.
        doc.wake();
        doc.settle();
        doc.paint(false);
        doc.paint(true);
        assert!(PENDING.take(id).is_none());
    }

    #[test]
    fn an_email_dark_by_its_own_wish_is_drawn_dark_without_darkening() {
        use blitz_dom::CopyStyleGetters as _;
        let surface = [30., 30., 34.];
        // Id, email, darkening chosen, drawn dark.
        for (id, html, darken, dark) in [
            (
                51,
                "<meta name=\"color-scheme\" content=\"light dark\"><p id=\"p\">Hi</p>",
                false,
                true,
            ),
            (
                52,
                "<style>:root{color-scheme:dark}</style><p id=\"p\">Hi</p>",
                false,
                true,
            ),
            (53, "<p id=\"p\">Hi</p>", false, false),
            // Darkening gives up on a page with a background picture: shown as sent.
            (
                54,
                "<meta name=\"color-scheme\" content=\"light dark\">\
                 <body style=\"background-image:url(data:image/png;base64,AA==)\">\
                 <p id=\"p\">Hi</p></body>",
                true,
                false,
            ),
            // The first such meta counts.
            (
                55,
                "<meta name=\"color-scheme\" content=\"light\">\
                 <meta name=\"color-scheme\" content=\"dark\"><p id=\"p\">Hi</p>",
                false,
                false,
            ),
        ] {
            let mut doc = EmailDoc::new(id);
            doc.set_look(Look {
                dark: true,
                darken,
                surface,
            });
            doc.place(400., Some((0., 100.)));
            doc.show(html, false);
            doc.settle();
            doc.paint(false);
            let drawn = PENDING.take(id).expect("a frame");
            // BGRA.
            let corner = &drawn.tiles[0].2[..4];
            let blitz = doc.doc.as_ref().unwrap();
            let text = blitz
                .get_node(blitz.get_element_by_id("p").unwrap())
                .unwrap()
                .primary_styles()
                .unwrap()
                .clone_color()
                .into_srgb_legacy()
                .raw_components()[0];
            if dark {
                assert_eq!(corner, &[34, 30, 30, 255], "email {id}");
                assert!(text > 0.8, "email {id}: text {text}");
            } else {
                assert_eq!(corner, &[255, 255, 255, 255], "email {id}");
                assert!(text < 0.2, "email {id}: text {text}");
            }
        }
    }

    #[test]
    fn a_dark_logo_gets_back_its_light_backdrop_whatever_its_own_style_holds() {
        use base64::Engine as _;
        // Half clear, half near-black ink: lost on the dark page.
        let mut logo = image::RgbaImage::new(40, 40);
        for (x, _, pixel) in logo.enumerate_pixels_mut() {
            *pixel = if x % 2 == 0 {
                image::Rgba([20, 20, 20, 255])
            } else {
                image::Rgba([0, 0, 0, 0])
            };
        }
        let mut png = std::io::Cursor::new(Vec::new());
        logo.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let src = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
        // Its own style whole, unclosed, or unclosed after an `!important` one.
        for (id, own) in [
            (71, "width:40px"),
            (72, "width:40px /*"),
            (73, "color:#222!important;font-family:'Arial"),
        ] {
            let mut doc = EmailDoc::new(id);
            doc.set_look(Look {
                dark: true,
                darken: true,
                surface: [30., 30., 34.],
            });
            doc.place(400., Some((0., 100.)));
            doc.show(
                &format!(
                    "<body style=\"background:#fff\"><img id=\"logo\" \
                     src=\"data:image/png;base64,{src}\" style=\"{own}\"></body>"
                ),
                false,
            );
            doc.settle();
            assert!(doc.darkened.is_some(), "email {id} darkened");
            let blitz = doc.doc.as_ref().unwrap();
            let style = blitz
                .get_node(blitz.get_element_by_id("logo").unwrap())
                .unwrap()
                .primary_styles()
                .unwrap();
            let (back, alpha) = super::dark::background(&style);
            assert_eq!((back, alpha), ([255., 255., 255.], 1.), "email {id}");
            let value = blitz
                .get_node(blitz.get_element_by_id("logo").unwrap())
                .unwrap()
                .attr(local_name!("style"))
                .unwrap();
            assert_eq!(
                value.matches("background-color").count(),
                1,
                "email {id}: {value}"
            );
        }
    }

    #[test]
    fn an_email_wider_than_its_column_is_drawn_as_wide_as_it_is() {
        let narrow = "<body style=\"margin:0\"><p>Short</p></body>";
        let wide = "<body style=\"margin:0\"><table style=\"width:700px\"><tr>\
                    <td>Wide</td></tr></table><p>Text</p></body>";
        let overflowing = "<body style=\"margin:0\"><div style=\"overflow:hidden\">\
                           <div style=\"width:900px\">Cut</div></div></body>";
        for (id, html, width) in [(61, narrow, 400), (62, wide, 700), (63, overflowing, 400)] {
            let mut doc = shown(id, html);
            doc.place(400., Some((0., 100.)));
            doc.paint(false);
            assert_eq!(
                PENDING.take(id).expect("a frame").width,
                width,
                "email {id}"
            );
        }
    }

    #[test]
    fn the_warm_up_lays_out_and_paints_without_a_view() {
        warm();
        assert!(PENDING.take(0).is_none());
    }

    #[test]
    fn a_hidden_email_has_its_first_screen_painted_ahead_and_opens_painted() {
        let id = 41;
        let mut doc = shown(
            id,
            "<body style=\"margin:0\"><div style=\"height:4000px;background:#123456\"></div></body>",
        );
        // Hidden and not loaded ahead: nothing.
        assert!(!doc.paint(false));
        assert!(!doc.paint(true));
        assert!(PENDING.take(id).is_none());
        // Loaded ahead: its first screen, when no other work waits.
        doc.paint_ahead(Some(600.));
        assert!(doc.paint(false));
        assert!(painted(&PENDING.take(id).expect("a frame")).is_empty());
        assert!(!doc.paint(true));
        assert_eq!(painted(&PENDING.take(id).expect("a frame")), [0, 1, 2]);
        // Opened: already painted.
        doc.paint_ahead(None);
        doc.place(400., Some((0., 600.)));
        assert!(doc.paint(false));
        assert!(PENDING.take(id).is_none());
        assert!(!doc.paint(true));
        assert_eq!(painted(&PENDING.take(id).expect("a frame")), [3, 4]);
        // Hidden again, loaded ahead: only its first screen is kept.
        doc.place(400., None);
        doc.paint_ahead(Some(600.));
        assert!(!doc.paint(false));
        let drawn = PENDING.take(id).expect("a frame");
        assert!(drawn.tiles.is_empty());
        let mut dropped = drawn.dropped.clone();
        dropped.sort();
        assert_eq!(dropped, [3, 4]);
    }

    #[test]
    fn only_the_tiles_whose_drawing_changed_are_painted_again() {
        let id = 9;
        let mut doc = shown(
            id,
            "<body style=\"margin:0\"><div style=\"height:600px\"></div>\
             <p id=\"p\">Words</p><div style=\"height:600px\"></div></body>",
        );
        doc.place(400., Some((0., 1300.)));
        doc.paint(false);
        assert_eq!(painted(&PENDING.take(id).unwrap()), [0, 1, 2, 3, 4]);
        // A colour changes in tile 2 (600 px down): only it is painted again.
        let blitz = doc.doc.as_mut().unwrap();
        let p = blitz.get_element_by_id("p").unwrap();
        blitz.mutate().set_style_property(p, "color", "red");
        doc.wake();
        doc.settle();
        doc.paint(false);
        let drawn = PENDING.take(id).unwrap();
        assert!(!drawn.full);
        assert_eq!(painted(&drawn), [2]);
    }

    #[test]
    fn a_taller_email_keeps_the_tiles_above_what_grew() {
        let id = 10;
        let mut doc = shown(
            id,
            "<body style=\"margin:0\"><div style=\"height:600px\"></div>\
             <div id=\"grows\" style=\"height:100px\"></div></body>",
        );
        doc.place(400., Some((0., 700.)));
        doc.paint(false);
        assert_eq!(painted(&PENDING.take(id).unwrap()), [0, 1, 2]);
        let blitz = doc.doc.as_mut().unwrap();
        let grows = blitz.get_element_by_id("grows").unwrap();
        blitz.mutate().set_style_property(grows, "height", "400px");
        doc.wake();
        doc.settle();
        doc.place(400., Some((0., 1000.)));
        doc.paint(false);
        let drawn = PENDING.take(id).unwrap();
        assert!(!drawn.full);
        assert_eq!(drawn.height, 1000);
        // Tile 2 was cut short (88 rows): painted again with tile 3; 0 and 1 kept.
        assert_eq!(painted(&drawn), [2, 3]);
    }

    #[test]
    fn a_tile_kept_to_what_shows_in_it_paints_the_same_pixels() {
        for (id, html) in [
            (
                11,
                include_str!("../../../tests/blitz-corpus/cerberus/cerberus-hybrid.html"),
            ),
            (
                12,
                include_str!("../../../tests/blitz-corpus/postmark/basic-receipt.html"),
            ),
            (
                13,
                include_str!("../../../tests/blitz-corpus/nimbra-sample/sample.html"),
            ),
            // Blurs across the first tile's edge (128 points down at scale 2).
            (
                14,
                "<body style=\"margin:0\"><div style=\"height:110px\"></div>\
                 <p style=\"margin:0;font-size:40px;text-shadow:0 0 6px #000\">Shadow</p>\
                 <div style=\"margin-top:-30px;height:40px;background:#c00;filter:blur(5px)\">\
                 </div></body>",
            ),
        ] {
            let mut doc = EmailDoc::new(id);
            doc.set_scale(2.);
            doc.place(375., None);
            doc.show(html, false);
            doc.settle();
            let (width, height) = doc.device;
            let blitz = doc.doc.as_mut().unwrap();
            for tile in 0..height.div_ceil(TILE).min(8) {
                let rows = TILE.min(height - tile * TILE);
                let kept = record(blitz, width, rows, tile * TILE, 2., Color::WHITE, false);
                blitz.set_viewport_scroll(blitz_dom::Point {
                    x: 0.,
                    y: (tile * TILE) as f64 / 2.,
                });
                let mut whole = Scene::new();
                whole.fill(
                    Fill::NonZero,
                    Affine::IDENTITY,
                    Color::WHITE,
                    None,
                    &Rect::new(0., 0., width as f64, rows as f64),
                    AntiAliasing::Enabled,
                );
                blitz_paint::paint_scene(&mut whole, blitz, 1., width, rows, 0, 0);
                blitz.set_viewport_scroll(blitz_dom::Point { x: 0., y: 0. });
                assert!(
                    raster(&kept, width, rows) == raster(&whole, width, rows),
                    "email {id}, tile {tile}"
                );
            }
        }
    }

    /// Times each step over the corpus (release: `cargo test --release --bin nimbra
    /// blitz_speed -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn blitz_speed() {
        let corpus = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/blitz-corpus");
        let mut files: Vec<_> = walk(&corpus);
        files.sort();
        let (mut fresh, mut kept, mut glyphs, mut recording) = (
            Duration::ZERO,
            Duration::ZERO,
            Duration::ZERO,
            Duration::ZERO,
        );
        let (mut threads2, mut threads4) = (Duration::ZERO, Duration::ZERO);
        let (mut layout, mut darkening, mut tiles) = (Duration::ZERO, Duration::ZERO, 0);
        for (n, file) in files.iter().enumerate() {
            let html = std::fs::read_to_string(file).unwrap();
            let html = crate::webview::document_without_fonts(&html, false);
            let mut doc = EmailDoc::new(100 + n as u64);
            doc.set_scale(2.);
            doc.place(700., None);
            doc.show(&html, false);
            let laying = Instant::now();
            doc.settle();
            layout += laying.elapsed();
            let (width, height) = doc.device;
            let blitz = doc.doc.as_mut().unwrap();
            let count = height.div_ceil(TILE).min(6);
            let mut scenes = Vec::new();
            for tile in 0..count {
                let rows = TILE.min(height - tile * TILE);
                let at = Instant::now();
                scenes.push((
                    record(blitz, width, rows, tile * TILE, 2., Color::WHITE, false),
                    rows,
                ));
                recording += at.elapsed();
            }
            tiles += count;
            let at = Instant::now();
            for (scene, rows) in &scenes {
                let _ = anyrender::render_to_buffer::<VelloCpuImageRenderer, _>(
                    |p| scene.replay(p, Affine::IDENTITY),
                    width,
                    *rows,
                );
            }
            fresh += at.elapsed();
            let at = Instant::now();
            for (scene, rows) in &scenes {
                raster(scene, width, *rows);
            }
            kept += at.elapsed();
            let mut renderer = VelloCpuImageRenderer::new(width, TILE);
            renderer.set_glyph_caching(true);
            let at = Instant::now();
            for (scene, _) in &scenes {
                renderer.reset();
                let mut out = Vec::new();
                renderer.render_to_vec(|p| scene.replay(p, Affine::IDENTITY), &mut out);
            }
            glyphs += at.elapsed();
            for (threads, total) in [(2, &mut threads2), (4, &mut threads4)] {
                let at = Instant::now();
                std::thread::scope(|scope| {
                    for part in scenes.chunks(scenes.len().div_ceil(threads)) {
                        scope.spawn(move || {
                            let mut renderer = VelloCpuImageRenderer::new(width, TILE);
                            for (scene, _) in part {
                                renderer.reset();
                                let mut out = Vec::new();
                                renderer
                                    .render_to_vec(|p| scene.replay(p, Affine::IDENTITY), &mut out);
                            }
                        });
                    }
                });
                *total += at.elapsed();
            }
            // Darkening, from a fresh layout.
            let mut dark = EmailDoc::new(500 + n as u64);
            dark.set_scale(2.);
            dark.place(700., None);
            dark.set_look(Look {
                dark: true,
                darken: true,
                surface: [14., 14., 20.],
            });
            dark.show(&html, false);
            let at = Instant::now();
            dark.settle();
            darkening += at.elapsed();
        }
        let per = |d: Duration| d / tiles.max(1);
        eprintln!(
            "{} emails, {tiles} tiles at 1400 px wide (scale 2)\n\
             layout per email {:.2?}; layout + darkening per email {:.2?}\n\
             per tile: record {:.2?}; paint with a new renderer {:.2?}; with the kept one {:.2?}; \
             with glyph caching {:.2?}\n\
             per tile, wall clock: 2 threads {:.2?}, 4 threads {:.2?}",
            files.len(),
            layout / files.len() as u32,
            darkening / files.len() as u32,
            per(recording),
            per(fresh),
            per(kept),
            per(glyphs),
            per(threads2),
            per(threads4),
        );
    }

    fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else if path.extension().is_some_and(|e| e == "html") {
                out.push(path);
            }
        }
        out
    }

    /// A press, a move with the button held or a release, at a point.
    fn mouse(doc: &mut EmailDoc, kind: Pointer, x: f32, y: f32, clicks: usize) {
        doc.pointer(PointerAt {
            kind,
            x,
            y,
            button: 0,
            buttons: u8::from(kind != Pointer::Up),
            clicks,
            shift: false,
            control: false,
            alt: false,
        });
        doc.settle();
    }

    fn selected(doc: &EmailDoc) -> Option<String> {
        doc.doc.as_ref().unwrap().get_selected_text()
    }

    #[test]
    fn a_double_click_selects_the_word_and_a_triple_click_the_paragraph() {
        let mut doc = shown(
            22,
            "<body style=\"margin:0;font:20px/30px monospace\"><div>one <b>two</b>, three\
             <br>next line</div><p>last words</p></body>",
        );
        // On the "w" of "two" (each letter is about 12 points wide).
        for (clicks, text) in [(1, None), (2, Some("two")), (3, Some("one two, three"))] {
            mouse(&mut doc, Pointer::Down, 66., 15., clicks);
            assert_eq!(selected(&doc).as_deref(), text, "{clicks}");
            // A hand that shakes keeps it, and so does letting go.
            mouse(&mut doc, Pointer::Move, 67., 16., clicks);
            mouse(&mut doc, Pointer::Move, 74., 16., clicks);
            if clicks > 1 {
                assert_eq!(selected(&doc).as_deref(), text, "{clicks}, moved");
            }
            mouse(&mut doc, Pointer::Up, 74., 16., clicks);
            if clicks > 1 {
                assert_eq!(selected(&doc).as_deref(), text, "{clicks}, let go");
            }
        }
        // A click after it selects nothing, and moving on without the button neither.
        mouse(&mut doc, Pointer::Down, 66., 15., 1);
        mouse(&mut doc, Pointer::Up, 66., 15., 1);
        assert_eq!(selected(&doc), None);
    }

    #[test]
    fn a_drag_after_a_double_click_goes_on_by_words() {
        let mut doc = shown(
            23,
            "<body style=\"margin:0;font:20px/30px monospace\"><div>one two three</div>\
             <div>four five</div></body>",
        );
        mouse(&mut doc, Pointer::Down, 66., 15., 2);
        // On to the "h" of "three", back to the "n" of "one", and down to "four".
        mouse(&mut doc, Pointer::Move, 114., 15., 2);
        assert_eq!(selected(&doc).as_deref(), Some("two three"));
        mouse(&mut doc, Pointer::Move, 18., 15., 2);
        assert_eq!(selected(&doc).as_deref(), Some("one two"));
        mouse(&mut doc, Pointer::Move, 18., 45., 2);
        assert_eq!(selected(&doc).as_deref(), Some("two three four"));
        mouse(&mut doc, Pointer::Up, 18., 45., 2);
        // And up from the second line.
        mouse(&mut doc, Pointer::Down, 18., 45., 2);
        mouse(&mut doc, Pointer::Move, 114., 15., 2);
        assert_eq!(selected(&doc).as_deref(), Some("three four"));
    }

    #[test]
    fn select_all_selects_the_whole_email() {
        let mut doc = shown(6, "<body><p>First words</p><p>last words</p></body>");
        doc.select_all();
        let text = doc.doc.as_ref().unwrap().get_selected_text().unwrap();
        assert!(
            text.contains("First words") && text.contains("last words"),
            "{text}"
        );
    }

    #[test]
    fn an_email_too_deep_is_not_laid_out() {
        let html = "<div>".repeat(DEEPEST + 10);
        let doc = shown(7, &html);
        assert!(doc.doc.is_none());
    }
}

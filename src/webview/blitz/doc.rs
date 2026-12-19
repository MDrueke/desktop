//! One email on Blitz's thread: its document, laid out at the width and scale its column
//! gives it, measured as `MEASURE` measures a web view's page, and painted in tiles of
//! `TILE` device pixels, only those near what shows, as the WPE view's frames are
//! (`crate::webview::tiles`).
//!
//! The document's own viewport is one device pixel tall and never scrolls, except for a
//! moment while a tile further down is painted: so pointer positions are the email's own
//! points, and an email whose page is `height: 100%` is as tall as its content, as in the
//! web views, whose view is no taller than what they measured.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use anyrender::{AntiAliasing, PaintScene as _, render_to_buffer};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{BaseDocument, Document as _, DocumentConfig, NodeId, local_name};
use blitz_html::HtmlDocument;
use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
    PointerDetails, UiEvent, UiEventData,
};
use blitz_traits::shell::{ColorScheme, Viewport};
use blitz_traits::time::Timestamp;
use kurbo::Rect;
use peniko::{Color, Fill};

use super::net::{MailNavigation, MailNet, MailShell};
use super::{Event, PENDING, tell};
use crate::webview::tiles::Drawn;

/// How tall a tile is, in device pixels (as WPE's frames).
pub(super) const TILE: u32 = crate::webview::tiles::TILE as u32;

/// Tiles painted ahead of what shows, above and below it.
const AHEAD: u32 = 2;

/// The most tiles one email keeps painted: past them, only those near what shows are
/// painted again, and the rest let go of.
const KEPT: usize = 24;

/// The biggest email Blitz is given, in bytes of HTML, and the most elements and the
/// deepest nesting it lays out. Past them the email shows in Nimbra's own reader.
const LARGEST: usize = 8 << 20;
const MOST_NODES: usize = 60_000;
const DEEPEST: usize = 256;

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
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

/// An answer to `measure`: the email's height and where the first found word is (points).
pub(super) type Measured = Box<dyn FnOnce(f32, Option<f32>) + Send>;

pub(super) struct EmailDoc {
    id: u64,
    doc: Option<HtmlDocument>,
    /// Tells the email's remote fetches it is gone.
    gone: Arc<AtomicBool>,
    started: Instant,
    /// As the view gives them: width (points), scale (device pixels a point), zoom.
    width: f32,
    scale: f32,
    zoom: f32,
    dark: bool,
    /// Set while a redraw it asked for (`MailShell`) waits on Blitz's thread.
    woken: Arc<AtomicBool>,
    /// What of the email shows, in its own points (top, bottom); `None` when nothing does.
    seen: Option<(f32, f32)>,
    /// Its size in device pixels and its height in CSS pixels, as last laid out.
    device: (u32, u32),
    css_height: f32,
    found: Option<f32>,
    laid_out: bool,
    /// The tiles painted since the last full frame, and whether everything painted is out
    /// of date (laid out again, or restyled).
    painted: Vec<u32>,
    stale: bool,
    /// Measures asked for before the first layout.
    waiting: Vec<Measured>,
    /// The link under the pointer, as last told.
    link: Option<String>,
}

impl EmailDoc {
    pub(super) fn new(id: u64) -> Self {
        Self {
            id,
            doc: None,
            gone: Arc::new(AtomicBool::new(false)),
            started: Instant::now(),
            width: 1.,
            scale: 1.,
            zoom: 1.,
            dark: false,
            woken: Arc::new(AtomicBool::new(false)),
            seen: None,
            device: (0, 0),
            css_height: 0.,
            found: None,
            laid_out: false,
            painted: Vec::new(),
            stale: true,
            waiting: Vec::new(),
            link: None,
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
            if self.dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            },
        );
        viewport.zoom = self.zoom;
        viewport
    }

    fn device_width(&self) -> u32 {
        (self.width * self.scale).round().max(1.) as u32
    }

    /// Loads a page: the email's HTML, already wrapped (`webview::document_with`).
    pub(super) fn show(&mut self, html: &str, images: bool) {
        // The fetches of the page before have nothing to go back to.
        self.gone.store(true, Ordering::Relaxed);
        self.gone = Arc::new(AtomicBool::new(false));
        self.doc = None;
        self.laid_out = false;
        self.link = None;
        if html.len() > LARGEST {
            tell(Event::Failed(self.id));
            return;
        }
        let parsing = Instant::now();
        let doc = HtmlDocument::from_html(
            html,
            DocumentConfig {
                viewport: Some(self.viewport()),
                net_provider: Some(Arc::new(MailNet::new(images, self.gone.clone()))),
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
            tell(Event::Failed(self.id));
            return;
        }
        let parsed = parsing.elapsed();
        self.doc = Some(doc);
        self.lay_out();
        if debug() {
            eprintln!(
                "nimbra: blitz {}: {} bytes parsed in {parsed:.1?}, laid out in {:.1?}, {} points tall",
                self.id,
                html.len(),
                parsing.elapsed() - parsed,
                self.height_points(),
            );
        }
        tell(Event::Loaded(self.id));
    }

    /// Lays the document out again and measures it; true when its height changed.
    fn lay_out(&mut self) -> bool {
        let now = self.now();
        let Some(doc) = self.doc.as_mut() else {
            return false;
        };
        doc.resolve_frame(now);
        let css_height = measure(doc);
        let found = doc
            .get_element_by_id("nimbra-found")
            .and_then(|id| doc.get_client_bounding_rect(id))
            .map(|rect| rect.y as f32);
        let scale = doc.viewport().scale();
        let device = (
            self.device_width(),
            ((css_height * scale).ceil() as u32).max(1),
        );
        let changed = (css_height - self.css_height).abs() > 0.25 || !self.laid_out;
        self.css_height = css_height;
        self.found = found;
        self.device = device;
        self.laid_out = true;
        self.stale = true;
        for answer in std::mem::take(&mut self.waiting) {
            answer(self.height_points(), self.found_points());
        }
        changed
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
        if self.doc.is_none() {
            return;
        }
        // Pictures change how tall the email is: the app measures again.
        if self.lay_out() {
            tell(Event::Loaded(self.id));
        }
    }

    pub(super) fn measure(&mut self, answer: Measured) {
        if self.laid_out {
            answer(self.height_points(), self.found_points());
        } else {
            self.waiting.push(answer);
        }
    }

    /// The column's width (points) and what of the email shows.
    pub(super) fn place(&mut self, width: f32, seen: Option<(f32, f32)>) {
        self.seen = seen;
        if (width - self.width).abs() > 0.25 {
            self.width = width;
            self.restyle_viewport();
        }
    }

    pub(super) fn set_scale(&mut self, scale: f32) {
        if scale > 0. && scale != self.scale {
            self.scale = scale;
            self.restyle_viewport();
        }
    }

    pub(super) fn set_zoom(&mut self, zoom: f32) {
        if zoom > 0. && zoom != self.zoom {
            self.zoom = zoom;
            self.restyle_viewport();
        }
    }

    pub(super) fn set_dark(&mut self, dark: bool) {
        if dark != self.dark {
            self.dark = dark;
            self.restyle_viewport();
        }
    }

    fn restyle_viewport(&mut self) {
        let viewport = self.viewport();
        if let Some(doc) = self.doc.as_mut() {
            doc.set_viewport(viewport);
            if self.lay_out() {
                tell(Event::Loaded(self.id));
            }
        }
    }

    /// Paints the tiles near what shows that are not painted yet, and hands them over.
    pub(super) fn paint(&mut self) {
        let (Some((top, bottom)), true) = (self.seen, self.laid_out) else {
            return;
        };
        let (width, height) = self.device;
        if width == 0 || height == 0 || bottom <= top {
            return;
        }
        let count = height.div_ceil(TILE);
        let first = ((top * self.scale) as u32 / TILE).saturating_sub(AHEAD);
        let last = (((bottom * self.scale).ceil() as u32).saturating_sub(1) / TILE + AHEAD)
            .min(count.saturating_sub(1));
        let wanted: Vec<u32> = (first..=last).collect();
        let full = self.stale || self.painted.len() + wanted.len() > KEPT;
        if full {
            self.painted.clear();
        }
        let todo: Vec<u32> = wanted
            .into_iter()
            .filter(|tile| !self.painted.contains(tile))
            .collect();
        if todo.is_empty() && !full {
            return;
        }
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        let scale = doc.viewport().scale_f64();
        let painting = Instant::now();
        let mut tiles = Vec::with_capacity(todo.len());
        for &tile in &todo {
            let from = tile * TILE;
            let rows = TILE.min(height - from);
            let mut pixels = paint_tile(doc, width, rows, from, scale);
            // BGRA, as GPUI draws.
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            tiles.push((tile as usize, rows, pixels));
        }
        if debug() {
            eprintln!(
                "nimbra: blitz {}: tiles {todo:?} of {} painted in {:.1?}{}",
                self.id,
                height.div_ceil(TILE),
                painting.elapsed(),
                if full { " (all again)" } else { "" },
            );
        }
        self.painted.extend(todo);
        self.stale = false;
        let drawn = Drawn {
            width,
            height,
            tag: 0.,
            full,
            tiles,
        };
        if PENDING.post(self.id, drawn) {
            tell(Event::Frame(self.id));
        }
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
                tell(Event::Menu(self.id, link, doc.has_text_selection()));
            }
            return;
        }
        let hovered = doc.get_hover_node_id();
        let selected = doc.get_text_selection_ranges().len();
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
            Pointer::Move => UiEventData::PointerMove(event),
            Pointer::Leave => UiEventData::PointerLeave(event),
        };
        doc.handle_ui_event(UiEvent::new(data, now));
        doc.resolve_frame(now);
        // Hovering restyles (`:hover`), and pressing and dragging select: draw again.
        let changed = hovered != doc.get_hover_node_id()
            || at.kind != Pointer::Move
            || at.buttons != 0
            || selected != doc.get_text_selection_ranges().len();
        let link = if at.kind == Pointer::Leave {
            None
        } else {
            link_at(doc, x, y)
        };
        if link != self.link {
            self.link = link.clone();
            tell(Event::Hovered(self.id, link));
        }
        if changed {
            self.stale = true;
        }
    }

    pub(super) fn copy(&self) {
        if let Some(text) = self.doc.as_ref().and_then(|doc| doc.get_selected_text())
            && !text.is_empty()
        {
            tell(Event::Copied(text));
        }
    }

    pub(super) fn select_all(&mut self) {
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        let roots = inline_roots(doc);
        if let (Some(&(first, _)), Some(&(last, length))) = (roots.first(), roots.last()) {
            doc.set_text_selection(first, 0, last, length);
            doc.resolve_frame(Timestamp::from_duration(self.started.elapsed()));
            self.stale = true;
        }
    }
}

impl Drop for EmailDoc {
    fn drop(&mut self) {
        self.gone.store(true, Ordering::Relaxed);
        PENDING.take(self.id);
    }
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

/// Paints `rows` device pixels of the document from row `from` down, on white.
fn paint_tile(doc: &mut BaseDocument, width: u32, rows: u32, from: u32, scale: f64) -> Vec<u8> {
    // `paint_scene`'s offsets place the page in the surface: the part painted is the one
    // the viewport is scrolled to (CSS pixels), for this tile only.
    doc.set_viewport_scroll(blitz_dom::Point {
        x: 0.,
        y: from as f64 / scale,
    });
    let pixels = render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| {
            scene.fill(
                Fill::NonZero,
                Default::default(),
                Color::WHITE,
                Default::default(),
                &Rect::new(0., 0., width as f64, rows as f64),
                AntiAliasing::Enabled,
            );
            blitz_paint::paint_scene(scene, doc, 1., width, rows, 0, 0);
        },
        width,
        rows,
    );
    doc.set_viewport_scroll(blitz_dom::Point { x: 0., y: 0. });
    pixels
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
        id = node.parent?;
    }
}

/// The document's runs of text (its inline roots), in layout order, and how long each is
/// (bytes): what Select all selects from the first to the last.
fn inline_roots(doc: &BaseDocument) -> Vec<(NodeId, usize)> {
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

    /// A document laid out at 400 points, scale 1, from `html`.
    fn shown(id: u64, html: &str) -> EmailDoc {
        let mut doc = EmailDoc::new(id);
        doc.place(400., None);
        doc.show(html, false);
        doc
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
    fn only_the_tiles_near_what_shows_are_painted() {
        let id = 5;
        let mut doc = shown(
            id,
            "<body style=\"margin:0\"><div style=\"height:4000px;background:#123456\"></div></body>",
        );
        doc.place(400., Some((0., 100.)));
        doc.paint();
        let drawn = PENDING.take(id).expect("a frame");
        assert_eq!((drawn.width, drawn.height), (400, 4000));
        assert!(drawn.full);
        let painted: Vec<usize> = drawn.tiles.iter().map(|(index, ..)| *index).collect();
        assert_eq!(painted, [0, 1, 2]);
        // BGRA, the email's own colour.
        assert_eq!(&drawn.tiles[0].2[..4], &[0x56, 0x34, 0x12, 0xff]);
        // Further down, only the new ones.
        doc.place(400., Some((1000., 1100.)));
        doc.paint();
        let drawn = PENDING.take(id).expect("a frame");
        assert!(!drawn.full);
        let painted: Vec<usize> = drawn.tiles.iter().map(|(index, ..)| *index).collect();
        assert_eq!(painted, [3, 4, 5, 6]);
        // Nothing new: nothing painted.
        doc.paint();
        assert!(PENDING.take(id).is_none());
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

//! The native message editor: the same calls and events as the editor page
//! (`crate::editor`), drawn by the app with GPUI's text system.
//!
//! It has no view of its own: the composer's canvas calls `prepaint` and `paint` each frame
//! (as for the WPE editor), the editor shapes and draws its blocks there, and the input
//! (mouse, keys before the app's shortcuts, the input method) comes in the same way.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::channel::mpsc::UnboundedSender;
use gpui::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Bounds, ClipboardItem, ContentMask,
    CursorStyle, DispatchPhase, FocusHandle, Font, FontStyle, FontWeight, Hitbox, HitboxBehavior,
    Hsla, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, RenderImage,
    Rgba, ScrollDelta, ScrollEvent, SharedString, StrikethroughStyle, Subscription, TextAlign,
    TextRun, UTF16Selection, UnderlineStyle, Window, fill, point, px, size,
};
use unicode_segmentation::UnicodeSegmentation as _;

use super::html;
use super::layout::{BlockLayout, Layout, rows};
use super::model::{Align, Block, Editor, Family, Image, Kind, Marks, Pos, Selection, Size};
use super::popup::{self, Action, MenuKind, Popup};
use super::quote::Quote;
use super::spelling;

mod access;
use crate::editor::EditorEvent;
use crate::webview::menu;

/// The message's text, as the page sets it: 15 px on a 1.6 line.
const BASE: f32 = 15.;
const LEADING: f32 = 1.6;
/// How long the caret stays on, and off, as it blinks.
const BLINK: Duration = Duration::from_millis(530);

/// A picture decoded, ready to draw.
#[derive(Clone)]
struct Picture {
    data: Arc<RenderImage>,
    width: u32,
    height: u32,
}

/// A picture's own size, read from its first bytes.
fn picture_dimensions(uri: &str) -> Option<(u32, u32)> {
    use base64::Engine as _;
    let data = uri.split_once(";base64,")?.1;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .ok()?;
    let (w, h) = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    (w > 0 && h > 0).then_some((w, h))
}

fn decode_picture(uri: &str) -> Option<Picture> {
    use base64::Engine as _;
    let data = uri.split_once(";base64,")?.1;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .ok()?;
    let mut pixels = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let (width, height) = pixels.dimensions();
    // GPUI draws BGRA.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Picture {
        data: Arc::new(RenderImage::new([image::Frame::new(pixels)])),
        width,
        height,
    })
}

/// The app's copy of a picture, under its id: decoded again at the next layout.
fn put_image(s: &mut State, id: &str, data_uri: &str) {
    s.images.insert(id.to_string(), data_uri.to_string());
    s.decoding.remove(&format!("id:{id}"));
    s.pictures.remove(&format!("id:{id}"));
    s.images_changed += 1;
}

/// The picture once its background decode has completed.
fn picture_cached(s: &State, image: &Image) -> Option<Picture> {
    let key = image.key()?;
    s.pictures.get(key).cloned().flatten()
}

/// The page's colours and room (`theme`).
#[derive(Clone, PartialEq)]
struct Theme {
    bg: Hsla,
    text: Hsla,
    dim: Hsla,
    accent: Hsla,
    link: Hsla,
    line: Hsla,
    /// The widest the column goes.
    max: Option<f32>,
    pad: f32,
    side: f32,
    /// The mail text size (1 at Default): text and room are this much larger.
    zoom: f32,
}

impl Theme {
    /// The theme at `zoom`: the app gives the room in the page's pixels, at 1/zoom.
    fn at_zoom(mut self, zoom: f32) -> Theme {
        let by = zoom / self.zoom;
        self.max = self.max.map(|max| max * by);
        self.pad *= by;
        self.side *= by;
        self.zoom = zoom;
        self
    }
}

impl Default for Theme {
    fn default() -> Self {
        let grey = |l: f32| Hsla {
            h: 0.,
            s: 0.,
            l,
            a: 1.,
        };
        Theme {
            bg: grey(0.08),
            text: grey(0.92),
            dim: grey(0.6),
            accent: Hsla {
                h: 0.7,
                s: 0.8,
                l: 0.65,
                a: 1.,
            },
            link: Hsla {
                h: 0.6,
                s: 0.8,
                l: 0.65,
                a: 1.,
            },
            line: grey(0.3),
            max: None,
            pad: 14.,
            side: 20.,
            zoom: 1.,
        }
    }
}

fn css_hsla(value: &serde_json::Value) -> Option<Hsla> {
    let (r, g, b, a) = crate::editor::rgba(value.as_str()?)?;
    Some(
        Rgba {
            r: f32::from(r) / 255.,
            g: f32::from(g) / 255.,
            b: f32::from(b) / 255.,
            a: f32::from(a) / 255.,
        }
        .into(),
    )
}

fn css_px(value: &serde_json::Value) -> Option<f32> {
    value.as_str()?.strip_suffix("px")?.trim().parse().ok()
}

impl Theme {
    fn from_vars(vars: &serde_json::Value) -> Theme {
        let mut theme = Theme::default();
        let take = |name: &str, into: &mut Hsla| {
            if let Some(color) = css_hsla(&vars[name]) {
                *into = color;
            }
        };
        take("--bg", &mut theme.bg);
        take("--text", &mut theme.text);
        take("--dim", &mut theme.dim);
        take("--accent", &mut theme.accent);
        take("--link", &mut theme.link);
        take("--line", &mut theme.line);
        theme.max = css_px(&vars["--max"]);
        theme.pad = css_px(&vars["--pad"]).unwrap_or(theme.pad);
        theme.side = css_px(&vars["--side"]).unwrap_or(theme.side);
        theme
    }
}

/// The app's shortcuts the editor runs itself (`shortcuts::editor_keys`).
#[derive(Default)]
struct Chords {
    send: Vec<String>,
    save: Vec<String>,
    later: Vec<String>,
    attach: Vec<String>,
    full: Vec<String>,
    bold: Vec<String>,
    italic: Vec<String>,
    underline: Vec<String>,
    link: Vec<String>,
    plain: Vec<String>,
    ai: Vec<String>,
    cc: Vec<String>,
    discard: Vec<String>,
}

impl Chords {
    fn from_json(keys: &serde_json::Value) -> Chords {
        let of = |name: &str| -> Vec<String> {
            keys[name]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|k| k.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        Chords {
            send: of("send"),
            save: of("save"),
            later: of("later"),
            attach: of("attach"),
            full: of("full"),
            bold: of("bold"),
            italic: of("italic"),
            underline: of("underline"),
            link: of("link"),
            plain: of("plain"),
            ai: of("ai"),
            cc: of("cc"),
            discard: of("discard"),
        }
    }
}

/// A key as the editor reads it. On a Mac ⌘ does what Ctrl does elsewhere, and the Mac's
/// own moves are spelled as the others' are: ⌥← and ⌥→ a word, ⌘← and ⌘→ the line's start
/// and end, ⌘↑ and ⌘↓ the message's, ⌥⌫ a word and ⌘⌫ the line before the caret
/// (`backspace-line`). `None` for a key the editor leaves alone: ⌃ on a Mac, the system's
/// and the app's.
fn as_read(k: &gpui::Keystroke) -> Option<gpui::Keystroke> {
    read_as(k, cfg!(target_os = "macos"))
}

fn read_as(k: &gpui::Keystroke, mac: bool) -> Option<gpui::Keystroke> {
    let mut k = k.clone();
    if !mac {
        return Some(k);
    }
    let m = k.modifiers;
    if m.control {
        return None;
    }
    k.modifiers.platform = false;
    match (k.key.as_str(), m.platform, m.alt) {
        ("left" | "right" | "backspace" | "delete", false, true) => {
            k.modifiers.alt = false;
            k.modifiers.control = true;
        }
        ("left" | "right" | "up" | "down" | "backspace", true, _) => {
            k.modifiers.alt = false;
            let (key, whole) = match k.key.as_str() {
                "left" => ("home", false),
                "right" => ("end", false),
                "up" => ("home", true),
                "down" => ("end", true),
                _ => ("backspace-line", false),
            };
            k.key = key.into();
            k.modifiers.control = whole;
        }
        _ => k.modifiers.control = m.platform,
    }
    Some(k)
}

/// Whether `keystroke` (as `as_read` spells it) is the key spelled `spelled`
/// ("cmd-shift-f"): ⌘ and Ctrl are the same key.
fn is_chord(spelled: &str, keystroke: &gpui::Keystroke, shift_held: bool) -> bool {
    let mut parts: Vec<&str> = spelled.split('-').collect();
    let mut key = parts.pop().unwrap_or("");
    if key.is_empty() && parts.last() == Some(&"") {
        parts.pop();
        key = "-";
    }
    let has = |m: &[&str]| parts.iter().any(|p| m.contains(p));
    let m = &keystroke.modifiers;
    has(&["cmd", "ctrl"]) == m.control
        && has(&["alt"]) == m.alt
        && has(&["shift"]) == (m.shift || shift_held)
        && !m.platform
        && keystroke.key.eq_ignore_ascii_case(key)
}

fn any_chord(spelled: &[String], keystroke: &gpui::Keystroke, shift_held: bool) -> bool {
    spelled.iter().any(|s| is_chord(s, keystroke, shift_held))
}

/// Everything the layout is made from: while it is the same, the shaped lines are too (a
/// caret blinking, the view scrolling and the pointer moving make no new ones).
#[derive(Clone, PartialEq)]
struct LayoutKey {
    revision: u64,
    width: Pixels,
    scale: f32,
    rem: Pixels,
    theme: Theme,
    marked: Option<(usize, Range<usize>)>,
    resize: Option<(usize, (f32, f32))>,
    quote: (bool, u32),
    dictionary: u8,
    /// The caret where a word could end, which the word being typed is not marked wrong at
    /// (`typing_at`): other moves of the caret change nothing in the layout.
    typing: Option<Pos>,
    flags: (bool, bool, bool),
    pictures: (u64, usize),
}

/// The caret, when a word may end there: text before it that is no space, and no letter or
/// digit after it. Only there can the caret change which words the layout marks wrong
/// (`NativeEditor::misspelled`); wherever else it goes the layout stays.
fn typing_at(ed: &Editor) -> Option<Pos> {
    if !ed.sel.is_caret() {
        return None;
    }
    let at = ed.sel.head;
    let text = &ed.doc.blocks.get(at.block)?.text;
    let before = text.get(..at.offset)?.chars().next_back()?;
    let after = text.get(at.offset..)?.chars().next();
    (!before.is_whitespace() && !after.is_some_and(char::is_alphanumeric)).then_some(at)
}

struct State {
    layout_key: Option<LayoutKey>,
    ed: Editor,
    session: u64,
    theme: Theme,
    chords: Chords,
    placeholder: String,
    /// The page's bounds in the window, where the app last put it.
    placed: Option<Bounds<Pixels>>,
    visible: bool,
    want_focus: bool,
    layout: Layout,
    scroll: Pixels,
    reveal: bool,
    goal_x: Option<Pixels>,
    /// The block and text being composed by the input method.
    marked: Option<(usize, Range<usize>)>,
    selecting: bool,
    /// A picture's corner being dragged: the block, which side, where the pointer and the
    /// width were at the start, height per width, and the size now.
    resize: Option<Resize>,
    /// A picture pressed on, to be moved: its block, where the press was, and once the
    /// pointer has gone far enough to be a drag, where it would land.
    moving: Option<Moving>,
    /// Showing the message's HTML as text, for this session (Settings' signature editor).
    source: Option<u64>,
    /// A signature's pictures: centred, and one may stand beside the text.
    sig_pictures: bool,
    /// The signature in the message: its name in the menu, whether it was edited here, and
    /// its HTML as last told to the app.
    sig_name: String,
    sig_edited: bool,
    sig_html: String,
    /// The app has told about a signature (even an empty one): the row that adds one shows.
    sig_known: bool,
    /// The quoted message (HTML), its view once made, where the pointer reaches it, and
    /// whether it was taken out.
    quote_html: String,
    quote: Option<Quote>,
    quote_hit: Option<Hitbox>,
    quote_gone: bool,
    /// The quoted message is shown (else only its button row; folded at first, as in WebKit).
    quote_open: bool,
    /// The quote's light page is darkened in a dark theme.
    quote_darken: bool,
    /// Whether the quote was made for a dark theme.
    quote_look: (bool, [u8; 3]),
    /// Whether the last layout had room for the quote (the page is placed a frame later).
    quote_laid: bool,
    /// Whether a frame is already asked for when the dictionary is read.
    dictionary_awaited: bool,
    /// Pictures decoded, by their id or address (`None`: not a picture that can be shown).
    pictures: HashMap<String, Option<Picture>>,
    decoding: HashMap<String, gpui::Task<()>>,
    /// Counts the app's changes to `images`, so a layout drawn with an old copy is redone.
    images_changed: u64,
    /// A menu item or swatch the button is held down on: it acts when released over it.
    pressed: Option<(Bounds<Pixels>, Action)>,
    activity: Instant,
    allow_images: bool,
    tab_leaves: bool,
    images: HashMap<String, String>,
    last_format: Option<[bool; 8]>,
    last_selected: String,
    /// The selection writing help works on, with its text: kept while its menu is open.
    pinned: Option<(Selection, String)>,
    painted: bool,
    popup: Option<Popup>,
    /// The message as it was loaded, with the blocks read from it: while the text is those
    /// blocks, the message is still that HTML, with whatever they can't hold.
    original: Option<(String, Vec<Block>)>,
    /// Where the caret or selection last was in the message, once it was put there.
    body_caret: Option<Selection>,
    /// Escape put the picture's or the link's bar away, until the caret moves.
    bar_closed: bool,
}

/// What a key does while a popup is open (`popup_key`).
#[derive(Clone, Copy)]
enum PopupKey {
    Took,
    Typing,
    App,
}

#[derive(Clone, Copy)]
struct Moving {
    block: usize,
    from: Point<Pixels>,
    /// The pointer has gone far enough from the press to be a drag (not just a click).
    dragging: bool,
    to: Option<Pos>,
    /// The document's revision at the press: a drag outlives no change to it.
    revision: u64,
}

#[derive(Clone, Copy)]
struct Resize {
    block: usize,
    /// Which side is held: -1 left or top, 1 right or bottom, 0 neither. Pulling a left
    /// or top side outwards makes the picture larger.
    sx: f32,
    sy: f32,
    x0: Pixels,
    y0: Pixels,
    w0: f32,
    aspect: f32,
    now: (f32, f32),
    /// The document's revision at the press: a drag outlives no change to it.
    revision: u64,
}

/// The squares a picture's corners and sides take a drag on, each with the side it holds
/// (`sx`, `sy`: -1 left or top, 1 right or bottom, 0 neither).
const HANDLE: f32 = 9.;

fn handles(picture: Bounds<Pixels>) -> [(Bounds<Pixels>, f32, f32); 8] {
    let at = |x: Pixels, y: Pixels, sx: f32, sy: f32| {
        (
            Bounds::new(
                point(x - px(HANDLE / 2.), y - px(HANDLE / 2.)),
                size(px(HANDLE), px(HANDLE)),
            ),
            sx,
            sy,
        )
    };
    let (mx, my) = (
        picture.left() + picture.size.width / 2.,
        picture.top() + picture.size.height / 2.,
    );
    // Corners first: where they meet a side, they win.
    [
        at(picture.left(), picture.top(), -1., -1.),
        at(picture.right(), picture.top(), 1., -1.),
        at(picture.left(), picture.bottom(), -1., 1.),
        at(picture.right(), picture.bottom(), 1., 1.),
        at(mx, picture.top(), 0., -1.),
        at(mx, picture.bottom(), 0., 1.),
        at(picture.left(), my, -1., 0.),
        at(picture.right(), my, 1., 0.),
    ]
}

fn resize_cursor(sx: f32, sy: f32) -> CursorStyle {
    match (sx != 0., sy != 0.) {
        (true, true) if sx == sy => CursorStyle::ResizeUpLeftDownRight,
        (true, true) => CursorStyle::ResizeUpRightDownLeft,
        (true, false) => CursorStyle::ResizeLeftRight,
        _ => CursorStyle::ResizeUpDown,
    }
}

pub struct Shared {
    state: RefCell<State>,
    events: UnboundedSender<EditorEvent>,
    window: AnyWindowHandle,
    app: RefCell<Option<AsyncApp>>,
    focus: RefCell<Option<FocusHandle>>,
    keys: RefCell<Option<Subscription>>,
    blinking: Cell<bool>,
    /// Whether its window was in front when last drawn (`input::window_in_front`): only
    /// there is the caret drawn, and only there does it blink.
    front: Cell<bool>,
    /// The view it is drawn in: a blink draws that view again, not the whole window.
    drawn_in: Cell<Option<gpui::EntityId>>,
    /// What the popups drawn last answer to a click.
    hits: RefCell<Vec<(Bounds<Pixels>, Action)>>,
    /// The misspelled words of each text checked, by text.
    spell: RefCell<HashMap<String, Vec<Range<usize>>>>,
    /// The text rows a screen reader was told about last (`access.rs`).
    a11y_rows: RefCell<Vec<access::Row>>,
}

impl State {
    fn reset_session(&mut self) {
        self.popup = None;
        self.pinned = None;
        self.pressed = None;
        self.goal_x = None;
        self.selecting = false;
        self.moving = None;
        self.resize = None;
        self.want_focus = false;
        self.marked = None;
        self.original = None;
        self.body_caret = None;
        self.bar_closed = false;
        self.ed.signature_locked = false;
        self.pictures.clear();
        self.decoding.clear();
    }

    fn new() -> State {
        State {
            ed: Editor::default(),
            session: 0,
            theme: Theme::default(),
            chords: Chords::default(),
            placeholder: String::new(),
            placed: None,
            visible: false,
            want_focus: false,
            layout: Layout::default(),
            layout_key: None,
            scroll: px(0.),
            reveal: false,
            goal_x: None,
            marked: None,
            selecting: false,
            resize: None,
            moving: None,
            source: None,
            sig_pictures: false,
            sig_name: String::new(),
            sig_edited: false,
            sig_html: String::new(),
            sig_known: false,
            quote_html: String::new(),
            quote: None,
            quote_hit: None,
            quote_gone: false,
            quote_open: false,
            quote_darken: true,
            quote_look: (false, [0; 3]),
            quote_laid: false,
            dictionary_awaited: false,
            pictures: HashMap::new(),
            decoding: HashMap::new(),
            images_changed: 0,
            pressed: None,
            activity: Instant::now(),
            allow_images: false,
            tab_leaves: false,
            images: HashMap::new(),
            last_format: None,
            last_selected: String::new(),
            pinned: None,
            painted: false,
            popup: None,
            original: None,
            body_caret: None,
            bar_closed: false,
        }
    }

    /// Takes `html` as the message.
    fn open(&mut self, html: &str) {
        self.ed.read_only = false;
        let known = |id: &str| self.images.contains_key(id);
        let options = html::Options {
            allow_images: self.allow_images,
            signature_pictures: self.sig_pictures,
            known_image: &known,
        };
        let mut blocks = html::parse(html, &options);
        // A signature inside an old draft's own text is that text: the message's one
        // comes apart (`show_signature`).
        blocks.iter_mut().for_each(|b| b.sig = false);
        self.original = Some((html.to_string(), blocks.clone()));
        self.ed.set_doc(super::model::Doc { blocks });
    }

    /// Shows `html` as the message's signature.
    fn show_signature(&mut self, html: &str) {
        let options = html::Options {
            allow_images: true,
            signature_pictures: true,
            known_image: &|_| false,
        };
        let mut blocks = html::parse(html, &options);
        // Nothing but empty lines is no signature.
        if blocks
            .iter()
            .all(|b| b.is_text() && b.text.trim().is_empty())
        {
            blocks.clear();
        }
        self.ed.set_signature(blocks);
        // One with more than the blocks hold is shown, not edited: an edit would send it
        // without its tables, sizes and pictures not here yet.
        self.ed.signature_locked = !html::fits(html, true);
    }

    /// The message's HTML: as it was loaded until its text is changed.
    fn message_html(&self) -> String {
        let blocks = &self.ed.doc.blocks[..self.ed.boundary()];
        match &self.original {
            Some((html, read)) if read == blocks => html.clone(),
            _ => html::emit(blocks, true),
        }
    }

    /// Remembers where the caret is, when it is in the message.
    fn keep_body_caret(&mut self) {
        if self.source.is_none() && self.ed.sel.ordered().1.block < self.ed.boundary() {
            self.body_caret = Some(self.ed.sel);
        }
    }

    /// Where something put in the message without a place of its own goes: at the caret
    /// last in it, else at its end.
    fn body_place(&self) -> Selection {
        self.body_caret
            .filter(|sel| self.ed.holds(*sel) && sel.ordered().1.block < self.ed.boundary())
            .unwrap_or_else(|| Selection::caret(self.ed.body_end()))
    }

    /// The address of the link at the caret, or of the picture it is on.
    fn link_here(&self) -> Option<String> {
        let at = self.ed.sel.head;
        match &self.ed.doc.blocks.get(at.block)?.kind {
            Kind::Image(image) => image.link.clone(),
            _ => self.ed.link_at(at).map(|(_, href)| href),
        }
    }

    /// Whether what is typed now is refused: a preview, or a signature that can't be edited.
    fn refuses_text(&self) -> bool {
        self.ed.read_only || self.ed.locked_here()
    }

    /// Puts a saved template in: as the message when nothing is written, else at the caret
    /// last in the message, on a line of its own after text (never in the signature).
    fn put_template(&mut self, html: &str) -> bool {
        let known = |id: &str| self.images.contains_key(id);
        let options = html::Options {
            allow_images: self.allow_images,
            known_image: &known,
            ..html::Options::default()
        };
        let mut blocks = html::parse(html, &options);
        let blank = |blocks: &[Block]| {
            blocks
                .iter()
                .all(|b| b.is_text() && b.text.trim().is_empty())
        };
        if blank(&blocks) {
            return false;
        }
        if blank(&self.ed.doc.blocks[..self.ed.boundary()]) {
            self.ed.replace_body(blocks);
            return true;
        }
        self.ed.select(self.body_place());
        let at = self.ed.sel.ordered().0;
        let line = &self.ed.doc.blocks[at.block];
        if !line.is_text() {
            // After a picture, not in its place.
            blocks.insert(0, line.clone());
        } else if !line.text[..at.offset].trim().is_empty() {
            blocks.insert(0, Block::default());
        }
        self.ed.insert_blocks(blocks);
        true
    }
}

// --- Text: what the keys do to the document ------------------------------------------

use super::model::{grapheme_after, grapheme_before};

fn word_before(text: &str, offset: usize) -> usize {
    text[..offset]
        .split_word_bound_indices()
        .rev()
        .find(|(_, word)| word.chars().any(char::is_alphanumeric))
        .map_or(0, |(i, _)| i)
}

fn word_after(text: &str, offset: usize) -> usize {
    for (i, word) in text[offset..].split_word_bound_indices() {
        if word.chars().any(char::is_alphanumeric) {
            return offset + i + word.len();
        }
    }
    text.len()
}

/// The word at `offset`, as a double-click selects it.
fn word_at(text: &str, offset: usize) -> Range<usize> {
    for (i, word) in text.split_word_bound_indices() {
        if offset >= i && offset <= i + word.len() && !word.trim().is_empty() {
            return i..i + word.len();
        }
    }
    offset..offset
}

#[derive(Clone, Copy)]
enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    Up,
    Down,
    LineStart,
    LineEnd,
    DocStart,
    DocEnd,
    PageUp,
    PageDown,
}

impl Shared {
    fn send(&self, event: EditorEvent) {
        let _ = self.events.unbounded_send(event);
    }

    /// Draws what the editor changed: the view it is drawn in, not the whole window (every
    /// pane would be built again, the cached ones too).
    fn redraw(&self, window: &mut Window, cx: &mut App) {
        match self.drawn_in.get() {
            Some(view) => cx.notify(view),
            None => window.refresh(),
        }
    }

    /// Asks for a frame, from where no window is at hand.
    fn poke(&self) {
        let (Some(mut app), handle) = (self.app.borrow().clone(), self.window) else {
            return;
        };
        let executor = app.foreground_executor().clone();
        executor
            .spawn(async move {
                let _ = app.update_window(handle, |_, window, _| window.refresh());
            })
            .detach();
    }

    fn mark_activity(&self, s: &mut State) {
        s.activity = Instant::now();
    }

    /// What the page reports after the text changed: its content, the formatting at the
    /// cursor, and what is selected.
    fn changed(&self, s: &mut State, edited: bool) {
        s.marked = s.marked.take().filter(|(block, range)| {
            s.ed.doc.blocks.get(*block).is_some_and(|b| {
                range.start <= range.end
                    && range.end <= b.text.len()
                    && b.text.is_char_boundary(range.start)
                    && b.text.is_char_boundary(range.end)
            })
        });
        if let Some(session) = s.source {
            let text =
                s.ed.doc
                    .blocks
                    .iter()
                    .map(|b| b.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
            if edited {
                self.send(EditorEvent::Source { session, text });
            }
            self.selection_changed(s);
            return;
        }
        let boundary = s.ed.boundary();
        let html = s.message_html();
        if edited {
            s.keep_body_caret();
        }
        let blocks = &s.ed.doc.blocks[..boundary];
        self.trace(format_args!(
            "changed: pending {:?} html {}",
            s.ed.pending, html
        ));
        self.send(EditorEvent::Content {
            session: s.session,
            html,
            text: html::plain_text(blocks),
            edited,
        });
        // The signature, as edited in this message (what was shown is not an edit).
        if edited && !std::mem::take(&mut s.ed.signature_changed) {
            self.selection_changed(s);
            return;
        }
        let signature = html::emit(&s.ed.doc.blocks[boundary..], false);
        if signature != s.sig_html {
            s.sig_html = signature.clone();
            if edited {
                s.sig_edited = true;
                self.send(EditorEvent::SignatureEdited {
                    session: s.session,
                    html: signature,
                });
            }
        }
        self.selection_changed(s);
    }

    /// The cursor or selection moved: the toolbar's state and the selected text.
    fn selection_changed(&self, s: &mut State) {
        s.reveal = true;
        s.bar_closed = false;
        self.mark_activity(s);
        let marks = s.ed.typing_marks();
        let (start, _) = s.ed.sel.ordered();
        let kind = &s.ed.doc.blocks[start.block].kind;
        let (ul, ol) = match kind {
            Kind::Item { ordered, .. } => (!ordered, *ordered),
            _ => (false, false),
        };
        let state = [
            marks.bold,
            marks.italic,
            marks.underline,
            ul,
            ol,
            marks.strike,
            s.ed.can_undo(),
            s.ed.can_redo(),
        ];
        if s.last_format != Some(state) {
            s.last_format = Some(state);
            self.send(EditorEvent::Format {
                session: s.session,
                state,
            });
        }
        let selected = if s.ed.sel.is_caret() {
            String::new()
        } else {
            s.ed.selected_body_text()
        };
        if selected != s.last_selected {
            s.last_selected = selected.clone();
            self.send(EditorEvent::Selection {
                session: s.session,
                text: selected,
            });
        }
    }

    fn set_selection(&self, s: &mut State, selection: Selection, keep_goal: bool) {
        s.ed.select(selection);
        s.keep_body_caret();
        if !keep_goal {
            s.goal_x = None;
        }
        self.selection_changed(s);
    }

    fn move_pos(&self, s: &State, from: Pos, motion: Move) -> Pos {
        let blocks = &s.ed.doc.blocks;
        let block = &blocks[from.block];
        let text = &block.text;
        let last = blocks.len() - 1;
        match motion {
            Move::Left => {
                if from.offset > 0 && block.is_text() {
                    Pos {
                        block: from.block,
                        offset: grapheme_before(text, from.offset),
                    }
                } else if from.block > 0 {
                    let prev = &blocks[from.block - 1];
                    Pos {
                        block: from.block - 1,
                        offset: prev.text.len(),
                    }
                } else {
                    from
                }
            }
            Move::Right => {
                if from.offset < text.len() {
                    Pos {
                        block: from.block,
                        offset: grapheme_after(text, from.offset),
                    }
                } else if from.block < last {
                    Pos {
                        block: from.block + 1,
                        offset: 0,
                    }
                } else {
                    from
                }
            }
            Move::WordLeft => {
                if from.offset > 0 {
                    Pos {
                        block: from.block,
                        offset: word_before(text, from.offset),
                    }
                } else {
                    self.move_pos(s, from, Move::Left)
                }
            }
            Move::WordRight => {
                if from.offset < text.len() {
                    Pos {
                        block: from.block,
                        offset: word_after(text, from.offset),
                    }
                } else {
                    self.move_pos(s, from, Move::Right)
                }
            }
            Move::LineStart => Pos {
                block: from.block,
                offset: s
                    .layout
                    .row_span(from)
                    .map_or(0, |r| r.start.min(text.len())),
            },
            Move::LineEnd => {
                let end = s
                    .layout
                    .row_span(from)
                    .map_or(text.len(), |r| r.end.min(text.len()));
                // The end of a wrapped row is before the space it wrapped at.
                let end = if end < text.len() && text[..end].ends_with(' ') {
                    end - 1
                } else {
                    end
                };
                Pos {
                    block: from.block,
                    offset: end,
                }
            }
            // Of the message or of the signature, whichever the caret is in.
            Move::DocStart => s.ed.region(from).0,
            Move::DocEnd => s.ed.region(from).1,
            Move::Up | Move::Down | Move::PageUp | Move::PageDown => {
                let Some((at, height)) = s.layout.caret(from) else {
                    return from;
                };
                let x = s.goal_x.unwrap_or(at.x);
                let viewport = s.placed.map_or(px(400.), |b| b.size.height);
                let y = match motion {
                    Move::Up => at.y - px(1.),
                    Move::Down => at.y + height + px(1.),
                    Move::PageUp => at.y - viewport * 0.9,
                    _ => at.y + viewport * 0.9,
                };
                if y < px(0.) {
                    return s.ed.region(from).0;
                }
                if y >= s.layout.height {
                    return s.ed.region(from).1;
                }
                let found = s.layout.position_at(point(x, y));
                Pos {
                    block: found.block.min(last),
                    offset: found.offset.min(blocks[found.block.min(last)].text.len()),
                }
            }
        }
    }

    /// An arrow, Home, End or Page key: moves the cursor, or the selection's head.
    fn do_move(&self, s: &mut State, motion: Move, select: bool) {
        let sel = s.ed.sel;
        let vertical = matches!(
            motion,
            Move::Up | Move::Down | Move::PageUp | Move::PageDown
        );
        // A selection collapses to its edge on a plain Left or Right.
        if !select && !sel.is_caret() && matches!(motion, Move::Left | Move::Right) {
            let (a, b) = sel.ordered();
            let to = if matches!(motion, Move::Left) { a } else { b };
            self.set_selection(s, Selection::caret(to), false);
            return;
        }
        if vertical && s.goal_x.is_none() {
            s.goal_x = s.layout.caret(sel.head).map(|(p, _)| p.x);
        }
        let head = self.move_pos(s, sel.head, motion);
        let selection = if select {
            Selection {
                anchor: sel.anchor,
                head,
            }
        } else {
            Selection::caret(head)
        };
        let goal = s.goal_x;
        self.set_selection(s, selection, vertical);
        s.goal_x = goal.filter(|_| vertical);
    }

    fn delete_by(&self, s: &mut State, motion: Move) {
        if s.refuses_text() {
            return;
        }
        if s.ed.sel.is_caret() {
            let head = s.ed.sel.head;
            let to = self.move_pos(s, head, motion);
            if to == head {
                return;
            }
            s.ed.sel = Selection {
                anchor: head,
                head: to,
            };
        }
        s.ed.delete_selection();
        self.changed(s, true);
    }

    /// The picture the selection is on (the whole selection being that one picture).
    fn picture(&self, s: &State) -> Option<usize> {
        let sel = s.ed.sel;
        let block = s.ed.doc.blocks.get(sel.head.block)?;
        (sel.anchor.block == sel.head.block && matches!(block.kind, Kind::Image(_)))
            .then_some(sel.head.block)
    }

    /// Sizes the picture as one of the picture bar's sizes.
    fn size_picture(&self, s: &mut State, size: popup::PictureSize) {
        let Some(index) = self.picture(s) else {
            return;
        };
        let Kind::Image(image) = &s.ed.doc.blocks[index].kind else {
            return;
        };
        let natural = picture_cached(s, image).map(|p| (p.width as f32, p.height as f32));
        let (nw, nh) = natural.unwrap_or((240., 144.));
        let room = s
            .layout
            .blocks
            .get(index)
            .map_or(nw, |b| f32::from(b.wrap).max(40.));
        match popup::picture_width(size, nw, room) {
            Some(w) => {
                let w = w.max(16.).round();
                let h = (w * nh / nw).round().max(1.);
                s.ed.set_image_size(index, w as u32, h as u32);
            }
            None => s.ed.update_picture(index, |b| {
                if let Kind::Image(image) = &mut b.kind {
                    image.full = true;
                    image.width = None;
                    image.height = None;
                }
            }),
        }
    }

    /// All of the message, or of the signature with the caret in it.
    fn select_all(&self, s: &mut State) {
        let (anchor, head) = s.ed.region(s.ed.sel.head);
        self.set_selection(s, Selection { anchor, head }, false);
    }

    fn copy_item(s: &State) -> Option<ClipboardItem> {
        if s.ed.sel.is_caret()
            && s.ed
                .doc
                .blocks
                .get(s.ed.sel.head.block)
                .is_none_or(Block::is_text)
        {
            return None;
        }
        let mut blocks = s.ed.selected_blocks();
        if s.source.is_some() {
            return Some(ClipboardItem::new_string(s.ed.selected_text()));
        }
        for block in &mut blocks {
            if let Kind::Image(image) = &mut block.kind
                && let Some(id) = image.id.take()
                && let Some(uri) = s.images.get(&id)
            {
                image.src = Some(uri.clone());
            }
        }
        Some(ClipboardItem::new_html(
            s.ed.selected_text(),
            html::emit(&blocks, false),
        ))
    }

    fn paste(&self, s: &mut State, cx: &mut App) {
        if s.ed.read_only {
            return;
        }
        if let Some(item) = cx.read_from_clipboard() {
            // Capture the clipboard once for HTML and text, even when Office
            // also offered a bitmap. Files still take priority.
            let paths = item.entries().iter().any(
                |e| matches!(e, gpui::ClipboardEntry::ExternalPaths(p) if !p.paths().is_empty()),
            );
            let bitmap = item
                .entries()
                .iter()
                .any(|e| matches!(e, gpui::ClipboardEntry::Image(_)));
            let text = item.text();
            if s.source.is_some()
                || (!paths
                    && (!bitmap || crate::paste_media::is_text_paste(item.html(), text.as_deref()))
                    && (item.html().is_some() || text.is_some()))
            {
                self.paste_item(s, &item);
                return;
            }
        }
        if s.source.is_none() {
            self.send(EditorEvent::Paste { session: s.session });
        }
    }

    fn paste_item(&self, s: &mut State, item: &ClipboardItem) {
        if Self::insert_clipboard(s, item) {
            self.changed(s, true);
        }
    }

    fn insert_clipboard(s: &mut State, item: &ClipboardItem) -> bool {
        // A signature takes plain text only, what it can send.
        let plain = s.source.is_some() || s.ed.doc.blocks[s.ed.sel.anchor.block].sig;
        let rich = item.html().filter(|_| !plain).map(|h| {
            let known = |id: &str| s.images.contains_key(id);
            // Pasted pictures stay where the page keeps them too: in a message, as data
            // addresses (a remote one is dropped), and not in Settings' signature editor.
            let options = html::Options {
                allow_images: s.allow_images,
                signature_pictures: false,
                known_image: &known,
            };
            let mut blocks = html::parse(h, &options);
            html::pasted_look(&mut blocks);
            blocks
        });
        match rich {
            Some(blocks) if blocks.iter().any(|b| !b.is_text() || !b.text.is_empty()) => {
                s.ed.insert_blocks(blocks)
            }
            _ => {
                if let Some(text) = item.text().filter(|t| !t.is_empty()) {
                    s.ed.insert_text(&text);
                } else {
                    return false;
                }
            }
        }
        true
    }

    /// A key the editor takes before the app's shortcuts see it, as `as_read` spells it.
    /// Returns whether it did.
    fn key(&self, s: &mut State, k: &gpui::Keystroke, shift_held: bool, cx: &mut App) -> bool {
        let m = &k.modifiers;
        // GPUI leaves Shift out of a symbol's keystroke; the window knows it is down.
        let (ctrl, alt, shift) = (m.control, m.alt, m.shift || shift_held);
        if m.platform {
            return false;
        }
        // A shortcut the open field has no use for is the app's (Send, Ctrl+W …), never
        // the message's behind it.
        let mut app_only = false;
        if s.popup.is_some() {
            match self.popup_key(s, k, shift_held, cx) {
                PopupKey::Took => return true,
                PopupKey::App => app_only = true,
                PopupKey::Typing => {}
            }
        }
        // The app's own shortcuts.
        let c = &s.chords;
        let plain = |e: EditorEvent| Some(e);
        let app_event = if any_chord(&c.send, k, shift_held) {
            plain(EditorEvent::Send)
        } else if any_chord(&c.save, k, shift_held) {
            plain(EditorEvent::Save)
        } else if any_chord(&c.later, k, shift_held) {
            plain(EditorEvent::SendLater)
        } else if any_chord(&c.attach, k, shift_held) {
            plain(EditorEvent::Attach)
        } else if any_chord(&c.full, k, shift_held) {
            plain(EditorEvent::ToggleFull)
        } else if any_chord(&c.plain, k, shift_held) {
            plain(EditorEvent::PastePlain)
        } else if any_chord(&c.ai, k, shift_held) {
            plain(EditorEvent::Ai)
        } else if any_chord(&c.cc, k, shift_held) {
            plain(EditorEvent::ToggleCcBcc)
        } else if any_chord(&c.discard, k, shift_held) {
            plain(EditorEvent::Discard)
        } else {
            None
        };
        if let Some(app_event) = app_event {
            self.send(app_event);
            return true;
        }
        if app_only {
            return false;
        }
        if any_chord(&c.link, k, shift_held) {
            self.exec_in(s, "link");
            return true;
        }
        if any_chord(&c.bold, k, shift_held) {
            self.exec_in(s, "bold");
            return true;
        }
        if any_chord(&c.italic, k, shift_held) {
            self.exec_in(s, "italic");
            return true;
        }
        if any_chord(&c.underline, k, shift_held) {
            self.exec_in(s, "underline");
            return true;
        }
        let key = k.key.as_str();
        match (key, ctrl, alt) {
            ("left", _, false) => {
                self.do_move(s, if ctrl { Move::WordLeft } else { Move::Left }, shift)
            }
            ("right", _, false) => {
                self.do_move(s, if ctrl { Move::WordRight } else { Move::Right }, shift)
            }
            ("up", false, false) => {
                // From the very start only: elsewhere on the first line, to the start.
                if s.ed.sel == Selection::default() && !shift {
                    self.send(EditorEvent::Up);
                } else {
                    self.do_move(s, Move::Up, shift);
                }
            }
            ("down", false, false) => self.do_move(s, Move::Down, shift),
            ("home", _, false) => self.do_move(
                s,
                if ctrl {
                    Move::DocStart
                } else {
                    Move::LineStart
                },
                shift,
            ),
            ("end", _, false) => {
                self.do_move(s, if ctrl { Move::DocEnd } else { Move::LineEnd }, shift)
            }
            ("pageup", false, false) => self.do_move(s, Move::PageUp, shift),
            ("pagedown", false, false) => self.do_move(s, Move::PageDown, shift),
            // ⌘⌫ on a Mac (`as_read`).
            ("backspace-line", _, _) => self.delete_by(s, Move::LineStart),
            ("backspace", _, false) => {
                if ctrl {
                    self.delete_by(s, Move::WordLeft);
                } else {
                    s.ed.backspace();
                    self.changed(s, true);
                }
            }
            ("delete", _, false) => {
                if ctrl {
                    self.delete_by(s, Move::WordRight);
                } else {
                    s.ed.delete_forward();
                    self.changed(s, true);
                }
            }
            ("enter", false, false) => {
                if shift || s.source.is_some() {
                    s.ed.insert_break();
                } else {
                    s.ed.enter();
                }
                self.changed(s, true);
            }
            ("tab", false, false) => {
                let in_list =
                    matches!(s.ed.doc.blocks[s.ed.sel.head.block].kind, Kind::Item { .. });
                let nested = matches!(
                    s.ed.doc.blocks[s.ed.sel.head.block].kind,
                    Kind::Item { depth, .. } if depth > 0
                );
                if s.source.is_some() && !shift {
                    s.ed.insert_text("  ");
                    self.changed(s, true);
                } else if in_list && (!shift || nested) {
                    s.ed.indent(if shift { -1 } else { 1 });
                    self.changed(s, true);
                } else if shift {
                    self.send(EditorEvent::Up);
                } else if s.tab_leaves {
                    self.send(EditorEvent::Down);
                } else {
                    s.ed.insert_text("\t");
                    self.changed(s, true);
                }
            }
            // The bar of the picture or link the caret is on goes first.
            ("escape", false, false) if self.bar_shown(s) => s.bar_closed = true,
            ("escape", false, false) => self.send(EditorEvent::Escape),
            ("a", true, false) => self.select_all(s),
            ("x", true, false) if shift => self.exec_in(s, "strikeThrough"),
            ("7" | "&", true, false) if shift => self.exec_in(s, "insertOrderedList"),
            ("8" | "*", true, false) if shift => self.exec_in(s, "insertUnorderedList"),
            ("z", true, false) => {
                let done = if shift { s.ed.redo() } else { s.ed.undo() };
                if done {
                    self.changed(s, true);
                }
            }
            ("y", true, false) => {
                if s.ed.redo() {
                    self.changed(s, true);
                }
            }
            ("c", true, false) | ("x", true, false) if !shift => {
                if let Some(item) = Self::copy_item(s) {
                    cx.write_to_clipboard(item);
                    if key == "x" {
                        s.ed.cut_selection();
                        self.changed(s, true);
                    }
                }
            }
            ("v", true, false) if !shift => {
                self.paste(s, cx);
            }
            ("insert", false, false) if shift => self.paste(s, cx),
            _ => {
                // Anything else is not the editor's: plain keys type through the input
                // method, and a shortcut of the app's (Ctrl+W, Ctrl+N …) goes on to it.
                return false;
            }
        }
        self.mark_activity(s);
        true
    }

    /// A toolbar command, or a key's.
    fn exec_in(&self, s: &mut State, command: &str) {
        if let Some(rest) = command.strip_prefix("menu:") {
            let mut parts = rest.split(':');
            let kind = parts.next().and_then(MenuKind::named);
            let x = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0.);
            // Opened by a key, the keys go to the choice in effect.
            let keys = parts.next() == Some("keys");
            let same = matches!(&s.popup, Some(Popup::Menu { kind: k, .. }) if Some(*k) == kind);
            s.popup = match kind {
                Some(kind) if !same => Some(Popup::Menu {
                    kind,
                    x,
                    at: keys.then(|| self.chosen_item(s, kind)),
                }),
                _ => None,
            };
            return;
        }
        if command != "link" {
            s.popup = None;
        }
        // Source is plain text: no formatting, only undo and redo.
        if s.source.is_some() && !matches!(command, "undo" | "redo") {
            return;
        }
        // Lists, quotes and indents are the message's: a signature takes none.
        if s.ed.doc.blocks[s.ed.sel.anchor.block].sig
            && matches!(
                command,
                "blockquote" | "insertUnorderedList" | "insertOrderedList" | "indent" | "outdent"
            )
        {
            return;
        }
        match command {
            "link" => {
                let text = s
                    .link_here()
                    .filter(|_| s.ed.sel.is_caret())
                    .unwrap_or_default();
                let cursor = text.len();
                s.popup = Some(Popup::Link {
                    text,
                    cursor,
                    alt: None,
                    all: false,
                    composing: None,
                });
            }
            "blockquote" => {
                s.ed.toggle_quote();
                self.changed(s, true);
            }
            "removeFormat" => {
                s.ed.clear_formatting();
                self.changed(s, true);
            }
            "bold" => self.toggle(s, |m| &mut m.bold),
            "italic" => self.toggle(s, |m| &mut m.italic),
            "underline" => self.toggle(s, |m| &mut m.underline),
            "strikeThrough" => self.toggle(s, |m| &mut m.strike),
            "undo" => {
                if s.ed.undo() {
                    self.changed(s, true);
                }
            }
            "redo" => {
                if s.ed.redo() {
                    self.changed(s, true);
                }
            }
            "insertUnorderedList" => {
                s.ed.toggle_list(false);
                self.changed(s, true);
            }
            "insertOrderedList" => {
                s.ed.toggle_list(true);
                self.changed(s, true);
            }
            "indent" => {
                s.ed.indent(1);
                self.changed(s, true);
            }
            "outdent" => {
                s.ed.indent(-1);
                self.changed(s, true);
            }
            _ => {}
        }
    }

    /// Whether the bar of the picture or the link the caret is on shows.
    fn bar_shown(&self, s: &State) -> bool {
        !s.bar_closed
            && s.popup.is_none()
            && s.source.is_none()
            && (self.picture(s).is_some() || self.link_inside(s).is_some())
    }

    /// The address of the link the caret is inside of.
    fn link_inside(&self, s: &State) -> Option<String> {
        let head = s.ed.sel.head;
        s.ed.link_at(head)
            .filter(|(r, _)| s.ed.sel.is_caret() && r.start < head.offset && head.offset < r.end)
            .map(|(_, href)| href)
    }

    /// The item of a menu that is in effect at the caret, else its first.
    fn chosen_item(&self, s: &State, kind: MenuKind) -> usize {
        let (family, size, align, marks) = self.current(s);
        let chosen = match kind {
            MenuKind::Font => Action::Font(family.unwrap_or(Family::Sans)),
            MenuKind::Size => Action::Size(size),
            MenuKind::Align => Action::Align(align),
            MenuKind::Color => Action::Highlight(marks.highlight),
        };
        popup::menu_items(kind)
            .iter()
            .position(|item| *item == chosen)
            .unwrap_or(0)
    }

    /// Flips one mark on the selection: off if the whole selection has it, else on.
    fn toggle(&self, s: &mut State, field: fn(&mut Marks) -> &mut bool) {
        let on = if s.ed.sel.is_caret() {
            let mut marks = s.ed.typing_marks();
            *field(&mut marks)
        } else {
            s.ed.selection_has(&mut |m| *field(&mut m.clone()))
        };
        s.ed.mark(&|m| *field(m) = !on);
        if s.ed.sel.is_caret() {
            self.selection_changed(s);
        } else {
            self.changed(s, true);
        }
    }

    // --- Mouse ------------------------------------------------------------------------

    fn content_point(&self, s: &State, at: Point<Pixels>) -> Option<Point<Pixels>> {
        let b = s.placed?;
        Some(point(at.x - b.origin.x, at.y - b.origin.y + s.scroll))
    }

    /// With NIMBRA_EDITOR_DEBUG set, what the editor does with the mouse, on stderr.
    fn trace(&self, what: std::fmt::Arguments) {
        if super::debugging() {
            eprintln!("editor: {what}");
        }
    }

    /// The right-click menu: the spelling suggestions for the word under the pointer, then
    /// Cut, Copy and Paste where they apply, and Select all.
    fn context_menu(self: &Rc<Self>, at: Point<Pixels>, cx: &mut App) {
        use crate::webview::menu::{EmailMenu, EmailMenuItem};
        let mut s = self.state.borrow_mut();
        s.popup = None;
        // A right click outside the selection puts the caret there.
        let Some(point) = self.content_point(&s, at) else {
            return;
        };
        let pos = s.layout.position_at(point);
        let (start, end) = s.ed.sel.ordered();
        let inside = !s.ed.sel.is_caret() && (start..=end).contains(&pos);
        if !inside {
            self.set_selection(&mut s, Selection::caret(pos), false);
        }
        // A misspelled word under the pointer.
        let mut word = None;
        if !inside {
            let block = &s.ed.doc.blocks[pos.block];
            if let Some(range) = self
                .misspelled(&s, usize::MAX, block)
                .into_iter()
                .find(|r| r.start <= pos.offset && pos.offset <= r.end)
            {
                word = Some((pos.block, range));
            }
        }
        let mut items = Vec::new();
        let mut target = None;
        if let Some((block, range)) = word {
            let text = s.ed.doc.blocks[block].text[range.clone()].to_string();
            for (i, guess) in spelling::suggestions(&text, 5).into_iter().enumerate() {
                items.push(EmailMenuItem::Guess(i, guess));
            }
            target = Some((block, range, text));
        }
        let selection = !s.ed.sel.is_caret() || self.picture(&s).is_some();
        if selection {
            items.push(EmailMenuItem::Cut);
            items.push(EmailMenuItem::Copy);
        }
        if s.refuses_text() {
            items.retain(|item| matches!(item, EmailMenuItem::Copy));
        } else {
            items.push(EmailMenuItem::Paste);
        }
        items.push(EmailMenuItem::SelectAll);
        drop(s);
        let me = Rc::downgrade(self);
        let menu = EmailMenu::new(self.window, at, items, move |item, cx| {
            if let Some(me) = me.upgrade() {
                me.pick(item, target.as_ref(), cx);
            }
        });
        // The app's menu is opened in this window, which is being updated: when it is done.
        cx.defer(move |cx| crate::webview::menu::open_menu(menu, cx));
    }

    /// What an item of the right-click menu does; `target` is the misspelled word it was
    /// opened on (its block, range and text).
    fn pick(
        &self,
        item: &crate::webview::menu::EmailMenuItem,
        target: Option<&(usize, Range<usize>, String)>,
        cx: &mut App,
    ) {
        use crate::webview::menu::EmailMenuItem;
        let mut s = self.state.borrow_mut();
        match item {
            EmailMenuItem::Guess(_, guess) => {
                if let Some((block, range, word)) = target {
                    // Only where the word still stands.
                    let same =
                        s.ed.doc
                            .blocks
                            .get(*block)
                            .and_then(|b| b.text.get(range.clone()))
                            == Some(word.as_str());
                    if same {
                        let (a, b) = (
                            Pos {
                                block: *block,
                                offset: range.start,
                            },
                            Pos {
                                block: *block,
                                offset: range.end,
                            },
                        );
                        s.ed.select(Selection { anchor: a, head: b });
                        s.ed.insert_text(guess);
                        self.changed(&mut s, true);
                    }
                }
            }
            EmailMenuItem::Cut | EmailMenuItem::Copy => {
                if let Some(copied) = Self::copy_item(&s) {
                    cx.write_to_clipboard(copied);
                    if matches!(item, EmailMenuItem::Cut) {
                        s.ed.cut_selection();
                        self.changed(&mut s, true);
                    }
                }
            }
            EmailMenuItem::Paste => self.paste(&mut s, cx),
            EmailMenuItem::SelectAll => self.select_all(&mut s),
            EmailMenuItem::OpenLink(_) | EmailMenuItem::CopyLink(_) | EmailMenuItem::Image(..) => {}
        }
        s.want_focus = true;
    }

    fn mouse_down(&self, s: &mut State, event: &MouseDownEvent) {
        let hit = self
            .hits
            .borrow()
            .iter()
            .rev() // later entries sit on top of earlier ones
            .find(|(b, _)| b.contains(&event.position))
            .map(|(b, a)| (*b, a.clone()));
        if let Some((bounds, action)) = hit {
            self.trace(format_args!("down {:?} hit {action:?}", event.position));
            // Done at once, as the press lands; shown pressed until it is let go.
            if !matches!(action, Action::Keep) {
                s.pressed = Some((bounds, action.clone()));
                self.act(s, action);
            }
            return;
        }
        // A corner of a picture: dragged to resize it.
        if let (Some(placed), false) = (s.placed, s.ed.read_only) {
            let origin = placed.origin - point(px(0.), s.scroll);
            let found = s.layout.blocks.iter().enumerate().find_map(|(i, b)| {
                let picture = b.picture?;
                let picture = Bounds::new(origin + picture.origin, picture.size);
                handles(picture)
                    .iter()
                    .find(|(h, ..)| h.contains(&event.position))
                    .map(|(_, sx, sy)| (i, *sx, *sy, picture))
            });
            if let Some((block, sx, sy, picture)) = found {
                let w0 = f32::from(picture.size.width);
                let h0 = f32::from(picture.size.height);
                s.resize = Some(Resize {
                    block,
                    sx,
                    sy,
                    x0: event.position.x,
                    y0: event.position.y,
                    w0,
                    aspect: h0 / w0.max(1.),
                    now: (w0, h0),
                    revision: s.ed.revision,
                });
                s.popup = None;
                self.set_selection(s, Selection::caret(Pos { block, offset: 0 }), false);
                // The view stays where it is: a tall picture's caret is at its top.
                s.reveal = false;
                return;
            }
        }
        // A click anywhere else puts a menu away, and goes on to the text.
        s.popup = None;
        let Some(at) = self.content_point(s, event.position) else {
            return;
        };
        // On a picture: chosen, and moved if the pointer goes on to drag it.
        if !s.ed.read_only
            && event.click_count == 1
            && !event.modifiers.shift
            && let Some(block) = s
                .layout
                .blocks
                .iter()
                .position(|b| b.picture.is_some_and(|p| p.contains(&at)))
        {
            self.trace(format_args!("down {:?} on picture {block}", event.position));
            s.moving = Some(Moving {
                block,
                from: event.position,
                dragging: false,
                to: None,
                revision: s.ed.revision,
            });
            self.set_selection(s, Selection::caret(Pos { block, offset: 0 }), false);
            s.reveal = false;
            return;
        }
        let mut pos = s.layout.position_at(at);
        // The space under everything writes at the end of the message, not in the signature.
        if s.ed.boundary() < s.ed.doc.blocks.len()
            && s.layout
                .blocks
                .last()
                .is_some_and(|b| at.y > b.top + b.height + px(8.))
        {
            pos = s.ed.body_end();
        }
        // The system counts the clicks (a slow frame must not make a double click two).
        let count = event.click_count.clamp(1, 3);
        self.trace(format_args!(
            "down {:?} count {count} -> {pos:?}",
            event.position
        ));
        let block = &s.ed.doc.blocks[pos.block];
        let selection = match count {
            2 if block.is_text() => {
                let range = word_at(&block.text, pos.offset);
                Selection {
                    anchor: Pos {
                        block: pos.block,
                        offset: range.start,
                    },
                    head: Pos {
                        block: pos.block,
                        offset: range.end,
                    },
                }
            }
            3 => Selection {
                anchor: Pos {
                    block: pos.block,
                    offset: 0,
                },
                head: Pos {
                    block: pos.block,
                    offset: block.text.len(),
                },
            },
            _ if event.modifiers.shift => Selection {
                anchor: s.ed.sel.anchor,
                head: pos,
            },
            _ => Selection::caret(pos),
        };
        s.selecting = true;
        self.set_selection(s, selection, false);
    }

    /// Lets go of a picture being moved or resized once the document changed under it (an
    /// undo, a paste, a new draft): its block may be another one now.
    fn drop_stale_drags(s: &mut State) {
        let now = s.ed.revision;
        s.moving = s.moving.filter(|m| m.revision == now);
        s.resize = s.resize.filter(|r| r.revision == now);
    }

    fn mouse_move(&self, s: &mut State, at: Point<Pixels>) {
        Self::drop_stale_drags(s);
        if let Some(m) = s.moving {
            // A few points before a press is a drag, so a click only chooses the picture.
            let far = (at.x - m.from.x).abs() > px(4.) || (at.y - m.from.y).abs() > px(4.);
            if m.dragging || far {
                let blocks = &s.ed.doc.blocks;
                let to = blocks.get(m.block).and_then(|moved| {
                    self.content_point(s, at)
                        .map(|p| s.layout.position_at(p))
                        .filter(|p| blocks.get(p.block).is_some_and(|b| b.sig == moved.sig))
                });
                s.moving = Some(Moving {
                    to,
                    dragging: true,
                    ..m
                });
            }
            return;
        }
        if let Some(r) = s.resize {
            let room = f32::from(s.layout.width) - 2. * s.theme.side;
            let h0 = r.w0 * r.aspect;
            // The scale each held side asks for; a corner follows the one that moved more.
            let by_x = (r.sx != 0.).then(|| (r.w0 + r.sx * f32::from(at.x - r.x0)) / r.w0.max(1.));
            let by_y = (r.sy != 0.).then(|| (h0 + r.sy * f32::from(at.y - r.y0)) / h0.max(1.));
            let scale = match (by_x, by_y) {
                (Some(a), Some(b)) => {
                    if (a - 1.).abs() >= (b - 1.).abs() {
                        a
                    } else {
                        b
                    }
                }
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => 1.,
            };
            let w = (r.w0 * scale).clamp(24., room.max(24.));
            s.resize = Some(Resize {
                now: (w, w * r.aspect),
                ..r
            });
            return;
        }
        if !s.selecting {
            return;
        }
        let Some(at) = self.content_point(s, at) else {
            return;
        };
        let head = s.layout.position_at(at);
        let sel = Selection {
            anchor: s.ed.sel.anchor,
            head,
        };
        self.set_selection(s, sel, false);
    }

    // --- Layout and paint -------------------------------------------------------------

    fn font_for(base: &Font, marks: &Marks, family: Option<Family>, bold: bool) -> Font {
        let mut font = base.clone();
        let name = if marks.code {
            Some("Geist Mono")
        } else {
            family.map(|f| match f {
                // Metric-compatible stand-ins: Arial, Times New Roman and Courier New are
                // rarely installed on Linux (an unknown family only logs a warning).
                Family::Sans => "Liberation Sans",
                Family::Serif => "Liberation Serif",
                Family::Fixed => "Liberation Mono",
                Family::Wide => "Noto Sans",
                Family::Narrow => "Liberation Sans",
            })
        };
        if let Some(name) = name {
            font.family = SharedString::from(name);
        }
        if marks.bold || bold {
            font.weight = FontWeight::BOLD;
        }
        if marks.italic {
            font.style = FontStyle::Italic;
        }
        font
    }

    /// The misspelled words of a block (not code, a picture or what can't be edited),
    /// leaving out the word the caret ends, which is still being typed.
    fn misspelled(&self, s: &State, index: usize, block: &Block) -> Vec<Range<usize>> {
        if s.ed.read_only
            || s.source.is_some()
            || (block.sig && s.ed.signature_locked)
            || !block.is_text()
            || matches!(block.kind, Kind::Pre)
            || block.text.is_empty()
        {
            return Vec::new();
        }
        let mut cache = self.spell.borrow_mut();
        if cache.len() > 4000 {
            cache.clear();
        }
        let words = match cache.get(&block.text) {
            Some(words) => words.clone(),
            None => {
                let words = spelling::misspelled(&block.text);
                // Not kept before the dictionary is read.
                if spelling::state() == spelling::State::Ready {
                    cache.insert(block.text.clone(), words.clone());
                }
                words
            }
        };
        let caret = s.ed.sel.is_caret().then_some(s.ed.sel.head);
        // Links and code are not prose.
        let segments = if words.is_empty() {
            Vec::new()
        } else {
            block.segments()
        };
        words
            .into_iter()
            .filter(|r| {
                !caret.is_some_and(|c| c.block == index && c.offset > r.start && c.offset == r.end)
                    && !segments.iter().any(|(range, marks)| {
                        (marks.link.is_some() || marks.code)
                            && range.start < r.end
                            && r.start < range.end
                    })
            })
            .collect()
    }

    fn runs(
        &self,
        s: &State,
        index: usize,
        block: &Block,
        base: &Font,
        bold: bool,
        color: Hsla,
    ) -> Vec<TextRun> {
        let theme = &s.theme;
        let marked = s
            .marked
            .as_ref()
            .filter(|(b, _)| *b == index)
            .map(|(_, r)| r.clone());
        let mut cuts: Vec<usize> = vec![0, block.text.len()];
        for (range, _) in block.segments() {
            cuts.push(range.start);
            cuts.push(range.end);
        }
        if let Some(range) = &marked {
            cuts.push(range.start.min(block.text.len()));
            cuts.push(range.end.min(block.text.len()));
        }
        let wrong = self.misspelled(s, index, block);
        for range in &wrong {
            cuts.push(range.start);
            cuts.push(range.end);
        }
        cuts.sort_unstable();
        cuts.dedup();
        let segments = block.segments();
        let mut out = Vec::new();
        for pair in cuts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a == b {
                continue;
            }
            let marks = segments
                .iter()
                .find(|(r, _)| r.start <= a && b <= r.end)
                .map(|(_, m)| m.clone())
                .unwrap_or_default();
            let linked = marks.link.is_some();
            // A colour that all but vanishes on what is behind it (a black chosen for a light
            // page, on the dark theme) shows as the text around it, as in the page: only on
            // screen, never sent.
            let behind = marks.highlight.map_or(theme.bg, rgba_color);
            let chosen = marks
                .color
                .map(rgba_color)
                .filter(|c| contrast(*c, behind) >= 1.5);
            let mut run_color = chosen.unwrap_or(color);
            let mut background = marks.highlight.map(rgba_color);
            if background.is_some() && chosen.is_none() {
                // Highlighted text reads dark on its colour, as it does for who gets it; a
                // colour chosen for the text stays.
                run_color = Hsla {
                    h: 0.,
                    s: 0.,
                    l: 0.13,
                    a: 1.,
                };
            }
            if linked {
                run_color = theme.link;
            }
            if marks.code && background.is_none() {
                background = Some(theme.line.opacity(0.35));
            }
            let misspelled =
                !linked && !marks.code && wrong.iter().any(|r| r.start <= a && b <= r.end);
            let underline = if misspelled {
                Some(UnderlineStyle {
                    color: Some(Hsla {
                        h: 0.,
                        s: 0.8,
                        l: 0.5,
                        a: 1.,
                    }),
                    thickness: px(1.),
                    wavy: true,
                })
            } else {
                (marks.underline
                    || linked
                    || marked.as_ref().is_some_and(|m| m.start <= a && b <= m.end))
                .then_some(UnderlineStyle {
                    color: Some(run_color),
                    thickness: px(1.),
                    wavy: false,
                })
            };
            out.push(TextRun {
                len: b - a,
                font: Self::font_for(base, &marks, block.family, bold),
                color: run_color,
                background_color: background,
                underline,
                strikethrough: marks.strike.then_some(StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(run_color),
                }),
            });
        }
        out
    }

    /// Shapes every block for a column `width` wide.
    fn request_pictures(self: &Rc<Self>, s: &mut State, cx: &mut App) {
        for block in &s.ed.doc.blocks {
            let Kind::Image(image) = &block.kind else {
                continue;
            };
            let Some(key) = image.key() else { continue };
            if s.pictures.contains_key(key) || s.decoding.contains_key(key) {
                continue;
            }
            let Some(uri) = image
                .id
                .as_ref()
                .and_then(|id| s.images.get(id))
                .or(image.src.as_ref())
                .cloned()
            else {
                continue;
            };
            let key = key.to_owned();
            let weak = Rc::downgrade(self);
            let decoded = cx.background_spawn(async move { decode_picture(&uri) });
            // Dropping the foreground task on replacement discards stale results.
            s.decoding.insert(
                key.clone(),
                cx.spawn(async move |cx| {
                    let picture = decoded.await;
                    if let Some(shared) = weak.upgrade() {
                        let mut state = shared.state.borrow_mut();
                        state.pictures.insert(key.clone(), picture);
                        if let Some(task) = state.decoding.remove(&key) {
                            task.detach();
                        }
                        drop(state);
                        if let Some(id) = shared.drawn_in.get() {
                            cx.update(|cx| cx.notify(id));
                        } else {
                            shared.poke();
                        }
                    }
                }),
            );
        }
    }

    fn build_layout(&self, s: &mut State, width: Pixels, window: &mut Window) {
        let theme = s.theme.clone();
        let style = window.text_style();
        let base = style.font();
        let col = match theme.max {
            Some(max) => width.min(px(max)),
            None => width,
        };
        let col_left = (width - col) / 2.;
        let text_left = col_left + px(theme.side);
        let text_right = col_left + col - px(theme.side);
        let mut y = px(theme.pad);
        let mut blocks: Vec<BlockLayout> = Vec::with_capacity(s.ed.doc.blocks.len());
        // Per depth: whether its list is numbered, and the count so far. A list of the
        // other kind at the same depth starts its own count, as in the HTML sent.
        let mut counters: Vec<(bool, u32)> = Vec::new();
        let count = s.ed.doc.blocks.len();
        // A picture beside the text (a signature's): how far the text is moved in, and where
        // the picture ends.
        let mut beside: Option<(Pixels, Pixels)> = None;
        for index in 0..count {
            let block = &s.ed.doc.blocks[index];
            if !block.beside
                && let Some((_, bottom)) = beside.take()
            {
                y = y.max(bottom);
            }
            // A second picture beside the text goes under the first, as any picture does.
            if block.beside
                && matches!(block.kind, Kind::Image(_))
                && let Some((_, bottom)) = beside.take()
            {
                y = y.max(bottom);
            }
            let prev_item =
                index > 0 && matches!(s.ed.doc.blocks[index - 1].kind, Kind::Item { .. });
            let next_item =
                index + 1 < count && matches!(s.ed.doc.blocks[index + 1].kind, Kind::Item { .. });
            let (font_px, leading, bold) = match (&block.kind, block.size) {
                (Kind::Heading(1), _) => (26., 1.3, true),
                (Kind::Heading(2), _) => (21., 1.35, true),
                (Kind::Heading(_), _) => (17., 1.4, true),
                (Kind::Pre, _) => (13., LEADING, false),
                (_, Some(Size::Small)) => (12., LEADING, false),
                (_, Some(Size::Large)) => (18., LEADING, false),
                (_, Some(Size::Huge)) => (32., 1.3, false),
                _ => (BASE, LEADING, false),
            };
            let font_px = font_px * s.theme.zoom;
            let line_height = px(font_px * leading);
            let mut left = text_left + px(f32::from(block.indent) * 40.);
            let mut bars = Vec::new();
            let mut marker = None;
            match &block.kind {
                Kind::Item { ordered, depth } => {
                    let depth = usize::from(*depth);
                    left = text_left + px(24. * (depth as f32 + 1.));
                    counters.truncate(depth + 1);
                    if counters.get(depth).is_some_and(|(o, _)| o != ordered) {
                        counters.truncate(depth);
                    }
                    while counters.len() < depth + 1 {
                        counters.push((*ordered, 0));
                    }
                    counters[depth].1 += 1;
                    marker = Some(if *ordered {
                        format!("{}.", counters[depth].1)
                    } else {
                        ["•", "◦", "▪"][depth.min(2)].to_string()
                    });
                    if !prev_item {
                        y += px(4.);
                    }
                }
                other => {
                    counters.clear();
                    if let Kind::Quote(depth) = other {
                        for d in 0..*depth {
                            bars.push(text_left + px(2. + 14. * f32::from(d)));
                        }
                        left = text_left + px(14. * f32::from(*depth) + 2.);
                    }
                }
            }
            if block.beside
                && !matches!(block.kind, Kind::Image(_))
                && let Some((off, _)) = beside
            {
                left += off;
            }
            let wrap = (text_right - left).max(px(40.));
            if block.sig && (index == 0 || !s.ed.doc.blocks[index - 1].sig) {
                y += px(16.);
            }
            let mut item = BlockLayout {
                top: y,
                height: line_height,
                left,
                wrap,
                line_height,
                lines: Vec::new(),
                marker,
                bars,
                picture: None,
                align: block.align,
            };
            if let Kind::Image(image) = &block.kind {
                let align = block.align;
                // The size the message gives it, else the picture's own, never wider than
                // the column; a missing side keeps the proportions.
                let natural = picture_cached(s, image).map(|p| (p.width as f32, p.height as f32));
                let (nw, nh) = natural.unwrap_or((240., 144.));
                let (mut w, mut h) = match (image.width, image.height) {
                    _ if image.full => {
                        let w = f32::from(wrap).max(40.);
                        (w, w * nh / nw)
                    }
                    (Some(w), Some(h)) => (w as f32, h as f32),
                    (Some(w), None) => (w as f32, w as f32 * nh / nw),
                    (None, Some(h)) => (h as f32 * nw / nh, h as f32),
                    (None, None) => (nw, nh),
                };
                let room = f32::from(wrap).max(40.);
                if w > room {
                    h *= room / w;
                    w = room;
                }
                let (w, h) = match s.resize {
                    Some(r) if r.block == index => r.now,
                    _ => (w.max(16.), h.max(16.)),
                };
                item.height = px(h);
                let x = match align {
                    Align::Center => left + (wrap - px(w)).max(px(0.)) / 2.,
                    Align::End => left + (wrap - px(w)).max(px(0.)),
                    _ => left,
                };
                item.picture = Some(Bounds::new(point(x, y), size(px(w), px(h))));
            } else {
                let color = match block.kind {
                    Kind::Quote(_) => theme.dim,
                    _ if block.sig => theme.dim,
                    _ => theme.text,
                };
                let runs = self.runs(s, index, block, &base, bold, color);
                let mut base_run_font = base.clone();
                if matches!(block.kind, Kind::Pre) {
                    base_run_font.family = SharedString::from("Geist Mono");
                }
                let runs = if matches!(block.kind, Kind::Pre) {
                    runs.into_iter()
                        .map(|mut r| {
                            r.font.family = base_run_font.family.clone();
                            r
                        })
                        .collect()
                } else {
                    runs
                };
                let shaped = window
                    .text_system()
                    .shape_text(
                        SharedString::from(block.text.clone()),
                        px(font_px),
                        &runs,
                        Some(wrap),
                        None,
                    )
                    .map(|l| l.into_iter().collect::<Vec<_>>())
                    .unwrap_or_default();
                let mut start = 0;
                let mut total = px(0.);
                for line in shaped {
                    let len = line.len();
                    total += line.size(line_height).height;
                    item.lines.push((start, line));
                    start += len + 1;
                }
                item.height = total.max(line_height);
            }
            if block.beside && matches!(block.kind, Kind::Image(_)) {
                // The text that follows starts at the picture's top.
                let width = item.picture.map_or(px(0.), |p| p.size.width);
                beside = Some((width + px(16.), y + item.height));
            } else {
                y += item.height;
            }
            if matches!(block.kind, Kind::Item { .. }) && !next_item {
                y += px(4.);
            }
            blocks.push(item);
        }
        if let Some((_, bottom)) = beside {
            y = y.max(bottom);
        }
        // The signature's box, or the row that adds one.
        let mut signature: Option<Bounds<Pixels>> = None;
        for (item, block) in blocks.iter().zip(&s.ed.doc.blocks) {
            if block.sig {
                let b = Bounds::new(
                    point(text_left, item.top),
                    size(text_right - text_left, item.height),
                );
                signature = Some(match signature {
                    Some(first) => Bounds::new(
                        first.origin,
                        size(first.size.width, b.bottom() - first.origin.y),
                    ),
                    None => b,
                });
            }
        }
        let add_row = if signature.is_none() && s.sig_known {
            y += px(14.);
            let b = Bounds::new(point(text_left, y), size(px(150.), px(24.)));
            y += px(24.);
            Some(b)
        } else {
            None
        };
        // The quoted message: a row with its button, then the page.
        let (mut quote_toggle, mut quote_bar, mut quote) = (None, None, None);
        let mut quote_folded = None;
        if !s.quote_html.is_empty() {
            y += px(20.);
            quote_toggle = Some(Bounds::new(point(text_left, y), size(px(34.), px(22.))));
            quote_bar = Some(Bounds::new(
                point(text_left + px(42.), y),
                size(px(100.), px(22.)),
            ));
            y += px(26.);
            let height = px(s.quote.as_ref().map_or(0., Quote::height));
            let page = Bounds::new(point(text_left, y), size(text_right - text_left, height));
            if s.quote_open {
                quote = Some(page);
                y += height;
            } else {
                quote_folded = Some(page);
            }
        }
        y += px(28.);
        s.layout = Layout {
            blocks,
            height: y,
            width,
            signature,
            add_row,
            quote_toggle,
            quote_bar,
            quote,
            quote_folded,
        };
    }

    fn paint(
        self: &Rc<Self>,
        hitbox: Option<Hitbox>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.app.borrow().is_none() {
            self.app.replace(Some(cx.to_async()));
        }
        self.focus.replace(Some(focus.clone()));
        self.take_keys(cx);
        let (visible, placed) = {
            let s = self.state.borrow();
            (s.visible, s.placed)
        };
        let (Some(hitbox), Some(placed), true) = (hitbox, placed, visible) else {
            return;
        };
        let focused = focus.is_focused(window);
        self.front.set(crate::input::window_in_front(window, cx));
        self.drawn_in.set(Some(window.current_view()));
        // Debug builds: lines in the file NIMBRA_EDITOR_SCRIPT names are run once (`exec
        // <command>`, `hit <n>` for the n-th place a click would land, `type <text>`), for
        // tests where no pointer reaches the window.
        #[cfg(debug_assertions)]
        if let Some(path) = std::env::var_os("NIMBRA_EDITOR_SCRIPT")
            && let Ok(script) = std::fs::read_to_string(&path)
        {
            let _ = std::fs::remove_file(&path);
            for line in script.lines() {
                let mut s = self.state.borrow_mut();
                if let Some(command) = line.strip_prefix("exec ") {
                    self.exec_in(&mut s, command);
                } else if let Some(n) = line.strip_prefix("hit ") {
                    let action = n
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .and_then(|n| self.hits.borrow().get(n).map(|(_, a)| a.clone()));
                    if let Some(action) = action {
                        self.act(&mut s, action);
                    }
                } else if let Some(html) = line.strip_prefix("sig ") {
                    self.put_signature(&mut s, html, "Work", false);
                } else if let Some(path) = line.strip_prefix("image ") {
                    use base64::Engine as _;
                    if let Ok(bytes) = std::fs::read(path.trim()) {
                        let uri = format!(
                            "data:image/png;base64,{}",
                            base64::engine::general_purpose::STANDARD.encode(bytes)
                        );
                        put_image(&mut s, "t1", &uri);
                        let block = Block::new(Kind::Image(Image {
                            id: Some("t1".into()),
                            ..Image::default()
                        }));
                        s.ed.insert_blocks(vec![block]);
                        self.changed(&mut s, true);
                    }
                } else if let Some(dy) = line.strip_prefix("scroll ") {
                    s.scroll = px(dy.trim().parse().unwrap_or(0.));
                } else if let Some(text) = line.strip_prefix("type ") {
                    s.ed.insert_text(text);
                    self.changed(&mut s, true);
                }
            }
            window.refresh();
        }
        let first = {
            let mut s = self.state.borrow_mut();
            if s.want_focus {
                s.want_focus = false;
                if s.body_caret.is_none() {
                    s.keep_body_caret();
                }
                window.focus(focus, cx);
            }
            let width = placed.size.width;
            // Another theme: the quote is made again for it.
            if s.quote.is_some() && s.quote_look != quote_look(&s.theme) {
                s.quote = None;
                s.quote_hit = None;
            }
            if s.quote.is_none() && !s.quote_html.is_empty() && !s.quote_gone {
                let handle = self.window;
                s.quote_look = quote_look(&s.theme);
                let (dark, surface) = s.quote_look;
                s.quote = Quote::new(
                    window,
                    cx,
                    &s.quote_html,
                    dark,
                    s.quote_darken,
                    surface,
                    move |cx| {
                        let _ = handle.update(cx, |_, w, _| w.refresh());
                    },
                );
                // Not tried again where no view can be made.
                if s.quote.is_none() {
                    s.quote_gone = true;
                }
            }
            if let Some(quote) = &s.quote {
                quote.set_zoom(s.theme.zoom);
            }
            // The dictionary is read in the background: one frame when it is there.
            if spelling::state() == spelling::State::Loading && !s.dictionary_awaited {
                s.dictionary_awaited = true;
                let (send, read) = futures::channel::oneshot::channel::<()>();
                spelling::when_read(move || {
                    let _ = send.send(());
                });
                window
                    .spawn(cx, async move |cx| {
                        if read.await.is_ok() {
                            cx.update(|window, _| window.refresh()).ok();
                        }
                    })
                    .detach();
            }
            let began = Instant::now();
            let key = LayoutKey {
                revision: s.ed.revision,
                width,
                scale: window.scale_factor(),
                rem: window.rem_size(),
                theme: s.theme.clone(),
                marked: s.marked.clone(),
                resize: s.resize.as_ref().map(|r| (r.block, r.now)),
                quote: (
                    s.quote_open,
                    s.quote.as_ref().map_or(0, |q| q.height().to_bits()),
                ),
                dictionary: match spelling::state() {
                    spelling::State::Loading => 0,
                    spelling::State::Missing => 1,
                    spelling::State::Ready => 2,
                },
                typing: typing_at(&s.ed),
                flags: (s.ed.read_only, s.source.is_some(), s.sig_known),
                pictures: (s.images_changed, s.pictures.len()),
            };
            let fresh = s.layout_key.as_ref() == Some(&key);
            if !fresh {
                self.request_pictures(&mut s, cx);
                self.build_layout(&mut s, width, window);
                s.layout_key = Some(key);
            }
            if !fresh && super::debugging() {
                self.trace(format_args!(
                    "layout of {} blocks took {:?}",
                    s.ed.doc.blocks.len(),
                    began.elapsed()
                ));
            }
            // The quote's pointer area is made from the last layout: it needs one more frame
            // where the quote has just come or gone.
            let laid = s.layout.quote.is_some();
            if std::mem::replace(&mut s.quote_laid, laid) != laid {
                window.request_animation_frame();
            }
            // Keep the cursor in view after what moved it.
            let viewport = placed.size.height;
            let max_scroll = (s.layout.height - viewport).max(px(0.));
            if s.reveal {
                s.reveal = false;
                if let Some((at, height)) = s.layout.caret(s.ed.sel.head) {
                    let margin = px(8.);
                    if at.y - margin < s.scroll {
                        s.scroll = at.y - margin;
                    } else if at.y + height + margin > s.scroll + viewport {
                        s.scroll = at.y + height + margin - viewport;
                    }
                }
            }
            s.scroll = s.scroll.clamp(px(0.), max_scroll);
            !std::mem::replace(&mut s.painted, true)
        };
        // An arrow over a menu or the link bar, the text cursor elsewhere.
        // The topmost menu item or button under the pointer, if any.
        let over_hit = {
            let at = window.mouse_position();
            self.hits
                .borrow()
                .iter()
                .rev()
                .find(|(b, _)| b.contains(&at))
                .map(|(_, a)| !matches!(a, Action::Keep))
        };
        let on_handle = {
            let s = self.state.borrow();
            let at = window.mouse_position();
            let origin = placed.origin - point(px(0.), s.scroll);
            match s.resize {
                Some(r) => Some(resize_cursor(r.sx, r.sy)),
                // Nothing to resize in a preview, or under a menu.
                None if s.ed.read_only || over_hit.is_some() => None,
                None => s.layout.blocks.iter().find_map(|b| {
                    let p = b.picture?;
                    let p = Bounds::new(origin + p.origin, p.size);
                    handles(p)
                        .iter()
                        .find(|(h, ..)| h.contains(&at))
                        .map(|(_, sx, sy)| resize_cursor(*sx, *sy))
                }),
            }
        };
        let on_picture = {
            let s = self.state.borrow();
            let at = window.mouse_position();
            let origin = placed.origin - point(px(0.), s.scroll);
            if s.moving.is_some() {
                // Held from the press to the release, wherever the pointer goes.
                Some(CursorStyle::ClosedHand)
            } else {
                (!s.ed.read_only && over_hit.is_none())
                    .then(|| {
                        s.layout.blocks.iter().any(|b| {
                            b.picture.is_some_and(|p| {
                                Bounds::new(origin + p.origin, p.size).contains(&at)
                            })
                        })
                    })
                    .filter(|on| *on)
                    .map(|_| CursorStyle::OpenHand)
            }
        };
        let style = if let Some(style) = on_handle {
            style
        } else if let Some(style) = on_picture {
            style
        } else if let Some(clickable) = over_hit {
            if clickable {
                CursorStyle::PointingHand
            } else {
                CursorStyle::Arrow
            }
        } else {
            CursorStyle::IBeam
        };
        let dragging = {
            let s = self.state.borrow();
            s.moving.is_some() || s.resize.is_some()
        };
        if dragging {
            // A picture held keeps its cursor outside the editor too, until the release.
            window.set_window_cursor_style(style);
        } else {
            window.set_cursor_style(style, &hitbox);
        }
        window.handle_input(focus, Input(self.clone()), cx);
        self.listen(hitbox, window);
        {
            let s = self.state.borrow();
            self.draw(&s, placed, focused, window, cx);
            self.draw_quote(&s, placed, window, cx);
            self.draw_popups(&s, placed, focused, window, cx);
        }
        if first {
            self.send(EditorEvent::Painted);
        }
        // In the background or out of sight there is no caret, so no blink: the window's
        // activation draws it again, which starts one.
        if focused && self.front.get() && !self.blinking.replace(true) {
            self.blink(cx);
        }
    }

    fn blink(self: &Rc<Self>, cx: &mut App) {
        let me = Rc::downgrade(self);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(BLINK).await;
                let Some(shared) = me.upgrade() else {
                    return;
                };
                let alive = cx.update(|app| {
                    let shown = shared.focus.borrow().as_ref().is_some_and(|f| {
                        shared
                            .window
                            .update(app, |_, w, app| {
                                f.is_focused(w) && crate::input::window_in_front(w, app)
                            })
                            .unwrap_or(false)
                    });
                    if !shown {
                        shared.blinking.set(false);
                    } else if let Some(view) = shared.drawn_in.get() {
                        app.notify(view);
                    } else {
                        let _ = shared.window.update(app, |_, w, _| w.refresh());
                    }
                    shown
                });
                if !alive {
                    return;
                }
            }
        })
        .detach();
    }

    /// The quoted message's page, where its box is, cut to the editor.
    fn draw_quote(&self, s: &State, placed: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let (Some(q), Some(b)) = (&s.quote, s.layout.quote) else {
            // Folded: its page is not shown, but it is drawn off screen all the same, so it is
            // there when unfolded.
            if let (Some(q), Some(b)) = (&s.quote, s.layout.quote_folded) {
                q.warm(
                    Bounds::new(placed.origin + b.origin, b.size),
                    window.scale_factor(),
                );
            } else if let Some(q) = &s.quote {
                q.hide();
            }
            return;
        };
        let full = Bounds::new(placed.origin + b.origin - point(px(0.), s.scroll), b.size);
        q.paint(
            full,
            full.intersect(&placed),
            s.quote_hit.clone(),
            window,
            cx,
        );
    }

    fn draw(
        &self,
        s: &State,
        placed: Bounds<Pixels>,
        focused: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = &s.theme;
        window.with_content_mask(Some(ContentMask { bounds: placed }), |window| {
            window.paint_quad(fill(placed, theme.bg));
            let origin = placed.origin - point(px(0.), s.scroll);
            let (sel_start, sel_end) = s.ed.sel.ordered();
            let selection_color = theme.accent.opacity(0.35);
            let body = s.ed.boundary();
            let empty = body == 1
                && s.ed.doc.blocks[0].text.is_empty()
                && !matches!(s.ed.doc.blocks[0].kind, Kind::Image(_) | Kind::Item { .. });
            for (index, block) in s.layout.blocks.iter().enumerate() {
                let top = origin.y + block.top;
                if top > placed.bottom() || top + block.height < placed.top() {
                    continue;
                }
                let doc_block = &s.ed.doc.blocks[index];
                // Quote bars.
                for bar in &block.bars {
                    window.paint_quad(fill(
                        Bounds::new(point(origin.x + *bar, top), size(px(2.), block.height)),
                        theme.line,
                    ));
                }
                if let Some(marker) = &block.marker {
                    let run = TextRun {
                        len: marker.len(),
                        font: window.text_style().font(),
                        color: theme.dim,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped = window.text_system().shape_line(
                        SharedString::from(marker.clone()),
                        px(BASE * theme.zoom),
                        &[run],
                        None,
                    );
                    // Beside the first row's text, wherever alignment puts it.
                    let shift = block
                        .lines
                        .first()
                        .map_or(px(0.), |(_, line)| block.row_offset(line, 0));
                    let _ = shaped.paint(
                        point(origin.x + block.left + shift - px(8.) - shaped.width, top),
                        block.line_height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }
                if let Some(picture) = block.picture {
                    let b = Bounds::new(origin + picture.origin, picture.size);
                    let shown = match &doc_block.kind {
                        Kind::Image(image) => picture_cached(s, image),
                        _ => None,
                    };
                    match shown {
                        Some(shown) => {
                            let _ = window.paint_image(
                                b,
                                b,
                                gpui::Corners::all(px(3.)),
                                shown.data,
                                0,
                                false,
                            );
                        }
                        None => window.paint_quad(fill(b, theme.line.opacity(0.3))),
                    }
                    // Chosen: the caret is on it, or it is within the selection.
                    let chosen = index >= sel_start.block && index <= sel_end.block;
                    if chosen {
                        window.paint_quad(
                            gpui::outline(b, theme.accent, gpui::BorderStyle::Solid)
                                .corner_radii(px(3.)),
                        );
                    }
                    // Its corners take a drag, once it is chosen or the pointer is on it.
                    let near = b.dilate(px(HANDLE / 2.)).contains(&window.mouse_position());
                    if !s.ed.read_only
                        && (chosen || near || s.resize.is_some_and(|r| r.block == index))
                    {
                        for (h, ..) in handles(b) {
                            window.paint_quad(fill(h, theme.bg));
                            window.paint_quad(
                                gpui::outline(h, theme.accent, gpui::BorderStyle::Solid)
                                    .corner_radii(px(2.)),
                            );
                        }
                    }
                    continue;
                }
                // Highlights first, then the selection over them, then the text.
                let mut line_top = px(0.);
                for (_, line) in &block.lines {
                    let at = point(origin.x + block.left, top + line_top);
                    let (align, room) = block.paint_align(at);
                    let _ = line.paint_background(at, block.line_height, align, room, window, cx);
                    line_top += line.size(block.line_height).height;
                }
                // Selection.
                if sel_start != sel_end && index >= sel_start.block && index <= sel_end.block {
                    let highlights: Vec<(Range<usize>, [u8; 4])> = doc_block
                        .segments()
                        .into_iter()
                        .filter_map(|(r, m)| m.highlight.map(|h| (r, h)))
                        .collect();
                    let from = if index == sel_start.block {
                        sel_start.offset
                    } else {
                        0
                    };
                    let to = if index == sel_end.block {
                        sel_end.offset
                    } else {
                        doc_block.text.len()
                    };
                    let mut line_top = px(0.);
                    for (start, line) in &block.lines {
                        let local_from = from.saturating_sub(*start).min(line.len());
                        let local_to = to.saturating_sub(*start).min(line.len());
                        let covers_end = index < sel_end.block && to >= start + line.len();
                        for (r, range) in rows(line).into_iter().enumerate() {
                            let a = local_from.max(range.start);
                            let b = local_to.min(range.end);
                            let last_row = range.end == line.len();
                            if a > b || (a == b && !(covers_end && last_row)) {
                                continue;
                            }
                            if from > start + range.end {
                                continue;
                            }
                            let x_of = |i: usize| {
                                if i <= range.start {
                                    px(0.)
                                } else {
                                    line.position_for_index(i, block.line_height)
                                        .map_or(px(0.), |p| p.x)
                                }
                            };
                            let mut right = x_of(b);
                            if covers_end && last_row {
                                right += px(6.);
                            }
                            let shift = block.row_offset(line, r);
                            let y = top + line_top + block.line_height * r;
                            let left = origin.x + block.left + shift;
                            let piece =
                                |from: Pixels, to: Pixels, color: Hsla, window: &mut Window| {
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(left + from, y),
                                            size((to - from).max(px(0.)), block.line_height),
                                        ),
                                        color,
                                    ))
                                };
                            // Over a highlight, a grey that stands out from its colour (the
                            // accent's tint would vanish in it); elsewhere the accent.
                            let mut x = x_of(a);
                            for (range, colour) in &highlights {
                                let ha = range.start.saturating_sub(*start).max(a);
                                let hb = range.end.saturating_sub(*start).min(b);
                                if range.end <= *start || ha >= hb {
                                    continue;
                                }
                                piece(x, x_of(ha), selection_color, window);
                                piece(x_of(ha), x_of(hb), selection_over(*colour), window);
                                x = x_of(hb);
                            }
                            piece(x, right, selection_color, window);
                        }
                        line_top += line.size(block.line_height).height;
                    }
                }
                let mut line_top = px(0.);
                for (_, line) in &block.lines {
                    let at = point(origin.x + block.left, top + line_top);
                    let (align, room) = block.paint_align(at);
                    let _ = line.paint(at, block.line_height, align, room, window, cx);
                    line_top += line.size(block.line_height).height;
                }
            }
            if empty && !s.placeholder.is_empty() {
                let style = window.text_style();
                let run = TextRun {
                    len: s.placeholder.len(),
                    font: style.font(),
                    color: theme.dim,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window.text_system().shape_line(
                    SharedString::from(s.placeholder.clone()),
                    px(BASE * theme.zoom),
                    &[run],
                    None,
                );
                if let Some(first) = s.layout.blocks.first() {
                    let _ = shaped.paint(
                        point(origin.x + first.left, origin.y + first.top),
                        first.line_height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }
            }
            // The caret.
            let blink_on = (s.activity.elapsed().as_millis() / BLINK.as_millis()).is_multiple_of(2);
            if focused
                && self.front.get()
                && s.ed.sel.is_caret()
                && blink_on
                && let Some((at, height)) = s.layout.caret(s.ed.sel.head)
            {
                window.paint_quad(fill(
                    Bounds::new(origin + at, size(px(2.), height)),
                    theme.accent,
                ));
            }
            // Where a picture being moved would land.
            if let Some(Moving { to: Some(to), .. }) = s.moving
                && let Some((at, height)) = s.layout.caret(to)
            {
                window.paint_quad(fill(
                    Bounds::new(origin + at - point(px(1.), px(0.)), size(px(3.), height)),
                    theme.accent,
                ));
            }
        });
    }

    /// The keys, before the app's shortcuts see them, while the editor has the keyboard.
    fn take_keys(self: &Rc<Self>, cx: &mut App) {
        if self.keys.borrow().is_some() {
            return;
        }
        let me = Rc::downgrade(self);
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(shared) = me.upgrade() else {
                return;
            };
            let has_keys = shared
                .focus
                .borrow()
                .as_ref()
                .is_some_and(|f| f.is_focused(window));
            if !has_keys {
                return;
            }
            // An open menu's, which hears it even so. Left to the window, a letter would run
            // a shortcut (A: Reply all).
            if menu::menu_has_keys(window, cx) {
                cx.stop_propagation();
                return;
            }
            // Quit and Settings mean nothing in text: the app runs them.
            if menu::is_apps(&event.keystroke, cx) {
                return;
            }
            let mut s = shared.state.borrow_mut();
            shared.trace(format_args!(
                "key {:?} shift {} marked {}",
                event.keystroke,
                window.modifiers().shift,
                s.marked.is_some()
            ));
            if !s.visible || s.marked.is_some() {
                return;
            }
            let Some(keystroke) = as_read(&event.keystroke) else {
                return;
            };
            if shared.key(&mut s, &keystroke, window.modifiers().shift, cx) {
                cx.stop_propagation();
                drop(s);
                shared.redraw(window, cx);
            }
        });
        self.keys.replace(Some(keys));
    }

    fn listen(self: &Rc<Self>, hitbox: Hitbox, window: &mut Window) {
        let me = self.clone();
        let over = hitbox.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble
                && event.button == MouseButton::Right
                && over.is_hovered(window)
            {
                if let Some(focus) = me.focus.borrow().as_ref() {
                    window.focus(focus, cx);
                }
                me.context_menu(event.position, cx);
                me.redraw(window, cx);
                cx.stop_propagation();
                return;
            }
            if phase != DispatchPhase::Bubble
                || event.button != MouseButton::Left
                || !over.is_hovered(window)
            {
                return;
            }
            if let Some(focus) = me.focus.borrow().as_ref() {
                if !focus.is_focused(window) {
                    me.send(EditorEvent::Focused);
                }
                window.focus(focus, cx);
            }
            me.mouse_down(&mut me.state.borrow_mut(), event);
            me.redraw(window, cx);
            cx.stop_propagation();
        });
        let me = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let mut s = me.state.borrow_mut();
            if s.selecting && event.pressed_button != Some(MouseButton::Left) {
                // The release was missed.
                s.selecting = false;
            }
            if s.resize.is_some() && event.pressed_button != Some(MouseButton::Left) {
                s.resize = None;
            }
            if s.moving.is_some() && event.pressed_button != Some(MouseButton::Left) {
                s.moving = None;
            }
            if s.selecting || s.resize.is_some() || s.moving.is_some() {
                me.mouse_move(&mut s, event.position);
                me.redraw(window, cx);
            } else if s.popup.is_some()
                || !me.hits.borrow().is_empty()
                || s.layout.blocks.iter().any(|b| b.picture.is_some())
            {
                // Menu items light up under the pointer.
                me.redraw(window, cx);
            }
        });
        let me = self.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                me.trace(format_args!("up"));
                let mut s = me.state.borrow_mut();
                s.selecting = false;
                Self::drop_stale_drags(&mut s);
                if let Some(r) = s.resize.take() {
                    s.ed.set_image_size(r.block, r.now.0.round() as u32, r.now.1.round() as u32);
                    me.changed(&mut s, true);
                    s.reveal = false;
                    me.redraw(window, cx);
                }
                if let Some(m) = s.moving.take() {
                    if let Some(to) = m.to
                        && s.ed.move_picture(m.block, to)
                    {
                        me.changed(&mut s, true);
                    }
                    me.redraw(window, cx);
                }
                if s.pressed.take().is_some() {
                    me.redraw(window, cx);
                }
            }
        });
        let (me, over) = (self.clone(), hitbox);
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            // Over the quoted message too: it gives up and down to the text.
            let over_quote = me
                .state
                .borrow()
                .quote_hit
                .as_ref()
                .is_some_and(|hit| hit.is_hovered(window));
            if phase != DispatchPhase::Bubble || !(over.should_handle_scroll(window) || over_quote)
            {
                return;
            }
            let dy = match event.delta {
                ScrollDelta::Pixels(d) => d.y,
                ScrollDelta::Lines(d) => px(d.y * 40.),
            };
            // A sideways scroll is the quote's, a wide table in it (not the editor's).
            let dx = match event.delta {
                ScrollDelta::Pixels(d) => d.x,
                ScrollDelta::Lines(d) => px(d.x * 40.),
            };
            if dx.abs() > dy.abs() {
                return;
            }
            let mut s = me.state.borrow_mut();
            let viewport = s.placed.map_or(px(0.), |b| b.size.height);
            let max = (s.layout.height - viewport).max(px(0.));
            let wanted = s.scroll - dy;
            if wanted < px(0.) && s.scroll <= px(0.) || wanted > max && s.scroll >= max {
                // No room to scroll: what holds the editor does.
                // Settings scrolls its page by the event; left to go on, the turn would
                // scroll it twice.
                me.send(EditorEvent::Overscroll(f32::from(-dy)));
                if s.tab_leaves {
                    cx.stop_propagation();
                }
                return;
            }
            s.scroll = wanted.clamp(px(0.), max);
            me.redraw(window, cx);
            cx.stop_propagation();
        });
    }
}

// --- Popups: menus and the link bars ---------------------------------------------------

fn shape(
    window: &mut Window,
    text: &str,
    size_px: f32,
    color: Hsla,
    font: Font,
) -> gpui::ShapedLine {
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().shape_line(
        SharedString::from(text.to_string()),
        px(size_px),
        &[run],
        None,
    )
}

impl Shared {
    fn act(&self, s: &mut State, action: Action) {
        let keep = matches!(
            action,
            Action::Keep
                | Action::LinkChange
                | Action::Signatures { .. }
                | Action::RemoveQuote
                | Action::ToggleQuote
                | Action::PictureAlt
        );
        match action {
            Action::Font(family) => s.ed.each_block(&|b| b.family = Some(family)),
            Action::Size(size) => s.ed.each_block(&|b| b.size = size),
            Action::Align(align) => s.ed.each_block(&|b| b.align = align),
            Action::Text(color) => s.ed.mark(&|m| m.color = color),
            Action::Highlight(color) => s.ed.mark(&|m| m.highlight = color),
            Action::LinkGo(url) => self.send(EditorEvent::OpenLink(url)),
            Action::LinkRemove => s.ed.set_link(None),
            Action::LinkChange => {
                let text = s.link_here().unwrap_or_default();
                let cursor = text.len();
                s.popup = Some(Popup::Link {
                    text,
                    cursor,
                    alt: None,
                    all: false,
                    composing: None,
                });
            }
            Action::Keep => {}
            Action::ToggleQuote => s.quote_open = !s.quote_open,
            Action::PictureSize(size) => self.size_picture(s, size),
            Action::PictureBeside => {
                if let Some(block) = self.picture(s) {
                    s.ed.update_picture(block, |b| b.beside = !b.beside);
                }
            }
            Action::PictureAlt => {
                if let Some(block) = self.picture(s) {
                    let text = match &s.ed.doc.blocks[block].kind {
                        Kind::Image(image) => image.alt.clone(),
                        _ => String::new(),
                    };
                    let cursor = text.len();
                    s.popup = Some(Popup::Link {
                        text,
                        cursor,
                        alt: Some(block),
                        all: false,
                        composing: None,
                    });
                }
            }
            Action::PictureRemove => {
                if self.picture(s).is_some() {
                    s.ed.backspace();
                }
            }
            Action::RemoveQuote => {
                s.quote = None;
                s.quote_hit = None;
                s.quote_html.clear();
                s.quote_gone = true;
                self.send(EditorEvent::Quoted {
                    session: s.session,
                    html: String::new(),
                    text: String::new(),
                });
            }
            Action::Signatures { at } => {
                s.popup = None;
                self.send(EditorEvent::SignatureMenu {
                    session: s.session,
                    at,
                });
            }
        }
        if !keep {
            s.popup = None;
            self.changed(s, true);
        }
    }

    /// Shows `html` as the message's signature.
    fn put_signature(&self, s: &mut State, html: &str, name: &str, edited: bool) {
        s.show_signature(html);
        s.sig_name = name.to_string();
        s.sig_edited = edited;
        s.sig_known = true;
        s.sig_html = html::emit(&s.ed.doc.blocks[s.ed.boundary()..], false);
        self.selection_changed(s);
    }

    #[allow(clippy::too_many_arguments)]
    /// The quoted message's button.
    fn draw_quote_bar(
        &self,
        s: &State,
        placed: Bounds<Pixels>,
        mouse: Point<Pixels>,
        base: &Font,
        hits: &mut Vec<(Bounds<Pixels>, Action)>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = &s.theme;
        let origin = placed.origin - point(px(0.), s.scroll);
        if let (Some(toggle), Some(_)) = (
            s.layout.quote_toggle,
            s.quote.as_ref().filter(|q| !q.failed()),
        ) {
            let toggle = Bounds::new(origin + toggle.origin, toggle.size);
            let hot = toggle.contains(&mouse);
            let held = s.pressed.as_ref().is_some_and(|(b, _)| *b == toggle);
            let on = if hot || held || s.quote_open {
                theme.text
            } else {
                theme.dim
            };
            if hot || held {
                window.paint_quad(
                    fill(toggle, theme.text.opacity(if held { 0.14 } else { 0.07 }))
                        .corner_radii(px(6.)),
                );
            }
            window.paint_quad(
                gpui::outline(toggle, theme.line, gpui::BorderStyle::Solid).corner_radii(px(6.)),
            );
            let line = shape(window, "•••", 12., on, base.clone());
            let _ = line.paint(
                point(toggle.left() + px(7.), toggle.top() + px(3.)),
                px(16.),
                TextAlign::Left,
                None,
                window,
                cx,
            );
            hits.push((toggle, Action::ToggleQuote));
        }
        if let Some(bar) = s.layout.quote_bar {
            let bar = Bounds::new(origin + bar.origin, bar.size);
            let hot = bar.contains(&mouse);
            let color = if hot { theme.text } else { theme.dim };
            let label = crate::i18n::lookup("compose-editor-quote-remove", None).to_string();
            let line = shape(window, &label, 12., color, base.clone());
            let _ = line.paint(
                point(bar.left(), bar.top() + px(3.)),
                px(16.),
                TextAlign::Left,
                None,
                window,
                cx,
            );
            if s.quote.as_ref().is_none_or(Quote::failed) {
                let warning = crate::i18n::lookup("compose-editor-quote-failed", None);
                let line = shape(window, &warning, 12., theme.text, base.clone());
                let _ = line.paint(
                    point(bar.right() + px(6.), bar.top() + px(3.)),
                    px(16.),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            hits.push((bar, Action::RemoveQuote));
        }
    }

    /// The signature's chip (on hover, or with the caret in it), or the row that adds a
    /// signature when the message has none.
    #[allow(clippy::too_many_arguments)]
    fn draw_signature_controls(
        &self,
        s: &State,
        placed: Bounds<Pixels>,
        focused: bool,
        mouse: Point<Pixels>,
        base: &Font,
        hits: &mut Vec<(Bounds<Pixels>, Action)>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !s.sig_known {
            return;
        }
        let theme = &s.theme;
        let origin = placed.origin - point(px(0.), s.scroll);
        let view_at = |b: Bounds<Pixels>| {
            (
                f32::from(b.left() - placed.left()),
                f32::from(b.bottom() - placed.top()),
            )
        };
        let chevron = |window: &mut Window, cx: &mut App, at: Point<Pixels>, color: Hsla| {
            let line = shape(window, "⌄", 13., color, base.clone());
            let _ = line.paint(at, px(14.), TextAlign::Left, None, window, cx);
        };
        if let Some(region) = s.layout.signature {
            let region = Bounds::new(origin + region.origin, region.size);
            let (start, end) = s.ed.sel.ordered();
            let inside =
                focused && s.ed.doc.blocks[start.block].sig && s.ed.doc.blocks[end.block].sig;
            if !(region.contains(&mouse) || inside) {
                return;
            }
            let name = if s.sig_name.is_empty() {
                crate::i18n::lookup("compose-editor-signature-tip", None).to_string()
            } else {
                s.sig_name.clone()
            };
            let name: String = if name.chars().count() > 26 {
                name.chars().take(25).collect::<String>() + "…"
            } else {
                name
            };
            let label = shape(window, &name, 12., theme.dim, base.clone());
            let edited = s
                .sig_edited
                .then(|| crate::i18n::lookup("compose-editor-signature-edited", None).to_string())
                .map(|t| shape(window, &t, 12., theme.dim.opacity(0.75), base.clone()));
            let width = label.width
                + edited.as_ref().map_or(px(0.), |e| e.width + px(6.))
                + px(8. + 6. + 14.);
            let chip = Bounds::new(
                point(region.right() - width - px(6.), region.top() + px(2.)),
                size(width, px(22.)),
            );
            let hot = chip.contains(&mouse);
            window.paint_quad(
                fill(chip, theme.bg)
                    .corner_radii(px(6.))
                    .border_widths(px(1.))
                    .border_color(if hot {
                        theme.text.opacity(0.28)
                    } else {
                        theme.line
                    }),
            );
            let mut x = chip.left() + px(8.);
            let _ = label.paint(
                point(x, chip.top() + px(3.)),
                px(16.),
                TextAlign::Left,
                None,
                window,
                cx,
            );
            x += label.width + px(6.);
            if let Some(edited) = edited {
                let w = edited.width;
                let _ = edited.paint(
                    point(x, chip.top() + px(3.)),
                    px(16.),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                x += w + px(6.);
            }
            chevron(
                window,
                cx,
                point(x, chip.top() + px(1.)),
                if hot { theme.text } else { theme.dim },
            );
            hits.push((chip, Action::Signatures { at: view_at(chip) }));
        } else if let Some(row) = s.layout.add_row {
            let row = Bounds::new(origin + row.origin, row.size);
            let hot = row.contains(&mouse);
            let color = if hot { theme.text } else { theme.dim };
            window.paint_quad(fill(
                Bounds::new(
                    point(row.left(), row.top() + px(12.)),
                    size(px(22.), px(1.)),
                ),
                theme.line,
            ));
            chevron(
                window,
                cx,
                point(row.left() + px(28.), row.top() + px(3.)),
                color,
            );
            let label = crate::i18n::lookup("compose-editor-signature-add", None).to_string();
            let line = shape(window, &label, 12., color, base.clone());
            let _ = line.paint(
                point(row.left() + px(46.), row.top() + px(4.)),
                px(16.),
                TextAlign::Left,
                None,
                window,
                cx,
            );
            hits.push((row, Action::Signatures { at: view_at(row) }));
        }
    }

    /// Keys while a popup is open: whether it took the key, the key is typing for the
    /// text input, or it is a shortcut for the app (Ctrl+W, Ctrl+N …).
    fn popup_key(
        &self,
        s: &mut State,
        k: &gpui::Keystroke,
        shift_held: bool,
        cx: &mut App,
    ) -> PopupKey {
        let c = &s.chords;
        let key = k.key.as_str();
        let ctrl = k.modifiers.control;
        let Some(Popup::Link {
            text,
            cursor,
            alt,
            all,
            composing,
        }) = &mut s.popup
        else {
            // With the keys in it: they go through its items, Return or Space picks.
            if let Some(Popup::Menu {
                kind, at: Some(at), ..
            }) = &mut s.popup
            {
                if ctrl || k.modifiers.alt {
                    return PopupKey::App;
                }
                let (kind, item) = (*kind, *at);
                match key {
                    "enter" | "space" => {
                        if let Some(action) = popup::menu_items(kind).into_iter().nth(item) {
                            self.act(s, action);
                        }
                    }
                    "escape" | "tab" => s.popup = None,
                    _ => *at = popup::menu_step(kind, item, key).unwrap_or(item),
                }
                return PopupKey::Took;
            }
            // A menu goes away at Escape, or at any other key (which then does its work).
            let escape = key == "escape";
            s.popup = None;
            return if escape {
                PopupKey::Took
            } else {
                PopupKey::Typing
            };
        };
        // A key that edits the field or moves in it ends what the input method was
        // composing there: its range would no longer fit the text.
        let typing = !ctrl
            && !k.modifiers.alt
            && !k.modifiers.platform
            && (key.chars().count() == 1 || key == "space");
        if !typing {
            *composing = None;
        }
        // Everything selected: Ctrl+A selects it, and what is typed, deleted or pasted next
        // replaces it.
        if key == "a" && ctrl {
            *all = true;
            return PopupKey::Took;
        }
        if *all {
            match key {
                "backspace" | "delete" => {
                    text.clear();
                    *cursor = 0;
                    *all = false;
                    return PopupKey::Took;
                }
                "left" | "home" => {
                    *cursor = 0;
                    *all = false;
                    return PopupKey::Took;
                }
                "right" | "end" => {
                    *cursor = text.len();
                    *all = false;
                    return PopupKey::Took;
                }
                "v" if ctrl => {
                    text.clear();
                    *cursor = 0;
                    *all = false;
                }
                "insert" if k.modifiers.shift => {
                    text.clear();
                    *cursor = 0;
                    *all = false;
                }
                "c" | "x" if ctrl => {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
                    if key == "x" {
                        text.clear();
                        *cursor = 0;
                        *all = false;
                    }
                    return PopupKey::Took;
                }
                _ => {}
            }
        }
        match key {
            "escape" => s.popup = None,
            "enter" if alt.is_some() => {
                let (block, typed) = (alt.unwrap_or(0), text.trim().to_string());
                s.popup = None;
                s.ed.update_picture(block, |b| {
                    if let Kind::Image(image) = &mut b.kind {
                        image.alt = typed;
                    }
                });
                self.changed(s, true);
            }
            "enter" => {
                let typed = text.clone();
                match popup::link_target(&typed) {
                    Some(target) => {
                        s.popup = None;
                        s.ed.set_link(Some(&target));
                        self.changed(s, true);
                    }
                    None if typed.trim().is_empty() => {
                        s.popup = None;
                        s.ed.set_link(None);
                        self.changed(s, true);
                    }
                    None => {}
                }
            }
            "backspace" if *cursor > 0 => {
                let from = grapheme_before(text, *cursor);
                text.replace_range(from..*cursor, "");
                *cursor = from;
            }
            "delete" if *cursor < text.len() => {
                let to = grapheme_after(text, *cursor);
                text.replace_range(*cursor..to, "");
            }
            "left" => *cursor = grapheme_before(text, *cursor),
            "right" => *cursor = grapheme_after(text, *cursor),
            "home" => *cursor = 0,
            "end" => *cursor = text.len(),
            "v" if ctrl => paste_line(text, cursor, cx),
            "insert" if k.modifiers.shift => paste_line(text, cursor, cx),
            "backspace" | "delete" => {}
            // Typing goes on to the text input. Other keys are the field's own, and none of
            // them reaches the message behind it; a shortcut the field has no use for goes
            // on to the app.
            _ if typing => return PopupKey::Typing,
            // What the message would do with the key (undo, copy, lists, bold …) the field
            // does not: those it keeps from the message.
            "z" | "y" | "c" | "x" | "7" | "&" | "8" | "*" if ctrl => {}
            _ if [&c.bold, &c.italic, &c.underline, &c.link]
                .iter()
                .any(|chords| any_chord(chords, k, shift_held)) => {}
            _ if ctrl || k.modifiers.alt => return PopupKey::App,
            _ => {}
        }
        PopupKey::Took
    }

    /// What is selected or at the caret, for the ticks in the menus.
    fn current(&self, s: &State) -> (Option<Family>, Option<Size>, Align, Marks) {
        let (start, _) = s.ed.sel.ordered();
        let block = &s.ed.doc.blocks[start.block];
        (block.family, block.size, block.align, s.ed.typing_marks())
    }

    fn draw_popups(
        &self,
        s: &State,
        placed: Bounds<Pixels>,
        focused: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut hits: Vec<(Bounds<Pixels>, Action)> = Vec::new();
        let theme = &s.theme;
        let base = window.text_style().font();
        let panel = |window: &mut Window, b: Bounds<Pixels>| {
            window.paint_quad(
                fill(b, theme.bg)
                    .corner_radii(px(10.))
                    .border_widths(px(1.))
                    .border_color(theme.line),
            );
        };
        let hover = |at: Point<Pixels>, b: Bounds<Pixels>| b.contains(&at);
        let mouse = window.mouse_position();
        // Inside the editor only: scrolled out of it, they go with the text.
        window.with_content_mask(Some(ContentMask { bounds: placed }), |window| {
            self.draw_signature_controls(s, placed, focused, mouse, &base, &mut hits, window, cx);
            self.draw_quote_bar(s, placed, mouse, &base, &mut hits, window, cx);
        });
        hits.retain(|(b, _)| placed.intersects(b));
        let (family, size_now, align_now, marks) = self.current(s);
        match &s.popup {
            Some(Popup::Menu { kind, x, at }) => {
                let row = px(30.);
                let width = match kind {
                    MenuKind::Color => px(2. * 152. + 12. + 24.),
                    MenuKind::Align => px(190.),
                    _ => px(210.),
                };
                let rows = match kind {
                    MenuKind::Font => popup::FAMILIES.len(),
                    MenuKind::Size => popup::SIZES.len(),
                    MenuKind::Align => popup::ALIGNS.len(),
                    MenuKind::Color => 0,
                };
                let height = match kind {
                    MenuKind::Color => px(24. + 152. + 12.),
                    _ => row * rows + px(12.),
                };
                let left = (placed.left() + px(*x))
                    .max(placed.left() + px(4.))
                    .min(placed.right() - width - px(4.));
                let b = Bounds::new(point(left, placed.top() + px(4.)), size(width, height));
                panel(window, b);
                hits.push((b, Action::Keep));
                let draw_row = |window: &mut Window,
                                cx: &mut App,
                                hits: &mut Vec<(Bounds<Pixels>, Action)>,
                                i: usize,
                                label: &str,
                                px_size: f32,
                                font: Font,
                                on: bool,
                                action: Action| {
                    let r = Bounds::new(
                        point(b.left() + px(6.), b.top() + px(6.) + row * i),
                        size(width - px(12.), row),
                    );
                    let held = s.pressed.as_ref().is_some_and(|(b, _)| *b == r);
                    if held || hover(mouse, r) || *at == Some(i) {
                        let shade = if held { 0.16 } else { 0.08 };
                        window.paint_quad(fill(r, theme.text.opacity(shade)).corner_radii(px(6.)));
                    }
                    if on {
                        let tick = shape(window, "✓", 13., theme.text, base.clone());
                        let _ = tick.paint(
                            point(r.left() + px(8.), r.top() + px(5.)),
                            px(20.),
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    }
                    let line = shape(window, label, px_size, theme.text, font);
                    let _ = line.paint(
                        point(r.left() + px(30.), r.top() + (row - px(px_size * 1.3)) / 2.),
                        px(px_size * 1.3),
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    hits.push((r, action));
                };
                match kind {
                    MenuKind::Font => {
                        for (i, (fam, key)) in popup::FAMILIES.iter().enumerate() {
                            let label = crate::i18n::lookup(key, None);
                            let font = Self::font_for(&base, &Marks::default(), Some(*fam), false);
                            let on =
                                family == Some(*fam) || (family.is_none() && *fam == Family::Sans);
                            draw_row(
                                window,
                                cx,
                                &mut hits,
                                i,
                                &label,
                                15.,
                                font,
                                on,
                                Action::Font(*fam),
                            );
                        }
                    }
                    MenuKind::Size => {
                        for (i, (sz, key, px_size)) in popup::SIZES.iter().enumerate() {
                            let label = crate::i18n::lookup(key, None);
                            draw_row(
                                window,
                                cx,
                                &mut hits,
                                i,
                                &label,
                                *px_size,
                                base.clone(),
                                size_now == *sz,
                                Action::Size(*sz),
                            );
                        }
                    }
                    MenuKind::Align => {
                        for (i, (al, key)) in popup::ALIGNS.iter().enumerate() {
                            let label = crate::i18n::lookup(key, None);
                            draw_row(
                                window,
                                cx,
                                &mut hits,
                                i,
                                &label,
                                15.,
                                base.clone(),
                                align_now == *al,
                                Action::Align(*al),
                            );
                        }
                    }
                    MenuKind::Color => {
                        for (g, (title, current)) in [
                            ("compose-color-background", marks.highlight),
                            ("compose-color-text", marks.color),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let gx = b.left() + px(12.) + px(164.) * g;
                            let label = crate::i18n::lookup(title, None);
                            let line = shape(window, &label, 12., theme.dim, base.clone());
                            let _ = line.paint(
                                point(gx, b.top() + px(6.)),
                                px(16.),
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            );
                            let reset = Bounds::new(
                                point(gx + px(152. - 18.), b.top() + px(5.)),
                                size(px(18.), px(18.)),
                            );
                            // Where this group's items start among the menu's.
                            let from = g * (popup::COLORS.len() + 1);
                            if *at == Some(from) {
                                window.paint_quad(
                                    fill(reset, theme.text.opacity(0.08)).corner_radii(px(4.)),
                                );
                            }
                            let cross = shape(window, "×", 15., theme.dim, base.clone());
                            let _ = cross.paint(
                                point(reset.left() + px(4.), reset.top()),
                                px(18.),
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            );
                            hits.push((
                                reset,
                                if g == 0 {
                                    Action::Highlight(None)
                                } else {
                                    Action::Text(None)
                                },
                            ));
                            for (i, hex) in popup::COLORS.iter().enumerate() {
                                let rgba = popup::swatch(hex);
                                let sw = Bounds::new(
                                    point(
                                        gx + px(19. * (i % 8) as f32),
                                        b.top() + px(26. + 19. * (i / 8) as f32),
                                    ),
                                    size(px(16.), px(16.)),
                                );
                                // Outlined as chosen as soon as the button goes down.
                                let on_it = *at == Some(from + 1 + i);
                                let chosen = on_it
                                    || at.is_none() && *current == Some(rgba)
                                    || s.pressed.as_ref().is_some_and(|(b, _)| *b == sw);
                                window.paint_quad(
                                    fill(sw, rgba_color(rgba))
                                        .corner_radii(px(3.))
                                        .border_widths(if chosen { px(2.) } else { px(0.5) })
                                        .border_color(if chosen { theme.text } else { theme.line }),
                                );
                                hits.push((
                                    sw,
                                    if g == 0 {
                                        Action::Highlight(Some(rgba))
                                    } else {
                                        Action::Text(Some(rgba))
                                    },
                                ));
                            }
                        }
                    }
                }
            }
            Some(Popup::Link {
                text,
                cursor,
                alt,
                all,
                ..
            }) => {
                let at = (*alt)
                    .and_then(|block| s.layout.blocks.get(block)?.picture)
                    .map(|pic| {
                        point(
                            placed.left() + pic.left(),
                            placed.top() + pic.bottom() - s.scroll + px(6.),
                        )
                    })
                    .or_else(|| {
                        s.layout.caret(s.ed.sel.head).map(|(p, h)| {
                            point(
                                placed.left() + p.x,
                                placed.top() + p.y - s.scroll + h + px(4.),
                            )
                        })
                    })
                    .unwrap_or(point(placed.left() + px(20.), placed.top() + px(40.)));
                let width = px(340.);
                let b = Bounds::new(
                    point(
                        at.x.min(placed.right() - width - px(4.))
                            .max(placed.left() + px(4.)),
                        at.y.min(placed.bottom() - px(40.)),
                    ),
                    size(width, px(36.)),
                );
                panel(window, b);
                hits.push((b, Action::Keep));
                let (shown, color) = if text.is_empty() {
                    (
                        crate::i18n::lookup(
                            if alt.is_some() {
                                "compose-image-alt-placeholder"
                            } else {
                                "compose-editor-link-placeholder"
                            },
                            None,
                        )
                        .to_string(),
                        theme.dim,
                    )
                } else {
                    (text.clone(), theme.text)
                };
                let line = shape(window, &shown, 14., color, base.clone());
                // A long text goes by under the panel's edges, the caret kept in view.
                let inner = Bounds::new(
                    point(b.left() + px(12.), b.top()),
                    size(width - px(24.), b.size.height),
                );
                let caret_x = if text.is_empty() {
                    px(0.)
                } else {
                    let at = (*cursor).min(text.len());
                    shape(window, &text[..at], 14., theme.text, base.clone()).width
                };
                let pan = (caret_x - inner.size.width + px(4.)).max(px(0.));
                let origin = point(inner.left() - pan, b.top() + px(8.));
                let blink_on =
                    (s.activity.elapsed().as_millis() / BLINK.as_millis()).is_multiple_of(2);
                window.with_content_mask(Some(ContentMask { bounds: inner }), |window| {
                    if *all && !text.is_empty() {
                        window.paint_quad(fill(
                            Bounds::new(origin, size(line.width, px(20.))),
                            theme.accent.opacity(0.35),
                        ));
                    }
                    let _ = line.paint(origin, px(20.), TextAlign::Left, None, window, cx);
                    if focused && self.front.get() && blink_on {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(origin.x + caret_x, origin.y),
                                size(px(1.5), px(20.)),
                            ),
                            theme.accent,
                        ));
                    }
                });
            }
            None => {
                // The caret is in a link: where it goes, and Change and Remove.
                let head = s.ed.sel.head;
                let inside = self.link_inside(s).filter(|_| !s.bar_closed);
                if let (true, Some(href), Some((p, h))) = (focused, inside, s.layout.caret(head)) {
                    let go = crate::i18n::lookup("compose-editor-link-go", None).to_string();
                    let change =
                        crate::i18n::lookup("compose-editor-link-change", None).to_string();
                    let remove =
                        crate::i18n::lookup("compose-editor-link-remove", None).to_string();
                    let shown: String = if href.chars().count() > 40 {
                        href.chars().take(40).collect::<String>() + "…"
                    } else {
                        href.clone()
                    };
                    let parts = [
                        (go, theme.dim),
                        (shown, theme.link),
                        ("|".into(), theme.line),
                        (change, theme.text),
                        ("|".into(), theme.line),
                        (remove, theme.text),
                    ]
                    .into_iter()
                    .map(|(t, c)| (shape(window, &t, 13., c, base.clone()), t))
                    .collect::<Vec<_>>();
                    let total: Pixels = parts
                        .iter()
                        .map(|(l, _)| l.width + px(10.))
                        .fold(px(0.), |a, b| a + b)
                        + px(14.);
                    let top = placed.top() + p.y - s.scroll + h + px(4.);
                    let left = (placed.left() + p.x)
                        .min(placed.right() - total - px(4.))
                        .max(placed.left() + px(4.));
                    let b = Bounds::new(
                        point(left, top.min(placed.bottom() - px(32.))),
                        size(total, px(28.)),
                    );
                    panel(window, b);
                    hits.push((b, Action::Keep));
                    let mut x = b.left() + px(12.);
                    // The first label ("Open") is no button.
                    let actions = [
                        None,
                        Some(Action::LinkGo(href.clone())),
                        None,
                        Some(Action::LinkChange),
                        None,
                        Some(Action::LinkRemove),
                    ];
                    for ((line, _), action) in parts.into_iter().zip(actions) {
                        let w = line.width;
                        let _ = line.paint(
                            point(x, b.top() + px(5.)),
                            px(18.),
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                        if let Some(action) = action {
                            hits.push((
                                Bounds::new(
                                    point(x - px(2.), b.top()),
                                    size(w + px(4.), b.size.height),
                                ),
                                action,
                            ));
                        }
                        x += w + px(10.);
                    }
                }
            }
        }
        // A picture that is chosen: its sizes, place, alt text and Remove, under it. Not
        // while it is being moved or resized: the bar would be in the way.
        if s.popup.is_none()
            && focused
            && !s.bar_closed
            && s.resize.is_none()
            && !s.moving.is_some_and(|m| m.dragging)
            && let Some(index) = self.picture(s)
            && let Kind::Image(image) = &s.ed.doc.blocks[index].kind
            && let Some(pic) = s.layout.blocks.get(index).and_then(|b| b.picture)
        {
            let origin = placed.origin - point(px(0.), s.scroll);
            let pic = Bounds::new(origin + pic.origin, pic.size);
            if pic.bottom() > placed.top() && pic.top() < placed.bottom() {
                let (nw, _) = picture_cached(s, image)
                    .map_or((240., 144.), |p| (p.width as f32, p.height as f32));
                let room = s
                    .layout
                    .blocks
                    .get(index)
                    .map_or(nw, |b| f32::from(b.wrap).max(40.));
                let now = f32::from(pic.size.width);
                let is = |size| match popup::picture_width(size, nw, room) {
                    Some(w) => !image.full && (w - now).abs() <= 1.,
                    None => image.full,
                };
                let word = |key: &str| crate::i18n::lookup(key, None).to_string();
                let mut parts: Vec<(String, Option<Action>, Hsla)> = Vec::new();
                let button = |parts: &mut Vec<_>, text: String, action: Action, on: bool| {
                    if !parts.is_empty() {
                        parts.push(("|".into(), None, theme.line));
                    }
                    parts.push((text, Some(action), if on { theme.text } else { theme.link }));
                };
                use popup::PictureSize::{Fit, Full, Original, Small};
                for (size, key) in [
                    (Small, "compose-image-small"),
                    (Fit, "compose-image-fit"),
                    (Original, "compose-image-original"),
                    (Full, "compose-image-full"),
                ] {
                    button(&mut parts, word(key), Action::PictureSize(size), is(size));
                }
                if s.sig_pictures {
                    let key = if s.ed.doc.blocks[index].beside {
                        "compose-image-inline"
                    } else {
                        "compose-image-beside"
                    };
                    button(&mut parts, word(key), Action::PictureBeside, false);
                }
                let key = if !alt_written(&image.alt) {
                    "compose-image-alt"
                } else {
                    "compose-image-alt-edit"
                };
                button(&mut parts, word(key), Action::PictureAlt, false);
                button(
                    &mut parts,
                    word("compose-image-remove"),
                    Action::PictureRemove,
                    false,
                );
                let shaped: Vec<_> = parts
                    .into_iter()
                    .map(|(t, a, c)| (shape(window, &t, 13., c, base.clone()), a))
                    .collect();
                let total: Pixels = shaped
                    .iter()
                    .map(|(l, _)| l.width + px(10.))
                    .fold(px(0.), |a, b| a + b)
                    + px(14.);
                let below = pic.bottom() + px(6.);
                let top = if below + px(28.) <= placed.bottom() {
                    below
                } else {
                    (pic.top() - px(6.) - px(28.)).max(placed.top() + px(4.))
                };
                let left = pic
                    .left()
                    .min(placed.right() - total - px(4.))
                    .max(placed.left() + px(4.));
                let b = Bounds::new(point(left, top), size(total, px(28.)));
                panel(window, b);
                hits.push((b, Action::Keep));
                let mut x = b.left() + px(12.);
                for (line, action) in shaped {
                    let w = line.width;
                    let _ = line.paint(
                        point(x, b.top() + px(5.)),
                        px(18.),
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    if let Some(action) = action {
                        hits.push((
                            Bounds::new(
                                point(x - px(2.), b.top()),
                                size(w + px(4.), b.size.height),
                            ),
                            action,
                        ));
                    }
                    x += w + px(10.);
                }
            }
        }
        self.hits.replace(hits);
    }
}

/// How much `a` stands out from `b`, from 1 (not at all) to 21, as WCAG counts it.
fn contrast(a: Hsla, b: Hsla) -> f32 {
    let light = |color: Hsla| {
        let c = Rgba::from(color);
        let part = |v: f32| {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(c.r) + 0.7152 * part(c.g) + 0.0722 * part(c.b)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Is this alt text something somebody wrote: not empty, and not the file's name, which a
/// picture is given when it is put in.
fn alt_written(alt: &str) -> bool {
    let alt = alt.trim().to_ascii_lowercase();
    let file_name = [
        ".png", ".jpg", ".jpeg", ".gif", ".webp", ".tif", ".tiff", ".heic",
    ]
    .iter()
    .any(|ext| alt.ends_with(ext));
    !alt.is_empty() && !file_name
}

/// What the quote is made for: whether the theme is dark, and the colour the editor is
/// drawn on, which the quote's page is darkened to.
fn quote_look(theme: &Theme) -> (bool, [u8; 3]) {
    let c = gpui::Rgba::from(theme.bg);
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    (theme.bg.l < 0.5, [byte(c.r), byte(c.g), byte(c.b)])
}

/// The first line of the clipboard's text, put in at `cursor`.
fn paste_line(text: &mut String, cursor: &mut usize, cx: &mut App) {
    if let Some(pasted) = cx.read_from_clipboard().and_then(|i| i.text()) {
        let line: String = pasted.lines().next().unwrap_or("").trim().into();
        text.insert_str(*cursor, &line);
        *cursor += line.len();
    }
}

/// The selection over text highlighted in `highlight`: a see-through grey, dark on a light
/// colour and light on a dark one, so it shows in any colour.
fn selection_over(highlight: [u8; 4]) -> Hsla {
    let [r, g, b, _] = highlight.map(|c| f32::from(c) / 255.);
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if luminance > 0.45 {
        Hsla {
            h: 0.,
            s: 0.,
            l: 0.,
            a: 0.3,
        }
    } else {
        Hsla {
            h: 0.,
            s: 0.,
            l: 1.,
            a: 0.4,
        }
    }
}

fn rgba_color(c: [u8; 4]) -> Hsla {
    Rgba {
        r: f32::from(c[0]) / 255.,
        g: f32::from(c[1]) / 255.,
        b: f32::from(c[2]) / 255.,
        a: f32::from(c[3]) / 255.,
    }
    .into()
}

// --- The input method ---------------------------------------------------------------

/// The text the input method sees is the cursor's block: offsets are UTF-16 units in it.
struct Input(Rc<Shared>);

fn utf16_of(text: &str, byte: usize) -> usize {
    text[..byte.min(text.len())].encode_utf16().count()
}

fn byte_of(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (i, c) in text.char_indices() {
        if units >= utf16 {
            return i;
        }
        units += c.len_utf16();
    }
    text.len()
}

impl Shared {
    /// Whether the input method is composing, in the text or in the bar over it.
    fn composing(&self) -> bool {
        let s = self.state.borrow();
        s.marked.is_some()
            || matches!(
                &s.popup,
                Some(Popup::Link {
                    composing: Some(_),
                    ..
                })
            )
    }
}

impl gpui::InputHandler for Input {
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<UTF16Selection> {
        let s = self.0.state.borrow();
        let head = s.ed.sel.head;
        let block = &s.ed.doc.blocks[head.block];
        let (a, b) = s.ed.sel.ordered();
        let (from, to) = if a.block == b.block {
            (a.offset, b.offset)
        } else {
            (head.offset, head.offset)
        };
        Some(UTF16Selection {
            range: utf16_of(&block.text, from)..utf16_of(&block.text, to),
            reversed: s.ed.sel.head < s.ed.sel.anchor,
        })
    }

    fn marked_text_range(&mut self, _: &mut Window, _: &mut App) -> Option<Range<usize>> {
        let s = self.0.state.borrow();
        let (block, range) = s.marked.as_ref()?;
        let text = &s.ed.doc.blocks.get(*block)?.text;
        Some(utf16_of(text, range.start)..utf16_of(text, range.end))
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<String> {
        let s = self.0.state.borrow();
        let text = &s.ed.doc.blocks[s.ed.sel.head.block].text;
        let (a, b) = (byte_of(text, range.start), byte_of(text, range.end));
        *adjusted = Some(utf16_of(text, a)..utf16_of(text, b));
        Some(text[a..b.max(a)].to_string())
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        let shared = self.0.clone();
        // Under an open menu, only what was being composed before it opened.
        if !shared.composing() && menu::menu_has_keys(window, cx) {
            return;
        }
        let mut s = shared.state.borrow_mut();
        shared.trace(format_args!(
            "typed {text:?} (popup: {})",
            s.popup.is_some()
        ));
        let s = &mut *s;
        if let Some(Popup::Link {
            text: field,
            cursor,
            all,
            composing: marked,
            ..
        }) = &mut s.popup
        {
            if std::mem::take(all) {
                field.clear();
                *cursor = 0;
                *marked = None;
            }
            let typed: String = text.chars().filter(|c| !c.is_control()).collect();
            // What was being composed is what this replaces.
            if let Some(r) = marked.take()
                && r.start <= r.end
                && r.end <= field.len()
                && field.is_char_boundary(r.start)
                && field.is_char_boundary(r.end)
            {
                field.replace_range(r.clone(), "");
                *cursor = r.start;
            }
            field.insert_str(*cursor, &typed);
            *cursor += typed.len();
            shared.redraw(window, cx);
            return;
        }
        if s.refuses_text() {
            return;
        }
        let block = s.ed.sel.head.block;
        let replace = range
            .map(|r| {
                let t = &s.ed.doc.blocks[block].text;
                byte_of(t, r.start)..byte_of(t, r.end)
            })
            .or_else(|| {
                s.marked
                    .as_ref()
                    .filter(|(b, _)| *b == block)
                    .map(|(_, r)| r.clone())
            });
        if let Some(range) = replace {
            let len = s.ed.doc.blocks[block].text.len();
            let range = range.start.min(len)..range.end.min(len);
            s.ed.sel = Selection {
                anchor: Pos {
                    block,
                    offset: range.start,
                },
                head: Pos {
                    block,
                    offset: range.end,
                },
            };
        }
        // Composing text is replaced at each step: the new text takes the formatting the
        // composed text had (a colour chosen before typing, say), not what lies before it.
        if let Some((b, r)) = s.marked.clone()
            && b == block
            && r.end > r.start
            && s.ed.sel.ordered().0
                == (Pos {
                    block,
                    offset: r.start,
                })
            && s.ed.sel.ordered().1
                == (Pos {
                    block,
                    offset: r.end,
                })
        {
            let marks = s.ed.doc.blocks[block].marks_at(r.end);
            s.ed.pending = Some(marks);
            // Undo takes the whole composition back at once.
            s.ed.composing = true;
        }
        s.marked = None;
        s.ed.insert_text(text);
        s.ed.composing = false;
        shared.changed(s, true);
        shared.redraw(window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let shared = self.0.clone();
        if !shared.composing() && menu::menu_has_keys(window, cx) {
            return;
        }
        let mut s = shared.state.borrow_mut();
        let s = &mut *s;
        if let Some(Popup::Link {
            text: field,
            cursor,
            all,
            composing: marked,
            ..
        }) = &mut s.popup
        {
            if std::mem::take(all) {
                field.clear();
                *cursor = 0;
                *marked = None;
            }
            let typed: String = text.chars().filter(|c| !c.is_control()).collect();
            // What was being composed is what this replaces.
            if let Some(r) = marked.take()
                && r.start <= r.end
                && r.end <= field.len()
                && field.is_char_boundary(r.start)
                && field.is_char_boundary(r.end)
            {
                field.replace_range(r.clone(), "");
                *cursor = r.start;
            }
            field.insert_str(*cursor, &typed);
            // Still composing: what is typed so far is replaced at the next step.
            if !typed.is_empty() {
                *marked = Some(*cursor..*cursor + typed.len());
            }
            *cursor += typed.len();
            shared.redraw(window, cx);
            return;
        }
        if s.refuses_text() {
            return;
        }
        let block = s.ed.sel.head.block;
        let replace = range
            .map(|r| {
                let t = &s.ed.doc.blocks[block].text;
                byte_of(t, r.start)..byte_of(t, r.end)
            })
            .or_else(|| {
                s.marked
                    .as_ref()
                    .filter(|(b, _)| *b == block)
                    .map(|(_, r)| r.clone())
            });
        let sel = s.ed.sel;
        let (a, b) = sel.ordered();
        let range = replace.unwrap_or(if a.block == b.block {
            a.offset..b.offset
        } else {
            sel.head.offset..sel.head.offset
        });
        let len = s.ed.doc.blocks[block].text.len();
        let range = range.start.min(len)..range.end.min(len);
        s.ed.sel = Selection {
            anchor: Pos {
                block,
                offset: range.start,
            },
            head: Pos {
                block,
                offset: range.end,
            },
        };
        // Composing text is replaced at each step: the new text takes the formatting the
        // composed text had (a colour chosen before typing, say), not what lies before it.
        if let Some((b, r)) = s.marked.clone()
            && b == block
            && r.end > r.start
            && s.ed.sel.ordered().0
                == (Pos {
                    block,
                    offset: r.start,
                })
            && s.ed.sel.ordered().1
                == (Pos {
                    block,
                    offset: r.end,
                })
        {
            let marks = s.ed.doc.blocks[block].marks_at(r.end);
            s.ed.pending = Some(marks);
            // Undo takes the whole composition back at once.
            s.ed.composing = true;
        }
        s.marked = None;
        s.ed.insert_text(text);
        s.ed.composing = false;
        // Several lines (a commit that carries a line break) are not a composition: the
        // text is in, and the caret is where `insert_text` left it.
        if text.contains('\n') {
            s.marked = None;
            shared.changed(s, true);
            shared.redraw(window, cx);
            return;
        }
        let start = range.start;
        let new_len = text.len();
        s.marked = (!text.is_empty()).then_some((block, start..start + new_len));
        let inner = selected
            .map(|r| byte_of(text, r.start)..byte_of(text, r.end))
            .unwrap_or(new_len..new_len);
        s.ed.sel = Selection {
            anchor: Pos {
                block,
                offset: start + inner.start,
            },
            head: Pos {
                block,
                offset: start + inner.end,
            },
        };
        shared.changed(s, true);
        shared.redraw(window, cx);
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut App) {
        let mut s = self.0.state.borrow_mut();
        s.marked = None;
        if let Some(Popup::Link { composing, .. }) = &mut s.popup {
            *composing = None;
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let s = self.0.state.borrow();
        let placed = s.placed?;
        let block = s.ed.sel.head.block;
        let text = &s.ed.doc.blocks.get(block)?.text;
        let pos = Pos {
            block,
            offset: byte_of(text, range.start),
        };
        let (at, height) = s.layout.caret(pos)?;
        Some(Bounds::new(
            point(placed.origin.x + at.x, placed.origin.y + at.y - s.scroll),
            size(px(2.), height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        at: Point<Pixels>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<usize> {
        let s = self.0.state.borrow();
        let local = self.0.content_point(&s, at)?;
        let pos = s.layout.position_at(local);
        let text = &s.ed.doc.blocks.get(pos.block)?.text;
        Some(utf16_of(text, pos.offset))
    }
}

// --- The editor, as the app uses it ---------------------------------------------------

pub struct NativeEditor {
    shared: Rc<Shared>,
}

impl NativeEditor {
    pub fn new(window: &Window, events: UnboundedSender<EditorEvent>) -> Option<Self> {
        let shared = Rc::new(Shared {
            state: RefCell::new(State::new()),
            events,
            window: window.window_handle(),
            app: RefCell::new(None),
            focus: RefCell::new(None),
            keys: RefCell::new(None),
            blinking: Cell::new(false),
            front: Cell::new(true),
            drawn_in: Cell::new(None),
            hits: RefCell::default(),
            spell: RefCell::default(),
            a11y_rows: RefCell::default(),
        });
        shared.state.borrow_mut().placeholder = t!("compose-body-placeholder").to_string();
        shared.send(EditorEvent::Ready);
        Some(NativeEditor { shared })
    }

    fn with<R>(&self, work: impl FnOnce(&Shared, &mut State) -> R) -> R {
        let r = work(&self.shared, &mut self.shared.state.borrow_mut());
        self.shared.poke();
        r
    }

    pub fn load(&self, session: u64, html: &str, quoted: &str, focus: bool) {
        self.with(|sh, s| {
            s.reset_session();
            s.session = session;
            s.quote_html = quoted.trim().to_string();
            sh.trace(format_args!("quote html {} bytes", s.quote_html.len()));
            s.quote = None;
            s.quote_hit = None;
            s.quote_gone = false;
            s.quote_open = false;
            s.chords = Chords::from_json(&crate::shortcuts::editor_keys());
            s.source = None;
            s.open(html);
            s.scroll = px(0.);
            s.marked = None;
            s.last_format = None;
            s.last_selected.clear();
            s.sig_html.clear();
            s.sig_edited = false;
            sh.changed(s, false);
            if focus {
                s.want_focus = true;
            }
        });
    }

    pub fn signature(&self, html: &str, name: &str, edited: bool) {
        self.with(|sh, s| sh.put_signature(s, html, name, edited));
    }
    /// `html` as it is sent, alone and not editable, until `load` or `source`.
    pub fn preview(&self, html: &str) {
        self.with(|sh, s| {
            s.reset_session();
            s.source = None;
            s.ed.read_only = false;
            let known = |id: &str| s.images.contains_key(id);
            let options = html::Options {
                allow_images: true,
                signature_pictures: true,
                known_image: &known,
            };
            let blocks = html::parse(html, &options);
            s.ed.set_doc(super::model::Doc { blocks });
            s.ed.read_only = true;
            s.scroll = px(0.);
            s.marked = None;
            sh.selection_changed(s);
        });
    }
    pub fn reveal(&self) {
        self.with(|_, s| s.reveal = true);
    }

    /// Folds or unfolds the reply's quote as its button does (`NIMBRA_BENCH`); false when
    /// there is no quote.
    pub fn toggle_quote(&self) -> bool {
        self.with(|sh, s| {
            if s.quote.is_none() || s.quote_gone {
                return false;
            }
            sh.act(s, Action::ToggleQuote);
            true
        })
    }

    /// Whether the quote is unfolded (`NIMBRA_BENCH`).
    pub fn quote_open(&self) -> bool {
        self.shared.state.borrow().quote_open
    }

    /// Whether the quote is unfolded, laid out and has its picture to show (`NIMBRA_BENCH`).
    pub fn quote_shown(&self) -> bool {
        let s = self.shared.state.borrow();
        s.quote_open
            && s.layout.quote.is_some()
            && s.quote
                .as_ref()
                .is_some_and(|q| q.height() > 0. && q.drawn())
    }
    /// `text` as editable plain text in a monospace block; each change comes back as
    /// `EditorEvent::Source`.
    pub fn source(&self, session: u64, text: &str) {
        self.with(|sh, s| {
            s.reset_session();
            s.ed.read_only = false;
            let mut block = Block::paragraph(text);
            block.kind = Kind::Pre;
            s.ed.set_doc(super::model::Doc {
                blocks: vec![block],
            });
            s.source = Some(session);
            s.session = session;
            s.scroll = px(0.);
            s.marked = None;
            s.want_focus = false;
            sh.selection_changed(s);
        });
    }

    pub fn placeholder(&self, text: &str) {
        self.with(|_, s| s.placeholder = text.to_string());
    }

    pub fn pin_selection(&self) {
        self.with(|_, s| {
            s.pinned = Some((s.ed.sel, s.ed.selected_body_text()));
        });
    }
    pub fn replace_selection(&self, html: &str) {
        self.with(|sh, s| {
            // The text writing help worked on, where it was or where edits since have moved
            // it to; nothing changes if it is gone, or was never there.
            let Some(sel) = s
                .pinned
                .take()
                .and_then(|(sel, text)| s.ed.find_pinned(sel, &text))
            else {
                return;
            };
            s.ed.select(sel);
            let known = |id: &str| s.images.contains_key(id);
            let options = html::Options {
                known_image: &known,
                ..html::Options::default()
            };
            let blocks = html::parse(html, &options);
            s.ed.insert_blocks(blocks);
            sh.changed(s, true);
        });
    }
    pub fn replace_body(&self, html: &str) {
        self.with(|sh, s| {
            let known = |id: &str| s.images.contains_key(id);
            let options = html::Options {
                known_image: &known,
                ..html::Options::default()
            };
            let blocks = html::parse(html, &options);
            s.ed.replace_body(blocks);
            sh.changed(s, true);
        });
    }

    /// Puts a saved template in: as the message when nothing is written, else at the caret,
    /// on a line of its own after text (never in the signature).
    pub fn insert_template(&self, html: &str) {
        self.with(|sh, s| {
            if s.put_template(html) {
                sh.changed(s, true);
            }
        });
    }

    pub fn insert_plain(&self, text: &str) {
        self.with(|sh, s| {
            s.ed.insert_text(text);
            sh.changed(s, true);
        });
    }

    pub fn allow_images(&self, on: bool) {
        self.with(|_, s| s.allow_images = on);
    }
    pub fn signature_pictures(&self, on: bool) {
        self.with(|_, s| s.sig_pictures = on);
    }
    pub fn clear_images(&self) {
        self.with(|_, s| {
            s.images.clear();
            // Decoded from the app's copies: an id may come back with other bytes.
            s.decoding.retain(|key, _| !key.starts_with("id:"));
            s.pictures.retain(|key, _| !key.starts_with("id:"));
            s.images_changed += 1;
        });
    }
    pub fn put_image(&self, id: &str, data_uri: &str) {
        self.with(|_, s| put_image(s, id, data_uri));
    }
    pub fn insert_image(
        &self,
        id: &str,
        data_uri: &str,
        at: Option<(f32, f32)>,
        name: Option<&str>,
    ) {
        self.with(|sh, s| {
            put_image(s, id, data_uri);
            if let Some((x, y)) = at
                && let Some(content) = sh.content_point(s, point(px(x), px(y)))
            {
                let pos = s.layout.position_at(content);
                s.ed.select(Selection::caret(pos));
            }
            // Never in the signature, nor below it: where the message's caret was.
            if s.ed.sel.ordered().1.block >= s.ed.boundary() {
                s.ed.select(s.body_place());
            }
            // At its best fit, as the page puts it in: a photo is not sent wall-sized.
            let room = f32::from(s.layout.width) - 2. * s.theme.side;
            let room = if room > 40. { room } else { popup::BEST_FIT };
            let (width, height) = picture_dimensions(data_uri)
                .and_then(|(w, h)| {
                    let (w, h) = (w as f32, h as f32);
                    let fit = popup::picture_width(popup::PictureSize::Fit, w, room)?.round();
                    Some((fit as u32, (fit * h / w).round().max(1.) as u32))
                })
                .unzip();
            let block = Block::new(Kind::Image(Image {
                id: Some(id.to_string()),
                alt: name.unwrap_or_default().to_string(),
                width,
                height,
                ..Image::default()
            }));
            s.ed.insert_blocks(vec![block]);
            s.want_focus = true;
            sh.changed(s, true);
        });
    }

    pub fn page_point(&self, at: (f32, f32)) -> (f32, f32) {
        at
    }

    /// All usable HTML and text was handled at the press. An unsupported
    /// media offer must not paste a later clipboard into a different draft.
    pub fn paste_fallback(&self) {}

    pub fn exec(&self, command: &str) {
        self.with(|sh, s| {
            s.want_focus = true;
            sh.exec_in(s, command)
        });
    }

    pub fn tab_leaves(&self) {
        self.with(|_, s| s.tab_leaves = true);
    }

    pub fn theme(&self, vars: serde_json::Value) {
        self.with(|_, s| s.theme = Theme::from_vars(&vars).at_zoom(s.theme.zoom));
    }

    /// Sizes what is written with the mail text size (1 at Default), as WebKit's editor
    /// zooms its page.
    pub fn set_zoom(&self, zoom: f32) {
        if zoom > 0. {
            self.with(|_, s| s.theme = s.theme.clone().at_zoom(zoom));
        }
    }

    pub fn focus(&self) {
        self.with(|_, s| s.want_focus = true);
    }

    pub fn blur(&self) {
        // The app's focus moved elsewhere: nothing to give back.
    }

    pub fn set_scale(&self, _scale: f32) {}

    /// Whether the quoted message's light page is darkened in a dark theme (Settings ›
    /// Appearance); a change loads the quote again.
    pub fn set_dark_mail(&self, darken: bool) {
        let mut s = self.shared.state.borrow_mut();
        if s.quote_darken != darken {
            s.quote_darken = darken;
            s.quote = None;
            s.quote_hit = None;
        }
    }

    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        let mut s = self.shared.state.borrow_mut();
        s.placed = Some(Bounds::new(
            point(px(x), px(y)),
            size(px(width), px(height)),
        ));
    }

    pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}

    pub fn set_visible(&self, visible: bool) {
        let mut s = self.shared.state.borrow_mut();
        s.visible = visible;
        // Hidden with it (a WebKit quote is a window of its own), and not drawing for nobody.
        if !visible && let Some(q) = &s.quote {
            q.hide();
        }
    }

    /// The editor always paints its own background: nothing to do.
    pub fn set_opaque(&self, _opaque: bool) {}

    pub fn prepaint(&self, window: &mut Window, cx: &mut App) -> Option<Hitbox> {
        let mut s = self.shared.state.borrow_mut();
        let bounds = s.placed?;
        // The quote sits where the last frame's layout put it: it takes the pointer over it.
        s.quote_hit = match (&s.quote, s.layout.quote) {
            (Some(q), Some(b)) => {
                let full = Bounds::new(bounds.origin + b.origin - point(px(0.), s.scroll), b.size);
                let seen = full.intersect(&bounds);
                (seen.size.height > px(0.) && seen.size.width > px(0.))
                    .then(|| q.prepaint(seen, window, cx))
            }
            _ => None,
        };
        Some(window.insert_hitbox(bounds, HitboxBehavior::Normal))
    }

    pub fn paint(
        &self,
        hitbox: Option<Hitbox>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.shared.paint(hitbox, focus, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_only_clipboard_survives_cut_and_a_new_draft() {
        let mut s = State::new();
        s.allow_images = true;
        let uri = "data:image/png;base64,AAAA";
        put_image(&mut s, "one", uri);
        s.ed.set_doc(super::super::model::Doc {
            blocks: vec![Block::new(Kind::Image(Image {
                id: Some("one".into()),
                ..Default::default()
            }))],
        });
        let item = Shared::copy_item(&s).unwrap();
        assert!(!item.html().unwrap().contains("nimbra-img:"));
        s.ed.cut_selection();
        assert!(s.ed.doc.blocks[0].is_text());
        assert!(s.ed.undo());
        s.images.clear();
        s.ed.set_doc(Default::default());
        assert!(Shared::insert_clipboard(&mut s, &item));
        assert!(matches!(&s.ed.doc.blocks[0].kind,Kind::Image(i) if i.src.as_deref()==Some(uri)));
    }

    #[test]
    fn source_paste_is_literal_and_an_empty_paste_preserves_the_selection() {
        let mut s = State::new();
        s.source = Some(1);
        let item = ClipboardItem::new_html("<b>Hello</b>".into(), "<b>Hello</b>".into());
        assert!(Shared::insert_clipboard(&mut s, &item));
        s.ed.sel.anchor = Pos::default();
        assert!(!Shared::insert_clipboard(
            &mut s,
            &ClipboardItem::new_string(String::new())
        ));
        assert_eq!(s.ed.selected_text(), "<b>Hello</b>");
    }

    /// A key spelled as "cmd-shift-left" (cmd = ⌘), and back.
    fn keystroke(spelled: &str) -> gpui::Keystroke {
        let mut parts: Vec<&str> = spelled.split('-').collect();
        let key = parts.pop().unwrap().to_string();
        let mut k = gpui::Keystroke {
            key,
            ..Default::default()
        };
        for part in parts {
            match part {
                "cmd" => k.modifiers.platform = true,
                "ctrl" => k.modifiers.control = true,
                "alt" => k.modifiers.alt = true,
                "shift" => k.modifiers.shift = true,
                other => panic!("{other}"),
            }
        }
        k
    }

    fn spelled(k: &gpui::Keystroke) -> String {
        let m = k.modifiers;
        let mut out = String::new();
        for (on, name) in [
            (m.platform, "cmd-"),
            (m.control, "ctrl-"),
            (m.alt, "alt-"),
            (m.shift, "shift-"),
        ] {
            if on {
                out.push_str(name);
            }
        }
        out + &k.key
    }

    fn read_on_a_mac(spelled_as: &str) -> Option<String> {
        read_as(&keystroke(spelled_as), true).map(|k| spelled(&k))
    }

    #[test]
    fn a_mac_s_keys_are_read_as_the_others_are() {
        // ⌘ is Ctrl: formatting, undo, the clipboard.
        assert_eq!(read_on_a_mac("cmd-b").as_deref(), Some("ctrl-b"));
        assert_eq!(
            read_on_a_mac("cmd-shift-z").as_deref(),
            Some("ctrl-shift-z")
        );
        // The Mac's moves.
        assert_eq!(read_on_a_mac("alt-left").as_deref(), Some("ctrl-left"));
        assert_eq!(
            read_on_a_mac("alt-shift-right").as_deref(),
            Some("ctrl-shift-right")
        );
        assert_eq!(read_on_a_mac("cmd-left").as_deref(), Some("home"));
        assert_eq!(
            read_on_a_mac("cmd-shift-right").as_deref(),
            Some("shift-end")
        );
        assert_eq!(read_on_a_mac("cmd-up").as_deref(), Some("ctrl-home"));
        assert_eq!(read_on_a_mac("cmd-down").as_deref(), Some("ctrl-end"));
        assert_eq!(
            read_on_a_mac("alt-backspace").as_deref(),
            Some("ctrl-backspace")
        );
        assert_eq!(
            read_on_a_mac("cmd-backspace").as_deref(),
            Some("backspace-line")
        );
        // ⌃ is the system's and the app's; ⌥ and a letter types a character.
        assert_eq!(read_on_a_mac("ctrl-a"), None);
        assert_eq!(read_on_a_mac("alt-o").as_deref(), Some("alt-o"));
        // Elsewhere nothing changes.
        let k = keystroke("ctrl-left");
        assert_eq!(read_as(&k, false), Some(k));
    }

    fn texts(s: &State) -> Vec<&str> {
        s.ed.doc.blocks.iter().map(|b| b.text.as_str()).collect()
    }

    #[test]
    fn a_draft_stays_as_it_was_until_its_text_is_edited() {
        let html = "<p>Hi</p><table border=\"1\"><tr><td style=\"padding:4px\">a</td>\
                    <td>b</td></tr></table>";
        let mut s = State::new();
        s.open(html);
        assert_eq!(s.message_html(), html);
        // A signature coming, and an edit in it, change nothing of the message.
        s.show_signature("<div>Luan</div>");
        assert_eq!(s.message_html(), html);
        s.ed.select(Selection::caret(
            s.ed.region(Pos {
                block: 3,
                offset: 0,
            })
            .1,
        ));
        s.ed.insert_text("!");
        assert!(s.ed.signature_changed);
        assert_eq!(s.message_html(), html);
        // An edit does, and Undo brings the whole message back.
        s.ed.select(Selection::caret(Pos::default()));
        s.ed.insert_text("x");
        assert_eq!(s.message_html(), "<div>xHi</div><div>a</div><div>b</div>");
        assert!(s.ed.undo());
        assert_eq!(s.message_html(), html);
    }

    #[test]
    fn a_signature_inside_an_old_drafts_text_stays_in_it() {
        let html = "<div>Hi</div><div class=\"sig\"><div>-- </div><div>Luan</div></div>";
        let mut s = State::new();
        s.open(html);
        s.show_signature("<div>New one</div>");
        assert_eq!(texts(&s), ["Hi", "--", "Luan", "New one"]);
        assert_eq!(s.ed.boundary(), 3);
        s.ed.insert_text("x");
        assert_eq!(
            s.message_html(),
            "<div>xHi</div><div>--</div><div>Luan</div>"
        );
    }

    #[test]
    fn a_signature_with_more_than_the_blocks_hold_is_not_edited() {
        let mut s = State::new();
        s.open("<div>Hi</div>");
        s.show_signature("<table><tr><td>Luan</td><td>Riangle</td></tr></table>");
        let before = s.ed.doc.clone();
        s.ed.select(Selection::caret(Pos {
            block: 1,
            offset: 2,
        }));
        assert!(s.refuses_text());
        s.ed.insert_text("x");
        s.ed.enter();
        s.ed.backspace();
        s.ed.each_block(&|b| b.align = Align::Center);
        s.ed.insert_blocks(vec![Block::paragraph("pasted")]);
        assert_eq!(s.ed.doc, before);
        assert!(s.ed.sel.is_caret());
        assert!(!s.ed.signature_changed && !s.ed.can_undo());
        // The message above it is.
        s.ed.select(Selection::caret(Pos {
            block: 0,
            offset: 2,
        }));
        assert!(!s.refuses_text());
        s.ed.insert_text("!");
        assert_eq!(s.ed.doc.blocks[0].text, "Hi!");
        // And a simple one after it is edited again.
        s.show_signature("<div>Luan</div>");
        s.ed.select(Selection::caret(Pos {
            block: 1,
            offset: 4,
        }));
        s.ed.insert_text("!");
        assert_eq!(s.ed.doc.blocks[1].text, "Luan!");
    }

    #[test]
    fn a_template_goes_where_the_caret_was_with_its_pictures() {
        let mut s = State::new();
        s.allow_images = true;
        put_image(&mut s, "one", "data:image/png;base64,AAAA");
        let html = "<h2>Offer</h2><div><img src=\"nimbra-img:one\"></div><div>Bye</div>";
        // In place of a message with nothing written, the signature kept.
        s.open("<div><br></div>");
        s.show_signature("<div>Luan</div>");
        assert!(s.put_template(html));
        assert_eq!(texts(&s), ["Offer", "", "Bye", "Luan"]);
        assert!(
            matches!(&s.ed.doc.blocks[1].kind, Kind::Image(i) if i.id.as_deref() == Some("one"))
        );
        // At the end when the caret was never in the message.
        s.open("<div>one</div><div>two</div>");
        s.show_signature("<div>Luan</div>");
        s.body_caret = None;
        assert!(s.put_template(html));
        assert_eq!(texts(&s), ["one", "two", "Offer", "", "Bye", "Luan"]);
        // Before a line, its heading stays one; the caret being in the signature since
        // changes nothing.
        s.open("<div>one</div><div>two</div>");
        s.show_signature("<div>Luan</div>");
        s.ed.select(Selection::caret(Pos {
            block: 1,
            offset: 0,
        }));
        s.keep_body_caret();
        s.ed.select(Selection::caret(Pos {
            block: 2,
            offset: 0,
        }));
        s.keep_body_caret();
        assert!(s.put_template(html));
        assert_eq!(texts(&s), ["one", "Offer", "", "Byetwo", "Luan"]);
        assert_eq!(s.ed.doc.blocks[1].kind, Kind::Heading(2));
        // All selected: in its place.
        s.open("<div>one</div><div>two</div>");
        s.show_signature("<div>Luan</div>");
        let (anchor, head) = s.ed.region(Pos::default());
        s.ed.select(Selection { anchor, head });
        s.keep_body_caret();
        assert!(s.put_template("<div>new</div>"));
        assert_eq!(texts(&s), ["new", "Luan"]);
        assert!(!s.put_template("<div><br></div>"));
    }

    #[test]
    fn a_signature_takes_pasted_text_only() {
        let mut s = State::new();
        s.open("<div>Hi</div>");
        s.show_signature("<div>Luan</div>");
        s.ed.select(Selection::caret(Pos {
            block: 1,
            offset: 4,
        }));
        let item = ClipboardItem::new_html(" G".into(), "<ul><li><b>G</b></li></ul>".into());
        assert!(Shared::insert_clipboard(&mut s, &item));
        assert_eq!(texts(&s), ["Hi", "Luan G"]);
        assert!(s.ed.doc.blocks[1].runs.is_empty());
    }

    #[test]
    fn a_colour_that_vanishes_is_told_from_one_that_shows() {
        let dark = Theme::default().bg;
        assert!(contrast(rgba_color([0, 0, 0, 255]), dark) < 1.5);
        assert!(contrast(rgba_color([255, 0, 0, 255]), dark) > 1.5);
        let (black, white) = (rgba_color([0, 0, 0, 255]), rgba_color([255, 255, 255, 255]));
        assert!((contrast(black, white) - 21.).abs() < 0.1);
    }

    fn caret_at(text: &str, offset: usize) -> Editor {
        let mut ed = Editor::default();
        ed.insert_text(text);
        ed.select(Selection::caret(Pos { block: 0, offset }));
        ed
    }

    #[test]
    fn the_layout_only_follows_the_caret_where_a_word_may_end() {
        // After "teh": the word being typed.
        let at = Pos {
            block: 0,
            offset: 3,
        };
        assert_eq!(typing_at(&caret_at("teh cat", 3)), Some(at));
        // Inside a word, before a space, at the start, after a space: nothing to follow.
        assert_eq!(typing_at(&caret_at("teh cat", 1)), None);
        assert_eq!(typing_at(&caret_at("teh cat", 0)), None);
        assert_eq!(typing_at(&caret_at("teh cat", 4)), None);
        // A selection is no typing.
        let mut ed = caret_at("teh cat", 3);
        ed.select(Selection {
            anchor: Pos {
                block: 0,
                offset: 0,
            },
            head: at,
        });
        assert_eq!(typing_at(&ed), None);
    }
}

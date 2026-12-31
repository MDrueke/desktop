//! WPE WebKit on Linux: emails rendered offscreen and drawn by the app itself, as part of its
//! own frame (`view.rs`), with the app's mouse and keyboard fed back in.
//!
//! - The glue (`glue.c`) is C, built by `build.rs` and linked with WPE WebKit; the app opens
//!   both at the first web view (`loader.rs`).
//! - WebKit runs on a thread of its own ("nimbra-wpe"), with its own GLib main context. The
//!   app hands it work with `run`; what WebKit says comes back to the main thread as
//!   `Event`s, handled by the task `install` starts.
//! - Without WPE WebKit, or where its sandbox can't run (`chosen`), the app keeps its own
//!   reader and plain editor.

mod editor;
mod frames;
mod gpu;
pub mod keys;
mod loader;
mod sandbox;
mod view;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_double, c_int, c_void};
use std::rc::Weak;
use std::sync::OnceLock;

use futures::StreamExt as _;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::AppContext as _;

pub use editor::WpeEditor;
pub use loader::Fns;
pub use view::{EmailMenu, EmailMenuItem, WpeView};

/// Whether the app's web views are WPE's: in a build with WPE WebKit whose glue is there
/// (`loader::file`), where its sandbox can run (`sandbox::check`). Decided once, at the
/// first ask, without loading WebKit: `main` asks first, on a thread (another ask waits for
/// its answer). Otherwise emails show in Nimbra's own reader and messages are written in the
/// plain editor, and the log says why. The same when WebKit then can't be loaded (`run` says
/// so).
pub fn chosen() -> bool {
    static CHOSEN: OnceLock<bool> = OnceLock::new();
    *CHOSEN.get_or_init(|| {
        if loader::file().is_none() {
            eprintln!(
                "nimbra: no WPE WebKit (built without it, or its files are missing): emails \
                 show in Nimbra's own reader"
            );
            return false;
        }
        match sandbox::check() {
            Ok(()) => true,
            Err(why) => {
                eprintln!(
                    "nimbra: not using WPE WebKit, as its sandbox can't run: {why}. Emails \
                     show in Nimbra's own reader and messages use the plain editor"
                );
                false
            }
        }
    })
}

/// The glue's functions, for code that runs on WebKit's thread (`run`). Loads WebKit the
/// first time.
pub fn fns() -> Option<&'static Fns> {
    chosen().then(loader::get).flatten()
}

/// Printing's functions in the glue, likewise.
pub fn print_fns() -> Option<&'static crate::print_linux::Fns> {
    chosen().then(loader::print).flatten()
}

/// Runs `work` on WebKit's thread, after what was handed to it before; false (and `work`
/// dropped) when WPE is not in use. Loads WebKit and starts the thread the first time.
pub fn run(work: impl FnOnce() + Send + 'static) -> bool {
    match context() {
        Some(context) => {
            context.invoke(work);
            true
        }
        None => false,
    }
}

/// WebKit's thread's context, once WebKit has started on it.
fn context() -> Option<&'static glib::MainContext> {
    static CONTEXT: OnceLock<Option<glib::MainContext>> = OnceLock::new();
    CONTEXT
        .get_or_init(|| {
            let fns = fns()?;
            // The GPU WebKit draws on, where there is a choice (`gpu`): asked here, after
            // the platform has asked the display server for its own.
            let device = gpu::for_webkit().map(|device| {
                let path = |path: &std::path::Path| {
                    std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).ok()
                };
                (
                    device.primary.as_deref().and_then(path),
                    path(&device.render),
                )
            });
            let context = glib::MainContext::new();
            let (started, start) = std::sync::mpsc::channel();
            let own = context.clone();
            std::thread::Builder::new()
                .name("nimbra-wpe".into())
                .spawn(move || {
                    // Its own context, the thread's default before WebKit's first call: WebKit
                    // runs its loop on the context it finds there.
                    let _ = own.with_thread_default(|| {
                        let (primary, render) = device.unwrap_or_default();
                        let pointer = |path: &Option<std::ffi::CString>| {
                            path.as_ref().map_or(std::ptr::null(), |path| path.as_ptr())
                        };
                        // SAFETY: `HOST` lives for the program, the paths for the call (the
                        // glue copies them); WebKit's thread, as the glue asks.
                        let ok = unsafe {
                            (fns.nimbra_wpe_init)(&HOST, pointer(&primary), pointer(&render))
                        } != 0;
                        let _ = started.send(ok);
                        if ok {
                            glib::MainLoop::new(Some(&own), false).run();
                        }
                    });
                })
                .ok()?;
            start.recv().ok()?.then_some(context)
        })
        .as_ref()
}

/// What WebKit's thread tells the main thread.
enum Event {
    /// A view has a frame waiting (`frames::PENDING`): one event however many frames were
    /// drawn before the main thread took it.
    Frame(u64),
    Loaded(u64),
    Ended(u64),
    Hovered(u64, Option<String>),
    Cursor(u64, String),
    /// A clicked link to open (already checked: `navigation`).
    Open(u64, String),
    /// A right-click in the page: the link and the picture under it, and the glue's flags.
    Menu(u64, Option<String>, Option<String>, i32),
    /// Text the page copied, and before it its HTML, when it has one.
    Copied(String),
    CopiedHtml(String),
    /// The text selected in a page as the mouse was let go (`offer_selection`).
    Selected(String),
    /// A message from the editor's page.
    Ipc(u64, String),
    /// Where the editor's caret is (view points: x, y, width, height).
    Caret(u64, [f32; 4]),
    /// An editable field in the editor got (`true`) or lost the keyboard.
    Editable(u64, bool),
    /// WebKit ended the editor's composition itself.
    ImReset(u64),
    /// The spelling suggestions of a right-click in the editor, before its `Menu`.
    Guesses(u64, Vec<String>),
    /// The view's page went on (or, with a web process gone, off) the accessibility bus
    /// under its node (`a11y`): its window draws again, without its copy of the text.
    Plugged(u64),
}

static EVENTS: OnceLock<UnboundedSender<Event>> = OnceLock::new();

fn tell(event: Event) {
    if let Some(events) = EVENTS.get() {
        let _ = events.unbounded_send(event);
    }
}

thread_local! {
    /// The views on the main thread, by id, for their events.
    static VIEWS: RefCell<HashMap<u64, Weak<view::Shared>>> = RefCell::default();
}

/// Starts handling what WebKit says, on the main thread. Once, at launch; without it no
/// WPE view is made (tests). Leaves asking `chosen` to `run`: it may still be finding out.
pub fn install(cx: &mut gpui::App) {
    if EVENTS.get().is_some() {
        return;
    }
    let (events, mut received) = unbounded::<Event>();
    if EVENTS.set(events).is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Some(first) = received.next().await {
            // A burst at once: only one redraw for it.
            let mut batch = vec![first];
            while let Ok(Some(more)) = received.try_recv().map(Some) {
                batch.push(more);
            }
            cx.update(|cx| handle(batch, cx));
        }
    })
    .detach();
}

fn installed() -> bool {
    EVENTS.get().is_some()
}

/// The menu a right-click in an email opens, by the window it is in (`set_menu_handler`).
type MenuHandler = Box<dyn Fn(EmailMenu, &mut gpui::App)>;
type MenuKeys = Box<dyn Fn(&gpui::Window, &gpui::App) -> bool>;

thread_local! {
    static MENU: RefCell<Option<MenuHandler>> = RefCell::default();
    static MENU_KEYS: RefCell<Option<MenuKeys>> = RefCell::default();
}

/// Who opens an email's right-click menu: the app, with its own menus.
pub fn set_menu_handler(handler: impl Fn(EmailMenu, &mut gpui::App) + 'static) {
    MENU.with(|menu| menu.replace(Some(Box::new(handler))));
}

/// Who says whether an open menu has the keys pressed in a window: the app.
pub fn set_menu_keys(open: impl Fn(&gpui::Window, &gpui::App) -> bool + 'static) {
    MENU_KEYS.with(|keys| keys.replace(Some(Box::new(open))));
}

fn menu_has_keys(window: &gpui::Window, cx: &gpui::App) -> bool {
    MENU_KEYS.with_borrow(|open| open.as_ref().is_some_and(|open| open(window, cx)))
}

fn handle(batch: Vec<Event>, cx: &mut gpui::App) {
    let mut redraw: Vec<gpui::AnyWindowHandle> = Vec::new();
    let shared = |id: u64| VIEWS.with(|views| views.borrow().get(&id).and_then(Weak::upgrade));
    // The HTML of the copy whose text comes next.
    let mut copied_html = None;
    for event in batch {
        // The editor's own.
        let event = match editor::handle(event, &mut redraw, cx) {
            Some(event) => event,
            None => continue,
        };
        match event {
            Event::Frame(id) => {
                if let Some(view) = shared(id)
                    && let Some(drawn) = frames::PENDING.take(id)
                {
                    view.frame.borrow_mut().take(drawn);
                    if !redraw.contains(&view.window) {
                        redraw.push(view.window);
                    }
                }
            }
            Event::Loaded(id) => {
                if let Some(view) = shared(id) {
                    (view.loaded)();
                }
            }
            Event::Ended(id) => {
                if let Some(view) = shared(id) {
                    (view.ended)();
                }
            }
            Event::Hovered(id, link) => {
                if let Some(view) = shared(id) {
                    (view.hovered)(super::peeked(link.as_deref()));
                }
            }
            Event::Cursor(id, name) => {
                if let Some(view) = shared(id)
                    && view.set_cursor(&name)
                    && !redraw.contains(&view.window)
                {
                    redraw.push(view.window);
                }
            }
            Event::Open(id, link) => {
                if let Some(view) = shared(id) {
                    let account = view.account.borrow().clone();
                    super::follow_link(&link, account, view.window);
                }
            }
            Event::Menu(id, link, image, flags) => {
                if let Some(view) = shared(id) {
                    let menu = view.menu(link, image, flags);
                    MENU.with(|handler| {
                        if let Some(handler) = handler.borrow().as_ref() {
                            handler(menu, cx);
                        }
                    });
                }
            }
            Event::CopiedHtml(html) => copied_html = Some(html),
            Event::Copied(text) => cx.write_to_clipboard(match copied_html.take() {
                Some(html) => gpui::ClipboardItem::new_html(text, html),
                None => gpui::ClipboardItem::new_string(text),
            }),
            Event::Selected(text) => crate::primary::offer(text, cx),
            Event::Plugged(id) => {
                if let Some(view) = shared(id)
                    && !redraw.contains(&view.window)
                {
                    redraw.push(view.window);
                }
            }
            Event::Ipc(..)
            | Event::Caret(..)
            | Event::Editable(..)
            | Event::ImReset(..)
            | Event::Guesses(..) => {}
        }
    }
    for window in redraw {
        let _ = cx.update_window(window, |_, window, _| window.refresh());
    }
}

/// How long after the button is let go a page is asked what is selected: the pointer's last
/// moves reach it on their own way, which a script can overtake.
const SELECTED_AFTER: std::time::Duration = std::time::Duration::from_millis(50);

/// Offers what is selected in a page to the desktop (`crate::primary`), the left button just
/// let go over it. `evaluate` runs the script it is given in that page.
fn offer_selection(
    cx: &gpui::App,
    evaluate: impl FnOnce(&'static std::ffi::CStr, loader::Answer) + 'static,
) {
    extern "C" fn selected(_: *mut std::ffi::c_void, result: *const std::ffi::c_char) {
        if let Some(text) = text(result).filter(|text| !text.is_empty()) {
            tell(Event::Selected(text));
        }
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(SELECTED_AFTER).await;
        evaluate(c"String(window.getSelection()||'')", selected);
    })
    .detach();
}

// ---- What the glue calls, on WebKit's thread -------------------------------------------

/// A view's own, on WebKit's thread: its `ctx` in the glue.
struct Sink {
    id: u64,
    /// The message editor's (`editor`): no navigation at all but its own page's load.
    editor: bool,
    /// Documents handed over that have not started loading (see `super::navigation`).
    loads: std::cell::Cell<u32>,
    /// The size of the last frame, in device pixels: a frame of another sends every tile.
    size: std::cell::Cell<(i32, i32)>,
}

static HOST: loader::Host = loader::Host {
    frame: on_frame,
    loaded: on_loaded,
    ended: on_ended,
    hovered: on_hovered,
    cursor: on_cursor,
    decide: on_decide,
    menu: on_menu,
    copied: on_copied,
    ipc: on_ipc,
    caret: on_caret,
    editable: on_editable,
    im_reset: on_im_reset,
    copied_html: on_copied_html,
    guesses: on_guesses,
    accessible: on_accessible,
};

/// The scale WebKit draws a page at in a window at `scale`: a whole number of device pixels
/// a point, the window's rounded up. At a fractional one (1.6, a 4K screen at 160%) WebKit
/// leaves rows where its own tiles meet unpainted, such as the bottom border of a box with
/// rounded corners. The page is drawn at the whole scale and the GPU fits it to the window
/// (`Frame::paint`).
pub(super) fn page_scale(scale: f32) -> f32 {
    scale.max(1.).ceil()
}

/// How tall each piece of a frame is, in device pixels: only the pieces a frame changed are
/// copied and handed to the GPU again.
const TILE: i32 = 256;

/// # Safety
/// `ctx` is a live `Sink`, as every callback's.
unsafe fn sink<'a>(ctx: *mut c_void) -> Option<&'a Sink> {
    // SAFETY: the caller's.
    unsafe { ctx.cast::<Sink>().as_ref() }
}

fn text(text: *const c_char) -> Option<String> {
    // SAFETY: the glue's strings are NUL-terminated and live for the call.
    (!text.is_null()).then(|| {
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    })
}

#[allow(clippy::too_many_arguments)]
extern "C" fn on_frame(
    ctx: *mut c_void,
    pixels: *const u8,
    size: usize,
    width: c_int,
    height: c_int,
    stride: c_int,
    damage: *const c_int,
    n_damage: c_int,
    tag: c_double,
) {
    // SAFETY: the glue's ctx.
    let Some(sink) = (unsafe { sink(ctx) }) else {
        return;
    };
    if pixels.is_null() || width <= 0 || height <= 0 || stride < width * 4 {
        return;
    }
    let (w, h, stride) = (width as usize, height as usize, stride as usize);
    if stride.checked_mul(h).is_none_or(|needed| needed > size) {
        return;
    }
    // SAFETY: the glue checked the buffer holds `size` bytes, alive for the call.
    let pixels = unsafe { std::slice::from_raw_parts(pixels, size) };
    let damage: &[c_int] = if damage.is_null() || n_damage <= 0 {
        &[]
    } else {
        // SAFETY: the glue hands `n_damage` rectangles of four ints.
        unsafe { std::slice::from_raw_parts(damage, 4 * n_damage as usize) }
    };
    let full = damage.is_empty() || sink.size.replace((width, height)) != (width, height);
    let count = h.div_ceil(TILE as usize);
    let mut changed = vec![full; count];
    if !full {
        for rect in damage.as_chunks::<4>().0 {
            let (top, bottom) = (rect[1].max(0), (rect[1] + rect[3]).min(height));
            if rect[2] <= 0 || bottom <= top {
                continue;
            }
            for tile in (top / TILE)..=((bottom - 1) / TILE) {
                changed[tile as usize] = true;
            }
        }
    }
    let tiles = changed
        .iter()
        .enumerate()
        .filter(|(_, changed)| **changed)
        .map(|(tile, _)| {
            let top = tile * TILE as usize;
            let rows = (TILE as usize).min(h - top);
            let mut bytes = Vec::with_capacity(w * 4 * rows);
            for row in top..top + rows {
                bytes.extend_from_slice(&pixels[row * stride..row * stride + w * 4]);
            }
            (tile, rows as u32, bytes)
        })
        .collect::<Vec<_>>();
    if tiles.is_empty() {
        return;
    }
    let drawn = frames::Drawn {
        width: w as u32,
        height: h as u32,
        tag: tag as f32,
        full,
        tiles,
    };
    if frames::PENDING.post(sink.id, drawn) {
        tell(Event::Frame(sink.id));
    }
}

extern "C" fn on_loaded(ctx: *mut c_void) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Loaded(sink.id));
    }
}

extern "C" fn on_ended(ctx: *mut c_void) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        // Its page went with its process; the next one's comes with `on_accessible`.
        a11y::unplug(sink.id);
        tell(Event::Ended(sink.id));
    }
}

extern "C" fn on_hovered(ctx: *mut c_void, link: *const c_char) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Hovered(sink.id, text(link)));
    }
}

extern "C" fn on_cursor(ctx: *mut c_void, name: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(name)) = (unsafe { sink(ctx) }, text(name)) {
        tell(Event::Cursor(sink.id, name));
    }
}

/// Every navigation is refused unless it is a load of the app's own; a clicked link to the
/// web or mail goes to the system (`super::navigation`).
extern "C" fn on_decide(
    ctx: *mut c_void,
    uri: *const c_char,
    new_window: c_int,
    clicked: c_int,
) -> c_int {
    // SAFETY: the glue's ctx.
    let (Some(sink), Some(link)) = (unsafe { sink(ctx) }, text(uri)) else {
        return 0;
    };
    // Only about:blank, as WebKit starts each document the app hands it, may be one of the
    // app's; never a data: URL, which a mail's refresh could point at.
    let due = if new_window == 0 && link == "about:blank" {
        sink.loads.get()
    } else {
        0
    };
    // The editor never goes anywhere, and links in a message being written are not
    // followed: only its own page loads.
    if sink.editor {
        if due == 0 {
            return 0;
        }
        sink.loads.set(due - 1);
        return 1;
    }
    match super::navigation(&link, clicked != 0, due) {
        super::Navigation::Load => {
            sink.loads.set(sink.loads.get().saturating_sub(1));
            1
        }
        super::Navigation::Open => {
            tell(Event::Open(sink.id, link));
            0
        }
        super::Navigation::Stop => 0,
    }
}

extern "C" fn on_menu(ctx: *mut c_void, link: *const c_char, image: *const c_char, flags: c_int) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Menu(sink.id, text(link), text(image), flags));
    }
}

extern "C" fn on_copied(copied: *const c_char) {
    if let Some(copied) = text(copied) {
        tell(Event::Copied(copied));
    }
}

extern "C" fn on_ipc(ctx: *mut c_void, message: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(message)) = (unsafe { sink(ctx) }, text(message))
        && sink.editor
    {
        tell(Event::Ipc(sink.id, message));
    }
}

extern "C" fn on_caret(ctx: *mut c_void, x: c_int, y: c_int, width: c_int, height: c_int) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Caret(
            sink.id,
            [x as f32, y as f32, width as f32, height as f32],
        ));
    }
}

extern "C" fn on_editable(ctx: *mut c_void, editable: c_int) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Editable(sink.id, editable != 0));
    }
}

extern "C" fn on_im_reset(ctx: *mut c_void) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::ImReset(sink.id));
    }
}

extern "C" fn on_copied_html(html: *const c_char) {
    if let Some(html) = text(html) {
        tell(Event::CopiedHtml(html));
    }
}

extern "C" fn on_guesses(ctx: *mut c_void, words: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(words)) = (unsafe { sink(ctx) }, text(words)) {
        tell(Event::Guesses(
            sink.id,
            words.lines().map(str::to_string).collect(),
        ));
    }
}

extern "C" fn on_accessible(ctx: *mut c_void, plug: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(plug)) = (unsafe { sink(ctx) }, text(plug))
        && a11y::plug(sink.id, &plug)
    {
        tell(Event::Plugged(sink.id));
    }
}

/// Screen readers in the web views (Orca, through AT-SPI). WPE WebKit's web process puts
/// each page on the accessibility bus and the glue hands over where (`on_accessible`); the
/// page is listed as the last child of the view's node in the window's tree (the element
/// with `accessibility_id(a11y_id(id))`), through the patched accesskit_unix, which also
/// tells the page that node is its parent. Orca then reads, and follows the caret in, the
/// page itself: the email's Original view, and the message being written, typed into
/// through the app as any key is. Without a screen reader nothing is walked or sent: the
/// adapter only acts while one listens.
///
/// When the view's node gives up its own copy of the text (`host`): only once the page is
/// known to be reachable, not as soon as WebKit binds it. Binding says only where the page
/// will be; it comes with no screen reader at all, and a page may never reach the bus's
/// listeners. So the node takes the page's author id as soon as it is bound (that is how
/// the adapter finds it), and keeps its copy until the page has answered the adapter's
/// `Embedded` call (`accesskit_unix::embedded_child_answered`): that call goes out only
/// while AT-SPI is on, a screen reader listening, so an answer means the page is on the bus
/// under the node and something reads it. A screen reader started after Nimbra turns AT-SPI
/// on, the call goes out then, and the copy goes once the page answers. Where no answer
/// comes (a web process that hangs, AT-SPI off again, the node gone) the copy stays or
/// comes back.
pub mod a11y {
    use std::collections::HashSet;
    use std::sync::{Mutex, PoisonError};

    static PLUGGED: Mutex<Option<HashSet<u64>>> = Mutex::new(None);

    /// The `accessibility_id` of the node view `id`'s page goes under.
    pub fn a11y_id(id: u64) -> gpui::SharedString {
        format!("nimbra-web-{id}").into()
    }

    /// Whether WebKit has bound view `id`'s page: it is put under the view's node.
    pub fn plugged(id: u64) -> bool {
        let plugged = PLUGGED.lock().unwrap_or_else(PoisonError::into_inner);
        plugged.as_ref().is_some_and(|ids| ids.contains(&id))
    }

    /// View `id`'s node once its page is bound: the `accessibility_id` it takes, and whether
    /// the page is read there (it answered on the bus), so the node holds no copy of its
    /// text. `None` while unbound.
    pub fn host(id: u64) -> Option<(gpui::SharedString, bool)> {
        let author = a11y_id(id);
        let answered = plugged(id) && accesskit_unix::embedded_child_answered(&author);
        host_of(plugged(id), answered, author)
    }

    /// `host`'s rule: bound, the node takes the author id; read in place only once the
    /// page answered.
    fn host_of(
        bound: bool,
        answered: bool,
        author: gpui::SharedString,
    ) -> Option<(gpui::SharedString, bool)> {
        bound.then_some((author, answered))
    }

    /// The view an author id is (`a11y_id`'s inverse).
    fn view_of(author: &str) -> Option<u64> {
        author.strip_prefix("nimbra-web-")?.parse().ok()
    }

    /// Puts view `id`'s page, `<bus name>:<object path>` as WebKit says it, under its node;
    /// whether it was not there before.
    pub(super) fn plug(id: u64, plug: &str) -> bool {
        let Some((bus, path)) = split(plug) else {
            return false;
        };
        // The view is drawn again when its page answers, or no longer is answered, so its
        // node drops or takes back its copy (`host`).
        static OBSERVING: std::sync::Once = std::sync::Once::new();
        OBSERVING.call_once(|| {
            accesskit_unix::on_embedded_child_answered(|author| {
                if let Some(id) = view_of(author) {
                    super::tell(super::Event::Plugged(id));
                }
            })
        });
        accesskit_unix::set_embedded_child(&a11y_id(id), Some((bus, path)));
        let mut plugged = PLUGGED.lock().unwrap_or_else(PoisonError::into_inner);
        plugged.get_or_insert_with(HashSet::new).insert(id)
    }

    /// Takes view `id`'s page out (its view or web process gone); whether it was there.
    pub(super) fn unplug(id: u64) -> bool {
        let was = {
            let mut plugged = PLUGGED.lock().unwrap_or_else(PoisonError::into_inner);
            plugged.as_mut().is_some_and(|ids| ids.remove(&id))
        };
        if was {
            accesskit_unix::set_embedded_child(&a11y_id(id), None);
        }
        was
    }

    /// WebKit's plug id, `<bus name>:<object path>`, split; `None` for anything WebKit
    /// doesn't say. The page is embedded from whatever this names, so it takes only the two
    /// names WebKit's web process has on the accessibility bus: its unique name (`:1.42`),
    /// or the one a sandboxed web process owns, `<app id>.Sandboxed.WebProcess-<id>` with
    /// our own app id; and a valid object path. Never another app's object.
    fn split(plug: &str) -> Option<(&str, &str)> {
        let at = plug.find(":/")?;
        let (bus, path) = (&plug[..at], &plug[at + 1..]);
        (webkits_bus_name(bus) && object_path(path) && path != "/").then_some((bus, path))
    }

    /// A unique bus name (`:1.42`), or our sandboxed web process's.
    fn webkits_bus_name(bus: &str) -> bool {
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if let Some(unique) = bus.strip_prefix(':') {
            return unique
                .split_once('.')
                .is_some_and(|(a, b)| digits(a) && digits(b));
        }
        let sandboxed = format!("{}.Sandboxed.WebProcess-", crate::freedesktop::APP_ID);
        bus.strip_prefix(sandboxed.as_str()).is_some_and(|id| {
            !id.is_empty()
                && bus.len() <= 255
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
    }

    /// D-Bus's object path: `/`, or `/`-separated non-empty parts of `[A-Za-z0-9_]`.
    fn object_path(path: &str) -> bool {
        path == "/"
            || path.strip_prefix('/').is_some_and(|rest| {
                rest.split('/').all(|part| {
                    !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                })
            })
    }

    #[cfg(test)]
    mod tests {
        use super::{a11y_id, host_of, split, view_of};

        #[test]
        fn a_bound_page_is_read_in_place_only_once_it_answered() {
            let author = a11y_id(7);
            // Unbound: the node is the app's, with its copy.
            assert_eq!(host_of(false, false, author.clone()), None);
            // Bound (no screen reader yet, or the page not on the bus): the node takes the
            // page's author id, for the adapter to find it, and keeps its copy.
            assert_eq!(
                host_of(true, false, author.clone()),
                Some((author.clone(), false))
            );
            // Answered: read there, the copy goes.
            assert_eq!(host_of(true, true, author.clone()), Some((author, true)));
            // An author id back to its view, and nothing else.
            assert_eq!(view_of(&a11y_id(42)), Some(42));
            assert_eq!(view_of("compose-body"), None);
            assert_eq!(view_of("nimbra-web-x"), None);
        }

        #[test]
        fn splits_webkits_plug_id() {
            assert_eq!(
                split("com.riangle.nimbra.Sandboxed.WebProcess-1a2b:/org/a11y/webkit/accessible/7"),
                Some((
                    "com.riangle.nimbra.Sandboxed.WebProcess-1a2b",
                    "/org/a11y/webkit/accessible/7"
                ))
            );
            assert_eq!(
                split(":1.42:/org/a11y/webkit/accessible/root"),
                Some((":1.42", "/org/a11y/webkit/accessible/root"))
            );
            assert_eq!(split("no-path"), None);
            assert_eq!(split(":/"), None);
            assert_eq!(split("bus:/"), None);
        }

        #[test]
        fn takes_only_webkits_own_bus_names_and_valid_paths() {
            let path = ":/org/a11y/webkit/accessible/7";
            // Another app's well-known name, or anyone's, is never embedded.
            for bus in [
                "org.a11y.atspi.Registry",
                "org.gnome.Shell",
                "org.other.app.Sandboxed.WebProcess-1",
                "com.riangle.nimbra",
                "com.riangle.nimbra.Sandboxed.WebProcess-",
                "com.riangle.nimbra.Sandboxed.WebProcess-1.2",
                "xcom.riangle.nimbra.Sandboxed.WebProcess-1",
                ":1",
                ":1.",
                ":a.b",
                ":1.42.3",
            ] {
                assert_eq!(split(&format!("{bus}{path}")), None, "{bus}");
            }
            // Paths D-Bus would refuse.
            for bad in [
                ":1.42:/org//a11y",
                ":1.42:/org/a11y/",
                ":1.42:/org/a11y-x",
                ":1.42:/org/a11y.x",
                ":1.42:/org/a11y x",
                ":1.42:/",
            ] {
                assert_eq!(split(bad), None, "{bad}");
            }
            assert_eq!(
                split(":1.42:/org/a11y/webkit/accessible/root_1"),
                Some((":1.42", "/org/a11y/webkit/accessible/root_1"))
            );
        }
    }
}

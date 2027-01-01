//! Blitz on Linux: emails laid out and painted in Rust (Stylo, Taffy, Parley, vello_cpu),
//! on a thread of the app's own, and drawn by the app in its own frame as WPE's are
//! (`super::wpe`). The other engine emails can be shown with, as the user picks
//! (`super::linux::engine`).
//!
//! - The emails' documents live only on Blitz's thread ("nimbra-blitz", `doc.rs`); the app
//!   hands it work with `run_on`, and what it says comes back to the main thread as
//!   `Event`s, handled by the task `install` starts.
//! - Its frames are WPE's: tiles of `tiles::TILE` device pixels, BGRA, posted to
//!   `tiles::PENDING` and painted by `tiles::Frame`. Only the tiles near what shows are
//!   painted.
//! - No script of the email's or Nimbra's runs: Blitz has none. What a page asks for goes
//!   through `net.rs`.
//! - A panic in Blitz is the email's, not the app's: the email shows in Nimbra's own reader
//!   instead (`Event::Ended`, as a web view that went away), as does one too big to lay out.

mod copy;
mod dark;
mod doc;
mod find;
mod gifs;
mod net;
mod view;

use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Weak;
use std::sync::{OnceLock, mpsc};
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::AppContext as _;

use crate::webview::tiles::PENDING;
use doc::EmailDoc;
pub use view::BlitzView;

/// The first id of Blitz's views: apart from WPE's (from 1) and its editors' (from 2^62),
/// as their frames share `tiles::PENDING`.
const FIRST_ID: u64 = 1 << 61;

/// What Blitz's thread is handed.
enum Job {
    /// Readies the thread for the first email (`warm`).
    Warm,
    Make(u64),
    Hover(u64, doc::PointerAt),
    Run(u64, Box<dyn FnOnce(&mut EmailDoc) + Send>),
    Forget(u64),
}

static WORK: OnceLock<mpsc::Sender<Job>> = OnceLock::new();

/// Hands Blitz's thread a job, starting it the first time; false when it could not start.
fn send(job: Job) -> bool {
    let work = WORK.get_or_init(|| {
        let (send, receive) = mpsc::channel();
        let started = std::thread::Builder::new()
            .name("nimbra-blitz".into())
            .spawn(move || work(receive));
        if let Err(error) = started {
            eprintln!("nimbra: Blitz's thread did not start: {error}");
        }
        send
    });
    work.send(job).is_ok()
}

/// Readies Blitz's thread for the first email, in the background: its fonts found and its
/// engine started, which the first email would otherwise wait for. Once; at launch when
/// Blitz is the engine, or when it is chosen.
pub fn warm() {
    static WARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !WARMED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        send(Job::Warm);
    }
}

/// Runs `work` on view `id`'s document on Blitz's thread, if it is still there.
fn run_on(id: u64, work: impl FnOnce(&mut EmailDoc) + Send + 'static) {
    send(Job::Run(id, Box::new(work)));
}

/// Blitz's thread: does the jobs it is handed, a burst at a time, then lays out and paints
/// what shows of what the burst changed, once. When no job waits, the tiles ahead are
/// painted, one email at a time: around what shows first, then the first screen of the
/// emails loaded ahead, hidden, in the order they came.
fn work(jobs: mpsc::Receiver<Job>) {
    let mut docs: HashMap<u64, EmailDoc> = HashMap::new();
    let mut touched: Vec<u64> = Vec::new();
    let mut behind: Vec<u64> = Vec::new();
    // Stop taking jobs periodically so a continuous pointer stream cannot starve paint.
    let mut batch = Vec::with_capacity(64);
    loop {
        // Emails that show and move by themselves are drawn again when their next frame is
        // due; the tiles ahead are not held up by them.
        let due = docs.values_mut().filter_map(EmailDoc::due).min();
        let first = if let Some(due) = due {
            let wait = if behind.is_empty() {
                due.saturating_duration_since(Instant::now())
            } else {
                Duration::ZERO
            };
            match jobs.recv_timeout(wait) {
                Ok(job) => Some(job),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
                Err(mpsc::RecvTimeoutError::Timeout) => None,
            }
        } else if behind.is_empty() {
            match jobs.recv() {
                Ok(job) => Some(job),
                Err(_) => return,
            }
        } else {
            jobs.try_recv().ok()
        };
        let idle = first.is_none();
        if due.is_some_and(|due| due <= Instant::now()) {
            for (id, doc) in &mut docs {
                if doc.due().is_some_and(|due| due <= Instant::now())
                    && doc.tick()
                    && !touched.contains(id)
                {
                    touched.push(*id);
                }
            }
        }
        for job in first.into_iter().chain(jobs.try_iter()).take(64) {
            if let Job::Hover(id, at) = &job
                && let Some(Job::Hover(previous, last)) = batch.last_mut()
                && id == previous
            {
                *last = *at;
            } else {
                batch.push(job);
            }
        }
        for job in batch.drain(..) {
            match job {
                Job::Hover(id, at) => {
                    let Some(doc) = docs.get_mut(&id) else {
                        continue;
                    };
                    if catch_unwind(AssertUnwindSafe(|| doc.pointer(at))).is_err() {
                        failed(&mut docs, id);
                    } else if !touched.contains(&id) {
                        touched.push(id);
                    }
                }
                Job::Warm => {
                    // A panic here is no email's: the first one just takes longer.
                    let _ = catch_unwind(doc::warm);
                }
                Job::Make(id) => {
                    docs.insert(id, EmailDoc::new(id));
                }
                Job::Forget(id) => {
                    docs.remove(&id);
                    touched.retain(|&other| other != id);
                    behind.retain(|&other| other != id);
                }
                Job::Run(id, work) => {
                    let Some(doc) = docs.get_mut(&id) else {
                        continue;
                    };
                    if catch_unwind(AssertUnwindSafe(|| work(doc))).is_err() {
                        failed(&mut docs, id);
                    } else if !touched.contains(&id) {
                        touched.push(id);
                    }
                }
            }
        }
        for id in std::mem::take(&mut touched) {
            let Some(doc) = docs.get_mut(&id) else {
                continue;
            };
            match catch_unwind(AssertUnwindSafe(|| {
                doc.settle();
                doc.paint(false)
            })) {
                Err(_) => failed(&mut docs, id),
                Ok(true) if !behind.contains(&id) => behind.push(id),
                Ok(_) => {}
            }
        }
        // One email, then the jobs again: one that came meanwhile goes first.
        if idle && !behind.is_empty() {
            let at = behind
                .iter()
                .position(|id| docs.get(id).is_some_and(EmailDoc::shows))
                .unwrap_or(0);
            let id = behind.remove(at);
            if let Some(doc) = docs.get_mut(&id)
                && catch_unwind(AssertUnwindSafe(|| doc.paint(true))).is_err()
            {
                failed(&mut docs, id);
            }
        }
    }
}

/// Blitz panicked on view `id`'s email: it is let go of, and the app told.
fn failed(docs: &mut HashMap<u64, EmailDoc>, id: u64) {
    eprintln!("nimbra: Blitz could not show an email: it shows in Nimbra's own reader");
    if let Some(doc) = docs.remove(&id) {
        // Its drop may be what panics again.
        let _ = catch_unwind(AssertUnwindSafe(move || drop(doc)));
    }
    tell(Event::Failed(id));
}

/// The fonts every email starts from: the system's, found once (a scan takes a while), and
/// Geist, which the web views are given in every page (`webview::geist`), registered once
/// with the weights those pages give it.
fn fonts() -> blitz_dom::FontContext {
    static FONTS: OnceLock<blitz_dom::FontContext> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            use parley::fontique::{
                Blob, Collection, CollectionOptions, FontInfoOverride, FontWeight, SourceCache,
            };
            let mut fonts = blitz_dom::FontContext {
                source_cache: SourceCache::new_shared(),
                collection: Collection::new(CollectionOptions {
                    shared: false,
                    system_fonts: true,
                }),
            };
            for (bytes, weight) in super::GEIST.into_iter().zip([400., 600.]) {
                fonts.collection.register_fonts(
                    Blob::new(std::sync::Arc::new(bytes)),
                    Some(FontInfoOverride {
                        family_name: Some("Geist"),
                        weight: Some(FontWeight::new(weight)),
                        ..Default::default()
                    }),
                );
            }
            fonts
        })
        .clone()
}

/// What Blitz's thread tells the main thread.
enum Event {
    /// A view has a frame waiting (`tiles::PENDING`).
    Frame(u64),
    /// Laid out, or laid out again at another height: the app measures it.
    Loaded(u64),
    /// Blitz could not show it (a panic, or too big): the app shows its own reader.
    Failed(u64),
    Hovered(u64, Option<String>),
    Cursor(u64, cursor_icon::CursorIcon),
    /// A clicked link to open (already checked: `leaves_app`).
    Open(u64, String),
    /// A right-click: the link and the picture under it (their addresses), and whether
    /// something is selected.
    Menu(u64, Option<String>, Option<String>, bool),
    /// Text to copy, and the same as HTML.
    Copied(String, String),
    /// The text selected as the main button was let go (`crate::primary`).
    Selected(String),
    /// A sideways scroll none of the email's own boxes took (points): the whole email's.
    Sideways(u64, f32),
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

/// Starts handling what Blitz says, on the main thread. Once, at launch; without it no
/// Blitz view is made (tests).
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
            while let Ok(more) = received.try_recv() {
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

fn handle(batch: Vec<Event>, cx: &mut gpui::App) {
    let mut redraws: Vec<(gpui::AnyWindowHandle, Option<gpui::EntityId>)> = Vec::new();
    let shared = |id: u64| VIEWS.with(|views| views.borrow().get(&id).and_then(Weak::upgrade));
    for event in batch {
        match event {
            Event::Frame(id) => {
                if let Some(view) = shared(id)
                    && let Some(drawn) = PENDING.take(id)
                {
                    view.frame.borrow_mut().take(drawn);
                    let redraw = (view.window, view.drawn_in.get());
                    if !redraws.contains(&redraw) {
                        redraws.push(redraw);
                    }
                }
            }
            Event::Loaded(id) => {
                if let Some(view) = shared(id) {
                    (view.loaded)();
                }
            }
            Event::Failed(id) => {
                if let Some(view) = shared(id) {
                    view.failed.set(true);
                    (view.ended)();
                }
            }
            Event::Hovered(id, link) => {
                if let Some(view) = shared(id) {
                    (view.hovered)(super::peeked(link.as_deref()));
                }
            }
            Event::Cursor(id, icon) => {
                if let Some(view) = shared(id)
                    && view.set_cursor(icon)
                {
                    let redraw = (view.window, view.drawn_in.get());
                    if !redraws.contains(&redraw) {
                        redraws.push(redraw);
                    }
                }
            }
            Event::Open(id, link) => {
                if let Some(view) = shared(id) {
                    let account = view.account.borrow().clone();
                    super::follow_link(&link, account, view.window);
                }
            }
            Event::Menu(id, link, image, selected) => {
                if let Some(view) = shared(id) {
                    super::menu::open_menu(view.menu(link, image, selected), cx);
                }
            }
            Event::Copied(text, html) => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_html(text, html))
            }
            Event::Selected(text) => crate::primary::offer(text, cx),
            Event::Sideways(id, dx) => {
                if let Some(view) = shared(id)
                    && view.scroll_sideways(dx)
                {
                    let redraw = (view.window, view.drawn_in.get());
                    if !redraws.contains(&redraw) {
                        redraws.push(redraw);
                    }
                }
            }
        }
    }
    for (window, view) in redraws {
        redraw(window, view, cx);
    }
}

/// Draws an email again after a change that is its alone (a tile, the pointer's shape, a
/// sideways scroll): the view it was drawn in (a reading pane, a composer's quote), not the
/// whole window, which would draw the sidebar and the list again too (cached views skip
/// that otherwise). Before its first frame, the window.
pub(super) fn redraw(
    window: gpui::AnyWindowHandle,
    drawn_in: Option<gpui::EntityId>,
    cx: &mut gpui::App,
) {
    match drawn_in {
        Some(view) => cx.notify(view),
        None => {
            let _ = cx.update_window(window, |_, window, _| window.refresh());
        }
    }
}

//! `NIMBRA_BENCH=<file>`: on the sample mailbox (`NIMBRA_DEMO=1`), the app times itself
//! through what is felt as speed, then writes the times (milliseconds, as JSON) to the file
//! and quits. Run it once per engine (`NIMBRA_HTML`, `NIMBRA_EDITOR`); `NIMBRA_DEMO_HTML_DIR`
//! gives the sample's messages real emails to show.
//!
//! What is timed, each from the moment the app acts to the first moment the result is ready
//! to show (polled every millisecond, so to within about one; `poll` says how long a wait
//! between two looks really took):
//! - `first`: from `main` to the first conversation's open email, at launch (opened as
//!   `NIMBRA_OPEN` would);
//! - `next`, `prev`: to the next and back to the previous conversation's open emails;
//! - `reply_first`, `reply`: Reply to the editor showing the message, its first time (the
//!   editor is made) and the times after;
//! - `unfold_first`, `unfold`: the reply's quote unfolded (Nimbra's own editor only; the
//!   web view's page folds its quote itself, out of the app's sight).
//!
//! "Ready to show" is as far as the app can see. Where the app draws the email (Blitz, and
//! WPE WebKit on Linux) its first tiles are drawn. WebView2 draws itself, on its own: it has
//! loaded, and its pixels come after that. So WebView2's times are, if anything, short of
//! when its email is on the screen.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui::{AsyncApp, WeakEntity};

use super::Nimbra;
use super::composer::ComposeKind;

static START: OnceLock<Instant> = OnceLock::new();

/// Called first thing in `main`: where `first` is timed from.
pub fn started() {
    START.get_or_init(Instant::now);
}

/// The file the times go to, when `NIMBRA_BENCH` asks for them.
pub fn file() -> Option<std::path::PathBuf> {
    let path = std::env::var_os("NIMBRA_BENCH")?;
    (!path.is_empty()).then(|| path.into())
}

/// How many conversations it steps through each way.
const STEPS: usize = 10;
/// How many replies it opens (each unfolds its quote `UNFOLDS` times).
const REPLIES: usize = 5;
const UNFOLDS: usize = 4;
/// What is not ready by then is written down as not ready (`null`).
const GIVE_UP: Duration = Duration::from_secs(20);
/// Between steps, as a reader would leave between keys: what is done ahead has its time.
const PAUSE: Duration = Duration::from_millis(400);

#[derive(Default, serde::Serialize)]
struct Times {
    engine: String,
    editor: String,
    first: Option<f64>,
    next: Vec<Option<f64>>,
    prev: Vec<Option<f64>>,
    reply_first: Option<f64>,
    reply: Vec<Option<f64>>,
    unfold_first: Option<f64>,
    unfold: Vec<Option<f64>>,
    /// Steps that showed no email of the app's (plain-text messages), left out of `next`
    /// and `prev`.
    skipped: usize,
    /// How long one wait between two looks took, on average: what the times are measured to.
    poll: Option<f64>,
}

fn ms(d: Duration) -> f64 {
    (d.as_secs_f64() * 1e4).round() / 10.
}

/// Runs the sequence, writes `out` and quits.
pub async fn run(this: WeakEntity<Nimbra>, out: std::path::PathBuf, cx: &mut AsyncApp) {
    let mut times = Times {
        engine: engine_name(),
        editor: String::new(),
        ..Times::default()
    };
    let start = *START.get_or_init(Instant::now);
    // Windows' timers tick every 15.6 ms unless asked: the looks every millisecond would come
    // every tick, and every time end on one. Asked for 1 ms for the rest of the run.
    #[cfg(target_os = "windows")]
    // SAFETY: a plain call; the period is let go of when the process ends.
    unsafe {
        windows::Win32::Media::timeBeginPeriod(1);
    }
    let polled = Instant::now();
    for _ in 0..20 {
        cx.background_executor()
            .timer(Duration::from_millis(1))
            .await;
    }
    times.poll = Some(ms(polled.elapsed() / 20));
    // First: the open email, however long the launch takes.
    times.first = until(&this, cx, start, |n| {
        let (syncs, open, ready) = n.mail_views.open_ready();
        syncs > 0 && open > 0 && ready
    })
    .await;
    pause(cx, Duration::from_secs(2)).await;
    for (delta, into) in [(1, &mut times.next), (-1, &mut times.prev)] {
        for _ in 0..STEPS {
            let Ok(before) = this.update(cx, |n, cx| {
                let before = n.mail_views.open_ready().0;
                n.step(delta, cx);
                before
            }) else {
                return;
            };
            let at = Instant::now();
            let mut empty = false;
            let took = until(&this, cx, at, |n| {
                let (syncs, open, ready) = n.mail_views.open_ready();
                empty = open == 0;
                syncs > before && ready
            })
            .await;
            if empty {
                times.skipped += 1;
            } else {
                into.push(took);
            }
            pause(cx, PAUSE).await;
        }
    }
    replies(&this, &mut times, cx).await;
    let json = serde_json::to_string_pretty(&times).unwrap_or_default();
    if let Err(error) = std::fs::write(&out, json) {
        eprintln!(
            "nimbra: NIMBRA_BENCH={} not written: {error}",
            out.display()
        );
    }
    // A moment for whoever reads the file to count the processes and their memory, as they
    // are with a reply open.
    pause(cx, Duration::from_secs(5)).await;
    let _ = this.update(cx, |n, cx| n.close_compose(cx));
    cx.update(|cx| cx.quit());
}

async fn replies(this: &WeakEntity<Nimbra>, times: &mut Times, cx: &mut AsyncApp) {
    for reply in 0..REPLIES {
        let Ok(serial) = this.update(cx, |n, cx| {
            if n.aim(cx) {
                n.open_compose(ComposeKind::Reply, cx);
            }
            n.compose.as_ref().map(|c| c.serial)
        }) else {
            return;
        };
        let Some(serial) = serial else {
            eprintln!("nimbra: NIMBRA_BENCH: no reply opened");
            return;
        };
        let took = until(this, cx, Instant::now(), |n| {
            n.editor_shown == Some(serial) && n.editor_painted
        })
        .await;
        if reply == 0 {
            times.reply_first = took;
            times.editor = this.update(cx, |n, _| editor_name(n)).unwrap_or_default();
        } else {
            times.reply.push(took);
        }
        pause(cx, PAUSE).await;
        for unfold in 0..UNFOLDS {
            let Some(took) = toggle_quote(this, cx).await else {
                break;
            };
            if reply == 0 && unfold == 0 {
                times.unfold_first = took;
            } else {
                times.unfold.push(took);
            }
            pause(cx, PAUSE).await;
            // Folded again, for the next one.
            let _ = toggle_quote(this, cx).await;
            pause(cx, PAUSE).await;
        }
        if reply + 1 < REPLIES {
            let _ = this.update(cx, |n, cx| n.close_compose(cx));
            pause(cx, PAUSE).await;
        }
    }
}

/// Unfolds (or folds) the open reply's quote; the time until it shows, when unfolded.
/// `None` where the editor folds its quote itself.
async fn toggle_quote(this: &WeakEntity<Nimbra>, cx: &mut AsyncApp) -> Option<Option<f64>> {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        let toggled = this
            .update(cx, |n, cx| {
                let done = n.editor.as_ref().is_some_and(|e| e.toggle_quote());
                cx.notify();
                done
            })
            .unwrap_or(false);
        if !toggled {
            return None;
        }
        let at = Instant::now();
        let opened = this
            .update(cx, |n, _| n.editor.as_ref().is_some_and(|e| e.quote_open()))
            .unwrap_or(false);
        if !opened {
            return Some(None);
        }
        Some(
            until(this, cx, at, |n| {
                n.editor.as_ref().is_some_and(|e| e.quote_shown())
            })
            .await,
        )
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (this, cx);
        None
    }
}

/// Polls `ready` every millisecond; the time from `since` until it holds.
async fn until(
    this: &WeakEntity<Nimbra>,
    cx: &mut AsyncApp,
    since: Instant,
    mut ready: impl FnMut(&Nimbra) -> bool,
) -> Option<f64> {
    loop {
        match this.update(cx, |n, _| ready(n)) {
            Ok(true) => return Some(ms(since.elapsed())),
            Ok(false) => {}
            Err(_) => return None,
        }
        if since.elapsed() > GIVE_UP {
            return None;
        }
        cx.background_executor()
            .timer(Duration::from_millis(1))
            .await;
    }
}

async fn pause(cx: &mut AsyncApp, time: Duration) {
    cx.background_executor().timer(time).await;
}

fn engine_name() -> String {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        use crate::webview::switch::{Engine, engine};
        match engine() {
            Engine::Blitz => "blitz".into(),
            Engine::WebView if cfg!(target_os = "windows") => "webview2".into(),
            Engine::WebView => "webkit".into(),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        "webview".into()
    }
}

fn editor_name(n: &Nimbra) -> String {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    if n.editor.as_ref().is_some_and(|e| e.is_native()) {
        return "native".into();
    }
    if n.editor.is_some() {
        "webview".into()
    } else {
        "plain".into()
    }
}

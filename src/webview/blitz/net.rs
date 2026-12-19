//! What a Blitz email asks of the world, answered on the app's terms: its requests
//! (`MailNet`), its link clicks (`MailNavigation`), and its redraws and pointer shape
//! (`MailShell`). The same rules as the web views' (`super::super`):
//!
//! - `data:` (pictures, and Nimbra's own fonts) is always answered from the URL itself.
//! - Remote pictures load only when the user asked for them, only over HTTPS (an `http:`
//!   one is asked for at its `https:` address, as `upgrade-insecure-requests` does), and
//!   only through `rich::fetch_image`: public hosts, a size cap, a timeout.
//! - Everything else (style sheets, `@import`, fonts from the web, frames) is refused.
//!
//! Every request gets an answer, refused ones included: Blitz waits for a style sheet it
//! never hears back about and paints nothing until then.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use blitz_traits::navigation::{NavigationOptions, NavigationProvider};
use blitz_traits::net::{NetHandler, NetProvider, Request};
use blitz_traits::shell::ShellProvider;
use cursor_icon::CursorIcon;

use super::{Event, tell};

/// The most remote pictures fetched at once, over all emails.
const FETCHES: usize = 4;

/// The most remote pictures one email loads: past it, the rest stay out (as alt text).
const PICTURES: usize = 200;

/// Answers an email's requests (see the module).
pub(super) struct MailNet {
    /// Whether the user asked for its remote pictures.
    images: bool,
    /// Pictures asked for so far.
    asked: AtomicUsize,
    /// Set when the email is let go of: fetches not started yet are dropped.
    gone: Arc<AtomicBool>,
}

impl MailNet {
    pub(super) fn new(images: bool, gone: Arc<AtomicBool>) -> Self {
        Self {
            images,
            asked: AtomicUsize::new(0),
            gone,
        }
    }
}

impl NetProvider for MailNet {
    fn fetch(&self, _doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = request.url.to_string();
        match request.url.scheme() {
            "data" => match decode_data(&url) {
                Some(bytes) => handler.bytes(url, bytes.into()),
                None => handler.error(url, "a data: URL that does not decode".into()),
            },
            "https" | "http"
                if self.images && self.asked.fetch_add(1, Ordering::Relaxed) < PICTURES =>
            {
                let mut https = request.url.clone();
                if https.scheme() == "http" && https.set_scheme("https").is_err() {
                    return handler.error(url, "no https address".into());
                }
                fetch(https.to_string(), url, handler, self.gone.clone());
            }
            _ => handler.error(url, "not loaded in mail".into()),
        }
    }
}

/// The bytes of a `data:` URL.
pub(super) fn decode_data(url: &str) -> Option<Vec<u8>> {
    let data = data_url::DataUrl::process(url).ok()?;
    data.decode_to_vec().ok().map(|(bytes, _)| bytes)
}

/// A remote picture's fetch, waiting for one of the fetching threads.
struct Fetch {
    url: String,
    /// The address the email named, which Blitz knows the picture by.
    named: String,
    handler: Box<dyn NetHandler>,
    gone: Arc<AtomicBool>,
}

/// Hands `url` to the fetching threads (started the first time), which answer `handler`.
fn fetch(url: String, named: String, handler: Box<dyn NetHandler>, gone: Arc<AtomicBool>) {
    static QUEUE: std::sync::OnceLock<Mutex<mpsc::Sender<Fetch>>> = std::sync::OnceLock::new();
    let queue = QUEUE.get_or_init(|| {
        let (send, receive) = mpsc::channel::<Fetch>();
        let receive = Arc::new(Mutex::new(receive));
        for n in 0..FETCHES {
            let receive = receive.clone();
            let _ = std::thread::Builder::new()
                .name(format!("nimbra-blitz-net-{n}"))
                .spawn(move || {
                    loop {
                        let next = receive
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .recv();
                        let Ok(job) = next else { return };
                        if job.gone.load(Ordering::Relaxed) {
                            job.handler.error(job.named, "the email is gone".into());
                            continue;
                        }
                        match nimbra_core::rich::fetch_image(&job.url) {
                            Ok((_, bytes)) => job.handler.bytes(job.named, bytes.into()),
                            Err(error) => job.handler.error(job.named, error.to_string()),
                        }
                    }
                });
        }
        Mutex::new(send)
    });
    let job = Fetch {
        url,
        named,
        handler,
        gone,
    };
    let sent = queue
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .send(job);
    if let Err(mpsc::SendError(job)) = sent {
        job.handler.error(job.named, "no fetching thread".into());
    }
}

/// An email's link clicks and form posts: a clicked link that may leave the app goes to
/// the app (`Event::Open`), which follows it; nothing else goes anywhere.
pub(super) struct MailNavigation {
    pub(super) id: u64,
}

impl NavigationProvider for MailNavigation {
    fn navigate_to(&self, options: NavigationOptions) {
        // Blitz navigates only for a link that was clicked or a form that was sent. A form
        // never sends anything: mail is not a place to post data from.
        if options.method != blitz_traits::net::Method::GET
            || !matches!(options.document_resource, blitz_traits::net::Body::Empty)
        {
            return;
        }
        let link = options.url.to_string();
        if crate::webview::leaves_app(&link, true) {
            tell(Event::Open(self.id, link));
        }
    }
}

/// What Blitz tells its window: a resource arrived (lay out and draw again) and the shape
/// the pointer is to have.
pub(super) struct MailShell {
    pub(super) id: u64,
    /// Set while a redraw asked for waits: Blitz asks again and again (each hover does).
    pub(super) woken: Arc<AtomicBool>,
}

impl ShellProvider for MailShell {
    fn request_redraw(&self) {
        if !self.woken.swap(true, Ordering::Relaxed) {
            super::run_on(self.id, |doc| doc.wake());
        }
    }

    fn set_cursor(&self, icon: Option<CursorIcon>) {
        tell(Event::Cursor(self.id, icon.unwrap_or_default()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_urls_decode_and_others_do_not() {
        assert_eq!(
            decode_data("data:text/plain;base64,aGk=").as_deref(),
            Some(&b"hi"[..])
        );
        assert_eq!(decode_data("https://example.com/a.png"), None);
    }
}

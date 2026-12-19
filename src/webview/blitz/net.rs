//! What a Blitz email asks of the world, answered on the app's terms: its requests
//! (`MailNet`), its link clicks (`MailNavigation`), and its redraws and pointer shape
//! (`MailShell`). The same rules as the web views' (`super::super`):
//!
//! - A `data:` picture is always answered from the URL itself; any other `data:` URL (a
//!   style sheet, a page) is refused.
//! - Remote pictures load only when the user asked for them, only over HTTPS (an `http:`
//!   one is asked for at its `https:` address, as `upgrade-insecure-requests` does), and
//!   only through `rich::fetch_image`: public hosts, a size cap, a timeout.
//! - Style sheets and `@import` are refused by what they accept (`text/css`). Fonts from
//!   the web and frames ask as a CSS picture does, so they never get this far: the page
//!   is made inert first (`inert`).
//! - A form is never sent, by GET or POST: only a clicked link leaves.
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
    /// Its remote fetches not answered yet.
    loading: Arc<AtomicUsize>,
}

impl MailNet {
    pub(super) fn new(images: bool, gone: Arc<AtomicBool>, loading: Arc<AtomicUsize>) -> Self {
        Self {
            images,
            asked: AtomicUsize::new(0),
            gone,
            loading,
        }
    }
}

/// Whether a request is for a style sheet (`<link>`, `@import`): what it accepts says so.
fn is_style_sheet(request: &Request) -> bool {
    request
        .headers
        .get("accept")
        .and_then(|accept| accept.to_str().ok())
        .is_some_and(|accept| accept.trim_start().starts_with("text/css"))
}

impl NetProvider for MailNet {
    fn fetch(&self, _doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = request.url.to_string();
        if is_style_sheet(&request) {
            return handler.error(url, "no style sheets are loaded in mail".into());
        }
        match request.url.scheme() {
            "data" => match decode_picture(&url) {
                Some(bytes) => handler.bytes(url, bytes.into()),
                None => handler.error(url, "a data: URL that is no picture".into()),
            },
            "https" | "http"
                if self.images && self.asked.fetch_add(1, Ordering::Relaxed) < PICTURES =>
            {
                let mut https = request.url.clone();
                if https.scheme() == "http" && https.set_scheme("https").is_err() {
                    return handler.error(url, "no https address".into());
                }
                fetch(
                    https.to_string(),
                    url,
                    handler,
                    self.gone.clone(),
                    self.loading.clone(),
                );
            }
            _ => handler.error(url, "not loaded in mail".into()),
        }
    }
}

/// The bytes of a `data:` URL that holds a picture (`image/...`); `None` for any other.
pub(super) fn decode_picture(url: &str) -> Option<Vec<u8>> {
    let data = data_url::DataUrl::process(url).ok()?;
    if !data.mime_type().type_.eq_ignore_ascii_case("image") {
        return None;
    }
    data.decode_to_vec().ok().map(|(bytes, _)| bytes)
}

/// The page as Blitz is to have it: what the web views' policy keeps from loading
/// (`default-src 'none'`, `font-src data:`) never asks, as Blitz's requests for a frame or
/// a font are not told from a CSS picture's. Frames are no frames (`<iframe` is another
/// tag, its content shown as text), and `@font-face` rules are rules no one knows, so
/// they are left out (fonts in `data:` with them: mail seldom has them).
pub(super) fn inert(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut done = 0;
    let mut at = 0;
    while let Some(found) = html[at..].find(['<', '@']).map(|i| at + i) {
        let rest = &bytes[found + 1..];
        let (word, now): (&[u8], &str) = if bytes[found] == b'<' {
            (b"iframe", "<nimbra-frame")
        } else {
            (b"font-face", "@nimbra-font-face")
        };
        let ends =
            |next: Option<&u8>| !next.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'-');
        if rest.len() >= word.len()
            && rest[..word.len()].eq_ignore_ascii_case(word)
            && ends(rest.get(word.len()))
        {
            out.push_str(&html[done..found]);
            out.push_str(now);
            done = found + 1 + word.len();
        }
        at = found + 1;
    }
    out.push_str(&html[done..]);
    out
}

/// A remote picture's fetch, waiting for one of the fetching threads.
struct Fetch {
    url: String,
    /// The address the email named, which Blitz knows the picture by.
    named: String,
    handler: Box<dyn NetHandler>,
    gone: Arc<AtomicBool>,
    /// Its email's count of fetches not answered yet, one less once this one is.
    loading: Arc<AtomicUsize>,
}

/// Hands `url` to the fetching threads (started the first time), which answer `handler`.
fn fetch(
    url: String,
    named: String,
    handler: Box<dyn NetHandler>,
    gone: Arc<AtomicBool>,
    loading: Arc<AtomicUsize>,
) {
    loading.fetch_add(1, Ordering::Relaxed);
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
                        let loading = job.loading.clone();
                        if job.gone.load(Ordering::Relaxed) {
                            job.handler.error(job.named, "the email is gone".into());
                        } else {
                            match nimbra_core::rich::fetch_image(&job.url) {
                                Ok((_, bytes)) => job.handler.bytes(job.named, bytes.into()),
                                Err(error) => job.handler.error(job.named, error.to_string()),
                            }
                        }
                        loading.fetch_sub(1, Ordering::Relaxed);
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
        loading,
    };
    let sent = queue
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .send(job);
    if let Err(mpsc::SendError(job)) = sent {
        job.handler.error(job.named, "no fetching thread".into());
        job.loading.fetch_sub(1, Ordering::Relaxed);
    }
}

/// An email's link clicks and form posts: a clicked link that may leave the app goes to
/// the app (`Event::Open`), which follows it; nothing else goes anywhere.
pub(super) struct MailNavigation {
    pub(super) id: u64,
}

impl NavigationProvider for MailNavigation {
    fn navigate_to(&self, options: NavigationOptions) {
        if let Some(link) = followed(&options) {
            tell(Event::Open(self.id, link));
        }
    }
}

/// The link a navigation follows, when it is a clicked link that may leave the app. Blitz
/// navigates only for a link that was clicked or a form that was sent. A form never sends
/// anything, by GET either (its fields would be in the address): mail is not a place to
/// send data from. A form's navigation names its encoding; a link's has none.
fn followed(options: &NavigationOptions) -> Option<String> {
    if options.content_type.is_some()
        || options.method != blitz_traits::net::Method::GET
        || !matches!(options.document_resource, blitz_traits::net::Body::Empty)
    {
        return None;
    }
    let link = options.url.to_string();
    crate::webview::leaves_app(&link, true).then_some(link)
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
    fn only_data_pictures_decode() {
        assert_eq!(
            decode_picture("data:image/png;base64,aGk=").as_deref(),
            Some(&b"hi"[..])
        );
        assert_eq!(decode_picture("data:text/css,p{color:red}"), None);
        assert_eq!(decode_picture("data:text/html;base64,aGk="), None);
        assert_eq!(decode_picture("https://example.com/a.png"), None);
    }

    #[test]
    fn frames_and_web_fonts_are_made_inert_and_nothing_else() {
        assert_eq!(
            inert("<IFRAME src=x></iframe><iframes><p>@font-face</p>"),
            "<nimbra-frame src=x></iframe><iframes><p>@nimbra-font-face</p>"
        );
        assert_eq!(
            inert("<style>@Font-Face{src:url(https://a/f.woff)}@font-feature-values x{}</style>"),
            "<style>@nimbra-font-face{src:url(https://a/f.woff)}@font-feature-values x{}</style>"
        );
        assert_eq!(inert("a < b @ c"), "a < b @ c");
    }

    /// Answers kept for a test: what was refused, and the bytes given.
    #[derive(Clone, Default)]
    struct Answers(Arc<Mutex<Vec<Result<usize, String>>>>);

    impl NetHandler for Answers {
        fn bytes(self: Box<Self>, _url: String, bytes: bytes::Bytes) {
            self.0.lock().unwrap().push(Ok(bytes.len()));
        }
        fn error(self: Box<Self>, _url: String, error: String) {
            self.0.lock().unwrap().push(Err(error));
        }
    }

    #[test]
    fn style_sheets_are_refused_and_answered_and_pictures_kept() {
        let net = MailNet::new(false, Arc::default(), Arc::default());
        let answers = Answers::default();
        let mut sheet = Request::get("data:text/css,p{}".parse().unwrap());
        sheet
            .headers
            .insert("accept", "text/css,*/*;q=0.1".parse().unwrap());
        net.fetch(0, sheet, Box::new(answers.clone()));
        let picture = Request::get("data:image/gif;base64,R0lG".parse().unwrap());
        net.fetch(0, picture, Box::new(answers.clone()));
        let remote = Request::get("https://example.com/a.png".parse().unwrap());
        net.fetch(0, remote, Box::new(answers.clone()));
        let answers = answers.0.lock().unwrap().clone();
        assert!(answers[0].is_err());
        assert_eq!(answers[1], Ok(3));
        // Pictures were not asked for: refused, without a fetch.
        assert!(answers[2].is_err());
    }

    #[test]
    fn a_form_never_leaves_by_get_either() {
        let url: url::Url = "https://example.com/?q=secret".parse().unwrap();
        // As Blitz sends a GET form (`form.rs`): its fields in the address, no body.
        let form = NavigationOptions::new(
            url.clone(),
            Some("application/x-www-form-urlencoded".into()),
            0,
        );
        assert_eq!(followed(&form), None);
        let mailto = NavigationOptions::new(
            "mailto:a@example.com?body=x".parse().unwrap(),
            Some("text/plain".into()),
            0,
        );
        assert_eq!(followed(&mailto), None);
        // A clicked link, as `events/pointer.rs` makes it.
        let link = NavigationOptions::new(url.clone(), None, 0);
        assert_eq!(followed(&link), Some(url.to_string()));
    }
}

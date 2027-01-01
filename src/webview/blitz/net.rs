//! What a Blitz email asks of the world, answered on the app's terms: its requests
//! (`MailNet`), its link clicks (`MailNavigation`), and its redraws and pointer shape
//! (`MailShell`). The same rules as the web views' (`super::super`):
//!
//! - A `data:` picture is always answered from the URL itself; any other `data:` URL (a
//!   style sheet, a page) is refused.
//! - Remote pictures load only when the user asked for them: until then their fetches are
//!   kept, and sent if they are asked for later (`MailNet::allow`), without the email being
//!   read and laid out again. They load only over HTTPS (an `http:` one is asked for at its
//!   `https:` address, as `upgrade-insecure-requests` does), and only through
//!   `rich::fetch_image`: public hosts, a size cap, a timeout.
//! - Style sheets and `@import` are refused by what they accept (`text/css`). Frames ask
//!   as a CSS picture does, so the page is made inert first (`inert`). Fonts from the web
//!   ask so too, but only while the email is parsed: its remote fetches wait until then,
//!   and those its style sheets name as a font's are refused (`MailNet::release`).
//! - A form is never sent, by GET or POST: only a clicked link leaves.
//!
//! Every request but a picture's that is kept gets an answer, refused ones included: Blitz
//! waits for a style sheet it never hears back about and paints nothing until then. A picture
//! not in yet is drawn as one refused is.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use blitz_dom::BaseDocument;
use blitz_traits::navigation::{NavigationOptions, NavigationProvider};
use blitz_traits::net::{NetHandler, NetProvider, Request};
use blitz_traits::shell::ShellProvider;
use cursor_icon::CursorIcon;

use super::gifs::Brought;
use super::{Event, tell};

/// The most remote pictures fetched at once, over all emails.
const FETCHES: usize = 4;

/// The most remote pictures one email loads: past it, the rest stay out (as alt text).
const PICTURES: usize = 200;

/// Answers an email's requests (see the module).
pub(super) struct MailNet {
    /// Whether the user asked for its remote pictures.
    images: AtomicBool,
    /// Until they do (`allow`): the fetches of its remote pictures. None has gone out.
    withheld: Mutex<Vec<Held>>,
    /// Remote pictures fetched so far (`PICTURES`). A web font refused is not one.
    asked: AtomicUsize,
    /// Set when the email is let go of: fetches not started yet are dropped.
    gone: Arc<AtomicBool>,
    /// Its remote fetches not answered yet.
    loading: Arc<AtomicUsize>,
    /// Until the email is parsed (`release`): its remote fetches, as `fetch` takes them.
    held: Mutex<Option<Vec<Held>>>,
    /// Where the GIFs that come in go too, to be played.
    gifs: Brought,
}

/// A remote fetch held: the address to fetch, the one the email named, and who to answer.
type Held = (String, String, Box<dyn NetHandler>);

impl MailNet {
    pub(super) fn new(
        images: bool,
        gone: Arc<AtomicBool>,
        loading: Arc<AtomicUsize>,
        gifs: Brought,
    ) -> Self {
        Self {
            images: AtomicBool::new(images),
            withheld: Mutex::default(),
            asked: AtomicUsize::new(0),
            gone,
            loading,
            held: Mutex::new(Some(Vec::new())),
            gifs,
        }
    }

    /// Sends the fetches held while the email was parsed, but for those of its fonts
    /// (`web_fonts`): Blitz asks for the fonts of a style sheet as it takes the sheet in,
    /// which is while the email is parsed, and asks as for a picture. From now on what is
    /// asked for is sent at once.
    pub(super) fn release(&self, fonts: &HashSet<String>) {
        for (url, named, handler) in self.take_held() {
            if fonts.contains(&named) {
                handler.error(named, "no web fonts are loaded in mail".into());
            } else {
                self.picture(url, named, handler);
            }
        }
    }

    /// The user asked for its remote pictures: those withheld are fetched, and any other
    /// from now on.
    pub(super) fn allow(&self) {
        self.images.store(true, Ordering::Relaxed);
        let withheld = std::mem::take(&mut *self.withheld());
        for (url, named, handler) in withheld {
            self.picture(url, named, handler);
        }
    }

    /// Whether remote pictures of it wait for the user to ask for them.
    pub(super) fn withholds(&self) -> bool {
        !self.withheld().is_empty()
    }

    fn withheld(&self) -> std::sync::MutexGuard<'_, Vec<Held>> {
        self.withheld
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Fetches a remote picture, unless the email has had its `PICTURES` already, or keeps
    /// its fetch while the user has not asked for them.
    fn picture(&self, url: String, named: String, handler: Box<dyn NetHandler>) {
        if !self.images.load(Ordering::Relaxed) {
            self.withheld().push((url, named, handler));
        } else if self.asked.fetch_add(1, Ordering::Relaxed) < PICTURES {
            fetch(
                url,
                named,
                handler,
                self.gone.clone(),
                self.loading.clone(),
                self.gifs.clone(),
            );
        } else {
            handler.error(named, "more pictures than one email loads".into());
        }
    }

    /// Refuses the fetches held while the email was parsed: it is not shown.
    pub(super) fn refuse_held(&self) {
        for (_, named, handler) in self.take_held() {
            handler.error(named, "the email is not shown".into());
        }
    }

    /// The pictures withheld, for a test to answer.
    #[cfg(test)]
    pub(super) fn take_withheld(&self) -> Vec<Held> {
        std::mem::take(&mut *self.withheld())
    }

    fn take_held(&self) -> Vec<Held> {
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .unwrap_or_default()
    }
}

/// The addresses the `@font-face` rules of `doc`'s style sheets name, all of each rule's
/// sources (Blitz asks for one).
pub(super) fn web_fonts(doc: &BaseDocument) -> HashSet<String> {
    use style::font_face::Source;
    use style::stylesheets::{CssRule, StylesheetInDocument as _};
    let guard = doc.guard().read();
    let mut fonts = HashSet::new();
    for sheet in doc.author_stylesheets() {
        for rule in sheet.0.contents(&guard).rules(&guard).iter() {
            let CssRule::FontFace(face) = rule else {
                continue;
            };
            let Some(sources) = face.read_with(&guard).descriptors.src.as_ref() else {
                continue;
            };
            for source in &sources.0 {
                if let Source::Url(source) = source
                    && let Some(url) = source.url.url()
                {
                    fonts.insert(url.to_string());
                }
            }
        }
    }
    fonts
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
                Some(bytes) => {
                    let bytes = bytes.into();
                    self.gifs.note(&url, &bytes);
                    handler.bytes(url, bytes);
                }
                None => handler.error(url, "a data: URL that is no picture".into()),
            },
            // Counted against `PICTURES` once sent: a held one may be a web font.
            "https" | "http" => {
                let mut https = request.url.clone();
                if https.scheme() == "http" && https.set_scheme("https").is_err() {
                    return handler.error(url, "no https address".into());
                }
                let mut held = self
                    .held
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(held) = held.as_mut() {
                    return held.push((https.to_string(), url, handler));
                }
                drop(held);
                self.picture(https.to_string(), url, handler);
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

/// The page as Blitz is to have it: a frame, which the web views' policy keeps from
/// loading (`default-src 'none'`), never asks, as Blitz's request for one is not told from
/// a CSS picture's. Frames are no frames: `<iframe` is another tag (a tag's name has no
/// other spelling), its content shown as text.
pub(super) fn inert(html: &str) -> String {
    const WORD: &[u8] = b"iframe";
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut done = 0;
    let mut at = 0;
    while let Some(found) = html[at..].find('<').map(|i| at + i) {
        let rest = &bytes[found + 1..];
        if rest.len() >= WORD.len()
            && rest[..WORD.len()].eq_ignore_ascii_case(WORD)
            && !rest
                .get(WORD.len())
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'-')
        {
            out.push_str(&html[done..found]);
            out.push_str("<nimbra-frame");
            done = found + 1 + WORD.len();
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
    gifs: Brought,
}

/// Hands `url` to the fetching threads (started the first time), which answer `handler`.
fn fetch(
    url: String,
    named: String,
    handler: Box<dyn NetHandler>,
    gone: Arc<AtomicBool>,
    loading: Arc<AtomicUsize>,
    gifs: Brought,
) {
    loading.fetch_add(1, Ordering::Relaxed);
    static QUEUE: std::sync::OnceLock<mpsc::Sender<Fetch>> = std::sync::OnceLock::new();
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
                                Ok((_, bytes)) => {
                                    let bytes = bytes.into();
                                    job.gifs.note(&job.named, &bytes);
                                    job.handler.bytes(job.named, bytes);
                                }
                                Err(error) => job.handler.error(job.named, error.to_string()),
                            }
                        }
                        loading.fetch_sub(1, Ordering::Relaxed);
                    }
                });
        }
        send
    });
    let job = Fetch {
        url,
        named,
        handler,
        gone,
        loading,
        gifs,
    };
    let sent = queue.send(job);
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
    fn frames_are_made_inert_and_nothing_else() {
        assert_eq!(
            inert("<IFRAME src=x></iframe><iframes><p>@font-face</p>"),
            "<nimbra-frame src=x></iframe><iframes><p>@font-face</p>"
        );
        assert_eq!(inert("a < b @ c"), "a < b @ c");
    }

    #[test]
    fn web_fonts_are_told_from_pictures_however_they_are_written() {
        const HTML: &str = "<style>@\\66ont-face{font-family:a;src:url(https://f.example/a.ttf)}\
            @media all{@font-face{font-family:b;src:url(https://f.example/b.ttf)}}\
            p{background:url(https://p.example/bg.png)}</style>\
            <svg><style>@f&#111;nt-face{font-family:c;\
            src:url(https://f.example/c.ttf)}</style></svg>\
            <img src=\"https://p.example/i.png\"><p>@font-face</p>";
        let net = Arc::new(MailNet::new(
            true,
            Arc::default(),
            Arc::default(),
            Brought::default(),
        ));
        let doc = blitz_html::HtmlDocument::from_html(
            HTML,
            blitz_dom::DocumentConfig {
                net_provider: Some(net.clone()),
                ..Default::default()
            },
        );
        let fonts = web_fonts(&doc);
        for font in ["https://f.example/a.ttf", "https://f.example/c.ttf"] {
            assert!(fonts.contains(font), "{font} in {fonts:?}");
        }
        let held: Vec<String> = net
            .take_held()
            .into_iter()
            .map(|(_, named, _)| named)
            .collect();
        assert!(
            held.iter().any(|named| named == "https://f.example/a.ttf"),
            "{held:?}"
        );
        // What was asked for while it was parsed is a picture, or a font that is known.
        for named in &held {
            assert!(
                named == "https://p.example/i.png" || fonts.contains(named),
                "{named} in {held:?}"
            );
        }
        // The email's words are its own.
        assert!(doc.query_selector("p").unwrap().is_some());
    }

    #[test]
    fn a_held_font_is_refused_and_answered() {
        let net = MailNet::new(true, Arc::default(), Arc::default(), Brought::default());
        let answers = Answers::default();
        net.fetch(
            0,
            Request::get("https://f.example/a.woff2".parse().unwrap()),
            Box::new(answers.clone()),
        );
        assert!(answers.0.lock().unwrap().is_empty(), "held");
        net.release(&HashSet::from(["https://f.example/a.woff2".to_string()]));
        assert!(matches!(answers.0.lock().unwrap()[..], [Err(_)]));
    }

    #[test]
    fn web_fonts_refused_leave_the_pictures_their_count() {
        // Gone: the picture's fetch is answered without going out.
        let net = MailNet::new(
            true,
            Arc::new(AtomicBool::new(true)),
            Arc::default(),
            Brought::default(),
        );
        let answers = Answers::default();
        let mut fonts = HashSet::new();
        for n in 0..PICTURES + 10 {
            let font = format!("https://f.example/{n}.ttf");
            net.fetch(
                0,
                Request::get(font.parse().unwrap()),
                Box::new(answers.clone()),
            );
            fonts.insert(font);
        }
        let picture = Request::get("https://p.example/i.png".parse().unwrap());
        net.fetch(0, picture, Box::new(answers.clone()));
        net.release(&fonts);
        assert_eq!(
            net.asked.load(Ordering::Relaxed),
            1,
            "the picture alone counts"
        );
        let refused = answers
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.is_err())
            .count();
        assert!(refused >= PICTURES + 10, "the fonts are refused");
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
        let net = MailNet::new(false, Arc::default(), Arc::default(), Brought::default());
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
        net.release(&HashSet::new());
        let answers = answers.0.lock().unwrap().clone();
        assert!(answers[0].is_err());
        assert_eq!(answers[1], Ok(3));
        // Pictures were not asked for: kept, without a fetch.
        assert_eq!(answers.len(), 2);
        assert!(net.withholds());
        assert_eq!(net.asked.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn pictures_withheld_are_fetched_once_asked_for_and_fonts_never() {
        // Gone: a fetch is answered without going out.
        let gone = Arc::new(AtomicBool::new(true));
        let net = MailNet::new(false, gone, Arc::default(), Brought::default());
        let answers = Answers::default();
        let ask = |url: &str| {
            let request = Request::get(url.parse().unwrap());
            net.fetch(0, request, Box::new(answers.clone()));
        };
        let font = "https://f.example/a.ttf";
        ask(font);
        ask("http://p.example/a.png");
        net.release(&HashSet::from([font.to_string()]));
        assert!(matches!(answers.0.lock().unwrap()[..], [Err(_)]), "font");
        // One a style asks for once the email is laid out.
        ask("https://p.example/b.png");
        let kept: Vec<String> = net.withheld().iter().map(|held| held.0.clone()).collect();
        assert_eq!(kept, ["https://p.example/a.png", "https://p.example/b.png"]);
        assert_eq!(net.asked.load(Ordering::Relaxed), 0, "none went out");

        net.allow();
        assert!(!net.withholds());
        ask("https://p.example/c.png");
        assert_eq!(net.asked.load(Ordering::Relaxed), 3);
        assert!(!net.withholds());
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

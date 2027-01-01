//! User flows, played step by step in the whole app as a user does them: real clicks and
//! keys, a mail server in memory (`Fake`), the app's own clock, and no window. Each flow
//! is played on several kinds of accounts (`On`), and each step is drawn by the system's
//! own renderer, as on screen.
//!
//! `scripts/flows.sh` plays them all, several at once, and makes the page to look at them
//! (docs/testing.md). Under a plain `cargo test` they only check what they say, and draw
//! nothing.
//!
//! Emails in their own formatting and the editor are web views, which a window that is not
//! there cannot hold: here a message is drawn by the app's reader, and the editor's place
//! has the text alone.

#[path = "flow_daily.rs"]
mod flow_daily;
#[path = "flow_fit.rs"]
mod flow_fit;
#[path = "flow_more.rs"]
mod flow_more;
#[path = "flow_text.rs"]
pub(crate) mod flow_text;
#[path = "flow_troubles.rs"]
mod flow_troubles;

use super::a11y_tests::{A11yNode, A11yTree};
use super::app_tests::{
    OneApp, fake_provider, launched_after, sign_in_anew, signed_in, takes_password,
};
use super::*;
use crate::i18n::Language;
use flow_daily::*;
use flow_more::*;
use flow_troubles::*;
use nimbra_core::testing::Fake;
use std::borrow::Cow;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Instant;

/// The accounts a flow is played on.
#[derive(Clone, Copy, PartialEq)]
enum On {
    /// One account of its own servers.
    Imap,
    /// One Gmail account.
    Gmail,
    /// Two accounts, the first shown.
    Two,
    /// One account whose server stops answering during the flow (`goes_offline`).
    Offline,
    /// One account with no mail.
    Empty,
    /// One account whose mail has the longest names and subjects.
    Long,
    /// One account whose server does not answer as the app opens (`back_online`).
    Down,
    /// One account where a message has several recipients and a file, and another is signed
    /// (`Rich`).
    Rich,
    /// One account that keeps all of its mail on this computer.
    Kept,
    /// Two accounts, each in a Space of its own.
    Spaces,
    /// No account yet.
    New,
}

impl On {
    fn name(self) -> &'static str {
        match self {
            On::Imap => "imap",
            On::Gmail => "gmail",
            On::Two => "two",
            On::Offline => "offline",
            On::Empty => "empty",
            On::Long => "long",
            On::Down => "down",
            On::Rich => "rich",
            On::Kept => "kept",
            On::Spaces => "spaces",
            On::New => "new",
        }
    }
}

/// How the app looks while a flow is played: each language Nimbra speaks, light and dark in
/// turn, so that every text is drawn in both the shortest and the longest words it has.
#[derive(Clone, Copy)]
struct Look {
    language: Language,
    dark: bool,
}

impl Look {
    const PLAIN: Look = Look {
        language: Language::English,
        dark: false,
    };

    fn all() -> impl Iterator<Item = Look> {
        let turns = Language::ALL.into_iter().enumerate();
        let turns = turns.map(|(i, language)| Look {
            language,
            dark: i % 2 == 1,
        });
        // These two in both, so that a colour is not blamed on its words.
        let both = [Language::English, Language::French];
        turns.chain(both.map(|language| Look {
            language,
            dark: true,
        }))
    }

    fn name(self) -> String {
        let side = if self.dark { "dark" } else { "light" };
        format!("{}-{side}", self.language.id())
    }
}

/// Whether the flows' pictures are being drawn: whatever they show of today or of this Mac is
/// then fixed.
pub(crate) fn playing() -> bool {
    dir().is_some()
}

thread_local! {
    /// What the app's clock says in the flow this thread plays.
    static NOW: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// The day the flows are played on: 12 March 2024, 12:00 UTC.
const TODAY: i64 = 1_710_244_800_000;

/// The time it is in the flow being played, if one is (`Flow::later`).
pub(crate) fn now() -> Option<i64> {
    NOW.get().or_else(|| playing().then_some(TODAY))
}

/// The run's folder, when the steps are drawn (`scripts/flows.py`).
fn dir() -> Option<PathBuf> {
    std::env::var_os("NIMBRA_FLOWS_DIR").map(PathBuf::from)
}

/// A flow being played: the app, its servers, and what was done so far.
struct Flow {
    name: &'static str,
    on: On,
    servers: Vec<Arc<Fake>>,
    cx: gpui::VisualTestContext,
    /// The app, to change how it looks.
    nimbra: gpui::WeakEntity<Nimbra>,
    /// How it is drawn after each step: played in the first of these, and looked at in all.
    pages: Vec<Page>,
    /// Which pictures have a twin that another flow draws in every look (`find_twins` in
    /// `scripts/flows.py`), by number.
    twins: Vec<bool>,
    steps: Vec<serde_json::Value>,
    /// How many pictures were drawn.
    drawn: usize,
    began: Instant,
    /// The app's end, then the next test's turn: in this order.
    _headless: Option<gpui::HeadlessAppContext>,
    _one: OneApp,
}

/// A flow's pictures in one look, when it is drawn.
struct Page {
    look: Look,
    /// Its folder in the run's, and in the approved pictures' (a picture that is the same
    /// as there is not saved).
    out: PathBuf,
    approved_in: PathBuf,
    /// The approved pictures' hashes, by number.
    approved: Vec<String>,
    /// What the renderer was given for each approved picture (`fingerprint`): given the
    /// same again, it makes the same picture, and is not asked to.
    approved_scenes: Vec<String>,
    /// This run's.
    hashes: Vec<String>,
    scenes: Vec<String>,
    /// Each picture's texts, and what is wrong with their room (`flow_fit`), when asked.
    texts: Vec<serde_json::Value>,
}

impl Page {
    fn new(dir: &std::path::Path, flow: &str, look: Look, known: &serde_json::Value) -> Self {
        let folder = |of: &str| dir.join(of).join(flow).join(look.name());
        let list = |of: &str| -> Vec<String> {
            serde_json::from_value(known["looks"][look.name()][of].clone()).unwrap_or_default()
        };
        Self {
            out: folder("run"),
            approved_in: folder("approved"),
            look,
            approved: list("hashes"),
            // Only what this very renderer made them of.
            approved_scenes: if known["renderer"] == renderer() {
                list("scenes")
            } else {
                Vec::new()
            },
            hashes: Vec::new(),
            scenes: Vec::new(),
            texts: Vec::new(),
        }
    }

    /// Draws the window as it is now, or says that it is the approved picture.
    fn draw(&mut self, cx: &mut gpui::VisualTestContext) {
        if flow_fit::asked().is_some() {
            // Those of the look before.
            crate::tooltip::fit::noted();
            let mut texts = flow_fit::texts(cx);
            // All was drawn again, so all of its tooltips are noted.
            let tooltips = flow_fit::tooltips(cx);
            texts.as_array_mut().expect("texts").extend(tooltips);
            if flow_fit::any_wrong(&texts) {
                let name = format!("{:02}.png", self.texts.len() + 1);
                let image = render(cx);
                self.keep(&image, &name);
            }
            self.texts.push(texts);
            return;
        }
        let n = self.hashes.len();
        let scene = fingerprint(cx);
        let name = format!("{:02}.png", n + 1);
        let approved = self.approved.get(n);
        let same = !scene.is_empty() && self.approved_scenes.get(n) == Some(&scene);
        let hash = if let (true, Some(approved)) = (same, approved) {
            approved.clone()
        } else {
            let image = render(cx);
            let hash = hash(&image);
            match approved {
                Some(approved)
                    if *approved == hash || looks_like(&image, &self.approved_in.join(&name)) =>
                {
                    approved.clone()
                }
                _ => {
                    self.keep(&image, &name);
                    hash
                }
            }
        };
        self.hashes.push(hash);
        self.scenes.push(scene);
    }

    fn keep(&self, image: &image::RgbaImage, name: &str) {
        std::fs::create_dir_all(&self.out).expect("the flow's folder");
        save(image, &self.out.join(name));
    }

    /// Whether the last picture is the approved one.
    fn is_as_approved(&self) -> bool {
        let n = self.scenes.len() - 1;
        self.approved_scenes.get(n) == Some(&self.scenes[n])
    }
}

/// The window's picture. The flow is played again for a process's first (`NeedsRenderer`).
fn render(cx: &mut gpui::VisualTestContext) -> image::RgbaImage {
    if !RENDERS.swap(true, SeqCst) {
        KEPT_TILES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        std::panic::resume_unwind(Box::new(NeedsRenderer));
    }
    cx.update(|window, _| window.render_to_image())
        .expect("the step drawn")
}

/// Mail with the same names and dates at each run, so that its pictures are the same:
/// nothing recent, whose date would be told as an age.
fn mail(fake: &Fake) {
    let march = 1_710_160_200_000; // 11 March 2024, 12:30 UTC
    let day = 86_400_000;
    for (i, (id, who, subject, snippet, labels)) in [
        (
            "lunch",
            "Mira Chen",
            "Lunch on Friday?",
            "The new place by the canal, at noon?",
            &["INBOX", "UNREAD"][..],
        ),
        (
            "invoice",
            "Studio Nord",
            "Invoice 2024-031",
            "Thank you for your order. The invoice is due in 30 days.",
            &["INBOX"],
        ),
        (
            "trip",
            "Tom Weaver",
            "Photos of the trip",
            "I put the best ones in a shared album.",
            &["INBOX", "STARRED"],
        ),
        (
            "lease",
            "Ana Silva",
            "The lease, signed",
            "Both copies are signed, yours is in the post.",
            &["INBOX", "UNREAD"],
        ),
        (
            "old",
            "Mira Chen",
            "A walk by the canal",
            "Shall we go on Sunday?",
            &[],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut thread = Fake::thread(id, labels, march - i as i64 * day);
        thread.sender = who.into();
        thread.subject = subject.into();
        thread.snippet = snippet.into();
        fake.add(thread);
    }
}

/// `Fake` where the message `trip` went to several people and has a file, and `lease` is
/// signed with a certificate not trusted here: everything else is the fake's.
struct Rich(Arc<Fake>);

impl mail::Provider for Rich {
    fake_provider!(but threads and downloads);

    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.0.thread(id)?;
        if id == "trip" {
            let person = |name: &str, address: &str| mail::Person {
                name: name.into(),
                address: address.into(),
            };
            for message in &mut messages {
                message.to.push(person("Ana Silva", "ana@example.com"));
                message.cc = vec![person("Ben Okoro", "ben@example.com")];
                message.attachments = vec![mail::Attachment {
                    message_id: message.key.clone(),
                    attachment_id: "map".into(),
                    name: "Map of the trip.pdf".into(),
                    mime: "application/pdf".into(),
                    size: 48_000,
                    rfc_message_id: None,
                }];
            }
        }
        if id == "lease" {
            for message in &mut messages {
                message.security.signature = Some(crate::smime::Signature {
                    verdict: crate::smime::Verdict::Untrusted,
                    signer: Some(crate::smime::Certificate {
                        name: "Ana Silva".into(),
                        addresses: vec!["ana@example.com".into()],
                        issuer: "Example Certificate Authority".into(),
                        expires_ms: 1_830_297_600_000,
                        fingerprint: "3A:7F:0C:91:5E:D2:44:B8".into(),
                    }),
                });
            }
        }
        Ok(messages)
    }
    fn download(&self, message: &str, attachment: &str) -> anyhow::Result<Vec<u8>> {
        self.0.download(message, attachment)
    }
    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
}

/// Settles the accounts `ids` of a flow on `on` before its app opens.
fn before(on: On, ids: &[String], servers: &[Arc<Fake>]) {
    if on == On::Rich {
        sign_in_anew(&ids[0], Arc::new(Rich(servers[0].clone())));
    }
    if !matches!(on, On::Kept | On::Spaces) {
        return;
    }
    let mut settings = crate::settings::load();
    if on == On::Kept {
        settings.keep_mail = nimbra_core::mailstore::Window::Everything;
        // Mira wrote both of hers from one address, for her card.
        for thread in servers[0].threads.lock().unwrap().iter_mut() {
            if thread.id == "old" {
                thread.sender_address = "lunch@example.com".into();
                thread.senders = vec![thread.sender_address.clone()];
            }
        }
        // Three of its messages have a file, for Files.
        for (id, name, mime) in [
            ("invoice", "Invoice 2024-031.pdf", "application/pdf"),
            ("trip", "The canal.jpg", "image/jpeg"),
            ("old", "Map of the walk.pdf", "application/pdf"),
        ] {
            let file = mail::Attachment {
                message_id: format!("{id}-1"),
                attachment_id: name.into(),
                name: name.into(),
                mime: mime.into(),
                size: 48_000,
                rfc_message_id: None,
            };
            let mut threads = servers[0].threads.lock().unwrap();
            for thread in threads.iter_mut().filter(|thread| thread.id == id) {
                thread.has_attachments = Some(true);
            }
            let mut files = servers[0].files.lock().unwrap();
            files.insert(id.into(), vec![file]);
        }
    } else {
        let work = settings.add_space("Home", "Work", None, None);
        settings.set_account_space(&ids[1], &work);
    }
    crate::settings::save(&settings).expect("the flow's settings");
    crate::settings::flush();
}

type Renderer = Rc<RefCell<Box<dyn gpui::PlatformHeadlessRenderer>>>;

/// The system's renderer, one for all of a process's flows: its shaders are built once, and
/// the letters and icons it drew for a flow are there for the next.
struct Shared(Renderer);

impl gpui::PlatformHeadlessRenderer for Shared {
    fn render_scene_to_image(
        &mut self,
        scene: &gpui::Scene,
        size: gpui::Size<gpui::DevicePixels>,
    ) -> anyhow::Result<image::RgbaImage> {
        self.0.borrow_mut().render_scene_to_image(scene, size)
    }

    fn render_scene(
        &mut self,
        scene: &gpui::Scene,
        size: gpui::Size<gpui::DevicePixels>,
    ) -> anyhow::Result<()> {
        self.0.borrow_mut().render_scene(scene, size)
    }

    #[expect(clippy::arc_with_non_send_sync, reason = "GPUI asks for an Arc")]
    fn sprite_atlas(&self) -> Arc<dyn gpui::PlatformAtlas> {
        Arc::new(KeptAtlas(self.0.borrow().sprite_atlas()))
    }
}

/// Whether this process has had a picture to make. Until then it has no renderer, which
/// takes longer to start than a flow takes to play: a window that is drawn from what the
/// approved picture was made of needs none (`Page::draw`).
static RENDERS: AtomicBool = AtomicBool::new(false);

/// Ends the playing of a flow that needs the renderer after all: `play` starts it over.
struct NeedsRenderer;

/// No renderer: only places for the letters and icons, and what each holds.
struct Unrendered;

impl gpui::PlatformHeadlessRenderer for Unrendered {
    fn render_scene_to_image(
        &mut self,
        _: &gpui::Scene,
        _: gpui::Size<gpui::DevicePixels>,
    ) -> anyhow::Result<image::RgbaImage> {
        anyhow::bail!("no renderer yet")
    }

    fn render_scene(
        &mut self,
        _: &gpui::Scene,
        _: gpui::Size<gpui::DevicePixels>,
    ) -> anyhow::Result<()> {
        anyhow::bail!("no renderer yet")
    }

    fn sprite_atlas(&self) -> Arc<dyn gpui::PlatformAtlas> {
        static PLACES: LazyLock<Arc<Places>> = LazyLock::new(Arc::default);
        // An `Arc` is what GPUI takes; it stays on the thread of its window.
        #[allow(clippy::arc_with_non_send_sync)]
        Arc::new(KeptAtlas(PLACES.clone()))
    }
}

/// An atlas that gives each tile a number and keeps no pixels.
#[derive(Default)]
struct Places(Mutex<(u32, HashMap<gpui::AtlasKey, gpui::AtlasTile>)>);

impl gpui::PlatformAtlas for Places {
    fn get_or_insert_with<'a>(
        &self,
        key: gpui::AtlasKey,
        build: &mut dyn FnMut() -> anyhow::Result<
            Option<(gpui::Size<gpui::DevicePixels>, Cow<'a, [u8]>)>,
        >,
    ) -> anyhow::Result<Option<gpui::AtlasTile>> {
        let places = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(tile) = places().1.get(&key) {
            return Ok(Some(*tile));
        }
        let Some((size, _)) = build()? else {
            return Ok(None);
        };
        let (last, tiles) = &mut *places();
        *last += 1;
        let tile = gpui::AtlasTile {
            texture_id: gpui::AtlasTextureId {
                index: 0,
                kind: key.texture_kind(),
            },
            tile_id: gpui::TileId(*last),
            padding: 0,
            bounds: gpui::Bounds {
                origin: gpui::Point::default(),
                size,
            },
        };
        tiles.insert(key, tile);
        Ok(Some(tile))
    }

    fn remove(&self, key: &gpui::AtlasKey) {
        let mut places = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        places.1.remove(key);
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&gpui::AtlasKey) -> bool) {
        let mut places = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        places.1.retain(|key, _| !predicate(key));
    }

    fn texture_bytes(&self, _: gpui::AtlasTextureId) -> usize {
        0
    }

    fn take_glyphs_invalidated(&self) -> bool {
        false
    }
}

/// The renderer's letters and icons, kept from a flow to the next: a window takes its own
/// away when its scale changes, as each flow's does as it opens.
struct KeptAtlas(Arc<dyn gpui::PlatformAtlas>);

/// What each of the atlas's tiles holds, as `bits` of its pixels, by its place.
static KEPT_TILES: LazyLock<Mutex<Hashed<u128>>> = LazyLock::new(Mutex::default);

fn tile_key(tile: &gpui::AtlasTile) -> u128 {
    let texture = tile.texture_id;
    let place = [texture.index, texture.kind as u32, tile.tile_id.0];
    bits(&place.map(u32::to_le_bytes).concat())
}

/// A map by `bits`, which need no more hashing.
type Hashed<T> = HashMap<u128, T, std::hash::BuildHasherDefault<AlreadyHashed>>;

#[derive(Default)]
struct AlreadyHashed(u64);

impl std::hash::Hasher for AlreadyHashed {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, _: &[u8]) {
        unreachable!("only `bits` are keys")
    }

    fn write_u128(&mut self, bits: u128) {
        self.0 = bits as u64;
    }
}

fn bits(bytes: &[u8]) -> u128 {
    xxhash_rust::xxh3::xxh3_128(bytes)
}

impl gpui::PlatformAtlas for KeptAtlas {
    fn get_or_insert_with<'a>(
        &self,
        key: gpui::AtlasKey,
        build: &mut dyn FnMut() -> anyhow::Result<
            Option<(gpui::Size<gpui::DevicePixels>, Cow<'a, [u8]>)>,
        >,
    ) -> anyhow::Result<Option<gpui::AtlasTile>> {
        let mut made = None;
        let tile = self.0.get_or_insert_with(key, &mut || {
            let built = build()?;
            made = built.as_ref().map(|(_, pixels)| bits(pixels));
            Ok(built)
        })?;
        if let (Some(made), Some(tile)) = (made, &tile) {
            KEPT_TILES
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(tile_key(tile), made);
        }
        Ok(tile)
    }

    fn remove(&self, key: &gpui::AtlasKey) {
        if matches!(key, gpui::AtlasKey::Image(_)) {
            self.0.remove(key);
        }
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&gpui::AtlasKey) -> bool) {
        self.0
            .remove_where(&mut |key| matches!(key, gpui::AtlasKey::Image(_)) && predicate(key));
    }

    fn texture_bytes(&self, texture_id: gpui::AtlasTextureId) -> usize {
        self.0.texture_bytes(texture_id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.0.take_glyphs_invalidated()
    }
}

/// The app without a window, drawn for real: the system's text and renderer.
fn drawn_app(app: &mut gpui::TestAppContext) -> gpui::HeadlessAppContext {
    struct Kept(Renderer);
    // SAFETY: only the flow being played has it, and each flow's thread has ended, with all
    // it held of it, before the next one's begins (`play`, `OneApp`).
    unsafe impl Send for Kept {}
    // Shared by a run's flows: reading the system's fonts takes longer than a flow.
    static TEXT: LazyLock<Arc<dyn gpui::PlatformTextSystem>> =
        LazyLock::new(flow_text::system_text);
    static RENDERER: Mutex<Option<Kept>> = Mutex::new(None);
    let renderer = || {
        if !RENDERS.load(SeqCst) {
            return Ok(Some(
                Box::new(Unrendered) as Box<dyn gpui::PlatformHeadlessRenderer>
            ));
        }
        let mut kept = RENDERER.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.is_none() {
            *kept = gpui_platform::current_headless_renderer()?
                .map(|renderer| Kept(Rc::new(RefCell::new(renderer))));
        }
        Ok(kept.as_ref().map(|Kept(kept)| {
            Box::new(Shared(kept.clone())) as Box<dyn gpui::PlatformHeadlessRenderer>
        }))
    };
    let headless =
        gpui::HeadlessAppContext::with_platform(TEXT.clone(), Arc::new(crate::Assets), renderer);
    app.app = headless.app.clone();
    app.background_executor = headless.background_executor.clone();
    app.foreground_executor = headless.foreground_executor.clone();
    app.dispatcher = headless
        .background_executor
        .dispatcher()
        .as_test()
        .expect("a test's dispatcher")
        .clone();
    headless
}

/// Lets `time` pass and what it started run, then draws what changed, until nothing does.
fn wait(cx: &mut gpui::VisualTestContext, time: Duration) {
    // Second by second while something shows for it, as a notice counts its own time from
    // when it is first drawn; in longer and longer steps while nothing does.
    let (mut left, mut step) = (time, Duration::from_secs(1));
    while !left.is_zero() {
        let now = left.min(step);
        left -= now;
        cx.executor().advance_clock(now);
        step = if settle(cx) {
            Duration::from_secs(1)
        } else {
            step * 2
        };
    }
}

/// The older mail comes on a thread of the engine's own, whatever the app's clock says: all
/// of it first, then the note that says so is gone.
fn older_mail(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    let since = Instant::now();
    while nimbra.read_with(cx, |nimbra, _| nimbra.downloading().is_some())
        && since.elapsed() < Duration::from_secs(5)
    {
        std::thread::sleep(Duration::from_micros(200));
    }
    wait(cx, Duration::from_secs(10));
}

/// Runs what is ready and draws what it changed, until nothing is. Says whether any was.
fn settle(cx: &mut gpui::VisualTestContext) -> bool {
    // What always asks for one more frame is not waited for.
    for frame in 0..8 {
        cx.run_until_parked();
        if !cx.cx.update(|cx| cx.draw_test_windows()) {
            return frame > 0;
        }
    }
    true
}

/// `screen_reader_on`, drawn once: what a flow shows is found in what a screen reader is told.
fn listened_to(cx: &mut gpui::VisualTestContext) {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| crate::a11y::note_listening(window));
    cx.update(|window, _| window.refresh());
    settle(cx);
}

/// What says that this is the renderer the approved pictures were drawn by
/// (`scripts/flows.py`): GPUI as patched, and the system.
fn renderer() -> String {
    std::env::var("NIMBRA_FLOWS_RENDERER").unwrap_or_default()
}

/// All that the renderer is given to draw the window as it is now.
fn fingerprint(cx: &mut gpui::VisualTestContext) -> String {
    let tiles = KEPT_TILES.lock().unwrap_or_else(PoisonError::into_inner);
    cx.update(|window, _| {
        let size = window.viewport_size();
        window
            .rendered_scene()
            .fingerprint(&bits, &|tile| {
                tiles
                    .get(&tile_key(tile))
                    .copied()
                    .expect("a tile's pixels")
            })
            .map(|scene| {
                format!(
                    "{}x{}-{scene:032x}",
                    f32::from(size.width),
                    f32::from(size.height)
                )
            })
            .unwrap_or_default()
    })
}

/// A picture's size and pixels in a few letters.
fn hash(image: &image::RgbaImage) -> String {
    let hash = xxhash_rust::xxh3::xxh3_128(image.as_raw());
    format!("{}x{}-{hash:032x}", image.width(), image.height())
}

/// Whether nobody could tell `image` from the one saved at `path`: the renderer rounds a
/// shadow or an icon's edge one shade up or down, by where its atlas has them.
fn looks_like(image: &image::RgbaImage, path: &std::path::Path) -> bool {
    let Ok(other) = image::open(path) else {
        return false;
    };
    let other = other.into_rgba8();
    image.dimensions() == other.dimensions()
        && std::iter::zip(image.as_raw(), other.as_raw()).all(|(a, b)| a.abs_diff(*b) <= 2)
}

/// Saves a picture as fast as PNG can be: hundreds may be new at once.
fn save(image: &image::RgbaImage, to: &std::path::Path) {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let file = std::io::BufWriter::new(std::fs::File::create(to).expect("the picture's file"));
    image
        .write_with_encoder(PngEncoder::new_with_quality(
            file,
            CompressionType::Fast,
            FilterType::Up,
        ))
        .expect("the step's picture");
}

/// The flows played again in each look, not once for several: they show what keeps the words,
/// the colours or the place it opened with (a menu in its own window, an empty field, a
/// scheduled message's time, a page scrolled down), which `Words` does not say again.
const ONE_LANGUAGE: &[&str] = &[
    "account_first",
    "account_second",
    "files",
    "filter",
    "label_new",
    "mute_label",
    "move_to",
    "note",
    "palette_key",
    "schedule_cancelled",
    "schedule_changed",
    "schedule_due",
    "schedule_now",
    "settings_changed",
    "settings_scrolled",
    "several",
    "signed_back",
    "snooze",
    "snooze_undone",
    "template",
];

/// What the app keeps in the words it was first said in: the flow says it again in each
/// language it is drawn in, as when it is played there.
#[derive(Default)]
struct Words {
    notice: Option<SharedString>,
    notice_shown: Option<SharedString>,
    /// The failures not put away.
    failures: Vec<SharedString>,
    /// The Undo pill's: what it opened with, and what it says since.
    undo: Option<(SharedString, Option<SharedString>)>,
    /// Why the list is not there.
    failed: Option<SharedString>,
    /// The menu drawn in the window: its rows' words.
    menu: Vec<SharedString>,
    palette_sel: usize,
    /// What is wrong with the message being written.
    compose: Option<SharedString>,
}

impl Words {
    fn of(nimbra: &Nimbra, cx: &App) -> Self {
        Self {
            notice: nimbra.notice.clone(),
            notice_shown: nimbra.notice_shown.clone(),
            failures: nimbra.failures.iter().map(|f| f.text.clone()).collect(),
            undo: nimbra
                .undo_window
                .as_ref()
                .and_then(|pill| pill.read(cx))
                .map(|pill| (pill.label.clone(), pill.sent.clone())),
            failed: match &nimbra.status {
                Status::Failed(why) => Some(why.clone()),
                _ => None,
            },
            menu: nimbra
                .menu_inline
                .as_ref()
                .map(|(menu, ..)| menu.read(cx).words())
                .unwrap_or_default(),
            palette_sel: nimbra.palette_sel,
            compose: nimbra.compose.as_ref().and_then(|c| c.error.clone()),
        }
    }

    /// Says them again in the language now shown.
    fn say(&self, nimbra: &mut Nimbra, window: &Window, cx: &mut Context<Nimbra>) {
        use super::menus::Floating;
        use crate::i18n::said::{again, again_of};
        // Not the mailbox's name.
        let sent_pill = |said: &str| again_of(said, "actions-");
        if nimbra.palette {
            nimbra.palette_language_changed(cx);
            nimbra.light_palette_row(self.palette_sel);
        }
        if let Some(why) = &self.failed {
            nimbra.status = Status::Failed(again(why));
        }
        if let Some(composer) = &mut nimbra.compose {
            composer.error = self.compose.as_deref().map(again);
        }
        if let Some((menu, ..)) = &nimbra.menu_inline {
            menu.update(cx, |menu, cx| {
                for ((_, words, _), said) in menu.rows().iter_mut().zip(&self.menu) {
                    *words = again(said);
                }
                cx.notify();
            });
        }
        nimbra.notice = self.notice.as_deref().map(again);
        nimbra.notice_shown = self.notice_shown.as_deref().map(again);
        // Those under it are said under their new words too, wherever they are kept.
        for (failure, said) in nimbra.failures.iter_mut().zip(&self.failures) {
            let old = std::mem::replace(&mut failure.text, again(said));
            for text in nimbra
                .standing_shown
                .iter_mut()
                .chain(nimbra.standing.iter_mut().map(|(text, _)| text))
                .filter(|text| **text == old)
            {
                *text = failure.text.clone();
            }
        }
        let shown = nimbra.notice_shown.as_ref();
        let notices = shown.zip(nimbra.notice_window.as_mut()).into_iter();
        let standing = nimbra.standing.iter_mut().map(|(text, f)| (&*text, f));
        for (text, floating) in notices.chain(standing) {
            let room = crate::ui::from_screen(window.bounds().size.width);
            let dismiss = t!("actions-menu-dismiss");
            let action = floating
                .read(cx)
                .and_then(|notice| notice.toast.action.clone());
            let toast = Toast::with_action(text, action, &dismiss, room, window.text_system());
            if let Floating::Inline { size, .. } = floating {
                *size = (toast.width, toast.height);
            }
            floating.update(cx, |notice, cx| {
                notice.toast = toast;
                notice.about = text.clone();
                cx.notify();
            });
        }
        if let (Some((label, sent)), Some(floating)) = (&self.undo, &mut nimbra.undo_window) {
            let (label, sent) = (again(label), sent.as_deref().map(sent_pill));
            let pill = floating
                .read(cx)
                .map(|pill| (pill.job, pill.countdown.is_some()));
            let (job, sending) = pill.unwrap_or_default();
            if job.is_none()
                && let Floating::Inline { size, .. } = floating
            {
                let undo = t!("actions-menu-undo");
                size.0 = super::menus::undo_width(&label, &undo, None, sending, cx);
            }
            floating.update(cx, |pill, cx| {
                pill.label = label;
                pill.sent = sent;
                cx.notify();
            });
        }
    }
}

/// The app in `look`, from its next drawing on.
fn dressed(
    nimbra: &gpui::WeakEntity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    look: Look,
    place: &str,
    words: Option<&Words>,
) {
    // The room an address has beside a language's words (`measure_room`), from the last time
    // it was drawn: found out again, it takes a frame more.
    type Rooms = HashMap<Language, HashMap<String, f32>>;
    static ROOMS: LazyLock<Mutex<Rooms>> = LazyLock::new(Mutex::default);
    let before = crate::i18n::language();
    crate::i18n::set(look.language);
    cx.update(|window, cx| {
        nimbra
            .update(cx, |nimbra, cx| {
                let mut rooms = ROOMS.lock().unwrap_or_else(PoisonError::into_inner);
                let mut room = nimbra.address_room.borrow_mut();
                // Kept between runs too: a wrong one only takes the frame it would have.
                let kept = |language: Language, address: &str, width: Option<f32>| {
                    let from = format!("room {place} {} {address}", language.id());
                    let from = [from.as_bytes()];
                    flow_text::kept(&from, || Some(width?.to_le_bytes().to_vec()))
                        .and_then(|width| Some(f32::from_le_bytes(width.try_into().ok()?)))
                };
                let next = rooms.entry(look.language).or_default();
                for (address, width) in room.iter() {
                    kept(before, address, Some(*width));
                    if let Some(width) = kept(look.language, address, None) {
                        next.insert(address.clone(), width);
                    }
                }
                let next = next.clone();
                rooms.insert(before, std::mem::replace(&mut *room, next));
                drop((room, rooms));
                nimbra.settings.theme = if look.dark {
                    crate::settings::ThemeChoice::Dark
                } else {
                    crate::settings::ThemeChoice::Light
                };
                nimbra.settings.language = Some(look.language.id().into());
                nimbra.apply_theme(cx);
                nimbra.relabel_times();
                if let Some(words) = words {
                    words.say(nimbra, window, cx);
                }
            })
            .ok();
    });
}

impl Flow {
    fn start(name: &'static str, on: On, looks: &[Look], twins: bool) -> Self {
        let began = Instant::now();
        NOW.set(Some(TODAY));
        let look = looks[0];
        let flow = format!("{name}/{}", on.name());
        let (mut pages, mut has_twin) = (Vec::new(), Vec::new());
        if let Some(dir) = dir() {
            let known = dir.join(format!("approved/known/{name}.{}.json", on.name()));
            let known = std::fs::read(known)
                .ok()
                .and_then(|known| serde_json::from_slice::<serde_json::Value>(&known).ok())
                .unwrap_or_default();
            pages.extend(
                looks
                    .iter()
                    .map(|look| Page::new(&dir, &flow, *look, &known)),
            );
            if twins && let Some(twins) = known["twins"].as_array() {
                has_twin.extend(twins.iter().map(|twin| !twin.is_null()));
            }
        }
        crate::tooltip::fit::noted();
        let mut app = gpui::TestAppContext::single();
        let headless = dir().is_some().then(|| drawn_app(&mut app));
        // Nothing slides: a picture is of where things are, not of their way there.
        crate::integration::set_display_options_for_tests(crate::integration::DisplayOptions {
            reduce_motion: true,
            ..Default::default()
        });
        // Drawn when a step is looked at or a key needs it, as a window at its next frame:
        // not after each of the dozen answers that come as the app opens.
        app.update(|cx| {
            cx.set_reduce_motion(true);
            cx.hold_test_draws(true);
        });
        // Before the app opens, as at launch: some words are kept as the mail is listed.
        crate::i18n::set(look.language);
        crate::i18n::said::listen(look.language);
        crate::theme::set_dark(look.dark);
        let first = Fake::new("me@example.com");
        if on != On::Empty {
            mail(&first);
        }
        if on == On::Long {
            for thread in first.threads.lock().unwrap().iter_mut() {
                thread.sender +=
                    " von der Donaudampfschifffahrtsgesellschaft, 株式会社日本橋国際 🚢";
                thread.subject += " Re: Fwd: https://example.com/a-link-that-is-one-long-word-without-a-place-to-break-it-anywhere \u{202e}and back\u{202c} مرحبا 🎉";
            }
        }
        first.offline.store(on == On::Down, SeqCst);
        let mut servers = vec![first];
        if on == On::New {
            servers.clear();
        }
        if matches!(on, On::Two | On::Spaces) {
            let work = Fake::new("me@work.example");
            let mut thread = Fake::thread("plan", &["INBOX"], 1_710_000_000_000);
            thread.sender = "Priya Nair".into();
            thread.subject = "Plan for the spring".into();
            work.add(thread);
            servers.push(work);
        }
        let (one, nimbra, mut cx) = if on == On::Gmail {
            let (one, nimbra, cx) = signed_in(&mut app, servers[0].clone());
            (one, nimbra, cx.clone())
        } else {
            let (one, _, nimbra, cx) =
                launched_after(&mut app, &servers, |ids| before(on, ids, &servers));
            (one, nimbra, cx.clone())
        };
        let nimbra_kept = nimbra.downgrade();
        if on == On::New {
            // Tests have no way to sign in to Google, so the app opened on its sample mail:
            // signed out instead, as a user's first launch is.
            nimbra.update(&mut cx, |nimbra, cx| {
                nimbra.status = Status::SignedOut;
                nimbra.mails.clear();
                nimbra.scheduled.clear();
                nimbra.settings.welcomed = true;
                nimbra.keep_welcome_choices(cx);
                cx.notify();
            });
        }
        dressed(&nimbra_kept, &mut cx, look, "", None);
        let size = match flow_fit::asked() {
            Some(flow_fit::Window::Smallest) => crate::ui::MIN_WINDOW,
            _ => (1280., 800.),
        };
        cx.simulate_window_resize(cx.windows()[0], gpui::size(size.0.into(), size.1.into()));
        // One pixel to a point: a quarter of a Retina picture's to draw and compare.
        cx.simulate_window_scale_factor_change(cx.windows()[0], 1.);
        listened_to(&mut cx);
        wait(&mut cx, Duration::from_secs(1));
        older_mail(&nimbra, &mut cx);
        drop(nimbra);
        let mut flow = Self {
            name,
            on,
            servers,
            cx,
            nimbra: nimbra_kept,
            pages,
            twins: has_twin,
            steps: Vec::new(),
            drawn: 0,
            began,
            _headless: headless,
            _one: one,
        };
        flow.step("Launch".into(), began);
        flow
    }

    /// Notes a check begun at `from`: it changed nothing, so the picture is the last step's.
    fn checked(&mut self, what: String, from: Instant) {
        self.steps.push(serde_json::json!({
            "what": what,
            "acted_us": from.elapsed().as_micros() as u64,
            "drawn_us": 0,
            "picture": self.drawn,
        }));
    }

    /// Notes a step begun at `from`, and draws the app as it is after it.
    fn step(&mut self, what: String, from: Instant) {
        // As on screen: only what the app itself had drawn again is.
        settle(&mut self.cx);
        let acted = from.elapsed();
        // Those of the pictures are looked at in every language, by `flow_fit`.
        if self.pages.is_empty() {
            let out = flow_fit::tooltips_out(&mut self.cx);
            assert!(
                out.is_empty(),
                "{} on {}, {what}: tooltips out of their background: {out:?}",
                self.name,
                self.on.name()
            );
        } else {
            crate::tooltip::fit::noted();
        }
        self.drawn += 1;
        let mut drawn = Duration::ZERO;
        if !self.pages.is_empty() {
            let drawing = Instant::now();
            let mut pages = std::mem::take(&mut self.pages);
            let played = pages[0].look;
            let (words, dark) = self
                .nimbra
                .read_with(&self.cx, |nimbra, cx| (Words::of(nimbra, cx), nimbra.dark))
                .unwrap_or_default();
            // A flow that switched light and dark did so in every look.
            let switched = dark != played.dark;
            let worn = |look: Look| Look {
                dark: look.dark != switched,
                ..look
            };
            pages[0].draw(&mut self.cx);
            let n = self.drawn - 1;
            // In a look with no approved picture yet, there is nothing to be the twin of.
            let has_twin = self.twins.get(n) == Some(&true)
                && pages.iter().all(|page| page.approved.len() > n);
            if has_twin && pages[0].is_as_approved() {
                for page in &mut pages[1..] {
                    page.hashes.push("twin".into());
                    page.scenes.push("twin".into());
                }
            } else if pages.len() > 1 {
                for page in &mut pages[1..] {
                    self.dress(worn(page.look), &words);
                    settle(&mut self.cx);
                    page.draw(&mut self.cx);
                }
                // Drawn when the next step needs it.
                self.dress(worn(played), &words);
            }
            self.pages = pages;
            drawn = drawing.elapsed();
        }
        self.steps.push(serde_json::json!({
            "what": what,
            "acted_us": acted.as_micros() as u64,
            "drawn_us": drawn.as_micros() as u64,
            "picture": self.drawn,
        }));
    }

    /// Changes the app's look, as Settings does, from its next drawing on.
    fn dress(&mut self, look: Look, words: &Words) {
        let place = format!("{}/{}/{}", self.name, self.on.name(), self.drawn);
        dressed(&self.nimbra, &mut self.cx, look, &place, Some(words));
        self.cx.update(|window, _| window.refresh());
    }

    fn tree(&mut self) -> A11yTree {
        settle(&mut self.cx);
        A11yTree::of(&mut self.cx)
    }

    /// What the window shows that says `text`, by its name, its value or its description.
    fn saying(&mut self, text: &str) -> Vec<A11yNode> {
        let says = |said: Option<&str>| said.is_some_and(|said| said.contains(text));
        let mut nodes = self.tree().all();
        nodes.retain(|node| says(node.label()) || says(node.value()) || says(node.description()));
        nodes
    }

    fn fail(&mut self, why: &str) -> ! {
        self.step(format!("Failed: {why}"), Instant::now());
        let tree = self.tree().dump();
        self.end(false);
        panic!("{} on {}: {why}\n{tree}", self.name, self.on.name());
    }

    /// Clicks, with the mouse, what has this role and a name that says `name`.
    fn click(&mut self, role: &str, name: &str) {
        let from = Instant::now();
        self.press_on(role, name);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step(format!("Click: {name}"), from);
    }

    fn press_on(&mut self, role: &str, name: &str) {
        let mut nodes = self.tree().with_role(role);
        // The very name first: a page's may be a part of another's.
        nodes.sort_by_key(|node| node.label() != Some(name));
        let node = nodes
            .into_iter()
            .find(|node| node.label().is_some_and(|label| label.contains(name)));
        let Some(node) = node else {
            self.fail(&format!("no {role} \"{name}\" to click"));
        };
        self.press_node(&node);
    }

    /// Opens the right-click menu of `name`.
    fn right_clicks(&mut self, role: &str, name: &str) {
        let from = Instant::now();
        let Some(node) = self
            .tree()
            .with_role(role)
            .into_iter()
            .find(|node| node.label().is_some_and(|label| label.contains(name)))
        else {
            self.fail(&format!("no {role} \"{name}\" to right-click"));
        };
        let [x0, y0, x1, y1] = node.bounds().expect("a node's bounds");
        let scale = f64::from(self.cx.update(|window, _| window.scale_factor()));
        let middle = |a: f64, b: f64| gpui::px(((a + b) / 2. / scale) as f32);
        let at = gpui::point(middle(x0, x1), middle(y0, y1));
        let (right, none) = (gpui::MouseButton::Right, gpui::Modifiers::none());
        self.cx.simulate_mouse_down(at, right, none);
        self.cx.simulate_mouse_up(at, right, none);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step(format!("Right-click: {name}"), from);
    }

    /// Picks `option` of the setting `name`: a row of buttons, or a list to open where its
    /// words have no room for one.
    fn chooses(&mut self, name: &str, option: &str) {
        let buttons = self.tree().with_role("RadioButton");
        if buttons.iter().any(|node| node.label() == Some(option)) {
            return self.click("RadioButton", option);
        }
        self.click("ComboBox", name);
        let window = self.window();
        self.in_menu();
        let from = Instant::now();
        self.press_on("ListBoxOption", option);
        self.cx = gpui::VisualTestContext::from_window(window, &self.cx.cx);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step(format!("Click: {option}"), from);
    }

    fn press_node(&mut self, node: &A11yNode) {
        let [x0, y0, x1, y1] = node.bounds().expect("a node's bounds");
        let scale = f64::from(self.cx.update(|window, _| window.scale_factor()));
        let middle = |a: f64, b: f64| gpui::px(((a + b) / 2. / scale) as f32);
        self.cx.simulate_click(
            gpui::point(middle(x0, x1), middle(y0, y1)),
            gpui::Modifiers::none(),
        );
    }

    fn keys(&mut self, keys: &str) {
        let from = Instant::now();
        self.cx.simulate_keystrokes(keys);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step(format!("Press: {keys}"), from);
    }

    /// Presses what signs an account in, whose mail is then all here.
    fn signs_in_with(&mut self, keys: &str) {
        let from = Instant::now();
        self.cx.simulate_keystrokes(keys);
        wait(&mut self.cx, Duration::from_secs(1));
        let nimbra = self.nimbra.upgrade().expect("the app");
        older_mail(&nimbra, &mut self.cx);
        self.step(format!("Press: {keys}"), from);
    }

    fn types(&mut self, text: &str) {
        let from = Instant::now();
        self.cx.simulate_input(text);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step(format!("Type: {text}"), from);
    }

    /// Several keys, each a step.
    fn presses(&mut self, keys: &[&str]) {
        for keys in keys {
            self.keys(keys);
        }
    }

    /// The window opened last takes the clicks and keys, and is the one drawn.
    fn in_new_window(&mut self) {
        let from = Instant::now();
        let window = *self.cx.windows().last().expect("a window");
        if self.cx.windows().len() < 2 {
            self.fail("no window opened");
        }
        self.cx = gpui::VisualTestContext::from_window(window, &self.cx.cx);
        self.cx.simulate_window_scale_factor_change(window, 1.);
        if let Some(flow_fit::Window::Smallest) = flow_fit::asked() {
            let (width, height) = SETTINGS_MIN_SIZE;
            self.cx
                .simulate_window_resize(window, gpui::size(width.into(), height.into()));
        }
        listened_to(&mut self.cx);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step("Its window".into(), from);
    }

    /// Whether the app is dark at this point of the flow.
    fn dark(&self) -> bool {
        self.nimbra
            .read_with(&self.cx, |nimbra, _| nimbra.dark)
            .expect("the app")
    }

    /// The menu that just opened takes the clicks and keys: it is a window of its own, as
    /// large as what it offers.
    fn in_menu(&mut self) {
        let from = Instant::now();
        let window = *self.cx.windows().last().expect("a window");
        if self.cx.windows().len() < 2 {
            self.fail("no menu opened");
        }
        self.cx = gpui::VisualTestContext::from_window(window, &self.cx.cx);
        self.cx.simulate_window_scale_factor_change(window, 1.);
        listened_to(&mut self.cx);
        wait(&mut self.cx, Duration::from_secs(1));
        self.step("Its menu".into(), from);
    }

    /// Back to the mail window, which the flow opened with.
    fn in_first_window(&mut self) {
        let from = Instant::now();
        self.first_window();
        self.step("The mail window".into(), from);
    }

    fn first_window(&mut self) {
        let window = *self.cx.windows().first().expect("a window");
        self.cx = gpui::VisualTestContext::from_window(window, &self.cx.cx);
        wait(&mut self.cx, Duration::from_secs(1));
    }

    /// Presses what closes the window the flow is in, and goes on in the mail window.
    fn closes_with(&mut self, keys: &str) {
        let from = Instant::now();
        let window = self.window();
        self.cx.simulate_keystrokes(keys);
        self.closed(window, format!("Press: {keys}"), from);
    }

    fn window(&mut self) -> gpui::AnyWindowHandle {
        self.cx.update(|window, _| window.window_handle())
    }

    fn closed(&mut self, window: gpui::AnyWindowHandle, what: String, from: Instant) {
        let says = |flow: &Self| {
            flow.nimbra
                .read_with(&flow.cx, |n, _| {
                    n.notice.is_some() || n.undo_window.is_some()
                })
                .expect("the app")
        };
        let said = says(self);
        // What it chose may be written by a thread of the engine's own, on the real clock:
        // until the app says that it is, or long enough where it says nothing.
        let since = Instant::now();
        loop {
            settle(&mut self.cx);
            let long = since.elapsed();
            if long > Duration::from_millis(500)
                || long > Duration::from_millis(20) && (said || says(self))
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        self.first_window();
        if self.cx.windows().contains(&window) {
            self.fail(&format!("{what} left its window open"));
        }
        self.step(what, from);
    }

    fn waits(&mut self, time: Duration) {
        let from = Instant::now();
        wait(&mut self.cx, time);
        self.step(format!("Wait: {} s", time.as_secs()), from);
    }

    /// Its server starts or stops doing something.
    fn now(&mut self, what: &str, switch: impl Fn(&Fake) -> &AtomicBool, on: bool) {
        let from = Instant::now();
        switch(&self.servers[0]).store(on, SeqCst);
        self.checked(format!("The server {what}"), from);
    }

    /// `time` passes on the user's clock, and the app has had the time to notice.
    fn later(&mut self, time: Duration) {
        let from = Instant::now();
        NOW.set(now().map(|now| now + time.as_millis() as i64));
        wait(&mut self.cx, Duration::from_secs(120));
        self.step(format!("{} min later", time.as_secs() / 60), from);
    }

    /// A new message comes to the inbox, and the app hears of it.
    fn arrives(&mut self, id: &str, who: &str, subject: &str) {
        let from = Instant::now();
        // A minute later: it comes after all that was done until now.
        NOW.set(now().map(|now| now + 60_000));
        let mut thread = Fake::thread(id, &["INBOX", "UNREAD"], now().unwrap_or(TODAY));
        thread.sender = who.into();
        thread.subject = subject.into();
        thread.snippet = "Here is what I promised.".into();
        let server = &self.servers[0];
        server.add(thread);
        {
            let mut changes = server.changes.lock().unwrap();
            changes.threads.push(id.into());
            changes.new_unread_inbox.push(id.into());
        }
        server.changed.store(true, SeqCst);
        wait(&mut self.cx, Duration::from_secs(120));
        self.step(format!("New mail: {subject}"), from);
    }

    /// The server lists the drafts it holds, as a real one does: this one only keeps them.
    fn drafts_listed(&mut self) {
        let from = Instant::now();
        let server = &self.servers[0];
        let threads = server.draft_threads.lock().unwrap().clone();
        for (id, draft) in &*server.drafts.lock().unwrap() {
            let mut thread = Fake::thread(&threads[id], &["DRAFT"], now().unwrap_or(TODAY));
            thread.sender = server.email.clone();
            thread.sender_address = server.email.clone();
            thread.subject = draft.subject.clone();
            thread.snippet = draft.body.clone();
            server.add(thread);
        }
        self.checked("The server lists its drafts".into(), from);
    }

    /// Another app leaves a reply in the conversation `thread`, not sent.
    fn reply_drafted(&mut self, thread: &str, text: &str) {
        let from = Instant::now();
        let server = &self.servers[0];
        // Told apart once it has two: the one it had, then the draft.
        let before = now().unwrap_or(TODAY) - 3_600_000;
        server.add_message(thread, "m-first", &["INBOX"], before);
        server.add_message(thread, "m-reply", &["DRAFT"], now().unwrap_or(TODAY));
        let draft = mail::Outgoing {
            to: "mira@example.com".into(),
            subject: "Re: Lunch on Friday?".into(),
            body: text.into(),
            reply: Some(mail::ReplyTo {
                thread_id: thread.into(),
                message_id: "<lunch@example.com>".into(),
                references: Vec::new(),
            }),
            ..Default::default()
        };
        server.drafts.lock().unwrap().insert("d1".into(), draft);
        let mut threads = server.draft_threads.lock().unwrap();
        threads.insert("d1".into(), thread.into());
        drop(threads);
        server.changes.lock().unwrap().threads.push(thread.into());
        server.changed.store(true, SeqCst);
        wait(&mut self.cx, Duration::from_secs(120));
        self.step("A reply is left in Drafts".into(), from);
    }

    /// Settings › Appearance › Newest message first.
    fn newest_first(&mut self, on: bool) {
        let from = Instant::now();
        self.nimbra
            .update(&mut self.cx, |n, cx| {
                n.settings.newest_first = on;
                cx.notify();
            })
            .expect("the app");
        self.checked(format!("Newest message first: {on}"), from);
    }

    /// Drops files, each a name and a size, on the window's middle.
    fn drops(&mut self, files: &[(&str, u64)]) {
        let from = Instant::now();
        let dir = std::env::temp_dir().join(format!("nimbra-flow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("the files' folder");
        let paths: Vec<_> = files.iter().map(|(name, _)| dir.join(name)).collect();
        for (path, (_, size)) in paths.iter().zip(files) {
            // As long as it says, and nothing on the disk.
            let file = std::fs::File::create(path).expect("a file to drop");
            file.set_len(*size).expect("its size");
        }
        let size = self.cx.update(|window, _| window.viewport_size());
        let position = gpui::point(size.width / 2., size.height * 0.4);
        self.cx.simulate_event(gpui::FileDropEvent::Entered {
            position,
            paths: gpui::ExternalPaths(paths.into()),
        });
        settle(&mut self.cx);
        self.cx
            .simulate_event(gpui::FileDropEvent::Submit { position });
        wait(&mut self.cx, Duration::from_secs(2));
        let _ = std::fs::remove_dir_all(&dir);
        let names: Vec<_> = files.iter().map(|(name, _)| *name).collect();
        self.step(format!("Drop: {}", names.join(", ")), from);
    }

    /// Turns the wheel over the window's middle until its page has no more to show.
    fn scrolls_down(&mut self) {
        // All that was seen, not the last alone: drawn in a language whose page is shorter,
        // the page goes back up a little at each step.
        let mut seen = vec![flow_fit::places(&mut self.cx)];
        while seen.len() < 20 {
            let from = Instant::now();
            let size = self.cx.update(|window, _| window.viewport_size());
            self.cx.simulate_event(gpui::ScrollEvent {
                position: gpui::point(size.width * 0.6, size.height / 2.),
                delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-500.))),
                ..Default::default()
            });
            wait(&mut self.cx, Duration::from_secs(1));
            let now = flow_fit::places(&mut self.cx);
            if seen.contains(&now) {
                return;
            }
            seen.push(now);
            self.step("Scroll down".into(), from);
        }
        self.fail("the page never ends");
    }

    /// The sign-in of its account ends, as its server says.
    fn sign_in_ends(&mut self) {
        let from = Instant::now();
        let nimbra = self.nimbra.upgrade().expect("the app");
        super::app_tests::expire_shown(&nimbra, &mut self.cx);
        self.step("Its sign-in ends".into(), from);
    }

    /// From now on its account signs in with `password`, and so does the sign-in form.
    fn takes_password(&mut self, email: &str, password: &str) {
        takes_password(email, password, self.servers[0].clone());
    }

    /// An account the app does not have yet, with the usual mail.
    fn joins(&mut self, email: &str, password: &str) {
        let server = Fake::new(email);
        mail(&server);
        takes_password(email, password, server.clone());
        self.servers.push(server);
    }

    /// Turns Gatekeeper on, as its switch in Settings does.
    fn gatekept(&mut self) {
        let from = Instant::now();
        let nimbra = self.nimbra.upgrade().expect("the app");
        nimbra.update(&mut self.cx, |nimbra, cx| {
            let account = nimbra.account_id.clone();
            nimbra.set_screener(&account, true, cx);
        });
        wait(&mut self.cx, Duration::from_secs(2));
        self.step("Gatekeeper is on".into(), from);
    }

    /// Its inbox is sorted into categories, as Settings does it.
    fn sorted(&mut self) {
        let from = Instant::now();
        let nimbra = self.nimbra.upgrade().expect("the app");
        app_tests::as_gmail_imap(&nimbra, &mut self.cx);
        nimbra.update(&mut self.cx, |nimbra, cx| {
            let id = nimbra.account_id.clone();
            let style = nimbra_core::settings::CategoryStyle::Categories;
            nimbra.settings.inbox_categories.insert(id, style);
            cx.notify();
        });
        wait(&mut self.cx, Duration::from_secs(1));
        self.step("The inbox has categories".into(), from);
    }

    /// Every account's inbox is sorted into categories: what is unread is from people, and
    /// the rest automated.
    fn all_sorted(&mut self) {
        let from = Instant::now();
        for server in &self.servers {
            for thread in server.threads.lock().unwrap().iter_mut() {
                let unread = thread.labels.iter().any(|label| label == "UNREAD");
                let category = if unread { "PERSONAL" } else { "UPDATES" };
                thread.labels.push(format!("CATEGORY_{category}"));
            }
        }
        let nimbra = self.nimbra.upgrade().expect("the app");
        nimbra.update(&mut self.cx, |nimbra, cx| {
            let style = nimbra_core::settings::CategoryStyle::Categories;
            for account in nimbra.settings.accounts.clone() {
                nimbra.settings.inbox_categories.insert(account.id, style);
            }
            nimbra.reload(cx);
        });
        wait(&mut self.cx, Duration::from_secs(1));
        self.step("Every inbox has categories".into(), from);
    }

    /// Its server stops answering.
    fn offline(&mut self) {
        let from = Instant::now();
        self.servers[0].offline.store(true, SeqCst);
        self.step("Offline".into(), from);
    }

    /// Its server stops answering, when the flow is played offline.
    fn goes_offline(&mut self) {
        if self.on == On::Offline {
            self.offline();
        }
    }

    /// The server answers again, and the app has had the time to notice.
    fn back_online(&mut self) {
        let from = Instant::now();
        self.servers[0].offline.store(false, SeqCst);
        wait(&mut self.cx, crate::outbox::RETRY_EVERY);
        self.step("Back online".into(), from);
    }

    fn see(&mut self, text: &str) {
        let from = Instant::now();
        if self.saying(text).is_empty() {
            self.fail(&format!("\"{text}\" is not shown"));
        }
        self.checked(format!("Visible: {text}"), from);
    }

    /// The same for a text that only the eye has, as a screen reader is not told of it.
    fn see_drawn(&mut self, text: &str) {
        let from = Instant::now();
        if !self.draws(text) {
            self.fail(&format!("\"{text}\" is not drawn"));
        }
        self.checked(format!("Visible: {text}"), from);
    }

    /// The one of this role is on screen, all of it: not past the window's end.
    fn whole(&mut self, role: &str) {
        let from = Instant::now();
        let (size, scale) = self
            .cx
            .update(|window, _| (window.viewport_size(), window.scale_factor()));
        let (right, bottom) = (
            f64::from(f32::from(size.width) * scale),
            f64::from(f32::from(size.height) * scale),
        );
        let nodes = self.tree().with_role(role);
        let there = nodes.first().and_then(|node| node.bounds());
        let whole = there.is_some_and(|[x0, y0, x1, y1]| {
            x0 >= 0. && y0 >= 0. && x1 <= right && y1 <= bottom && y1 > y0
        });
        if !whole {
            self.fail(&format!("{role} is at {there:?}, in {right} by {bottom}"));
        }
        self.checked(format!("Whole: {role}"), from);
    }

    fn see_gone(&mut self, text: &str) {
        let from = Instant::now();
        if self.draws(text) {
            self.fail(&format!("\"{text}\" is still drawn"));
        }
        self.checked(format!("Gone: {text}"), from);
    }

    fn draws(&mut self, text: &str) -> bool {
        let drawn = flow_fit::texts(&mut self.cx);
        let says = |drawn: &serde_json::Value| {
            drawn["text"]
                .as_str()
                .is_some_and(|drawn| drawn.contains(text))
        };
        drawn.as_array().is_some_and(|drawn| drawn.iter().any(says))
    }

    /// The wait its server asked for has passed, which the app counts on the real clock, and
    /// the app looks for new mail again.
    fn cooled_down(&mut self) {
        let from = Instant::now();
        let nimbra = self.nimbra.upgrade().expect("the app");
        nimbra.update(&mut self.cx, |nimbra, _| {
            for (_, until) in nimbra.cooldowns.values_mut() {
                *until = Instant::now();
            }
        });
        self.servers[0].changed.store(true, SeqCst);
        wait(&mut self.cx, Duration::from_secs(120));
        self.step("The wait is over".into(), from);
    }

    /// A row of the list whose name says `text`, or none.
    fn listed(&mut self, text: &str, shown: bool) {
        let from = Instant::now();
        let mut rows = self.saying(text);
        rows.retain(|node| node.role() == "ListBoxOption");
        if rows.is_empty() == shown {
            let not = if shown { "not " } else { "still " };
            self.fail(&format!("\"{text}\" is {not}listed"));
        }
        let what = if shown { "Listed" } else { "Not listed" };
        self.checked(format!("{what}: {text}"), from);
    }

    /// What the server holds.
    fn server(&mut self, what: &str, holds: impl FnOnce(&Fake) -> bool) {
        let from = Instant::now();
        if !holds(&self.servers[0].clone()) {
            self.fail(&format!("on the server: not {what}"));
        }
        self.checked(format!("On the server: {what}"), from);
    }

    fn end(&mut self, passed: bool) {
        let Some(dir) = dir() else { return };
        let page = |page: &Page| {
            serde_json::json!({
                "look": page.look.name(),
                "hashes": page.hashes,
                "scenes": page.scenes,
                "texts": page.texts,
            })
        };
        let flow = format!("{}/{}", self.name, self.on.name());
        let report = serde_json::json!({
            "flow": flow,
            "renderer": renderer(),
            "passed": passed,
            "ms": self.began.elapsed().as_millis() as u64,
            "steps": self.steps,
            "pages": self.pages.iter().map(page).collect::<Vec<_>>(),
        });
        let look = self.pages[0].look.name();
        let to = format!("run/reports/{}.{look}.json", flow.replace('/', "."));
        std::fs::write(dir.join(to), report.to_string()).expect("the flow's report");
    }
}

/// Each flow, on each kind of account, as a test of its own, and all of them for `play`.
macro_rules! flows {
    ($($name:ident on [$($on:ident),*];)*) => {
        const FLOWS: &[(&str, On, fn(&mut Flow))] =
            &[$($((stringify!($name), On::$on, $name),)*)*];
        $(mod $name {
            $(#[test]
            #[allow(non_snake_case)]
            fn $on() {
                let look = super::Look::PLAIN;
                let mut flow = super::Flow::start(stringify!($name), super::On::$on, &[look], false);
                super::$name(&mut flow);
                flow.end(true);
            })*
        })*
    };
}

/// Plays every flow in every look, for `scripts/flows.sh`: several processes run this at
/// once, and each takes the next flow nobody has. Nothing under a plain `cargo test`.
#[test]
fn play() {
    let Some(dir) = dir() else { return };
    let plan = std::fs::read(dir.join("plan.json")).expect("the run's plan");
    let plan: serde_json::Value = serde_json::from_slice(&plan).expect("the plan's JSON");
    let only = std::env::var("NIMBRA_FLOWS_ONLY").unwrap_or_default();
    let twins = plan["twins"] == true;
    let mut turns = Vec::new();
    for (name, on, flow) in FLOWS {
        let whole = format!("{name}/{}", on.name());
        let these = plan["these"].as_array();
        if these.is_some_and(|these| !these.iter().any(|this| *this == *whole)) {
            continue;
        }
        let share = &plan["flows"][&whole];
        // One that is new: all at once, and first.
        let at_once = if ONE_LANGUAGE.contains(name) {
            1
        } else {
            share["looks"].as_u64().unwrap_or(u64::MAX) as usize
        };
        let ms = share["ms"].as_u64().unwrap_or(u64::MAX);
        let mut looks: Vec<_> = Look::all().collect();
        looks.retain(|look| format!("{whole}/{}", look.name()).contains(&only));
        let parts = looks.chunks(at_once.max(1));
        turns.extend(parts.map(|looks| (ms, *name, *on, *flow, looks.to_vec())));
    }
    // The longest first, so that all end together.
    turns.sort_by_key(|(ms, ..)| std::cmp::Reverse(*ms));
    let mut failed = false;
    for (n, (_, name, on, flow, looks)) in turns.into_iter().enumerate() {
        use std::io::Write;
        let Ok(mut claim) = std::fs::File::create_new(dir.join("claims").join(n.to_string()))
        else {
            continue;
        };
        // Which report it is to make: one that is missing is a flow that stopped.
        let look = looks.first().map(|look| look.name()).unwrap_or_default();
        let report = format!("{name}.{}.{look}", on.name());
        claim.write_all(report.as_bytes()).expect("the claim");
        // On a thread of its own: what the app keeps for its thread (where the keys were, a
        // date's words) ends with it, as when the app quits.
        let play = || {
            let looks = looks.clone();
            std::thread::spawn(move || {
                let mut playing = Flow::start(name, on, &looks, twins);
                flow(&mut playing);
                playing.end(true);
            })
            .join()
        };
        failed |= match play() {
            Err(why) if why.is::<NeedsRenderer>() => play().is_err(),
            played => played.is_err(),
        };
    }
    flow_text::keep_new_text();
    assert!(!failed, "a flow failed");
}

flows! {
    read on [Imap, Gmail, Two, Offline, Long];
    reply on [Imap, Gmail, Two, Offline, Long];
    archive on [Imap, Gmail, Two, Offline, Long];
    search on [Imap, Gmail, Two, Offline, Long];
    switch_account on [Two];
    places on [Imap, Gmail, Two, Offline];
    triage on [Imap, Gmail, Two, Offline, Long];
    write on [Imap, Gmail, Two, Offline];
    draft on [Imap, Gmail, Two, Offline];
    panels on [Imap, Gmail, Two, Offline];
    settings on [Imap, Gmail, Two];

    send_refused on [Imap, Gmail];
    send_unreachable on [Imap];
    send_busy on [Imap, Gmail];
    send_unsure on [Imap, Gmail];
    send_uncopied on [Imap];
    send_undone on [Imap];
    send_twice on [Imap];
    address_wrong on [Imap];
    address_missing on [Imap];
    message_empty on [Imap];
    draft_refused on [Imap];
    draft_discarded on [Imap, Gmail];
    change_refused on [Imap, Gmail];
    change_unreachable on [Imap];
    slowed_down on [Imap, Gmail];
    message_gone on [Imap];
    search_failed on [Imap, Gmail];
    search_nothing on [Imap, Two];

    trash on [Imap, Gmail, Offline, Long];
    spam on [Imap, Gmail];
    reply_all on [Rich];
    forward on [Rich];
    signed on [Rich];
    copies on [Imap];
    files on [Imap, Gmail];
    files_too_large on [Imap];
    schedule_due on [Imap, Gmail];
    schedule_changed on [Imap];
    schedule_now on [Imap];
    schedule_cancelled on [Imap];
    signed_back on [Imap];
    draft_resumed on [Imap, Gmail];
    draft_in_place on [Imap, Gmail];

    new_mail on [Imap, Gmail];
    new_mail_writing on [Imap];
    snooze on [Imap, Gmail];
    snooze_undone on [Imap];
    label_new on [Gmail];
    move_to on [Imap, Gmail];
    note on [Imap];
    several on [Imap, Gmail, Offline];
    search_kept on [Kept];
    files_place on [Kept];
    person on [Kept];
    account_first on [New];
    account_second on [Imap];

    gatekeeper on [Imap];
    sender_category on [Imap];
    every_category on [Two];
    filter on [Imap];
    mute_label on [Gmail];
    spaces on [Spaces];
    template on [Imap];
    message_out on [Imap];
    message_window on [Imap];
    settings_scrolled on [Imap];
    settings_changed on [Imap];
    palette_key on [Gmail];
    signed_out on [Imap, Two];
    nothing on [Empty];
    first_load on [Down];
}

/// Opens an unread message from the list: it is read, here and on the server.
fn read(f: &mut Flow) {
    f.goes_offline();
    f.click("ListBoxOption", "Mira Chen");
    if f.on == On::Offline {
        f.back_online();
    } else {
        f.see("Body of lunch");
    }
    f.server("read", |server| {
        !server.labels_of("lunch").contains(&"UNREAD".to_string())
    });
    f.keys("j");
    f.see("Body of invoice");
}

/// Answers a message, and sees it leave once Undo has passed.
fn reply(f: &mut Flow) {
    f.click("ListBoxOption", "Mira Chen");
    f.goes_offline();
    f.keys("r");
    f.types("Noon is perfect, see you there.");
    f.keys("secondary-enter");
    f.server("nothing sent yet", |server| {
        server.sent.lock().unwrap().is_empty()
    });
    f.waits(Duration::from_secs(30));
    if f.on == On::Offline {
        f.server("nothing sent offline", |server| {
            server.sent.lock().unwrap().is_empty()
        });
        f.back_online();
    }
    f.server("sent to Mira", |server| {
        let sent = server.sent.lock().unwrap();
        sent.len() == 1 && sent[0].body.contains("Noon is perfect")
    });
}

/// Archives a message, takes it back, and archives it again.
fn archive(f: &mut Flow) {
    f.goes_offline();
    f.click("ListBoxOption", "Mira Chen");
    f.keys("e");
    f.listed("Lunch on Friday?", false);
    f.keys("z");
    f.listed("Lunch on Friday?", true);
    f.keys("e");
    f.listed("Lunch on Friday?", false);
    if f.on == On::Offline {
        f.back_online();
    }
    f.server("out of the inbox", |server| {
        !server.labels_of("lunch").contains(&"INBOX".to_string())
    });
}

/// Finds an old message that is no longer in the inbox.
fn search(f: &mut Flow) {
    f.goes_offline();
    f.keys("/");
    f.types("canal");
    f.waits(Duration::from_secs(2));
    if f.on == On::Offline {
        f.back_online();
        f.keys("escape");
        f.see("Lunch on Friday?");
        return;
    }
    f.see("A walk by the canal");
    f.keys("enter");
    f.listed("A walk by the canal", true);
    f.keys("escape");
    f.see("Lunch on Friday?");
}

/// Shows the other account's mail, and comes back.
fn switch_account(f: &mut Flow) {
    f.listed("Plan for the spring", false);
    f.click("TreeItem", "me@work.example");
    f.listed("Plan for the spring", true);
    f.click("TreeItem", "me@example.com");
    f.listed("Lunch on Friday?", true);
}

/// Goes through each place of the sidebar by its keys, and back to the inbox.
fn places(f: &mut Flow) {
    f.goes_offline();
    f.presses(&["g s", "g b", "g l", "g t", "g d", "g a", "g i"]);
    f.listed("Lunch on Friday?", true);
    f.presses(&["shift-u"]);
    f.listed("Invoice 2024-031", false);
    f.presses(&["shift-u", "left", "down", "down"]);
    f.see("Lunch on Friday?");
}

/// Sorts the inbox by its keys: a star, unread again, a label's menu, and several at once.
fn triage(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.goes_offline();
    f.presses(&["s", "u", "l", "escape"]);
    f.presses(&["x", "shift-down", "secondary-a", "escape"]);
    if f.on == On::Offline {
        f.back_online();
    }
    f.server("starred", |server| {
        server.labels_of("invoice").contains(&"STARRED".to_string())
    });
}

/// Writes a new message and sends it.
fn write(f: &mut Flow) {
    f.presses(&["c"]);
    f.types("mira@example.com");
    f.keys("tab");
    f.types("The keys");
    f.keys("tab");
    f.types("They are under the mat.");
    f.goes_offline();
    f.presses(&["alt-t", "secondary-enter"]);
    f.waits(Duration::from_secs(30));
    if f.on == On::Offline {
        f.back_online();
    }
    f.server("sent to Mira", |server| {
        let sent = server.sent.lock().unwrap();
        sent.len() == 1 && sent[0].subject == "The keys"
    });
    f.presses(&["g t", "g i"]);
}

/// Leaves a message half written, and finds it again in Drafts.
fn draft(f: &mut Flow) {
    f.presses(&["c"]);
    f.types("mira@example.com");
    f.keys("tab");
    f.types("The spare keys");
    f.goes_offline();
    f.keys("secondary-s");
    f.presses(&["escape"]);
    if f.on == On::Offline {
        // Kept here until the server can take it.
        f.keys("g d");
        f.click("ListBoxOption", "The spare keys");
        f.presses(&["g i", "g d"]);
        f.listed("The spare keys", true);
        f.back_online();
    } else {
        f.presses(&["g d", "g i", "c", "escape"]);
    }
    f.server("the draft, and nothing sent", |server| {
        server.drafts.lock().unwrap().len() == 1 && server.sent.lock().unwrap().is_empty()
    });
}

/// Opens what draws over the mail, and folds each side.
fn panels(f: &mut Flow) {
    f.goes_offline();
    f.presses(&["?", "escape", "secondary-k"]);
    f.types("a");
    f.presses(&["down", "escape"]);
    f.presses(&[
        "secondary-b",
        "secondary-b",
        "secondary-shift-b",
        "secondary-shift-b",
    ]);
    f.presses(&["secondary-shift-l", "secondary-shift-l"]);
    f.see("Lunch on Friday?");
}

/// Shows each page of Settings.
fn settings(f: &mut Flow) {
    f.keys("secondary-,");
    f.in_new_window();
    let pages = f.tree().with_role("Tab");
    assert!(pages.len() > 10, "Settings has its pages");
    for page in pages {
        let name = page.label().expect("a page's name").to_string();
        f.click("Tab", &name);
    }
}

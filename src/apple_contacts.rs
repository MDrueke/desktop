//! Apple Contacts in the app: read with the Contacts framework (`crate::system_contacts`)
//! and handed to the engine's book of them (`nimbra_core::system_contacts::SystemBook`),
//! for address suggestions, the people search offers, the `apple` source of sender
//! pictures and the photo on the user's own card as their account's picture.
//!
//! Opt-in: off until the user turns it on in Settings › Privacy & Security, and only then
//! does macOS ask for access. While it is on and allowed, Contacts is read in the background
//! after the first frame, when it changes, and on coming to the front at most every
//! `ACTIVATION_READ`: one read at a time, and a reason to read during one makes exactly one
//! more. What is kept is forgotten when the switch goes off, when access goes, on Settings ›
//! Privacy & Security › Clear and when the last account signs out (the last two also turn
//! the switch off).

use std::hash::{Hash as _, Hasher as _};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::system_contacts::{self, Access, SystemBook, SystemContact};

use super::*;

/// What to do next about Apple Contacts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Nothing,
    /// Open the engine's book (from its encrypted store), then go on.
    Open,
    /// Read every card and hand them to the engine.
    Read,
    /// Forget every card kept.
    Clear,
    /// Show the system's question.
    AskAccess,
}

/// What the row may offer besides the switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fix {
    None,
    /// Read again (a read or the store failed).
    Retry,
    /// Ask macOS again (its question was closed without an answer).
    Ask,
    /// Open System Settings › Privacy & Security › Contacts (access was refused).
    OpenSettings,
}

/// Whether this system has Apple Contacts. Elsewhere Settings says nothing about it: no
/// Contacts section, no source in Profile Pictures, no mention when mail is cleared.
pub(super) const ON_THIS_SYSTEM: bool = cfg!(target_os = "macos");

/// What the Apple Contacts row in Settings › Privacy & Security shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) on: bool,
    /// The switch can be used (not on a Mac where Contacts is restricted).
    pub(super) available: bool,
    /// macOS was told no: the switch can go off, but not on (System Settings first).
    pub(super) refused: bool,
    pub(super) detail: String,
    /// The detail says something went wrong.
    pub(super) problem: bool,
    pub(super) fix: Fix,
}

// What the row says, by message (Settings › Privacy › Apple Contacts).
pub(super) fn about() -> SharedString {
    t!("app-contacts-about")
}
const RESTRICTED: &str = "app-contacts-restricted";
const DENIED: &str = "app-contacts-denied";
const NOT_ASKED: &str = "app-contacts-not-asked";
const WAITING: &str = "app-contacts-waiting";
/// The message for what went wrong reading them (`error`).
const NOT_READ: &str = "app-contacts-not-read";
const READING: &str = "app-contacts-reading";

/// The least time between two reads Nimbra coming to the front starts: changes come from
/// `observe_changes`, so this only catches one it missed.
const ACTIVATION_READ: Duration = Duration::from_secs(15 * 60);

/// How Apple Contacts stands, and the reads underway.
pub(super) struct AppleContacts {
    pub(super) access: Access,
    /// The switch in Settings (`Prefs`).
    pub(super) on: bool,
    /// How many cards the engine keeps, once known.
    pub(super) kept: Option<u32>,
    /// The system's question shows.
    pub(super) asking: bool,
    /// The engine's book is open: reads wait for it.
    ready: bool,
    opening: bool,
    reading: bool,
    again: bool,
    /// When the last read began.
    read_at: Option<Instant>,
    /// What went wrong opening or reading them, until they are read: its message's key.
    pub(super) error: Option<&'static str>,
    /// What the user's own card was last read as (`me_print`).
    me: Option<u64>,
    /// Bumped when what was kept is forgotten: a read begun before keeps nothing.
    turn: Arc<AtomicU64>,
}

impl AppleContacts {
    pub(super) fn new(access: Access, on: bool) -> Self {
        AppleContacts {
            access,
            on,
            kept: None,
            asking: false,
            ready: false,
            opening: false,
            reading: false,
            again: false,
            read_at: None,
            error: None,
            me: None,
            turn: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Contacts may be read now.
    pub(super) fn wanted(&self) -> bool {
        self.on && self.access == Access::Authorized
    }

    pub(super) fn turn(&self) -> u64 {
        self.turn.load(Ordering::SeqCst)
    }

    /// Whether a read begun in `turn` may still keep what it read.
    pub(super) fn current(turn: &AtomicU64, began: u64) -> bool {
        turn.load(Ordering::SeqCst) == began
    }

    pub(super) fn turn_handle(&self) -> Arc<AtomicU64> {
        self.turn.clone()
    }

    /// At launch: the book is opened (and read) only while the switch is on. Never asks
    /// for access.
    pub(super) fn launch(&mut self) -> Step {
        if !self.on {
            return Step::Nothing;
        }
        self.opening = true;
        Step::Open
    }

    /// The engine's book opened, keeping `count` cards from last time.
    pub(super) fn opened(&mut self, count: u32) -> Step {
        self.ready = true;
        self.opening = false;
        if self.wanted() {
            self.kept = Some(count);
            self.ask()
        } else if count > 0 {
            // Turned off or refused meanwhile, or access went while Nimbra was closed.
            self.stop()
        } else {
            Step::Nothing
        }
    }

    /// The engine's book did not open: said in the row, with Retry.
    pub(super) fn open_failed(&mut self) {
        self.opening = false;
        self.error = Some(NOT_READ);
    }

    /// Something says the cards may have changed (Nimbra came to the front, Contacts
    /// changed, access was just given): a read, or one more after the one underway.
    pub(super) fn ask(&mut self) -> Step {
        if !self.wanted() {
            return Step::Nothing;
        }
        if !self.ready {
            if self.opening {
                return Step::Nothing;
            }
            self.opening = true;
            return Step::Open;
        }
        if self.reading {
            self.again = true;
            return Step::Nothing;
        }
        self.reading = true;
        self.read_at = Some(Instant::now());
        Step::Read
    }

    /// Nimbra came to the front at `now`, with `access` as the system reports it: a change
    /// of access is taken up, and otherwise a read only if none began lately.
    pub(super) fn activated(&mut self, access: Access, now: Instant) -> Step {
        let step = self.access_is(access);
        if step != Step::Nothing
            || self
                .read_at
                .is_some_and(|at| now.saturating_duration_since(at) < ACTIVATION_READ)
        {
            return step;
        }
        self.ask()
    }

    /// Try Again in the row.
    pub(super) fn retry(&mut self) -> Step {
        self.error = None;
        self.ask()
    }

    /// The user's own card as just read (`me_print`): whether it changed.
    pub(super) fn me_is(&mut self, print: Option<u64>) -> bool {
        std::mem::replace(&mut self.me, print) != print
    }

    /// The read begun in `turn` ended, with how many cards the engine keeps now (`None`
    /// when it failed).
    pub(super) fn read_done(&mut self, turn: u64, kept: Option<u32>) -> Step {
        if turn != self.turn() {
            // Forgotten meanwhile: what it may have kept goes too.
            return if self.wanted() {
                Step::Nothing
            } else {
                Step::Clear
            };
        }
        self.reading = false;
        match kept {
            Some(kept) => {
                self.kept = Some(kept);
                self.error = None;
            }
            None => self.error = Some(NOT_READ),
        }
        if std::mem::take(&mut self.again) {
            self.ask()
        } else {
            Step::Nothing
        }
    }

    fn stop(&mut self) -> Step {
        self.turn.fetch_add(1, Ordering::SeqCst);
        self.reading = false;
        self.again = false;
        self.kept = None;
        self.error = None;
        self.me = None;
        Step::Clear
    }

    /// The switch in Settings. Turning it on asks macOS for access the first time.
    pub(super) fn set_on(&mut self, on: bool) -> Step {
        if on == self.on {
            return Step::Nothing;
        }
        self.on = on;
        if !on {
            return self.stop();
        }
        if self.access == Access::NotDetermined {
            self.connect()
        } else {
            self.ask()
        }
    }

    /// Forgets everything and turns the switch off (Settings › Privacy & Security › Clear,
    /// the last account signed out).
    pub(super) fn reset(&mut self) -> Step {
        if !self.on && !self.ready {
            // Never on this run, and forgotten when it was last turned off.
            return Step::Nothing;
        }
        self.on = false;
        self.stop()
    }

    /// The access the system reports now (asked again on coming to the front, or answered
    /// by its question).
    pub(super) fn access_is(&mut self, access: Access) -> Step {
        let was = self.access;
        self.access = access;
        if access == was {
            Step::Nothing
        } else if access == Access::Authorized {
            self.ask()
        } else if was == Access::Authorized {
            self.stop()
        } else {
            Step::Nothing
        }
    }

    /// The system's question, unless it shows or was answered.
    pub(super) fn connect(&mut self) -> Step {
        if self.access != Access::NotDetermined || self.asking {
            return Step::Nothing;
        }
        self.asking = true;
        Step::AskAccess
    }

    pub(super) fn row(&self) -> Row {
        let row = |detail: SharedString, problem, fix| Row {
            on: self.on,
            available: true,
            refused: self.access == Access::Denied,
            detail: detail.to_string(),
            problem,
            fix,
        };
        let says = |key: &str| crate::i18n::lookup(key, None);
        if self.access == Access::Restricted {
            return Row {
                on: false,
                available: false,
                ..row(says(RESTRICTED), false, Fix::None)
            };
        }
        // Off, but macOS was told no: the switch cannot turn it on, so the row says why.
        if !self.on && self.access == Access::Denied {
            return row(says(DENIED), true, Fix::OpenSettings);
        }
        if !self.on {
            return row(about(), false, Fix::None);
        }
        match self.access {
            Access::NotDetermined if self.asking => row(says(WAITING), false, Fix::None),
            Access::NotDetermined => row(says(NOT_ASKED), true, Fix::Ask),
            Access::Denied | Access::Restricted => row(says(DENIED), true, Fix::OpenSettings),
            Access::Authorized => match (self.error, self.kept) {
                (Some(problem), _) => row(says(problem), true, Fix::Retry),
                (None, Some(count)) => row(count_words(count), false, Fix::None),
                (None, None) if self.reading || self.opening => {
                    row(says(READING), false, Fix::None)
                }
                (None, None) => row(about(), false, Fix::None),
            },
        }
    }
}

/// How many cards are kept, as a sentence.
/// `{ $n }` is the count for the plural, `{ $count }` the same with its thousands
/// grouped as the language writes it ("1,204").
fn count_words(count: u32) -> SharedString {
    let grouped = crate::i18n::number(count.into());
    t!("app-contacts-count", n = count, count = grouped)
}

/// The switch, kept on this Mac apart from the engine's settings: off until turned on.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Prefs {
    pub(super) on: bool,
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("apple-contacts.json")
}

/// The switch as last saved: off when it never was. Blocking (disk).
pub(super) fn load_on() -> bool {
    if !crate::window_frame::kept() {
        return false;
    }
    path()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<Prefs>(&bytes).ok())
        .unwrap_or_default()
        .on
}

/// One save at a time, so the last change is the one on disk.
static SAVING: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// The switch as last set: what any save writes, however the saves are ordered.
static LATEST: AtomicBool = AtomicBool::new(false);

/// The switch was set to `on`: saved by the next `save_latest`.
fn remember_on(on: bool) {
    LATEST.store(on, Ordering::SeqCst);
}

/// Blocking (disk): call it off the main thread.
fn save_latest() {
    if !crate::window_frame::kept() {
        return;
    }
    if let Some(path) = path() {
        save_to(&path);
    }
}

fn save_to(path: &std::path::Path) {
    let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
    let on = LATEST.load(Ordering::SeqCst);
    let written = serde_json::to_vec(&Prefs { on })
        .map_err(std::io::Error::other)
        .and_then(|json| crate::folders::write_whole(path, &json));
    if written.is_err() {
        eprintln!("nimbra: could not save the Apple Contacts switch");
    }
}

/// The state a screenshot shows (`NIMBRA_APPLE_CONTACTS`): `off` (the default),
/// `waiting`, `authorized`, `reading`, `denied` (`denied-off`: turned off since), `failed`
/// or `restricted`. Sample data
/// never reads the real Contacts.
pub(super) fn sample() -> AppleContacts {
    let state = std::env::var("NIMBRA_APPLE_CONTACTS").unwrap_or_default();
    let access = match state.as_str() {
        "authorized" | "reading" | "failed" => Access::Authorized,
        "denied" | "denied-off" => Access::Denied,
        "restricted" => Access::Restricted,
        _ => Access::NotDetermined,
    };
    let on = !matches!(state.as_str(), "" | "off" | "restricted" | "denied-off");
    let mut apple = AppleContacts::new(access, on);
    apple.ready = true;
    match state.as_str() {
        "waiting" => apple.asking = true,
        "reading" => apple.reading = true,
        "authorized" => apple.kept = Some(SAMPLE_COUNT),
        "failed" => apple.error = Some(NOT_READ),
        _ => {}
    }
    apple
}

/// What the user's own card among `cards` holds that its photo is drawn from, to tell
/// whether it changed.
fn me_print(cards: &[SystemContact]) -> Option<u64> {
    let me = cards.iter().find(|card| card.is_me)?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    me.identifier.hash(&mut hasher);
    for email in &me.emails {
        email.address.hash(&mut hasher);
    }
    me.thumbnail.hash(&mut hasher);
    Some(hasher.finish())
}

/// The cards sample data says it keeps.
const SAMPLE_COUNT: u32 = 1204;

impl Nimbra {
    /// After the first frame: opens the engine's book if the switch is on (what was kept
    /// works at once), then reads Contacts if allowed, or forgets what was kept if not.
    /// Never asks for access.
    pub(super) fn start_apple_contacts(&mut self, cx: &mut Context<Self>) {
        // Someone saved is known to the Screener.
        nimbra_core::screener::set_saved_contacts(super::screener::is_saved_contact);
        if self.is_demo() {
            return;
        }
        let step = self.apple.launch();
        self.apply_apple(step, cx);
    }

    fn open_apple_book(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let opened = cx
                .background_executor()
                .spawn(async move {
                    let book = match system_contacts::book() {
                        Some(book) => book,
                        None => {
                            let book = Arc::new(SystemBook::open_shared()?);
                            system_contacts::set_book(book.clone());
                            book
                        }
                    };
                    anyhow::Ok((
                        system_contacts::status(),
                        u32::try_from(book.count()).unwrap_or(u32::MAX),
                    ))
                })
                .await;
            this.update(cx, |this, cx| match opened {
                Ok((access, count)) => {
                    this.apple.access = access;
                    let step = this.apple.opened(count);
                    if count > 0 && step != Step::Clear {
                        this.apple_changed(true, cx);
                    }
                    this.apply_apple(step, cx);
                }
                Err(error) => {
                    eprintln!("nimbra: Apple Contacts not opened ({error})");
                    this.apple.open_failed();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Nimbra came to the front: access may have changed in System Settings
    /// (`AppleContacts::activated`).
    pub(super) fn apple_contacts_activated(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || !self.apple.on {
            return;
        }
        let step = self
            .apple
            .activated(system_contacts::status(), Instant::now());
        self.apply_apple(step, cx);
    }

    /// Settings › Privacy & Security › Apple Contacts › Try Again or Allow Access.
    pub(super) fn retry_apple_contacts(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            self.apple.error = None;
            cx.notify();
            return;
        }
        let step = if self.apple.access == Access::NotDetermined {
            self.apple.connect()
        } else {
            self.apple.retry()
        };
        self.apply_apple(step, cx);
    }

    /// Settings › Privacy & Security › Apple Contacts: the switch.
    pub(super) fn set_apple_contacts_on(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.is_demo() {
            self.apple.on = on;
            cx.notify();
            return;
        }
        let step = self.apple.set_on(on);
        self.save_apple_switch(cx);
        self.apply_apple(step, cx);
    }

    fn save_apple_switch(&self, cx: &mut Context<Self>) {
        remember_on(self.apple.on);
        cx.background_executor()
            .spawn(async move { save_latest() })
            .detach();
    }

    /// Settings › Privacy & Security › Clear and signing out of the last account: what Nimbra
    /// keeps from Apple Contacts is deleted, and the switch goes off.
    pub(super) fn reset_apple_contacts(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        let step = self.apple.reset();
        self.save_apple_switch(cx);
        self.apply_apple(step, cx);
    }

    /// Settings › Privacy & Security › Apple Contacts › Open System Settings.
    pub(super) fn open_contacts_privacy(&self) {
        if !self.is_demo() {
            system_contacts::open_privacy_settings();
        }
    }

    fn apply_apple(&mut self, step: Step, cx: &mut Context<Self>) {
        match step {
            Step::Nothing => {}
            Step::Open => self.open_apple_book(cx),
            Step::Read => self.read_apple_contacts(cx),
            Step::Clear => self.clear_apple_contacts(cx),
            Step::AskAccess => self.ask_apple_access(cx),
        }
        self.watch_apple_contacts(cx);
        cx.notify();
    }

    fn read_apple_contacts(&mut self, cx: &mut Context<Self>) {
        let Some(book) = system_contacts::book() else {
            let step = self.apple.read_done(self.apple.turn(), None);
            self.apply_apple(step, cx);
            return;
        };
        let (began, turn) = (self.apple.turn(), self.apple.turn_handle());
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    let cards = system_contacts::read_all()?;
                    if !AppleContacts::current(&turn, began) {
                        return Ok(None);
                    }
                    let me = me_print(&cards);
                    let taken = book.set(cards)?;
                    anyhow::Ok(Some((taken, me)))
                })
                .await;
            this.update(cx, |this, cx| {
                let (kept, changed, me) = match read {
                    Ok(Some((taken, me))) => (Some(taken.contacts), taken.changed, Some(me)),
                    Ok(None) => (None, false, None),
                    Err(error) => {
                        eprintln!("nimbra: Apple Contacts not read ({error})");
                        (None, false, None)
                    }
                };
                let step = this.apple.read_done(began, kept);
                let me_changed = step != Step::Clear && me.is_some_and(|me| this.apple.me_is(me));
                if changed && step != Step::Clear {
                    this.apple_changed(me_changed, cx);
                }
                this.apply_apple(step, cx);
            })
            .ok();
        })
        .detach();
    }

    fn clear_apple_contacts(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move {
                    // Opened to clear it if it was not yet: what an earlier run kept goes too.
                    let book = system_contacts::book()
                        .or_else(|| SystemBook::open_shared().ok().map(Arc::new));
                    if let Some(book) = book {
                        book.clear();
                    }
                })
                .await;
            this.update(cx, |this, cx| this.apple_changed(true, cx))
                .ok();
        })
        .detach();
    }

    /// Shows the system's question; its answer comes back on any thread, and is taken up
    /// here.
    fn ask_apple_access(&mut self, cx: &mut Context<Self>) {
        let (answered, answer) = futures::channel::oneshot::channel();
        system_contacts::request_access(move |access| {
            answered.send(access).ok();
        });
        cx.spawn(async move |this, cx| {
            let access = answer.await.unwrap_or_else(|_| system_contacts::status());
            this.update(cx, |this, cx| {
                this.apple.asking = false;
                let step = this.apple.access_is(access);
                this.apply_apple(step, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Watches Contacts while it may be read, and stops when it may not.
    fn watch_apple_contacts(&mut self, cx: &mut Context<Self>) {
        if !self.apple.wanted() {
            self.apple_watch = None;
            return;
        }
        if self.apple_watch.is_some() {
            return;
        }
        let (changed, mut changes) = futures::channel::mpsc::unbounded::<()>();
        self.apple_watch = Some(system_contacts::observe_changes(move || {
            changed.unbounded_send(()).ok();
        }));
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while changes.next().await.is_some() {
                let alive = this.update(cx, |this, cx| {
                    let step = this.apple.ask();
                    this.apply_apple(step, cx);
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// The cards kept changed: the sender pictures are asked for again, and the account
    /// pictures too when the user's own card (`me`) changed.
    fn apple_changed(&mut self, me: bool, cx: &mut Context<Self>) {
        self.pictures.reset(&self.settings.avatar_order());
        self.sync_suggestions(cx);
        if me {
            self.reload_photos(cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_ACCESS: [Access; 4] = [
        Access::NotDetermined,
        Access::Authorized,
        Access::Denied,
        Access::Restricted,
    ];

    fn ready(access: Access, on: bool) -> AppleContacts {
        let mut apple = AppleContacts::new(access, on);
        apple.ready = true;
        apple
    }

    #[test]
    fn it_is_off_until_turned_on_and_launch_then_opens_nothing() {
        assert_eq!(
            serde_json::from_str::<Prefs>("{}").unwrap(),
            Prefs { on: false }
        );
        assert_eq!(Prefs::default(), Prefs { on: false });
        for access in EVERY_ACCESS {
            let mut apple = AppleContacts::new(access, false);
            assert_eq!(apple.launch(), Step::Nothing);
            assert_eq!(apple.ask(), Step::Nothing);
            // Off, it says what it does; refused, why it cannot be turned on.
            assert_eq!(
                apple.row().detail,
                match access {
                    Access::Restricted => crate::i18n::lookup(RESTRICTED, None),
                    Access::Denied => crate::i18n::lookup(DENIED, None),
                    _ => about(),
                }
            );
        }
    }

    #[test]
    fn turning_it_on_asks_macos_the_first_time_only() {
        let mut apple = ready(Access::NotDetermined, false);
        assert_eq!(apple.set_on(true), Step::AskAccess);
        assert_eq!(apple.row().detail, crate::i18n::lookup(WAITING, None));
        assert_eq!(apple.connect(), Step::Nothing, "never twice at once");
        // Allowed: the book is read.
        apple.asking = false;
        assert_eq!(apple.access_is(Access::Authorized), Step::Read);
        // Refused before: no question, and the row says how to allow it.
        let mut refused = ready(Access::Denied, false);
        assert_eq!(refused.set_on(true), Step::Nothing);
        let row = refused.row();
        assert_eq!(
            (row.detail.as_str(), row.fix),
            (
                crate::i18n::lookup(DENIED, None).as_ref(),
                Fix::OpenSettings
            )
        );
        // Allowed before: read at once, opening the book first when it is not open.
        assert_eq!(ready(Access::Authorized, false).set_on(true), Step::Read);
        assert_eq!(
            AppleContacts::new(Access::Authorized, false).set_on(true),
            Step::Open
        );
    }

    #[test]
    fn launch_coming_to_the_front_and_changes_never_ask_for_access() {
        for access in EVERY_ACCESS {
            for on in [true, false] {
                for count in [0, 5] {
                    let mut apple = AppleContacts::new(access, on);
                    let steps = [
                        apple.launch(),
                        apple.ask(),
                        apple.opened(count),
                        apple.access_is(access),
                        apple.activated(access, Instant::now()),
                        apple.read_done(apple.turn(), Some(count)),
                        apple.ask(),
                    ];
                    assert!(
                        !steps.contains(&Step::AskAccess),
                        "{access:?} on {on} count {count}: {steps:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn launch_reads_when_allowed_and_forgets_what_was_kept_when_not() {
        let mut allowed = AppleContacts::new(Access::Authorized, true);
        assert_eq!(allowed.launch(), Step::Open);
        assert_eq!(allowed.ask(), Step::Nothing, "opened once");
        assert_eq!(allowed.opened(40), Step::Read);
        assert_eq!(allowed.kept, Some(40));
        for access in [Access::NotDetermined, Access::Denied, Access::Restricted] {
            assert_eq!(AppleContacts::new(access, true).opened(3), Step::Clear);
            assert_eq!(AppleContacts::new(access, true).opened(0), Step::Nothing);
        }
    }

    #[test]
    fn a_reason_to_read_during_a_read_makes_exactly_one_more() {
        let mut apple = ready(Access::Authorized, true);
        assert_eq!(apple.ask(), Step::Read);
        assert_eq!(apple.ask(), Step::Nothing);
        assert_eq!(apple.ask(), Step::Nothing);
        assert_eq!(apple.read_done(apple.turn(), Some(3)), Step::Read);
        assert_eq!(apple.read_done(apple.turn(), Some(3)), Step::Nothing);
        assert_eq!(apple.ask(), Step::Read);
    }

    #[test]
    fn turning_it_off_forgets_and_a_read_underway_keeps_nothing() {
        let mut apple = ready(Access::Authorized, true);
        apple.kept = Some(12);
        assert_eq!(apple.ask(), Step::Read);
        let began = apple.turn();
        assert_eq!(apple.set_on(false), Step::Clear);
        assert!(!AppleContacts::current(&apple.turn_handle(), began));
        assert_eq!(apple.kept, None);
        assert_eq!(apple.ask(), Step::Nothing);
        assert_eq!(apple.read_done(began, Some(12)), Step::Clear);
        assert_eq!(apple.set_on(true), Step::Read);
    }

    #[test]
    fn clear_and_the_last_sign_out_forget_and_turn_it_off() {
        let mut apple = ready(Access::Authorized, true);
        apple.kept = Some(5);
        assert_eq!(apple.reset(), Step::Clear);
        assert!(!apple.on);
        assert_eq!(apple.ask(), Step::Nothing);
    }

    #[test]
    fn access_going_forgets_and_coming_back_reads() {
        for gone in [Access::NotDetermined, Access::Denied, Access::Restricted] {
            let mut apple = ready(Access::Authorized, true);
            apple.kept = Some(4);
            assert_eq!(apple.access_is(gone), Step::Clear, "{gone:?}");
            assert_eq!(apple.kept, None);
            assert_eq!(apple.ask(), Step::Nothing);
            assert_eq!(apple.access_is(Access::Authorized), Step::Read);
        }
        let mut apple = ready(Access::Authorized, true);
        assert_eq!(apple.activated(Access::Denied, Instant::now()), Step::Clear);
    }

    #[test]
    fn coming_to_the_front_reads_at_most_every_fifteen_minutes() {
        let mut apple = ready(Access::Authorized, true);
        let now = Instant::now();
        assert_eq!(apple.activated(Access::Authorized, now), Step::Read);
        apple.read_done(apple.turn(), Some(3));
        assert_eq!(apple.activated(Access::Authorized, now), Step::Nothing);
        let much_later = Instant::now() + ACTIVATION_READ;
        assert_eq!(apple.activated(Access::Authorized, much_later), Step::Read);
    }

    #[test]
    fn a_failed_read_says_so_with_try_again_until_one_works() {
        let mut apple = ready(Access::Authorized, true);
        apple.ask();
        apple.read_done(apple.turn(), None);
        let row = apple.row();
        assert_eq!(
            (row.detail.as_str(), row.problem, row.fix),
            ("Your contacts could not be read.", true, Fix::Retry)
        );
        assert_eq!(apple.retry(), Step::Read);
        apple.read_done(apple.turn(), Some(1204));
        let row = apple.row();
        assert_eq!(
            (row.detail.as_str(), row.problem),
            ("1,204 contacts with an email address.", false)
        );
    }

    #[test]
    fn every_line_is_a_full_sentence_without_dashes() {
        let lines = [RESTRICTED, DENIED, NOT_ASKED, WAITING, NOT_READ, READING]
            .map(|key| crate::i18n::lookup(key, None));
        for line in lines.iter().chain([&about()]) {
            assert!(line.ends_with('.'), "{line}");
            assert!(!line.contains('\u{2014}'), "{line}");
        }
        assert_eq!(
            count_words(0),
            "No contacts with an email address on this Mac."
        );
        assert_eq!(count_words(1), "1 contact with an email address.");
        assert_eq!(
            count_words(50_000),
            "50,000 contacts with an email address."
        );
    }

    #[test]
    fn the_account_pictures_are_read_again_only_when_the_own_card_changed() {
        use nimbra_core::system_contacts::Email;
        let card = |id: &str, is_me: bool, thumbnail: Option<Vec<u8>>| SystemContact {
            identifier: id.into(),
            emails: vec![Email {
                address: format!("{id}@example.com"),
                label: String::new(),
            }],
            thumbnail,
            is_me,
            ..SystemContact::default()
        };
        let mut apple = ready(Access::Authorized, true);
        assert!(apple.me_is(me_print(&[
            card("ana", true, None),
            card("ben", false, None)
        ])));
        assert!(!apple.me_is(me_print(&[
            card("ana", true, None),
            card("ben", false, Some(vec![1]))
        ])));
        assert!(apple.me_is(me_print(&[card("ana", true, Some(vec![2]))])));
        assert_eq!(me_print(&[card("ben", false, None)]), None);
    }

    #[test]
    fn the_last_switch_set_is_saved_whichever_save_runs_last() {
        let folder =
            std::env::temp_dir().join(format!("nimbra-apple-switch-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("apple-contacts.json");
        remember_on(true);
        remember_on(false);
        save_to(&path);
        save_to(&path);
        let saved: Prefs = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved, Prefs { on: false });
        std::fs::remove_dir_all(folder).unwrap();
    }
}

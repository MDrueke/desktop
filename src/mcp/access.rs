//! What assistants may do: whether they're on at all, each account's level, the assistants
//! the user allowed, and the log of everything they did.
//!
//! The switch is a plain file (`assistants.json`), so a launch with assistants off never
//! opens anything more. The rest is in an encrypted store of its own (`mcp`), whose key is in
//! the system's keychain. On macOS the Keychain gives it to Nimbra only: another program
//! running as the user can flip the switch, but can't raise a level, allow itself or
//! rewrite the log. On Windows (Credential Manager) and Linux (the Secret Service) any
//! program running as the user can read that key, so there the store keeps assistants'
//! settings and log out of other users' reach and off the disk in the clear, not out of
//! reach of the user's own programs (which SECURITY.md leaves out of scope). Off (no level)
//! is the default for every account.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock};

use nimbra_core::store::Store;
use serde::{Deserialize, Serialize};

/// What an assistant may do in one account. Each level includes the ones before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    #[default]
    Off,
    /// Search, list and read mail and attachments.
    Read,
    /// Also archive, trash, star and mark threads read or unread (each can be undone).
    Triage,
    /// Also write, change and delete its own drafts.
    Drafts,
    /// Also send a draft, after the user says yes in Nimbra.
    Send,
}

/// The encrypted record.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Access {
    /// By account id. Missing: `Off`.
    #[serde(default)]
    pub levels: BTreeMap<String, Level>,
    /// Assistants the user answered for, by name.
    #[serde(default)]
    pub clients: Vec<Client>,
    /// The drafts assistants wrote: each may change, delete or send only its own.
    #[serde(default)]
    pub drafts: Vec<OwnDraft>,
    /// Files on this computer assistants may attach to their drafts (`local`).
    #[serde(default)]
    pub files: super::local::Files,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnDraft {
    pub client: String,
    pub account: String,
    pub id: String,
    /// The ids it had before, oldest first: on some servers each save gives it a new one,
    /// and what the assistant and its views know it by may be any of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub was: Vec<String>,
}

/// The most drafts remembered (the oldest are forgotten).
const MOST_DRAFTS: usize = 500;
/// The most former ids remembered of a draft: its first, and the latest.
const MOST_FORMER_IDS: usize = 200;

impl Access {
    pub fn level(&self, account: &str) -> Level {
        self.levels.get(account).copied().unwrap_or_default()
    }

    /// The highest level of any account: which tools are offered at all.
    pub fn highest(&self) -> Level {
        self.levels.values().copied().max().unwrap_or_default()
    }

    /// The id now of the draft of `account` that `client` wrote and knows as `id`, its id
    /// now or one it had. `None`: `client` wrote no such draft.
    pub fn own_draft(&self, client: &str, account: &str, id: &str) -> Option<&str> {
        let own = || {
            self.drafts
                .iter()
                .filter(|d| d.client == client && d.account == account)
        };
        own()
            .find(|d| d.id == id)
            .or_else(|| own().find(|d| d.was.iter().any(|was| was == id)))
            .map(|d| d.id.as_str())
    }

    /// Remembers that `client` wrote a draft (replacing the id it had, if it changed).
    pub fn remember_draft(&mut self, client: &str, account: &str, id: &str, was: Option<&str>) {
        let mut former = Vec::new();
        self.drafts.retain(|d| {
            if d.account != account {
                return true;
            }
            if was.is_some_and(|was| d.id == was) {
                former = d.was.clone();
                if d.id != id {
                    former.push(d.id.clone());
                }
                return false;
            }
            d.id != id
        });
        if former.len() > MOST_FORMER_IDS {
            former.drain(1..=former.len() - MOST_FORMER_IDS);
        }
        self.drafts.push(OwnDraft {
            client: client.into(),
            account: account.into(),
            id: id.into(),
            was: former,
        });
        let over = self.drafts.len().saturating_sub(MOST_DRAFTS);
        self.drafts.drain(..over);
    }

    pub fn forget_draft(&mut self, account: &str, id: &str) {
        self.drafts
            .retain(|d| !(d.account == account && d.id == id));
    }

    /// Whether the user allowed this assistant: `None` when they haven't been asked.
    pub fn allowed(&self, client: &str) -> Option<bool> {
        self.clients
            .iter()
            .find(|c| c.name == client)
            .map(|c| c.allowed)
    }

    /// Forgets the user's answer for this assistant: they are asked again when it next
    /// connects.
    pub fn forget_client(&mut self, client: &Client) {
        self.clients.retain(|c| c.name != client.name);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Client {
    /// The app that started the helper, as Nimbra could tell it ("Claude", "Cursor").
    pub name: String,
    pub allowed: bool,
    /// When the user answered, and when it last connected (ms since 1970).
    pub answered_ms: i64,
    #[serde(default)]
    pub seen_ms: i64,
}

/// One thing an assistant did or tried. Never a message's text or anything secret.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub at_ms: i64,
    pub client: String,
    pub tool: String,
    /// The account's address, when the call named one.
    #[serde(default)]
    pub account: String,
    /// What it touched: thread, message or draft ids, a search's query, a send's recipients.
    #[serde(default)]
    pub detail: String,
    pub outcome: Outcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Done,
    /// Above the account's level, or the user said no.
    Refused,
    Failed,
}

/// The newest entries kept.
#[cfg(not(test))]
const MOST_ENTRIES: usize = 2000;
const RECORD: &str = "access";
const LOG: &str = "log";

/// The switch's file.
#[derive(Default, Serialize, Deserialize)]
struct Switch {
    #[serde(default)]
    on: bool,
}

const SWITCH_FILE: &str = "assistants.json";

/// Tests turn assistants on without the file.
#[cfg(test)]
pub static TEST_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether assistants are turned on. Reads a small file: fine on any thread.
#[cfg(test)]
pub fn turned_on() -> bool {
    TEST_ON.load(std::sync::atomic::Ordering::SeqCst)
}

/// Whether assistants are turned on. Reads a small file: fine on any thread.
#[cfg(not(test))]
pub fn turned_on() -> bool {
    crate::folders::data_file(SWITCH_FILE)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<Switch>(&bytes).ok())
        .is_some_and(|switch| switch.on)
}

/// Turns assistants on or off (written atomically).
pub fn set_turned_on(on: bool) -> std::io::Result<()> {
    let path = crate::folders::data_file(SWITCH_FILE)
        .ok_or_else(|| std::io::Error::other("no data folder"))?;
    crate::folders::write_whole(&path, &serde_json::to_vec(&Switch { on })?)
}

/// The record as last read or changed, shared by the server's thread and the app's.
fn current() -> &'static RwLock<Option<Access>> {
    static CURRENT: RwLock<Option<Access>> = RwLock::new(None);
    &CURRENT
}

/// The store, opened once. Blocking (the keychain may ask): never on the main thread.
fn store() -> anyhow::Result<Arc<Store>> {
    static STORE: OnceLock<Arc<Store>> = OnceLock::new();
    static OPENING: Mutex<()> = Mutex::new(());
    if let Some(store) = STORE.get() {
        return Ok(store.clone());
    }
    let _opening = OPENING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(store) = STORE.get() {
        return Ok(store.clone());
    }
    let store = Arc::new(Store::open_shared("mcp")?);
    Ok(STORE.get_or_init(|| store).clone())
}

/// The record. Blocking the first time (opens the store).
pub fn load() -> anyhow::Result<Access> {
    if let Some(access) = current()
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    {
        return Ok(access);
    }
    let access: Access = store()?.load(RECORD).unwrap_or_default();
    *current().write().unwrap_or_else(PoisonError::into_inner) = Some(access.clone());
    Ok(access)
}

/// The record as last read, without blocking: `None` before it was.
pub fn loaded() -> Option<Access> {
    current()
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Tests change the record in memory only.
#[cfg(test)]
pub fn change(edit: impl FnOnce(&mut Access)) -> anyhow::Result<Access> {
    let mut current = current().write().unwrap_or_else(PoisonError::into_inner);
    let access = current.get_or_insert_with(Access::default);
    edit(access);
    Ok(access.clone())
}

/// Changes the record and saves it. Blocking (the store).
#[cfg(not(test))]
pub fn change(edit: impl FnOnce(&mut Access)) -> anyhow::Result<Access> {
    let store = store()?;
    let access = store.update(RECORD, edit)?;
    *current().write().unwrap_or_else(PoisonError::into_inner) = Some(access.clone());
    Ok(access)
}

/// Tests' log (they never open the keychain).
#[cfg(test)]
pub static TEST_LOG: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

#[cfg(test)]
pub fn log(entry: Entry) {
    TEST_LOG
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(entry);
}

/// Tests set the record without the store.
#[cfg(test)]
pub fn set_loaded(access: Access) {
    *current().write().unwrap_or_else(PoisonError::into_inner) = Some(access);
}

/// Adds to the log. Blocking (the store); a failure is only printed.
#[cfg(not(test))]
pub fn log(entry: Entry) {
    let saved = store().and_then(|store| {
        store.update(LOG, |entries: &mut Vec<Entry>| {
            entries.push(entry);
            let over = entries.len().saturating_sub(MOST_ENTRIES);
            entries.drain(..over);
        })
    });
    if let Err(error) = saved {
        eprintln!("nimbra: assistants' log: {error:#}");
    }
}

/// Empties the log (Settings › Assistants MCP › Activity). Blocking (the store).
#[cfg(not(test))]
pub fn clear_log() -> anyhow::Result<()> {
    store()?.save(LOG, &Vec::<Entry>::new())
}

#[cfg(test)]
pub fn clear_log() -> anyhow::Result<()> {
    TEST_LOG
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
    Ok(())
}

/// The log, oldest first. Blocking (the store).
pub fn entries() -> Vec<Entry> {
    store()
        .ok()
        .and_then(|store| store.load(LOG))
        .unwrap_or_default()
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_account_starts_off() {
        let access = Access::default();
        assert_eq!(access.level(""), Level::Off);
        assert_eq!(access.highest(), Level::Off);
    }

    #[test]
    fn levels_include_the_ones_below() {
        assert!(Level::Send > Level::Drafts && Level::Drafts > Level::Triage);
        assert!(Level::Triage > Level::Read);
        let mut access = Access::default();
        access.levels.insert("a1".into(), Level::Read);
        access.levels.insert("".into(), Level::Drafts);
        assert_eq!(access.highest(), Level::Drafts);
        assert_eq!(access.level("other"), Level::Off);
    }

    #[test]
    fn a_draft_is_known_by_the_ids_it_had() {
        let mut access = Access::default();
        access.remember_draft("Claude", "a", "1", None);
        access.remember_draft("Claude", "a", "2", Some("1"));
        access.remember_draft("Claude", "a", "2", Some("2"));
        access.remember_draft("Claude", "a", "3", Some("2"));
        for id in ["1", "2", "3"] {
            assert_eq!(access.own_draft("Claude", "a", id), Some("3"));
            assert_eq!(access.own_draft("Cursor", "a", id), None);
            assert_eq!(access.own_draft("Claude", "b", id), None);
        }
        // An id the server gives again is the new draft's.
        access.remember_draft("Claude", "a", "1", None);
        assert_eq!(access.own_draft("Claude", "a", "1"), Some("1"));
        for id in 4..500 {
            let was = (id - 1).to_string();
            access.remember_draft("Claude", "a", &id.to_string(), Some(&was));
        }
        assert_eq!(access.own_draft("Claude", "a", "498"), Some("499"));
        assert_eq!(access.drafts.last().unwrap().was.len(), MOST_FORMER_IDS);
        assert_eq!(access.drafts.last().unwrap().was[0], "1");
        access.forget_draft("a", "499");
        assert_eq!(access.own_draft("Claude", "a", "3"), None);
    }

    #[test]
    fn an_assistant_forgotten_is_asked_about_again() {
        let client = |name: &str| Client {
            name: name.into(),
            allowed: true,
            answered_ms: 1,
            seen_ms: 0,
        };
        let mut access = Access {
            clients: vec![client("claude-code"), client("cursor-vscode")],
            ..Access::default()
        };
        access.forget_client(&client("claude-code"));
        assert_eq!(access.allowed("claude-code"), None);
        assert_eq!(access.allowed("cursor-vscode"), Some(true));
    }

    #[test]
    fn an_assistant_not_asked_about_is_neither_allowed_nor_refused() {
        let mut access = Access::default();
        access.clients.push(Client {
            name: "Claude".into(),
            allowed: false,
            answered_ms: 1,
            seen_ms: 0,
        });
        assert_eq!(access.allowed("Claude"), Some(false));
        assert_eq!(access.allowed("Cursor"), None);
    }
}

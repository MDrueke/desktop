//! Notes: one private note on a conversation, as a reminder to oneself. Kept only on this
//! computer, encrypted in an app-wide store of its own (`Store::open_shared`), by account
//! and thread: never sent to the mail server. Shown at the top of the conversation and
//! under its row's preview (Settings › Appearance › Notes), written in the reader, and
//! read, written and searched by assistants (`mcp`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use gpui::Hsla;
use serde::{Deserialize, Serialize};

use crate::store::Store;

/// The record the notes are kept under.
const RECORD: &str = "notes";
/// The longest note kept, in characters.
pub const MOST_CHARS: usize = 2000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub text: String,
    /// The conversation's subject when the note was written, to list the notes by.
    pub subject: String,
    pub at_ms: i64,
}

/// Every note: by account id, then by thread id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Notes(HashMap<String, HashMap<String, Note>>);

impl Notes {
    /// Whether there is no note at all: a long list then asks about none of its rows.
    pub fn is_empty(&self) -> bool {
        self.0.values().all(HashMap::is_empty)
    }

    pub fn get(&self, account: &str, thread: &str) -> Option<&Note> {
        self.0.get(account)?.get(thread)
    }

    /// Writes the note on `thread`, or removes it when `text` is blank. Whether it changed.
    pub fn set(
        &mut self,
        account: &str,
        thread: &str,
        text: &str,
        subject: &str,
        at_ms: i64,
    ) -> bool {
        let text: String = text.trim().chars().take(MOST_CHARS).collect();
        if text.is_empty() {
            let Some(threads) = self.0.get_mut(account) else {
                return false;
            };
            let removed = threads.remove(thread).is_some();
            if threads.is_empty() {
                self.0.remove(account);
            }
            return removed;
        }
        let threads = self.0.entry(account.to_string()).or_default();
        if threads.get(thread).is_some_and(|n| n.text == text) {
            return false;
        }
        let subject = subject.to_string();
        threads.insert(
            thread.to_string(),
            Note {
                text,
                subject,
                at_ms,
            },
        );
        true
    }

    /// The notes for a backup, by their accounts' addresses (`accounts`: id and address): an
    /// account has another id on another computer. Only the notes' own words go in, not the
    /// conversations' subjects, as no mail goes in that file.
    pub fn for_backup<'a>(&self, accounts: impl Iterator<Item = (&'a str, &'a str)>) -> Notes {
        let mut by_address = Notes::default();
        for (id, address) in accounts {
            let Some(threads) = self.0.get(id) else {
                continue;
            };
            let bare = |note: &Note| Note {
                subject: String::new(),
                ..note.clone()
            };
            let threads = threads.iter().map(|(thread, n)| (thread.clone(), bare(n)));
            by_address
                .0
                .insert(address.trim().to_lowercase(), threads.collect());
        }
        by_address
    }

    /// A backup's notes (`for_backup`) by the ids `accounts` have here. Those of an account
    /// that is not here are left out, and each note is no longer than one written here.
    pub fn by_ids<'a>(self, accounts: impl Iterator<Item = (&'a str, &'a str)>) -> Notes {
        let mut from = self.0;
        let mut here = Notes::default();
        for (id, address) in accounts {
            for (thread, note) in from
                .remove(&address.trim().to_lowercase())
                .unwrap_or_default()
            {
                here.set(id, &thread, &note.text, &note.subject, note.at_ms);
            }
        }
        here
    }

    /// Adds `from`'s notes (a backup's): on a conversation with a note in both, the newer
    /// one stays. Whether any changed.
    pub fn merge(&mut self, from: Notes) -> bool {
        let mut changed = false;
        for (account, threads) in from.0 {
            let here = self.0.entry(account).or_default();
            for (thread, note) in threads {
                if here.get(&thread).is_none_or(|was| was.at_ms < note.at_ms) {
                    here.insert(thread, note);
                    changed = true;
                }
            }
        }
        self.0.retain(|_, threads| !threads.is_empty());
        changed
    }

    /// Moves the account's notes on conversations that have another id `now`
    /// (`Provider::threads_now`) to it. Of two that meet on one, both texts are kept, the
    /// newer first. Whether any moved.
    fn moved(&mut self, account: &str, now: &HashMap<String, String>) -> bool {
        let Some(threads) = self.0.get_mut(account) else {
            return false;
        };
        let mut moving: Vec<(String, Note)> = Vec::new();
        for id in threads.keys().cloned().collect::<Vec<_>>() {
            let to = match crate::mail::message_row(&id) {
                Some((thread, message)) => now
                    .get(thread)
                    .map(|to| crate::mail::message_row_id(to, message)),
                None => now.get(&id).cloned(),
            };
            if let Some(to) = to
                && let Some(note) = threads.remove(&id)
            {
                moving.push((to, note));
            }
        }
        // The same whichever order the notes come in.
        moving.sort_by(|a, b| (&a.0, a.1.at_ms, &a.1.text).cmp(&(&b.0, b.1.at_ms, &b.1.text)));
        let changed = !moving.is_empty();
        for (to, mut note) in moving {
            if let Some(there) = threads.remove(&to) {
                let (mut newer, older) = if there.at_ms > note.at_ms {
                    (there, note)
                } else {
                    (note, there)
                };
                if newer.text != older.text {
                    newer.text = format!("{}\n\n{}", newer.text, older.text);
                }
                note = newer;
            }
            threads.insert(to, note);
        }
        changed
    }

    /// The account's notes whose text or subject has every word of `query` (any case),
    /// newest first. All of them for a blank query.
    pub fn search(&self, account: &str, query: &str) -> Vec<(String, Note)> {
        let mut found: Vec<(String, Note)> = self
            .0
            .get(account)
            .into_iter()
            .flatten()
            .filter(|(_, note)| has_words(&format!("{} {}", note.text, note.subject), query))
            .map(|(thread, note)| (thread.clone(), note.clone()))
            .collect();
        found.sort_by(|a, b| b.1.at_ms.cmp(&a.1.at_ms).then_with(|| a.0.cmp(&b.0)));
        found
    }
}

/// A note on one line, as a list row and a search result show it: its lines run on, a dot
/// between them so a list's items stay apart, blank ones left out.
pub fn one_line(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines.join(" · ")
}

/// The links in a note, in order, with where each goes: found as in plain-text email
/// (`rich::from_text`): web and email addresses, and bare domains with a common ending.
pub fn links(text: &str) -> Vec<(std::ops::Range<usize>, String)> {
    nimbra_core::rich::from_text(vec![text.to_string()])
        .into_iter()
        .flat_map(|block| block.spans)
        .filter_map(|span| Some((span.range, span.link?)))
        .collect()
}

/// Whether `text` has every word of `words`, in any case.
pub fn has_words(text: &str, words: &str) -> bool {
    let text = text.to_lowercase();
    words
        .split_whitespace()
        .all(|word| text.contains(&word.to_lowercase()))
}

struct Kept {
    store: Option<Arc<Store>>,
    notes: Notes,
}

/// None until read from the store (`load`).
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn kept<T>(f: impl FnOnce(&mut Option<Kept>) -> T) -> T {
    f(&mut KEPT.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Reads the notes from their store, once. Blocking (the keychain): off the main thread.
/// Test copies and screenshots keep theirs in memory only.
pub fn load() {
    if kept(|k| k.is_some()) {
        return;
    }
    let store = (crate::window_frame::kept() && !cfg!(test))
        .then(|| Store::open_shared(RECORD).ok().map(Arc::new))
        .flatten();
    let notes = store
        .as_ref()
        .and_then(|s| s.load::<Notes>(RECORD))
        .unwrap_or_default();
    kept(|k| {
        k.get_or_insert(Kept { store, notes });
    });
    crate::integration::post(crate::integration::Event::Notes);
}

/// Every note, to look up many at once; None before they are read.
pub fn read<T>(f: impl FnOnce(&Notes) -> T) -> Option<T> {
    kept(|k| k.as_ref().map(|k| f(&k.notes)))
}

/// The colour notes have out of the box: the yellow of the labels' colours.
pub const YELLOW: u32 = 0xfad165;

/// A note's background and edge in the theme, from its colour (Settings › Appearance ›
/// Notes; None for yellow): light enough that its text reads as any other.
pub fn colors(t: &crate::theme::Theme, color: Option<u32>) -> (Hsla, Hsla) {
    let base = Hsla::from(gpui::rgb(color.unwrap_or(YELLOW)));
    let (fill, edge) = if t.dark { (0.16, 0.32) } else { (0.3, 0.6) };
    (base.opacity(fill), base.opacity(edge))
}

/// The note on a conversation; None before the notes are read.
pub fn get(account: &str, thread: &str) -> Option<Note> {
    kept(|k| k.as_ref()?.notes.get(account, thread).cloned())
}

/// Writes (or, blank, removes) the note on a conversation and keeps it; every window
/// shows it. Whether it changed: never before the notes are read.
pub fn set(account: &str, thread: &str, text: &str, subject: &str) -> bool {
    let at_ms = crate::when::now_ms();
    change(|notes| notes.set(account, thread, text, subject, at_ms))
}

/// Moves the notes on conversations of `account` that `client` knows by another id now to
/// it, so they stay on their rows (Gmail over IMAP: conversations grouped again by Gmail's
/// own number). After each look at the account; not the network, but off the main thread,
/// as the client may be busy. Whether any moved.
pub fn follow(client: &crate::mail::Client, account: &str) -> bool {
    let ids: Vec<String> = read(|notes| {
        let threads = notes.0.get(account).into_iter().flat_map(HashMap::keys);
        threads
            .map(|id| crate::mail::thread_of_row(id).to_string())
            .collect()
    })
    .unwrap_or_default();
    if ids.is_empty() {
        return false;
    }
    let now = client.threads_now(&ids);
    !now.is_empty() && change(|notes| notes.moved(account, &now))
}

/// A backup's notes, added to these (`Notes::merge`).
pub fn restore(from: Notes) {
    change(|notes| notes.merge(from));
}

/// Changes the notes with `f` and, if it did, keeps them and shows them in every window.
fn change(f: impl FnOnce(&mut Notes) -> bool) -> bool {
    let changed = kept(|k| {
        let k = k.as_mut()?;
        f(&mut k.notes).then(|| (k.store.clone(), k.notes.clone()))
    });
    let Some((store, notes)) = changed else {
        return false;
    };
    if let Some(store) = store {
        store.save_soon(RECORD, notes);
    }
    crate::integration::post(crate::integration::Event::Notes);
    true
}

/// The account's notes matching `query` (`Notes::search`).
pub fn search(account: &str, query: &str) -> Vec<(String, Note)> {
    kept(|k| {
        k.as_ref()
            .map(|k| k.notes.search(account, query))
            .unwrap_or_default()
    })
}

/// The search word for conversations with a note.
pub const HAS_NOTE: &str = "has:note";

/// What a search asks of the notes: `has:note` alone or with words (only conversations
/// with a note, whose note or subject has the words), plain words (also conversations whose
/// note has them, besides what the server finds), or nothing (a search with other search
/// words, which notes can't answer). `in:` words don't count: a note is in no folder.
#[derive(Debug, PartialEq)]
pub enum Asks {
    Only(String),
    Also(String),
    /// The Reply later pile (`reply_later::SEARCH`), which no note or server answers.
    Later,
    Nothing,
}

impl Asks {
    pub fn of(query: &str) -> Asks {
        if query == crate::reply_later::SEARCH {
            return Asks::Later;
        }
        let mut only = false;
        let mut words = Vec::new();
        for word in query.split_whitespace() {
            if word.eq_ignore_ascii_case(HAS_NOTE) {
                only = true;
            } else if !word.to_ascii_lowercase().starts_with("in:") {
                words.push(word);
            }
        }
        let other = |w: &&str| w.contains(':') || w.starts_with(['-', '"', '(']);
        let plain = words.iter().filter(|w| !other(w)).copied();
        let plain = plain.collect::<Vec<_>>().join(" ");
        if only {
            Asks::Only(plain)
        } else if plain.is_empty() || words.iter().any(other) {
            Asks::Nothing
        } else {
            Asks::Also(plain)
        }
    }

    /// The words of the search the notes are searched for.
    pub fn words(&self) -> Option<&str> {
        match self {
            Asks::Only(words) | Asks::Also(words) => Some(words),
            Asks::Later | Asks::Nothing => None,
        }
    }

    /// Whether only what is kept on this computer answers it: the server is not asked.
    pub fn alone(&self) -> bool {
        matches!(self, Asks::Only(_) | Asks::Later)
    }
}

/// The conversations of `account` a search finds by their notes (`Asks`), newest note
/// first. Blocking: reads them from the account.
pub fn found(
    client: &crate::mail::Client,
    account: &str,
    asks: &Asks,
) -> Vec<crate::mail::Summary> {
    let Some(words) = asks.words() else {
        return Vec::new();
    };
    follow(client, account);
    let ids: Vec<String> = search(account, words)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    if ids.is_empty() {
        return Vec::new();
    }
    client
        .summaries(&ids, false)
        .map(|found| found.into_iter().flatten().collect())
        .unwrap_or_default()
}

/// What answers a search alone (`Asks::alone`), the server not asked for more. Blocking, as
/// `found`.
pub fn found_alone(
    client: &crate::mail::Client,
    account: &str,
    asks: &Asks,
) -> anyhow::Result<Vec<crate::mail::Summary>> {
    match asks {
        Asks::Later => crate::reply_later::found(client, account),
        _ => Ok(found(client, account, asks)),
    }
}

/// A search's results with those found by notes (`found`) among them, newest first.
pub fn add_found(threads: &mut Vec<crate::mail::Summary>, found: Vec<crate::mail::Summary>) {
    if found.is_empty() {
        return;
    }
    for summary in found {
        if !threads.iter().any(|t| t.id == summary.id) {
            threads.push(summary);
        }
    }
    threads.sort_by_key(|t| std::cmp::Reverse(t.timestamp_ms));
}

/// Lets go of a removed account's notes.
pub fn forget_account(account: &str) {
    let changed = kept(|k| {
        let k = k.as_mut()?;
        k.notes.0.remove(account)?;
        Some((k.store.clone()?, k.notes.clone()))
    });
    if let Some((store, notes)) = changed {
        store.save_soon(RECORD, notes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notes_links_are_found_as_in_mail() {
        let text = "See https://x.example/a, www.fedex.com/track, acme.com/order or mail \
                    (sam@acme.com). Not report.pdf, v0.1.82 or @handle.";
        let links: Vec<(&str, String)> = links(text)
            .into_iter()
            .map(|(range, link)| (&text[range], link))
            .collect();
        assert_eq!(
            links,
            [
                ("https://x.example/a", "https://x.example/a".to_string()),
                (
                    "www.fedex.com/track",
                    "https://www.fedex.com/track".to_string()
                ),
                ("acme.com/order", "https://acme.com/order".to_string()),
                ("sam@acme.com", "mailto:sam@acme.com".to_string()),
            ]
        );
    }

    #[test]
    fn a_note_on_one_line_runs_its_lines_on() {
        assert_eq!(
            one_line("A test.\nA checklist:\n\n1. Task 1\n"),
            "A test. · A checklist: · 1. Task 1"
        );
    }

    #[test]
    fn a_search_asks_the_notes_for_its_plain_words() {
        assert_eq!(Asks::of("has:note"), Asks::Only(String::new()));
        assert_eq!(
            Asks::of("Airport HAS:NOTE in:anywhere"),
            Asks::Only("Airport".into())
        );
        assert_eq!(
            Asks::of("airport in:anywhere"),
            Asks::Also("airport".into())
        );
        // Words a note can't answer: the server's alone.
        assert_eq!(Asks::of("from:ana airport"), Asks::Nothing);
        assert_eq!(Asks::of("-airport"), Asks::Nothing);
        assert_eq!(Asks::of("in:inbox"), Asks::Nothing);
        assert_eq!(Asks::of("has:note from:ana"), Asks::Only(String::new()));
    }

    #[test]
    fn a_backups_notes_are_added_and_the_newer_of_two_stays() {
        let mut here = Notes::default();
        here.set("a", "t1", "kept: newer here", "", 5);
        here.set("a", "t2", "older here", "", 1);
        let mut file = Notes::default();
        file.set("a", "t1", "older in the file", "", 2);
        file.set("a", "t2", "newer in the file", "", 3);
        file.set("b", "t3", "only in the file", "", 4);
        assert!(here.merge(file.clone()));
        assert_eq!(here.get("a", "t1").unwrap().text, "kept: newer here");
        assert_eq!(here.get("a", "t2").unwrap().text, "newer in the file");
        assert_eq!(here.get("b", "t3").unwrap().text, "only in the file");
        assert!(!here.merge(file), "nothing new the second time");
    }

    #[test]
    fn a_backups_notes_follow_their_address_to_another_computer() {
        let mut here = Notes::default();
        here.set("id-1", "t1", "Call back", "A subject", 5);
        here.set("gone", "t2", "Of an account not here", "", 5);
        let file = here.for_backup([("id-1", "Ana@Example.com")].into_iter());
        let written = serde_json::to_string(&file).unwrap();
        assert!(written.contains("Call back"));
        assert!(!written.contains("A subject"), "no mail in the file");
        assert!(!written.contains("not here"));

        // There the account has another id, and another account is there too.
        let accounts = [("x", "bo@example.com"), ("y", "ana@example.com ")];
        let there = file.clone().by_ids(accounts.into_iter());
        assert_eq!(there.get("y", "t1").unwrap().text, "Call back");
        assert_eq!(there.get("y", "t1").unwrap().at_ms, 5);
        assert!(there.0.len() == 1);
        // Imported where it was made, nothing changes: the subject is still known.
        let again = file.by_ids([("id-1", "ana@example.com")].into_iter());
        assert!(!here.merge(again));
        assert_eq!(here.get("id-1", "t1").unwrap().subject, "A subject");

        // A file made by hand can't bring one longer than a note is.
        let long = "x".repeat(MOST_CHARS + 10);
        let note = Note {
            text: long,
            subject: String::new(),
            at_ms: 1,
        };
        let threads = HashMap::from([("t1".to_string(), note)]);
        let file = Notes(HashMap::from([("ana@example.com".to_string(), threads)]));
        let there = file.by_ids([("y", "ana@example.com")].into_iter());
        assert_eq!(there.get("y", "t1").unwrap().text.len(), MOST_CHARS);
    }

    #[test]
    fn a_note_is_one_per_conversation_and_blank_removes_it() {
        let mut notes = Notes::default();
        assert!(notes.set("a1", "t1", "  Call back Friday ", "Quote", 1));
        assert_eq!(notes.get("a1", "t1").unwrap().text, "Call back Friday");
        assert!(!notes.set("a1", "t1", "Call back Friday", "Quote", 2));
        assert!(notes.set("a1", "t1", "Call back Monday", "Quote", 3));
        assert_eq!(notes.get("a1", "t1").unwrap().at_ms, 3);
        assert!(notes.get("a2", "t1").is_none());
        assert!(notes.set("a1", "t1", "   ", "Quote", 4));
        assert_eq!(notes, Notes::default());
        assert!(!notes.set("a1", "t1", "", "Quote", 5));
    }

    #[test]
    fn notes_move_with_conversations_that_have_another_id() {
        let mut notes = Notes::default();
        notes.set("a1", "t1", "Older", "Quote", 1);
        notes.set("a1", "t2", "Newer", "Quote", 2);
        notes.set("a1", "t3", "Stays", "Roof", 3);
        notes.set("a2", "t1", "Another account's", "Quote", 4);
        let now: HashMap<String, String> = [("t1", "g9"), ("t2", "g9")]
            .map(|(was, now)| (was.to_string(), now.to_string()))
            .into();
        assert!(notes.moved("a1", &now));
        assert_eq!(notes.get("a1", "g9").unwrap().text, "Newer\n\nOlder");
        assert!(notes.get("a1", "t1").is_none() && notes.get("a1", "t2").is_none());
        assert_eq!(notes.get("a1", "t3").unwrap().text, "Stays");
        assert_eq!(notes.get("a2", "t1").unwrap().text, "Another account's");
        assert!(!notes.moved("a1", &now), "once");
    }

    #[test]
    fn a_long_note_is_cut() {
        let mut notes = Notes::default();
        notes.set("a1", "t1", &"x".repeat(MOST_CHARS + 10), "", 1);
        assert_eq!(
            notes.get("a1", "t1").unwrap().text.chars().count(),
            MOST_CHARS
        );
    }

    #[test]
    fn search_finds_every_word_in_the_note_or_subject_newest_first() {
        let mut notes = Notes::default();
        notes.set("a1", "t1", "Pay the deposit", "Barn door", 1);
        notes.set("a1", "t2", "Ask about the deposit", "Roof repair", 2);
        notes.set("a2", "t3", "Deposit", "Other account", 3);
        let ids = |q: &str| -> Vec<String> {
            notes.search("a1", q).into_iter().map(|(t, _)| t).collect()
        };
        assert_eq!(ids("deposit"), ["t2", "t1"]);
        assert_eq!(ids("DEPOSIT barn"), ["t1"]);
        assert_eq!(ids(""), ["t2", "t1"]);
        assert!(ids("invoice").is_empty());
    }
}

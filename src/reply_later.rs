//! Reply later: the conversations the user put aside to answer. They stay where they are: a
//! mark kept only on this computer, encrypted in an app-wide store of its own
//! (`Store::open_shared`), by account and conversation, and never sent to the mail server.
//! Listed as a mailbox is, answered one after another (`reply_later_run.rs`), and taken off
//! the pile by the reply.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use crate::data::Row;
use crate::mail::{Client, Summary, thread_of_row};
use crate::store::Store;
use nimbra_core::mailstore::MailStore;

/// The record the pile is kept under.
const RECORD: &str = "reply-later";

/// The search that lists the pile, and nothing else.
pub const SEARCH: &str = "is:reply-later";

/// The conversations' ids, by account id.
type Pile = HashMap<String, HashSet<String>>;

struct Kept {
    store: Option<Arc<Store>>,
    pile: Pile,
}

/// None until read from the store (`load`).
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn kept<T>(f: impl FnOnce(&mut Option<Kept>) -> T) -> T {
    f(&mut KEPT.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Reads the pile from its store, once. Blocking (the keychain): off the main thread. Test
/// copies and screenshots keep theirs in memory only.
pub fn load() {
    if kept(|k| k.is_some()) {
        return;
    }
    let store = (crate::window_frame::kept() && !cfg!(test))
        .then(|| Store::open_shared(RECORD).ok().map(Arc::new))
        .flatten();
    let pile = store
        .as_ref()
        .and_then(|s| s.load::<Pile>(RECORD))
        .unwrap_or_default();
    kept(|k| {
        k.get_or_insert(Kept { store, pile });
    });
    crate::integration::post(crate::integration::Event::ReplyLater);
}

/// Changes the pile with `f` and, if it did, keeps it and shows it in every window. Never
/// before it is read.
fn change(f: impl FnOnce(&mut Pile) -> bool) -> bool {
    let changed = kept(|k| {
        let k = k.as_mut()?;
        f(&mut k.pile).then(|| (k.store.clone(), k.pile.clone()))
    });
    let Some((store, pile)) = changed else {
        return false;
    };
    if let Some(store) = store {
        store.save_soon(RECORD, pile);
    }
    crate::integration::post(crate::integration::Event::ReplyLater);
    true
}

/// Whether the conversation of `row`, a list row's id, is on the pile.
pub fn has(account: &str, row: &str) -> bool {
    kept(|k| {
        k.as_ref()
            .and_then(|k| k.pile.get(account))
            .is_some_and(|threads| threads.contains(thread_of_row(row)))
    })
}

/// Puts the conversation of `row` on the pile, or takes it off. Whether that changed it.
pub fn set(account: &str, row: &str, on: bool) -> bool {
    let thread = thread_of_row(row);
    change(|pile| {
        if on {
            let threads = pile.entry(account.to_string()).or_default();
            return threads.insert(thread.to_string());
        }
        let removed = pile
            .get_mut(account)
            .is_some_and(|threads| threads.remove(thread));
        if removed && pile.get(account).is_some_and(HashSet::is_empty) {
            pile.remove(account);
        }
        removed
    })
}

/// How many conversations of these accounts are on the pile.
pub fn count<'a>(accounts: impl Iterator<Item = &'a str>) -> usize {
    kept(|k| {
        k.as_ref().map_or(0, |k| {
            accounts
                .filter_map(|id| k.pile.get(id))
                .map(HashSet::len)
                .sum()
        })
    })
}

fn threads_of(account: &str) -> Vec<String> {
    kept(|k| {
        k.as_ref()
            .and_then(|k| k.pile.get(account))
            .map(|threads| threads.iter().cloned().collect())
            .unwrap_or_default()
    })
}

/// Follows the conversations of `account` that `client` knows by another id now
/// (`Provider::threads_now`), as the notes do. Not the network, but off the main thread.
pub fn follow(client: &Client, account: &str) {
    let ids = threads_of(account);
    if ids.is_empty() {
        return;
    }
    let now = client.threads_now(&ids);
    if !now.is_empty() {
        change(|pile| moved(pile, account, &now));
    }
}

fn moved(pile: &mut Pile, account: &str, now: &HashMap<String, String>) -> bool {
    let Some(threads) = pile.get_mut(account) else {
        return false;
    };
    let mut changed = false;
    for (was, is) in now {
        if threads.remove(was) {
            threads.insert(is.clone());
            changed = true;
        }
    }
    changed
}

/// The account's conversations on the pile as `kept`, its mail on this computer, has them, and
/// whether that is all of them. Blocking (disk).
pub fn found_kept(kept: Option<&MailStore>, account: &str) -> (Vec<Row>, bool) {
    let ids = threads_of(account);
    let rows: Vec<Row> = (ids.iter())
        .filter_map(|id| kept?.thread(id).ok().flatten())
        .collect();
    let whole = rows.len() == ids.len();
    (rows, whole)
}

/// The account's conversations on the pile, newest first; one no longer on the server leaves
/// it. Blocking: reads them from the account.
pub fn found(client: &Client, account: &str) -> anyhow::Result<Vec<Summary>> {
    follow(client, account);
    let ids = threads_of(account);
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = client.summaries(&ids, false)?;
    let gone: Vec<&String> = (ids.iter().zip(&rows))
        .filter_map(|(id, row)| row.is_none().then_some(id))
        .collect();
    if !gone.is_empty() {
        change(|pile| {
            let changed = pile.get_mut(account).is_some_and(|threads| {
                let before = threads.len();
                threads.retain(|id| !gone.contains(&id));
                threads.len() != before
            });
            if changed && pile.get(account).is_some_and(HashSet::is_empty) {
                pile.remove(account);
            }
            changed
        });
    }
    let mut found: Vec<Summary> = rows.into_iter().flatten().collect();
    found.sort_by_key(|t| std::cmp::Reverse(t.timestamp_ms));
    Ok(found)
}

/// Lets go of a removed account's.
pub fn forget_account(account: &str) {
    change(|pile| pile.remove(account).is_some());
}

/// Empties the pile, between tests.
#[cfg(test)]
pub fn reset() {
    kept(|k| {
        *k = Some(Kept {
            store: None,
            pile: Pile::new(),
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversation_known_by_another_id_stays_on_the_pile() {
        let mut pile = Pile::from([("a".into(), HashSet::from(["1".into(), "2".into()]))]);
        let now = HashMap::from([("1".into(), "9".into()), ("7".into(), "8".into())]);
        assert!(moved(&mut pile, "a", &now));
        assert_eq!(pile["a"], HashSet::from(["9".into(), "2".into()]));
        assert!(!moved(&mut pile, "b", &now), "not an account of the pile");
    }
}

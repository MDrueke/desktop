//! The colour rules, kept: one saved copy for the app, in an app-wide store of its own
//! (`Store::open_shared`) like the notes (`notes.rs`). Every window draws its rows from it,
//! and is told when it changes. Nothing is saved before the saved copy is read, so a saved
//! list is never overwritten by an empty one.

use std::sync::{Arc, Mutex, PoisonError};

use crate::color_rules::ColorRules;
use crate::store::Store;

/// Their store, and the record in it. Lowercase letters only, 16 at most: the engine opens
/// no other name.
const RECORD: &str = "colorrules";

struct Kept {
    store: Option<Arc<Store>>,
    rules: ColorRules,
    /// Steps on load and on each change, for what is worked out from the rules to know
    /// when to be worked out again.
    revision: u64,
}

/// None until read from the store (`load`).
type Slot = Mutex<Option<Kept>>;

static KEPT: Slot = Mutex::new(None);

fn kept<T>(slot: &Slot, f: impl FnOnce(&mut Option<Kept>) -> T) -> T {
    f(&mut slot.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Reads the rules from their store, once. Blocking (the keychain): off the main thread.
/// Test copies and screenshots keep theirs in memory only. Where the store does not open
/// they stay unread until the next launch: a list that could not be saved would look as if
/// it were, and a backup of it would empty the rules of whoever read it in.
pub fn load() {
    let store = if crate::window_frame::kept() && !cfg!(test) {
        match Store::open_shared(RECORD) {
            Ok(store) => Some(Arc::new(store)),
            Err(error) => {
                eprintln!("nimbra: the color rules could not be opened: {error:#}");
                return;
            }
        }
    } else {
        None
    };
    if load_into(&KEPT, store) {
        crate::integration::post(crate::integration::Event::ColorRules);
    }
}

/// Reads the rules from `store` into `slot`, unless they are there already. Whether it did.
fn load_into(slot: &Slot, store: Option<Arc<Store>>) -> bool {
    if kept(slot, |k| k.is_some()) {
        return false;
    }
    let rules = store
        .as_ref()
        .and_then(|s| s.load::<ColorRules>(RECORD))
        .unwrap_or_default();
    kept(slot, |k| {
        k.get_or_insert(Kept {
            store,
            rules,
            revision: 1,
        });
    });
    true
}

/// The rules, to look at; None before they are read.
pub fn read<T>(f: impl FnOnce(&ColorRules) -> T) -> Option<T> {
    kept(&KEPT, |k| k.as_ref().map(|k| f(&k.rules)))
}

/// A number that is different each time the rules are read or changed; 0 before they are
/// read.
pub fn revision() -> u64 {
    kept(&KEPT, |k| k.as_ref().map_or(0, |k| k.revision))
}

/// Changes the rules with `f` and, if it did (it says so), keeps them and shows them in
/// every window. Whether it changed: never before the rules are read.
pub fn change(f: impl FnOnce(&mut ColorRules) -> bool) -> bool {
    let Some(to_save) = change_in(&KEPT, f) else {
        return false;
    };
    if let Some((store, rules)) = to_save {
        store.save_soon(RECORD, rules);
    }
    crate::integration::post(crate::integration::Event::ColorRules);
    true
}

/// The part of `change` that touches `slot`: None if nothing changed, otherwise what is to
/// be saved (None in memory-only copies).
fn change_in(
    slot: &Slot,
    f: impl FnOnce(&mut ColorRules) -> bool,
) -> Option<Option<(Arc<Store>, ColorRules)>> {
    kept(slot, |k| {
        let k = k.as_mut()?;
        if !f(&mut k.rules) {
            return None;
        }
        k.revision += 1;
        Some(k.store.clone().map(|store| (store, k.rules.clone())))
    })
}

/// A backup's rules, in place of these.
pub fn restore(from: ColorRules) {
    change(|rules| {
        if *rules == from {
            return false;
        }
        *rules = from;
        true
    });
}

/// As before the saved rules are read.
#[cfg(test)]
pub fn unread_for_tests() {
    kept(&KEPT, |k| *k = None);
}

/// Whether `rules`, changed as the app changes them, are there when their own store is
/// opened again. For a test that has the app's folders (`OneApp`).
#[cfg(test)]
pub fn last_for_tests(rules: &ColorRules) -> bool {
    let open = || Arc::new(Store::open_shared(RECORD).expect("the rules' store"));
    let slot: Slot = Mutex::new(None);
    assert!(load_into(&slot, Some(open())));
    let (store, changed) = change_in(&slot, |kept| {
        *kept = rules.clone();
        true
    })
    .expect("read")
    .expect("kept in a store");
    store.save_soon(RECORD, changed);
    crate::store::flush(std::time::Instant::now() + std::time::Duration::from_secs(10));
    let again: Slot = Mutex::new(None);
    assert!(load_into(&again, Some(open())));
    kept(&again, |k| k.as_ref().is_some_and(|k| k.rules == *rules))
}

/// Puts `rules` in place of the kept ones, in memory only.
#[cfg(test)]
pub fn set_for_tests(rules: ColorRules) {
    kept(&KEPT, |k| {
        let revision = k.as_ref().map_or(0, |k| k.revision) + 1;
        *k = Some(Kept {
            store: None,
            rules,
            revision,
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color_rules::{Tint, When};

    fn slot_with(rules: ColorRules) -> Slot {
        let slot = Mutex::new(None);
        assert!(load_into(&slot, None));
        kept(&slot, |k| k.as_mut().unwrap().rules = rules);
        slot
    }

    fn a_rule() -> (Tint, When) {
        (Tint::Red, When::Search("from:dana@example.com".into()))
    }

    #[test]
    fn nothing_is_changed_before_the_saved_rules_are_read() {
        let slot: Slot = Mutex::new(None);
        let mut ran = false;
        let changed = change_in(&slot, |_| {
            ran = true;
            true
        });
        assert!(changed.is_none());
        assert!(!ran, "the change was run before the rules were read");
        assert!(kept(&slot, |k| k.is_none()));
    }

    #[test]
    fn a_change_steps_the_revision_and_no_change_does_not() {
        let slot = slot_with(ColorRules::default());
        let revision = || kept(&slot, |k| k.as_ref().unwrap().revision);
        let loaded = revision();
        assert!(loaded > 0, "reading them is a step from 0");

        let (tint, when) = a_rule();
        assert!(
            change_in(&slot, |rules| {
                rules.add(tint, when);
                true
            })
            .is_some()
        );
        assert_eq!(revision(), loaded + 1);
        assert_eq!(kept(&slot, |k| k.as_ref().unwrap().rules.rules.len()), 1);

        assert!(change_in(&slot, |_| false).is_none());
        assert_eq!(revision(), loaded + 1);
        // Reading again keeps what was read, and does not step.
        assert!(!load_into(&slot, None));
        assert_eq!(revision(), loaded + 1);
    }
}

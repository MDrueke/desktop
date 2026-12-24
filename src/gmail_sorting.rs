//! Whether Nimbra also sorts a Gmail account's inbox on Gmail itself: automated mail leaves
//! Primary there, on every device. Off until it is turned on (Settings › Accounts › an
//! account), as it changes the user's own Gmail; without it Gmail's categories only show.
//! Only the desktop app's: the account ids are kept in `gmail-sorting.json` in the data
//! folder, not in the settings (nor their backups).

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use nimbra_core::settings::{AccountRef, Settings};

fn file() -> Option<std::path::PathBuf> {
    crate::window_frame::kept()
        .then(|| crate::folders::data_file("gmail-sorting.json"))
        .flatten()
}

/// The accounts it is on for, read from the file the first time.
fn accounts() -> MutexGuard<'static, Option<BTreeSet<String>>> {
    static ON: Mutex<Option<BTreeSet<String>>> = Mutex::new(None);
    let mut on = ON.lock().unwrap_or_else(PoisonError::into_inner);
    on.get_or_insert_with(|| {
        file()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    });
    on
}

/// Whether the switch is on for the account.
pub fn is_on(account: &str) -> bool {
    accounts().as_ref().is_some_and(|on| on.contains(account))
}

/// Turns it on or off, and saves it off the main thread.
pub fn set(account: &str, on: bool) {
    let mut kept = accounts();
    let ids = kept.get_or_insert_default();
    let changed = if on {
        ids.insert(account.to_string())
    } else {
        ids.remove(account)
    };
    if !changed {
        return;
    }
    drop(kept);
    let Some(path) = file() else {
        return;
    };
    std::thread::spawn(move || {
        // Held while it writes, so the last change is the one the file ends with.
        let kept = accounts();
        let written = serde_json::to_vec(&*kept)
            .map_err(std::io::Error::other)
            .and_then(|json| crate::folders::write_whole(&path, &json));
        if written.is_err() {
            eprintln!("nimbra: could not save which Gmail accounts are sorted on Gmail");
        }
    });
}

/// Whether the account's connection sorts its inbox into the categories
/// (`mail::Provider::sort_inbox`): with its categories on and, on Gmail, only when asked to.
pub fn sorts(settings: &Settings, account: &AccountRef) -> bool {
    settings.has_split(account)
        && (account.kind() != nimbra_core::accounts::Kind::Gmail || is_on(&account.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nimbra_core::settings::CategoryStyle;

    #[test]
    fn gmail_is_sorted_only_once_asked_to() {
        let account: AccountRef =
            serde_json::from_str(r#"{"id":"gmail-sorting-test","email":"me@example.com"}"#)
                .expect("a Gmail account, as an older settings file has it");
        let mut settings = Settings::default();
        assert!(!settings.has_split(&account), "no categories until chosen");
        settings
            .inbox_categories
            .insert(account.id.clone(), CategoryStyle::Categories);
        assert!(settings.has_split(&account), "Gmail's categories show");
        assert!(!sorts(&settings, &account), "nothing is moved unasked");
        set(&account.id, true);
        assert!(sorts(&settings, &account));
        settings
            .inbox_categories
            .insert(account.id.clone(), CategoryStyle::Off);
        assert!(!sorts(&settings, &account), "its categories are off");
        settings.inbox_categories.clear();
        set(&account.id, false);
        assert!(!sorts(&settings, &account));
    }
}

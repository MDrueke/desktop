//! The sidebar's preferences that only the desktop app has, kept in `sidebar.json` in the
//! data folder (the mailboxes it hides are in the shared settings, `sidebar_hidden`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarPrefs {
    /// A section with hidden mailboxes ends with a row saying how many ("4 hidden"), to
    /// show them for now. Off, they come back from Settings › Appearance › Sidebar, or a
    /// right-click on the row while it is there.
    pub hidden_row: bool,
    /// The Space switcher at the bottom of the sidebar while there are no
    /// Spaces: Home (every account) and +, to make one. With Spaces it always
    /// shows. Off, the sidebar is as it was before Spaces; back on from Settings › Spaces.
    pub show_space_switcher: bool,
    /// The titles of the sections scrolled out of view wait at the top and bottom of the
    /// sidebar, to go to their section (`sidebar_docks`). Off, they scroll away.
    pub titles_in_view: bool,
}

impl Default for SidebarPrefs {
    fn default() -> Self {
        SidebarPrefs {
            hidden_row: true,
            show_space_switcher: true,
            titles_in_view: true,
        }
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("sidebar.json")
}

/// The saved preferences; the defaults where none are saved (or the file isn't understood).
pub fn load() -> SidebarPrefs {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> SidebarPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// The preferences to save: the last change wins, whichever save finishes last.
static SAVING: crate::folders::Latest<SidebarPrefs> = crate::folders::Latest::new();

/// Saves them off the main thread, written whole or not at all.
pub fn save(prefs: SidebarPrefs) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    SAVING.set(prefs);
    std::thread::spawn(move || {
        if SAVING.write(&path, serde_json::to_vec).is_err() {
            eprintln!("nimbra: could not save the sidebar's preferences");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hidden_row_shows_unless_turned_off() {
        assert!(SidebarPrefs::default().hidden_row);
        assert!(parse(b"{}").hidden_row);
        assert!(!parse(br#"{"hidden_row":false}"#).hidden_row);
        assert!(parse(b"not json").hidden_row);
    }

    #[test]
    fn the_titles_stay_in_view_unless_turned_off() {
        assert!(SidebarPrefs::default().titles_in_view);
        // Saved before there was the setting: on.
        assert!(parse(br#"{"hidden_row":false}"#).titles_in_view);
        assert!(!parse(br#"{"titles_in_view":false}"#).titles_in_view);
    }

    #[test]
    fn the_space_switcher_shows_unless_turned_off() {
        assert!(SidebarPrefs::default().show_space_switcher);
        // Saved before there was the setting: on.
        assert!(parse(br#"{"hidden_row":false}"#).show_space_switcher);
        assert!(!parse(br#"{"show_space_switcher":false}"#).show_space_switcher);
    }
}

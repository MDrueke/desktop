//! The mark on an email to come back to: Nimbra's star, or a flag as Apple Mail and Outlook
//! have (Settings › Appearance › Star or flag, `list_look::Mark`). Only how it is drawn and
//! what it is called: mail servers have one mark for both (IMAP's `\Flagged`), so an
//! email flagged in those apps is starred in Nimbra and the other way round.

use std::cell::Cell;

use gpui::App;

use crate::list_look::Mark;

thread_local! {
    /// Set where everything is drawn, the main thread.
    static FLAGS: Cell<bool> = const { Cell::new(false) };
}

/// Takes the mark chosen, and has the menu bar say it.
pub fn follow(mark: Mark, cx: &mut App) {
    let on = mark == Mark::Flag;
    if FLAGS.replace(on) != on {
        cx.defer(crate::apply_shortcuts);
    }
}

/// `star`, one of the star's icons, or the flag's in its place.
pub fn icon(star: &'static str) -> &'static str {
    if !FLAGS.get() {
        return star;
    }
    match star {
        "star" => "flag",
        "star-fill" => "flag-fill",
        "star-minus" => "flag-off",
        other => other,
    }
}

/// The message to say for `key`: where it speaks of the star, the one that says flag.
pub fn said(key: &str) -> &str {
    if !FLAGS.get() {
        return key;
    }
    WORDS
        .iter()
        .find(|(star, _)| *star == key)
        .map_or(key, |(_, flag)| flag)
}

/// Every message that says star, and the one that says flag.
const WORDS: &[(&str, &str)] = &[
    ("actions-menu-star", "flag-it"),
    ("actions-menu-unstar", "flag-clear"),
    ("actions-swipe-button-star", "flag-it"),
    ("actions-swipe-button-star-tip", "flag-it"),
    ("actions-swipe-button-unstar", "flag-unflag"),
    ("actions-swipe-button-unstar-tip", "flag-clear"),
    ("actions-swipe-star", "flag-it"),
    ("app-view-starred", "flag-view"),
    ("keyboard-star", "flag-keyboard"),
    ("list-group-ask-starred", "flag-group-ask"),
    ("list-row-starred-a11y", "flag-view"),
    ("list-section-starred", "flag-section"),
    ("list-star", "flag-it"),
    ("menu-dock-starred", "flag-view"),
    ("menu-message-star", "flag-it"),
    ("queue-done-starred", "flag-done-flagged"),
    ("queue-done-unstarred", "flag-done-unflagged"),
    ("quick-star-off", "flag-clear"),
    ("quick-star-on", "flag-it"),
    ("quick-step-star", "flag-it"),
    ("reading-remove-star", "flag-clear"),
    ("reading-star", "flag-it"),
    ("settings-custom-star", "flag-colors"),
    ("settings-filter-does-star", "flag-filter-does"),
    ("settings-filter-star", "flag-filter"),
    ("settings-inbox-starred-first", "flag-first"),
    ("settings-row-button-star", "flag-it"),
    ("shortcuts-action-go-starred", "flag-go-to"),
    ("shortcuts-action-toggle-star", "flag-it"),
    ("smart-field-flagged", "flag-field-flagged"),
    ("smart-field-unflagged", "flag-field-unflagged"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, lookup_in};

    /// A Space's icon and the choice between the two, a star whatever the mark is.
    const NOT_THE_MARK: &[&str] = &["spaces-icon-star", "settings-mark-star"];

    #[test]
    fn every_message_that_says_star_has_one_that_says_flag() {
        let locale = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales/en-US");
        let mut stars = Vec::new();
        for file in std::fs::read_dir(locale).unwrap().flatten() {
            let Ok(text) = std::fs::read_to_string(file.path()) else {
                continue;
            };
            let keys = text.lines().filter_map(|line| line.split_once(" ="));
            stars.extend(
                keys.map(|(key, _)| key.to_string())
                    .filter(|key| !key.contains([' ', '#']))
                    .filter(|key| {
                        key.split('-')
                            .any(|word| matches!(word, "star" | "starred" | "unstar" | "unstarred"))
                    }),
            );
        }
        for star in stars {
            if NOT_THE_MARK.contains(&star.as_str()) {
                continue;
            }
            assert!(
                WORDS.iter().any(|(known, _)| *known == star),
                "{star} would still say star"
            );
        }
        for (star, flag) in WORDS {
            for key in [star, flag] {
                assert!(
                    lookup_in(Language::English, key).is_some(),
                    "no English for {key}"
                );
            }
        }
    }
}

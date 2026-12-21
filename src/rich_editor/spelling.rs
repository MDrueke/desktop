//! Spell checking for the native editor: the system's own checker on Windows
//! (`spelling_windows.rs`) and the Mac (`spelling_macos.rs`); on Linux the system's Hunspell
//! dictionaries (the same ones WebKit's editor uses through Enchant), read by spellbook.
//! Without a dictionary nothing is underlined.
// Hunspell's part is built everywhere (and tested), but only Linux uses it.
#![cfg_attr(any(target_os = "windows", target_os = "macos"), allow(dead_code))]

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use spellbook::Dictionary;
use unicode_segmentation::UnicodeSegmentation;

#[cfg(target_os = "macos")]
#[path = "spelling_macos.rs"]
mod system;
#[cfg(target_os = "windows")]
#[path = "spelling_windows.rs"]
mod system;
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub use system::{misspelled, state, suggestions, when_read};

/// Where Hunspell dictionaries are kept on Linux.
const DIRECTORIES: &[&str] = &[
    "/usr/share/hunspell",
    "/usr/share/myspell/dicts",
    "/usr/share/myspell",
    "/usr/local/share/hunspell",
];

fn directories() -> Vec<PathBuf> {
    DIRECTORIES.iter().map(PathBuf::from).collect()
}

/// The dictionary, once read (`None` inside: there is none to read).
static LOADED: OnceLock<Option<Dictionary>> = OnceLock::new();
static STARTED: std::sync::Once = std::sync::Once::new();
/// What waits for the dictionary to be read (`when_read`).
static WAITING: std::sync::Mutex<Vec<Box<dyn FnOnce() + Send>>> = std::sync::Mutex::new(Vec::new());

/// Runs `then` once the dictionary is read (or found missing): at once if it is. From the
/// reading thread, so it only hands the news on.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn when_read(then: impl FnOnce() + Send + 'static) {
    state();
    let mut waiting = WAITING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if LOADED.get().is_some() {
        drop(waiting);
        then();
    } else {
        waiting.push(Box::new(then));
    }
}

/// Where the dictionary stands: still being read, missing, or ready.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Loading,
    Missing,
    Ready,
}

/// The dictionary for the user's language, read on first use in a thread of its own (a
/// large one takes a moment).
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn state() -> State {
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            // The app's language first, then the system's, then English.
            let found = locales().iter().find_map(|l| find(l)).or_else(english);
            let _ = LOADED.set(found.and_then(|(aff, dic)| read(&aff, &dic)));
            let waiting = std::mem::take(
                &mut *WAITING
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
            for then in waiting {
                then();
            }
        });
    });
    match LOADED.get() {
        None => State::Loading,
        Some(None) => State::Missing,
        Some(Some(_)) => State::Ready,
    }
}

/// The locale as the system names it, as `en_US`.
fn system_locale() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .map(|v| v.split(['.', '@']).next().unwrap_or("").to_string())
        .find(|v| v.len() >= 2 && v != "POSIX")
}

/// The locales to look a dictionary for: the app's language (Settings), then the system's.
fn locales() -> Vec<String> {
    let mut out = vec![crate::i18n::language().tag().to_string().replace('-', "_")];
    out.extend(system_locale().filter(|l| !out.contains(l)));
    out
}

/// The dictionary files for `locale` (`de_AT`): its own, else another region of its
/// language.
fn find(locale: &str) -> Option<(PathBuf, PathBuf)> {
    let language = locale.split('_').next().unwrap_or("en");
    for dir in directories() {
        let dir = dir.as_path();
        let pair = |name: &str| {
            let (aff, dic) = (
                dir.join(format!("{name}.aff")),
                dir.join(format!("{name}.dic")),
            );
            (aff.is_file() && dic.is_file()).then_some((aff, dic))
        };
        if let Some(found) = pair(locale) {
            return Some(found);
        }
        // Another region of the language: the first, in name order.
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let stem = name.strip_suffix(".dic")?.to_string();
                (stem == language || stem.starts_with(&format!("{language}_"))).then_some(stem)
            })
            .collect();
        names.sort();
        // The plain name before the large or variant ones.
        names.sort_by_key(|n| n.len());
        if let Some(found) = names.iter().find_map(|n| pair(n)) {
            return Some(found);
        }
    }
    None
}

/// American English, where nothing else is found.
fn english() -> Option<(PathBuf, PathBuf)> {
    directories().iter().find_map(|dir| {
        let (aff, dic) = (dir.join("en_US.aff"), dir.join("en_US.dic"));
        (aff.is_file() && dic.is_file()).then_some((aff, dic))
    })
}

fn read(aff: &Path, dic: &Path) -> Option<Dictionary> {
    let (aff, dic) = decode(&std::fs::read(aff).ok()?, &std::fs::read(dic).ok()?)?;
    Dictionary::new(&aff, &dic).ok()
}

/// The two files as UTF-8. Several distributions still ship dictionaries in ISO-8859-1,
/// -15 or Windows-1252: their `.aff` names the encoding (`SET`), and is made to say UTF-8
/// once the text has been converted.
fn decode(aff: &[u8], dic: &[u8]) -> Option<(String, String)> {
    if let (Ok(aff), Ok(dic)) = (std::str::from_utf8(aff), std::str::from_utf8(dic)) {
        return Some((aff.to_string(), dic.to_string()));
    }
    let head = String::from_utf8_lossy(aff);
    let name = head
        .lines()
        .find_map(|l| l.strip_prefix("SET "))
        .map(|n| n.trim().trim_start_matches("microsoft-").to_string())?;
    let encoding = encoding_rs::Encoding::for_label(name.as_bytes())?;
    let (aff, _, _) = encoding.decode(aff);
    let (dic, _, _) = encoding.decode(dic);
    let aff: String = aff
        .lines()
        .map(|l| {
            if l.starts_with("SET ") {
                "SET UTF-8"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some((aff, dic.into_owned()))
}

fn dictionary() -> Option<&'static Dictionary> {
    LOADED.get().and_then(|d| d.as_ref())
}

/// The words of `text` that are not in the dictionary, as byte ranges. Nothing while no
/// dictionary is ready.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn misspelled(text: &str) -> Vec<Range<usize>> {
    let Some(dict) = dictionary() else {
        return Vec::new();
    };
    misspelled_with(text, |word| dict.check(word))
}

fn misspelled_with(text: &str, known: impl Fn(&str) -> bool) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for (start, word) in text.split_word_bound_indices() {
        if !checkable(text, start, word) {
            continue;
        }
        let word = word.replace('’', "'");
        if !known(&word) {
            out.push(start..start + word_len(text, start, &word));
        }
    }
    out
}

/// The length of the word in the text (a typographic apostrophe is longer than a plain one).
fn word_len(text: &str, start: usize, normalised: &str) -> usize {
    text[start..]
        .chars()
        .take(normalised.chars().count())
        .map(char::len_utf8)
        .sum()
}

/// The byte offset of each UTF-16 unit of `text`, and of its end: where the systems'
/// checkers' places fall in it.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn utf16_offsets(text: &str) -> Vec<usize> {
    let mut out = Vec::with_capacity(text.len() + 1);
    for (at, c) in text.char_indices() {
        for _ in 0..c.len_utf16() {
            out.push(at);
        }
    }
    out.push(text.len());
    out
}

/// Is this piece of text a word worth checking: letters, no digits, and not part of an
/// address or a file name.
fn checkable(text: &str, start: usize, word: &str) -> bool {
    if !word.chars().next().is_some_and(char::is_alphabetic)
        || word.chars().any(|c| c.is_numeric())
        || word.chars().count() < 2
        // The text segmentation keeps example.com and snake_case in one piece.
        || word.contains(['.', '_'])
    {
        return false;
    }
    let before = text[..start].chars().next_back();
    let after = text[start + word.len()..].chars().next();
    let joins = |c: Option<char>| matches!(c, Some('@' | '/' | '_' | '#' | '\\'));
    !(joins(before) || joins(after))
}

/// Up to `limit` corrections for `word`.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn suggestions(word: &str, limit: usize) -> Vec<String> {
    let Some(dict) = dictionary() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    dict.suggest(&word.replace('’', "'"), &mut out);
    out.truncate(limit);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_systems_utf16_places_fall_in_the_text() {
        let text = "naïve 😀 word";
        let bytes = utf16_offsets(text);
        // "word" starts after five units, a space, two for the emoji and a space.
        assert_eq!(&text[bytes[9]..bytes[13]], "word");
        assert_eq!(*bytes.last().unwrap(), text.len());
    }

    fn known(word: &str) -> bool {
        matches!(
            word.to_lowercase().as_str(),
            "hello" | "world" | "don't" | "the" | "a"
        )
    }

    #[test]
    fn unknown_words_are_marked_where_they_stand() {
        let text = "Hello wrold, the wrold";
        assert_eq!(misspelled_with(text, known), [6..11, 17..22]);
    }

    #[test]
    fn digits_addresses_and_file_names_are_left_alone() {
        let text = "abc123 me@example.com example.com notes.txt /usr/bin x_y #tag";
        assert!(misspelled_with(text, |_| false).is_empty());
    }

    #[test]
    fn an_apostrophe_stays_in_its_word() {
        assert!(misspelled_with("don’t", known).is_empty());
        assert_eq!(misspelled_with("dont", known), vec![0..4]);
        // The range covers the typographic apostrophe's three bytes.
        assert_eq!(misspelled_with("xyz’s", |_| false), vec![0.."xyz’s".len()]);
    }

    #[test]
    fn a_dictionary_is_read_and_used() {
        let dict = Dictionary::new("SET UTF-8\n", "3\nhello\nworld\ncolor\n").unwrap();
        assert!(dict.check("hello"));
        assert!(!dict.check("wrold"));
        let mut guesses = Vec::new();
        dict.suggest("wrold", &mut guesses);
        assert!(guesses.contains(&"world".to_string()), "{guesses:?}");
    }

    #[test]
    fn a_locale_finds_its_language() {
        // The system's dictionaries, where installed: de_AT has its own; "xx" has none.
        if Path::new("/usr/share/hunspell/en_US.dic").exists() {
            let (_, dic) = find("en_GB").unwrap();
            assert!(dic.to_string_lossy().contains("en_"));
        }
        assert!(locales().iter().all(|l| l.len() >= 2));
    }

    #[test]
    fn a_latin_1_dictionary_is_read_as_utf_8() {
        let aff = b"SET ISO8859-1\nTRY e\n";
        // "caf\xe9" in ISO 8859-1.
        let dic = b"1\ncaf\xe9\n";
        let (aff, dic) = decode(aff, dic).expect("decoded");
        assert!(aff.contains("SET UTF-8"));
        assert!(dic.contains("café"));
        // What is UTF-8 already is left as it is.
        assert!(decode("SET UTF-8\n".as_bytes(), "1\ncafé\n".as_bytes()).is_some());
        // An encoding that is not known is no dictionary.
        assert!(decode(b"SET NOPE-1\n", b"1\ncaf\xe9\n").is_none());
    }
}

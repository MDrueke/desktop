//! Spell checking on the Mac: the system's own (`NSSpellChecker`), in the languages set in
//! System Settings › Keyboard › Text Input (Automatic by Language, as Mail), with the words
//! the user taught it. AppKit's checker is the main thread's, where the editor lays out.

use std::ops::Range;

use objc2::MainThreadMarker;
use objc2_app_kit::NSSpellChecker;
use objc2_foundation::{NSNotFound, NSRange, NSString};

use super::State;

/// Always there.
pub fn state() -> State {
    State::Ready
}

pub fn when_read(then: impl FnOnce() + Send + 'static) {
    then();
}

/// The words of `text` the system's checker finds misspelled, as byte ranges. Nothing off
/// the main thread.
pub fn misspelled(text: &str) -> Vec<Range<usize>> {
    if MainThreadMarker::new().is_none() || text.is_empty() {
        return Vec::new();
    }
    let checker = NSSpellChecker::sharedSpellChecker();
    let string = NSString::from_str(text);
    let units = string.length();
    let bytes = super::utf16_offsets(text);
    let mut out = Vec::new();
    let mut from = 0;
    while from < units {
        // SAFETY: no word count is asked for (a null pointer).
        let found = unsafe {
            checker.checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                &string,
                from as isize,
                None,
                false,
                0,
                std::ptr::null_mut(),
            )
        };
        if found.location == NSNotFound as usize || found.length == 0 {
            break;
        }
        let (start, end) = (found.location, found.location + found.length);
        if let (Some(&start), Some(&end)) = (bytes.get(start), bytes.get(end))
            && super::checkable(text, start, &text[start..end])
        {
            out.push(start..end);
        }
        from = end;
    }
    out
}

pub fn suggestions(word: &str, limit: usize) -> Vec<String> {
    if MainThreadMarker::new().is_none() {
        return Vec::new();
    }
    let checker = NSSpellChecker::sharedSpellChecker();
    let string = NSString::from_str(&word.replace('’', "'"));
    let range = NSRange::new(0, string.length());
    checker
        .guessesForWordRange_inString_language_inSpellDocumentWithTag(range, &string, None, 0)
        .map(|guesses| {
            guesses
                .iter()
                .take(limit)
                .map(|guess| guess.to_string())
                .collect()
        })
        .unwrap_or_default()
}

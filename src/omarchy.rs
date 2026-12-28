//! Omarchy's notifications look for a verification code in any app's text and give it a Copy
//! code button of their own. Nimbra leaves its own out where that one will be there, so there
//! is one, not two.

use std::path::Path;

/// The name Omarchy's notification server goes by (its shell runs on Quickshell).
const SERVER: &str = "quickshell";
/// The part of Omarchy's shell that finds codes: older versions have none.
const DETECTOR: &str = "shell/plugins/notifications/Detect.js";

/// The words Omarchy looks for a code near. Not all of its own: only those that always count.
const WORDS: [&str; 7] = [
    "code",
    "otp",
    "passcode",
    "pin",
    "2fa",
    "verification",
    "verify",
];
/// How far from the word a code may start, before it and after its end, as JavaScript counts.
const BEFORE: usize = 24;
const AFTER: usize = 72;

/// Whether this session's notifications find codes themselves. `server` is the notification
/// server's name.
pub fn finds_codes(server: &str) -> bool {
    server == SERVER
        && std::env::var_os("OMARCHY_PATH")
            .is_some_and(|path| Path::new(&path).join(DETECTOR).is_file())
}

/// Whether Omarchy finds `code` in a notification's `title` and `body`. In doubt it says no:
/// two buttons are better than none.
pub fn will_offer(title: &str, body: &str, code: &str) -> bool {
    // Four digits that read as a year are no code to Omarchy.
    if code.len() == 4 && (code.starts_with("19") || code.starts_with("20")) {
        return false;
    }
    let text = format!("{title}\n{body}");
    let units = |end: usize| text[..end].encode_utf16().count();
    let apart = |at: usize, end: usize| {
        let part = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
        !text[..at].chars().next_back().is_some_and(part)
            && !text[end..].chars().next().is_some_and(part)
    };
    let codes: Vec<usize> = text
        .match_indices(code)
        .filter(|(at, found)| apart(*at, at + found.len()))
        .map(|(at, _)| units(at))
        .collect();
    // ASCII only, so the places in `lower` are those in `text`.
    let lower = text.to_ascii_lowercase();
    WORDS.iter().any(|word| {
        lower.match_indices(word).any(|(at, _)| {
            let end = at + word.len();
            // "Claude Code" is a product's name to Omarchy, not a code.
            let named = *word == "code" && text[at..].starts_with('C');
            let (from, to) = (units(at).saturating_sub(BEFORE), units(end) + AFTER);
            !named && apart(at, end) && codes.iter().any(|code| (from..to).contains(code))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omarchy_offers_a_code_near_a_word_it_knows() {
        let offers = |body: &str| will_offer("Example Bank", body, "482913");
        assert!(offers("Your verification code\n482913"));
        assert!(offers("482913 is your login code"));
        assert!(offers("Your Verification Code\n482913"));
        // No word it knows, or one it may take for a name.
        assert!(!offers("Sign in to Example\n482913"));
        assert!(!offers("Dein Bestätigungscode\n482913"));
        assert!(!offers("Claude Code\n482913"));
        // Too far from the word, part of something longer, or a year.
        assert!(!offers(&format!(
            "Your code{}\n482913",
            " and more".repeat(9)
        )));
        assert!(!offers("Your code\nA482913"));
        assert!(!will_offer("Example Bank", "Your code\n2024", "2024"));
    }

    #[test]
    fn another_notification_server_finds_no_codes() {
        assert!(!finds_codes("gnome-shell"));
        assert!(!finds_codes("mako"));
    }
}

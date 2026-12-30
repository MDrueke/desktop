//! What a proofread changed: the model's answer against the text it was given, word by word,
//! so the message keeps its bold, links and pictures and only the words that changed are
//! touched (`editor.html`'s `proofread`).
//!
//! Lines stay as they are: a proofread never adds, joins or drops one, whatever the model
//! answers.

use serde::Serialize;

/// A place to change. Every place and length is in UTF-16 units, as the page counts them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    /// Where it starts in the text, whole words wide: what is marked and shown.
    pub at: usize,
    pub old: String,
    pub new: String,
    /// The least of it that has to change: `cut` units, `skip` into it, become `put`. The
    /// letters around them keep their own formatting.
    pub skip: usize,
    pub cut: usize,
    pub put: String,
}

/// The longest pair of texts compared word by word, in words multiplied. Past it (a whole
/// chapter with no line in common) the memory it takes is not worth it.
pub(super) const LARGEST: usize = 25_000_000;

/// What turns `old` into `new`, first to last, never overlapping. `None` when they are too
/// long to compare.
pub fn changes(old: &str, new: &str) -> Option<Vec<Change>> {
    let olds = lines(old);
    let news = lines(new);
    let mut spans = Vec::new();
    if olds.len() == news.len() {
        for ((at, old), (_, new)) in olds.iter().zip(&news) {
            spans.extend(line_spans(*at, &words(old), &words(new))?);
        }
    } else {
        // The model joined or split lines: compared as a whole, and what would change where
        // a line ends is left as it was written.
        let (a, b) = (words(old), words(new));
        spans.extend(line_spans(0, &a, &b)?);
        spans.retain(|s| !s.old.contains('\n') && !s.new.contains('\n'));
    }
    let mut at_byte = 0;
    let mut at_unit = 0;
    Some(
        spans
            .into_iter()
            .map(|span| {
                at_unit += units(&old[at_byte..span.at]);
                at_byte = span.at;
                change(at_unit, span)
            })
            .collect(),
    )
}

/// A change in bytes, whole words wide.
#[derive(Debug)]
struct Span {
    at: usize,
    old: String,
    new: String,
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The lines with something on them, and where each starts, without the spaces around it.
fn lines(text: &str) -> Vec<(usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n')
        .filter_map(|line| {
            let start = at + (line.len() - line.trim_start().len());
            at += line.len();
            let line = line.trim();
            (!line.is_empty()).then_some((start, line))
        })
        .collect()
}

/// A word, a run of spaces or line ends, or one sign. An apostrophe or a hyphen inside a word
/// is part of it ("s’il", "dites-le-moi").
pub(super) fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let len = if first.is_whitespace() {
            rest.find(|c: char| !c.is_whitespace())
                .unwrap_or(rest.len())
        } else if is_letter(first) {
            let mut end = 0;
            let mut chars = rest.char_indices().peekable();
            while let Some((at, c)) = chars.next() {
                let next = chars.peek().is_some_and(|(_, c)| is_letter(*c));
                if !(is_letter(c) || (matches!(c, '\'' | '’' | '-' | '\u{2011}') && next)) {
                    break;
                }
                end = at + c.len_utf8();
            }
            end
        } else {
            first.len_utf8()
        };
        out.push(&rest[..len]);
        rest = &rest[len..];
    }
    out
}

/// Letters, digits and the marks that sit on them (an accent of its own, a vowel sign).
/// Languages written without spaces go a sign at a time, or a sentence would be one word.
fn is_letter(c: char) -> bool {
    let unspaced =
        matches!(c as u32, 0x3040..=0x30ff | 0x3400..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x3ffff);
    let mark = matches!(c as u32, 0x0300..=0x036f);
    (c.is_alphanumeric() || mark) && !unspaced
}

fn is_space(word: &str) -> bool {
    word.chars().all(char::is_whitespace)
}

/// Whether two words are the same to a reader: a no-break space is a space, how many there
/// are doesn't show, and where a line ends is not the model's to change.
pub(super) fn same(a: &str, b: &str) -> bool {
    a == b || (is_space(a) && is_space(b))
}

/// What differs between two lists of words, the first starting at `at`: each difference made
/// wide enough to be seen.
fn line_spans(at: usize, old: &[&str], new: &[&str]) -> Option<Vec<Span>> {
    // Places in `old` and `new` that differ, as word ranges.
    let mut found: Vec<(usize, usize, usize, usize)> = Vec::new();
    let head = old.iter().zip(new).take_while(|(a, b)| same(a, b)).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| same(a, b))
        .count();
    let (a, b) = (&old[head..old.len() - tail], &new[head..new.len() - tail]);
    if a.len().saturating_mul(b.len()) > LARGEST {
        return None;
    }
    // The longest list of words both have, from the end back.
    let wide = b.len() + 1;
    let mut best = vec![0u32; (a.len() + 1) * wide];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            best[i * wide + j] = if same(a[i], b[j]) {
                best[(i + 1) * wide + j + 1] + 1
            } else {
                best[(i + 1) * wide + j].max(best[i * wide + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && same(a[i], b[j]) {
            i += 1;
            j += 1;
            continue;
        }
        let (from_i, from_j) = (i, j);
        while i < a.len() || j < b.len() {
            if i < a.len() && j < b.len() && same(a[i], b[j]) {
                break;
            }
            if j == b.len() || (i < a.len() && best[(i + 1) * wide + j] >= best[i * wide + j + 1]) {
                i += 1;
            } else {
                j += 1;
            }
        }
        found.push((head + from_i, head + i, head + from_j, head + j));
    }
    // A comma or a space alone hardly shows, and a word taken out leaves nothing to mark: the
    // word beside it is marked with it.
    let shows = |words: &[&str]| words.iter().any(|w| w.chars().any(char::is_alphanumeric));
    let mut wider: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (mut a0, mut a1, mut b0, mut b1) in found {
        while !(shows(&old[a0..a1]) && shows(&new[b0..b1])) {
            let before =
                a0 > 0 && b0 > 0 && !old[a0 - 1].contains('\n') && same(old[a0 - 1], new[b0 - 1]);
            let after = a1 < old.len()
                && b1 < new.len()
                && !old[a1].contains('\n')
                && same(old[a1], new[b1]);
            if before {
                (a0, b0) = (a0 - 1, b0 - 1);
            } else if after {
                (a1, b1) = (a1 + 1, b1 + 1);
            } else {
                break;
            }
        }
        match wider.last_mut() {
            Some(last) if a0 <= last.1 || b0 <= last.3 => {
                (last.1, last.3) = (last.1.max(a1), last.3.max(b1));
            }
            _ => wider.push((a0, a1, b0, b1)),
        }
    }
    let place = |word: usize| at + old[..word].iter().map(|w| w.len()).sum::<usize>();
    Some(
        wider
            .into_iter()
            .map(|(a0, a1, b0, b1)| Span {
                at: place(a0),
                old: old[a0..a1].concat(),
                new: new[b0..b1].concat(),
            })
            .filter(|span| !(is_space(&span.old) && is_space(&span.new)))
            .collect(),
    )
}

/// `span` as the page takes it, starting `at` units in: what both sides begin and end with
/// is left alone.
fn change(at: usize, span: Span) -> Change {
    let head: usize = span
        .old
        .chars()
        .zip(span.new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let tail: usize = span.old[head..]
        .chars()
        .rev()
        .zip(span.new[head..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    Change {
        at,
        skip: units(&span.old[..head]),
        cut: units(&span.old[head..span.old.len() - tail]),
        put: span.new[head..span.new.len() - tail].to_string(),
        old: span.old,
        new: span.new,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The changes as "old>new", having checked that making them gives `whole`.
    fn made(old: &str, new: &str, whole: &str) -> Vec<String> {
        let changes = changes(old, new).unwrap();
        let mut text: Vec<u16> = old.encode_utf16().collect();
        for change in changes.iter().rev() {
            let own: Vec<u16> = change.old.encode_utf16().collect();
            assert_eq!(text[change.at..change.at + own.len()], own[..]);
            let from = change.at + change.skip;
            text.splice(from..from + change.cut, change.put.encode_utf16());
        }
        assert_eq!(String::from_utf16(&text).unwrap(), whole);
        changes
            .iter()
            .map(|c| format!("{}>{}", c.old, c.new))
            .collect()
    }

    #[test]
    fn only_the_words_that_changed() {
        let old = "La visite de jeudi a 14 h, avec sont architecte si il le souhaite.";
        let new = "La visite de jeudi à 14 h, avec son architecte s’il le souhaite.";
        assert_eq!(made(old, new, new), ["a>à", "sont>son", "si il>s’il"]);
        assert!(made(new, new, new).is_empty());
    }

    #[test]
    fn only_the_letters_that_changed_are_replaced() {
        let change = &changes("les diagnostiques", "les diagnostics").unwrap()[0];
        assert_eq!((change.at, change.skip, change.cut), (4, 9, 3));
        assert_eq!(change.put, "c");
        // Places are counted as the page counts them: an emoji is two.
        let change = &changes("👍 sont ami", "👍 son ami").unwrap()[0];
        assert_eq!((change.at, change.skip, change.cut), (3, 3, 1));
    }

    #[test]
    fn a_sign_or_a_missing_word_is_marked_with_the_word_beside_it() {
        let new = "Bonjour Camille, merci.";
        assert_eq!(
            made("Bonjour Camille merci.", new, new),
            ["Camille>Camille,"]
        );
        let new = "Je suis là.";
        assert_eq!(made("Je suis suis là.", new, new).len(), 1);
        let new = "Voici le plan.";
        assert_eq!(made("Voici plan.", new, new).len(), 1);
        let new = "Oui.";
        assert_eq!(made("Oui", new, new), ["Oui>Oui."]);
    }

    #[test]
    fn lines_stay_as_they_were_written() {
        // Blank lines and spaces around a line are the message's own.
        let old = "Bonjour\n\n\nje suis la. \nMerci\n";
        assert_eq!(
            made(
                old,
                "Bonjour\nJe suis là.\nMerci",
                "Bonjour\n\n\nJe suis là. \nMerci\n"
            ),
            ["je>Je", "la>là"]
        );
        // Lines joined by the model are not joined, and the words are still corrected.
        assert_eq!(
            made(
                "un chein\nun chat\nla",
                "un chien un chat\nlà",
                "un chien\nun chat\nlà"
            ),
            ["chein>chien", "la>là"]
        );
        // One it adds at the end is left out.
        assert_eq!(made("un chien", "un chien\n\nVoilà !", "un chien"), [""; 0]);
    }

    #[test]
    fn a_no_break_space_is_a_space() {
        assert!(changes("Ça va\u{a0}?", "Ça va ?").unwrap().is_empty());
        assert!(changes("un  mot", "un mot").unwrap().is_empty());
    }

    #[test]
    fn a_rewritten_line_is_still_made() {
        let old = "他昨天去了学校。\nab cd";
        let new = "他昨天去学校了。\nxy zz ww";
        made(old, new, new);
        assert!(changes("", "").unwrap().is_empty());
    }
}

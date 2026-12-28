//! A thread as the model reads it: who wrote, when, and what, as plain text. Built from the
//! blocks Nimbra already made of each message (`mcp::text`): no scripts or hidden HTML,
//! links reduced to their site, invisible characters removed, quoted history left out
//! (each earlier message is in the thread anyway). Addresses are left out; names are enough.
//! The newest messages are kept when the whole thread doesn't fit the budget.

use nimbra_core::listing::{Earlier, Row};

use crate::mcp::text;

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub from: String,
    pub date_ms: i64,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thread {
    pub subject: String,
    /// Oldest first.
    pub messages: Vec<Message>,
}

impl Thread {
    /// A fetched thread's messages. Empty when it isn't fetched yet.
    pub fn from_row(row: &Row) -> Self {
        Self {
            subject: one_line(&text::clean(&row.subject)),
            messages: row.messages().iter().map(message).collect(),
        }
    }

    /// `from_row` without the messages set aside where it is listed (in Trash, or Spam),
    /// unless the reader shows them.
    pub fn from_shown(row: &Row) -> Self {
        if row.showing_aside || row.aside.is_empty() {
            return Self::from_row(row);
        }
        let mut row = row.clone();
        row.aside = Default::default();
        Self::from_row(&row)
    }

    /// `from_shown` as a reply answers it: without what was written and never sent, the reply
    /// itself among it when it is a draft opened again.
    pub fn to_answer(row: &Row) -> Self {
        let mut shown = row.clone();
        if !row.showing_aside {
            shown.aside = Default::default();
        }
        let mut messages = shown.messages();
        messages.retain(|m| !m.header.draft);
        Self {
            subject: one_line(&text::clean(&row.subject)),
            messages: messages.iter().map(message).collect(),
        }
    }

    /// One message of a fetched thread alone (by its `Header::key`), for writing help on
    /// that message. Empty when it isn't there.
    pub fn of_message(row: &Row, key: &str) -> Self {
        Self {
            subject: one_line(&text::clean(&row.subject)),
            messages: row
                .messages()
                .iter()
                .filter(|m| m.header.key == key)
                .take(1)
                .map(message)
                .collect(),
        }
    }

    /// The whole thread as one message (as `render` writes it, within `budget`), for an
    /// action on one message to take all of it: translating the conversation.
    pub fn whole(row: &Row, budget: usize) -> Self {
        let thread = Self::from_row(row);
        let (text, _) = thread.render(budget);
        Self {
            messages: vec![Message {
                from: String::new(),
                date_ms: thread.messages.last().map_or(0, |m| m.date_ms),
                text,
            }],
            subject: thread.subject,
        }
    }

    /// The thread as text, newest messages kept within `budget` characters. Whether older
    /// ones were left out comes second.
    pub fn render(&self, budget: usize) -> (String, bool) {
        let mut parts: Vec<String> = Vec::new();
        let mut used = 0;
        let mut left_out = false;
        for m in self.messages.iter().rev() {
            let part = format!("From: {}\nDate: {}\n\n{}", m.from, date(m.date_ms), m.text);
            let len = part.chars().count() + 8;
            if used + len > budget {
                if parts.is_empty() {
                    // The newest alone is too long: its beginning, cut.
                    let (cut, _) = text::cut(&part, budget.saturating_sub(16));
                    parts.push(format!("{cut}\n[…cut]"));
                }
                left_out = true;
                break;
            }
            used += len;
            parts.push(part);
        }
        parts.reverse();
        (parts.join("\n\n---\n\n"), left_out)
    }

    /// The newest message's text, for actions on one message.
    pub fn latest(&self) -> Option<&Message> {
        self.messages.last()
    }
}

fn message(m: &Earlier) -> Message {
    let from = &m.header.from;
    let name = if from.name.trim().is_empty() {
        m.sender.trim()
    } else {
        from.name.trim()
    };
    let name = if name.is_empty() {
        from.address.trim()
    } else {
        name
    };
    Message {
        from: one_line(&text::clean(name)),
        date_ms: m.header.date_ms,
        text: text::body(&m.blocks, false).text,
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn date(ms: i64) -> String {
    use chrono::{Local, TimeZone};
    match Local.timestamp_millis_opt(ms).single() {
        Some(t) if ms > 0 => t.format("%a %Y-%m-%d %H:%M").to_string(),
        _ => "unknown".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(bodies: &[&str]) -> Thread {
        Thread {
            subject: "Lunch".into(),
            messages: bodies
                .iter()
                .enumerate()
                .map(|(i, b)| Message {
                    from: format!("Person {i}"),
                    date_ms: 1_700_000_000_000 + i as i64 * 60_000,
                    text: b.to_string(),
                })
                .collect(),
        }
    }

    #[test]
    fn keeps_order_oldest_first() {
        let (text, left_out) = thread(&["first", "second"]).render(10_000);
        assert!(!left_out);
        assert!(text.find("first").unwrap() < text.find("second").unwrap());
        assert!(text.contains("From: Person 1"));
    }

    #[test]
    fn keeps_the_newest_within_budget() {
        let long = "x".repeat(500);
        let (text, left_out) = thread(&[&long, &long, "newest"]).render(700);
        assert!(left_out);
        assert!(text.contains("newest"));
        assert!(text.chars().count() <= 700);
    }

    #[test]
    fn cuts_a_single_huge_message() {
        let huge = "y".repeat(5000);
        let (text, left_out) = thread(&[&huge]).render(300);
        assert!(left_out);
        assert!(text.ends_with("[…cut]"));
        assert!(text.chars().count() <= 300);
    }

    #[test]
    fn one_line_collapses_whitespace() {
        assert_eq!(one_line("  Re:\n  lunch\t\tplans "), "Re: lunch plans");
    }
}

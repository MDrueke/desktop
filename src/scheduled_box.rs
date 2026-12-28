//! The Scheduled mailbox: the messages waiting to be sent later (`scheduled`), listed from
//! the send-later lists kept in each account's store. It is in the sidebar only while
//! something is waiting there.

use crate::scheduled::Scheduled;

/// A message waiting to be sent, with the account its draft is in.
#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    /// The account whose store keeps it in its list.
    pub keeper: String,
    /// The account the draft is in (and sends from).
    pub account: String,
    pub item: ScheduledItem,
}

/// What the list keeps of a scheduled message.
#[derive(Clone, Debug, PartialEq)]
pub struct ScheduledItem {
    pub draft_id: String,
    pub at_ms: i64,
    pub subject: String,
}

impl From<&Scheduled> for ScheduledItem {
    fn from(item: &Scheduled) -> Self {
        ScheduledItem {
            draft_id: item.draft_id.clone(),
            at_ms: item.at_ms,
            subject: item.subject.clone(),
        }
    }
}

/// Every message waiting, from each keeper's list (`lists`: keeper, its list), for
/// `shown` alone or, under All inboxes (`every`), for every account. Each draft once,
/// soonest first (then by subject, so the order holds still).
pub fn waiting<'a>(
    lists: impl IntoIterator<Item = (&'a str, &'a [Scheduled])>,
    shown: &str,
    every: bool,
) -> Vec<Waiting> {
    let mut found: Vec<Waiting> = Vec::new();
    for (keeper, list) in lists {
        for item in list {
            // Not saved yet: it has no draft to send (`leaving` writes these down).
            if item.draft_id.is_empty() {
                continue;
            }
            let account = item.account.as_deref().unwrap_or(keeper);
            if !every && account != shown {
                continue;
            }
            if found
                .iter()
                .any(|w| w.account == account && w.item.draft_id == item.draft_id)
            {
                continue;
            }
            found.push(Waiting {
                keeper: keeper.to_string(),
                account: account.to_string(),
                item: item.into(),
            });
        }
    }
    found.sort_by(|a, b| {
        a.item
            .at_ms
            .cmp(&b.item.at_ms)
            .then_with(|| a.item.subject.cmp(&b.item.subject))
    });
    found
}

/// The count beside Scheduled in the sidebar, and whether it shows at all: never at zero.
pub fn count(waiting: usize) -> Option<String> {
    (waiting > 0).then(|| waiting.to_string())
}

/// The row's time spot: "Sends Mon 9:00 AM" within the week, "Sends Dec 12" after it, with
/// the weekday-and-time and the day as `when` writes them.
pub fn sends_label(at_ms: i64, now_ms: i64, soon: &str, later: &str) -> String {
    t!(
        "scheduling-sends",
        when = soon_or_later(at_ms, now_ms, soon, later)
    )
    .to_string()
}

/// `soon` within the week, `later` after it.
fn soon_or_later<'a>(at_ms: i64, now_ms: i64, soon: &'a str, later: &'a str) -> &'a str {
    const WEEK_MS: i64 = 6 * 24 * 60 * 60 * 1000;
    if at_ms - now_ms < WEEK_MS {
        soon
    } else {
        later
    }
}

/// The time spot for `at_ms`, from now, in the Mac's own formats.
pub fn sends(at_ms: i64) -> String {
    use crate::when::{DAY_MONTH, WEEKDAY_TIME, millis};
    sends_label(
        at_ms,
        crate::when::now_ms(),
        &millis(at_ms, WEEKDAY_TIME),
        &millis(at_ms, DAY_MONTH),
    )
}

/// When it sends, as short as the time spot says it: "Mon 9:00 AM", or "Dec 12".
pub fn when(at_ms: i64) -> String {
    use crate::when::{DAY_MONTH, WEEKDAY_TIME, millis};
    soon_or_later(
        at_ms,
        crate::when::now_ms(),
        &millis(at_ms, WEEKDAY_TIME),
        &millis(at_ms, DAY_MONTH),
    )
    .to_string()
}

/// The sender line of a scheduled row, as Sent shows it: who it goes to.
pub fn to_line(to: &str, cc: &str) -> String {
    let names: Vec<String> = [to, cc]
        .iter()
        .flat_map(|field| addresses(field))
        .map(|one| display_name(one.trim()))
        .filter(|one| !one.is_empty())
        .collect();
    if names.is_empty() {
        t!("scheduling-to-nobody").to_string()
    } else {
        t!("scheduling-to", names = names.join(", ")).to_string()
    }
}

/// A recipients field split at its commas, but not at one inside a quoted name
/// ("Ruiz, Ana" <ana@example.com>).
fn addresses(field: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut quoted) = (0, false);
    for (at, c) in field.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                parts.push(&field[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&field[start..]);
    parts
}

/// A recipients field as (name, address) pairs; a bare address has no name.
pub fn people(field: &str) -> Vec<(String, String)> {
    addresses(field)
        .into_iter()
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map(|one| match one.split_once('<') {
            Some((name, address)) => (
                name.trim().trim_matches('"').trim().to_string(),
                address.trim_end_matches('>').trim().to_string(),
            ),
            None => (String::new(), one.to_string()),
        })
        .collect()
}

/// The row's preview: the start of what was written, on one line.
pub fn preview(body: &str) -> String {
    let line = body
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut cut: String = line.chars().take(140).collect();
    if line.chars().count() > 140 {
        cut = format!("{}…", cut.trim_end());
    }
    cut
}

/// "Ana <ana@example.com>" as "Ana"; a bare address as itself.
fn display_name(one: &str) -> String {
    match one.split_once('<') {
        Some((name, _)) if !name.trim().trim_matches('"').is_empty() => {
            name.trim().trim_matches('"').to_string()
        }
        Some((_, address)) => address.trim_end_matches('>').trim().to_string(),
        None => one.to_string(),
    }
}

/// The open mailbox after the list changed: whether Scheduled, open now, is to give way to
/// the Inbox (nothing waits there any more).
pub fn leaves(open: bool, waiting: usize) -> bool {
    open && waiting == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, at: i64, account: Option<&str>) -> Scheduled {
        Scheduled {
            draft_id: id.into(),
            at_ms: at,
            subject: format!("s-{id}"),
            account: account.map(str::to_string),
        }
    }

    #[test]
    fn only_the_shown_accounts_unless_every_account() {
        let a = vec![item("d1", 30, None), item("d2", 10, Some("b"))];
        let b = vec![item("d3", 20, None)];
        let lists = || [("a", a.as_slice()), ("b", b.as_slice())];
        let of_a: Vec<_> = waiting(lists(), "a", false)
            .into_iter()
            .map(|w| w.item.draft_id)
            .collect();
        assert_eq!(of_a, ["d1"]);
        let of_b: Vec<_> = waiting(lists(), "b", false)
            .into_iter()
            .map(|w| (w.item.draft_id, w.keeper))
            .collect();
        // Kept by a for b's draft, and b's own: soonest first.
        assert_eq!(
            of_b,
            [
                ("d2".to_string(), "a".to_string()),
                ("d3".into(), "b".into())
            ]
        );
        let all: Vec<_> = waiting(lists(), "a", true)
            .into_iter()
            .map(|w| w.item.draft_id)
            .collect();
        assert_eq!(all, ["d2", "d3", "d1"]);
    }

    #[test]
    fn each_draft_once_and_unsaved_ones_left_out() {
        let a = vec![item("d1", 10, None), item("", 5, None)];
        let again = vec![item("d1", 10, Some("a"))];
        let found = waiting([("a", a.as_slice()), ("b", again.as_slice())], "a", true);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].item.draft_id, "d1");
    }

    #[test]
    fn soonest_first_then_by_subject() {
        let a = vec![
            item("z", 50, None),
            item("b", 20, None),
            item("a", 20, None),
        ];
        let order: Vec<_> = waiting([("a", a.as_slice())], "a", false)
            .into_iter()
            .map(|w| w.item.draft_id)
            .collect();
        assert_eq!(order, ["a", "b", "z"]);
    }

    #[test]
    fn scheduled_shows_only_with_something_waiting() {
        assert_eq!(count(0), None);
        assert_eq!(count(2).as_deref(), Some("2"));
        assert!(leaves(true, 0));
        assert!(!leaves(true, 1));
        assert!(!leaves(false, 0));
    }

    #[test]
    fn the_time_spot_says_when_it_sends() {
        let day = 24 * 60 * 60 * 1000;
        assert_eq!(
            sends_label(2 * day, 0, "Mon 9:00 AM", "Dec 1"),
            "Sends Mon 9:00 AM"
        );
        assert_eq!(
            sends_label(9 * day, 0, "Mon 9:00 AM", "Dec 10"),
            "Sends Dec 10"
        );
    }

    #[test]
    fn recipients_and_preview() {
        assert_eq!(
            people("\"Ruiz, Ana\" <ana@example.com>, ben@example.com"),
            [
                ("Ruiz, Ana".to_string(), "ana@example.com".to_string()),
                (String::new(), "ben@example.com".to_string())
            ]
        );
        assert_eq!(
            preview("Hi Ana,\n\n  See you Monday.  \n"),
            "Hi Ana, See you Monday."
        );
        let long = "word ".repeat(60);
        assert!(preview(&long).ends_with('…') && preview(&long).chars().count() <= 141);
    }

    #[test]
    fn the_sender_line_names_the_recipients() {
        assert_eq!(
            to_line("Ana Ruiz <ana@example.com>, ben@example.com", ""),
            "To: Ana Ruiz, ben@example.com"
        );
        assert_eq!(
            to_line("\"Kim\" <kim@example.com>", "<lee@example.com>"),
            "To: Kim, lee@example.com"
        );
        assert_eq!(
            to_line("\"Ruiz, Ana\" <ana@example.com>", ""),
            "To: Ruiz, Ana"
        );
        assert_eq!(to_line(" ", ""), "To: (no recipients)");
    }
}

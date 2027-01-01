//! Variables in templates (`templates.rs`): `{{year}}`, `{{to_first_name}}` and the like,
//! filled in as a template is put into a message. The template keeps them as written. Any
//! other name, `{{amount}}`, is one of the user's own, and Send asks about those still there.

use chrono::{DateTime, Datelike, Days, Local, Months};

use super::*;
use crate::when;

/// Every variable Nimbra fills in, in the order Settings lists them. The same in every language, so a
/// template still works after the language changes.
pub(super) const NAMES: [&str; 17] = [
    "date",
    "date_iso",
    "time",
    "weekday",
    "day",
    "month",
    "month_number",
    "prev_month",
    "next_month",
    "year",
    "week",
    "tomorrow",
    "to_name",
    "to_first_name",
    "to_email",
    "my_name",
    "my_email",
];

/// The variables as they are typed: "{{date}}, {{time}}".
pub(super) fn typed(names: impl IntoIterator<Item = impl std::fmt::Display>) -> String {
    names
        .into_iter()
        .map(|name| format!("{{{{{name}}}}}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `text` with each variable replaced by what `value` gives for its name, or else by its
/// backup, `{{to_name|there}}`. One with neither, and anything else in braces, stays as
/// written. Values are not searched again.
fn fill(text: &str, mut value: impl FnMut(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("{{") {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let found = variable(rest).and_then(|v| Some((value(&v.name).or(v.backup)?, v.length)));
        match found {
            Some((filled, length)) => {
                out.push_str(&filled);
                rest = &rest[length..];
            }
            // One brace only: "{{{year}}" has the variable after its first.
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

struct Variable {
    name: String,
    backup: Option<String>,
    /// In the text, with the braces.
    length: usize,
}

/// The variable `text` starts with.
fn variable(text: &str) -> Option<Variable> {
    let inside = text.strip_prefix("{{")?;
    let end = inside.find(['{', '}', '<'])?;
    if !inside[end..].starts_with("}}") {
        return None;
    }
    // The editor writes some spaces as no-break ones, in HTML as the entity.
    let written = inside[..end].replace("&nbsp;", " ").replace('\u{a0}', " ");
    let (name, backup) = match written.split_once('|') {
        Some((name, backup)) => (name.trim(), Some(backup.trim().to_string())),
        None => (written.trim(), None),
    };
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | ' ');
    if !name.starts_with(char::is_alphabetic) || !name.chars().all(allowed) {
        return None;
    }
    let known = NAMES.into_iter().find(|n| n.eq_ignore_ascii_case(name));
    Some(Variable {
        name: known.unwrap_or(name).to_string(),
        backup,
        length: end + 4,
    })
}

/// The variables `texts` have, each once. Copies only their names: a template can hold large
/// pictures, and Save as template asks on every frame.
pub(super) fn used<'a>(texts: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut names = Vec::new();
    for text in texts {
        for (at, _) in text.match_indices('{') {
            if let Some(found) = variable(&text[at..])
                && !names.contains(&found.name)
            {
                names.push(found.name);
            }
        }
    }
    names
}

/// What a date or time variable says at `now`, and `None` for the others.
fn of_moment(name: &str, now: DateTime<Local>) -> Option<String> {
    Some(match name {
        "date" => when::local(now, when::DAY_MONTH_YEAR),
        "date_iso" => now.format("%Y-%m-%d").to_string(),
        "time" => when::local(now, when::TIME),
        "weekday" => when::local(now, when::FULL_WEEKDAY),
        "day" => now.day().to_string(),
        "month" => when::local(now, when::MONTH),
        "month_number" => now.month().to_string(),
        // With the year: in January the month before is in another one.
        "prev_month" => when::day(
            now.date_naive().checked_sub_months(Months::new(1))?,
            when::MONTH_YEAR,
        ),
        "next_month" => when::day(
            now.date_naive().checked_add_months(Months::new(1))?,
            when::MONTH_YEAR,
        ),
        "year" => now.year().to_string(),
        "week" => now.iso_week().week().to_string(),
        "tomorrow" => when::day(
            now.date_naive().checked_add_days(Days::new(1))?,
            when::DAY_MONTH_YEAR,
        ),
        _ => return None,
    })
}

/// "Ana Lima", "Lima, Ana", "Dr. Ana Lima" and "Ana Lima, PhD" are all Ana. A name written
/// family name first, without a comma, gives the family name: nothing in it says so.
fn first_name(name: &str) -> Option<String> {
    const AFTER: [&str; 12] = [
        "phd", "md", "mba", "cpa", "esq", "jr", "sr", "ii", "iii", "inc", "ltd", "llc",
    ];
    let given = match name.split_once(',') {
        Some((before, after)) => {
            let word = after.split([' ', ',']).find(|w| !w.is_empty());
            let word = word.unwrap_or_default().replace('.', "").to_lowercase();
            if word.is_empty() || AFTER.contains(&word.as_str()) {
                before
            } else {
                after
            }
        }
        None => name,
    };
    // A title is a word with a full stop. One letter with it is an initial.
    let title = |word: &str| word.ends_with('.') && word.chars().count() > 2;
    given
        .split_whitespace()
        .find(|word| !title(word))
        .map(str::to_string)
}

impl Composer {
    /// The variables still in what was typed. A quoted message's own braces don't count.
    fn unfilled(&self, cx: &App) -> Vec<String> {
        used([self.subject.read(cx).text().as_str(), &self.typed(cx)])
    }

    /// Asks before it goes when a variable is still there that Send anyway did not let
    /// through: true, with the send kept for the reminder (`ask_unfilled`).
    pub(super) fn has_unfilled(&mut self, at: Option<i64>, cx: &App) -> bool {
        let left = self.unfilled(cx);
        let ask = left.iter().any(|name| !self.sent_unfilled.contains(name));
        self.ask_unfilled = ask.then_some(at);
        if ask {
            self.forgot = None;
            self.attach_checked = false;
        }
        ask
    }

    /// Lets the reminder go once all are filled in, so one typed later doesn't bring it
    /// back with the time Send later had then.
    pub(super) fn variables_changed(&mut self, cx: &App) {
        if self.ask_unfilled.is_some() && self.unfilled(cx).is_empty() {
            self.ask_unfilled = None;
        }
    }
}

impl Nimbra {
    /// Send anyway: the variables still there go as they are.
    pub(super) fn send_unfilled(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        let Some(at) = composer.ask_unfilled.take() else {
            return;
        };
        composer.sent_unfilled = composer.unfilled(cx);
        match at {
            Some(at) => self.schedule_send(at, cx),
            None => self.send_mail(cx),
        }
    }

    /// Send found variables still there: what the reminder says, and its buttons. None once
    /// they are filled in.
    pub(super) fn unfilled_reminder(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<(SharedString, AnyElement)> {
        use crate::ui::{ButtonKind, button};
        let composer = self.compose.as_ref()?;
        composer.ask_unfilled?;
        let left = composer.unfilled(cx);
        if left.is_empty() {
            return None;
        }
        let buttons = div()
            .flex()
            .gap(dp(8.))
            .pt(dp(10.))
            .child(
                button(t, ButtonKind::Secondary, &t!("compose-cancel"), None)
                    .id("unfilled-cancel")
                    .a11y_button(t!("compose-cancel"))
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(composer) = &mut this.compose {
                            composer.ask_unfilled = None;
                        }
                        this.back_to_message(cx);
                        cx.notify();
                    })),
            )
            .child(
                button(t, ButtonKind::Primary, &t!("compose-send-anyway"), None)
                    .id("unfilled-send")
                    .a11y_button(t!("compose-send-anyway"))
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| this.send_unfilled(cx))),
            );
        let said = t!("template-variables-left", names = typed(left));
        Some((said, buttons.into_any_element()))
    }

    /// A template's `subject` and `html` with their variables filled in for the message
    /// being written, and those of `NAMES` that had nothing to say.
    pub(super) fn filled_template(
        &self,
        subject: &str,
        html: &str,
        cx: &App,
    ) -> (String, String, Vec<String>) {
        let now = when::now_local();
        let value = |name: &str| {
            of_moment(name, now)
                .or_else(|| self.person_variable(name, cx).filter(|v| !v.is_empty()))
        };
        let subject = fill(subject, value);
        // A backup is HTML already.
        let html = fill(html, |name| {
            value(name).map(|v| crate::editor::html_escaped(&v))
        });
        let mut missing = used([subject.as_str(), &html]);
        missing.retain(|name| NAMES.contains(&name.as_str()));
        (subject, html, missing)
    }

    /// What the variables about people say: the first person in To, and who the message is
    /// from.
    fn person_variable(&self, name: &str, cx: &App) -> Option<String> {
        let composer = self.compose.as_ref()?;
        let account = self.compose_from()?;
        let recipient = || {
            super::send_window::people(&composer.recipients(Field::To, cx))
                .into_iter()
                .next()
                .filter(|(_, address)| mail::is_address(address))
        };
        // The name learnt from mail, never Apple Contacts': what the user calls someone
        // there is private, and this is sent.
        let recipient_name = || {
            let (name, address) = recipient()?;
            if !name.is_empty() {
                return Some(name);
            }
            self.client_for(Some(&account))?
                .contacts()?
                .name_of(&address)
        };
        match name {
            "to_name" => recipient_name(),
            "to_first_name" => first_name(&recipient_name()?),
            "to_email" => recipient().map(|(_, address)| address),
            "my_name" => match &composer.from {
                Some(from) => Some(from.name.clone()),
                None => self.account_ref(&account).map(|a| a.name.clone()),
            },
            "my_email" => self.compose_address(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone};

    fn year(name: &str) -> Option<String> {
        (name == "year").then(|| "2026".to_string())
    }

    #[test]
    fn a_variable_is_filled_in_however_it_is_typed() {
        assert_eq!(fill("© {{year}}, {{ Year }}", year), "© 2026, 2026");
        assert_eq!(fill("{{&nbsp;year&nbsp;}}", year), "2026");
        assert_eq!(fill("{{{year}}}", year), "{2026}");
    }

    #[test]
    fn anything_else_in_braces_stays_as_written() {
        for text in [
            "{{amount}}",
            "{{to_name}}",
            "{{1st}}",
            "{{a.b}}",
            "{{|there}}",
            "{{year}",
            "{year}",
            "{{",
            "{{}}",
            "{{<b>year</b>}}",
        ] {
            assert_eq!(fill(text, year), text);
        }
    }

    #[test]
    fn a_value_is_not_searched_for_variables() {
        let value = |_: &str| Some("{{year}}".to_string());
        assert_eq!(fill("{{to_name}}", value), "{{year}}");
    }

    #[test]
    fn a_backup_is_used_only_without_a_value() {
        assert_eq!(fill("{{year|then}}", year), "2026");
        assert_eq!(fill("Hi {{to_name | you there}}", year), "Hi you there");
        assert_eq!(fill("Hi{{to_name|}}", year), "Hi");
    }

    #[test]
    fn each_variable_is_found_once_the_users_own_too() {
        let texts = [
            "{{To_Name}} {{amount}} {{{year}}} {{#if}}",
            "{{amount|5}} {{due&nbsp;date}} {{due\u{a0}date}} {{összeg}}",
        ];
        let names = ["to_name", "amount", "year", "due date", "összeg"];
        assert_eq!(used(texts), names);
    }

    #[test]
    fn the_months_around_say_their_year() {
        let says = |name, y, m, d| {
            let now = Local.with_ymd_and_hms(y, m, d, 9, 5, 0).unwrap();
            of_moment(name, now).unwrap_or_default()
        };
        let month = |y, m| when::day(NaiveDate::from_ymd_opt(y, m, 1).unwrap(), when::MONTH_YEAR);
        assert_eq!(says("prev_month", 2027, 1, 31), month(2026, 12));
        assert_eq!(says("next_month", 2026, 12, 31), month(2027, 1));
        // February has no day 31.
        assert_eq!(says("next_month", 2027, 1, 31), month(2027, 2));
        assert_eq!(says("prev_month", 2027, 3, 31), month(2027, 2));
    }

    #[test]
    fn the_last_day_of_a_year_says_its_week_and_the_next_year_tomorrow() {
        let now = Local.with_ymd_and_hms(2026, 12, 31, 9, 5, 0).unwrap();
        let says = |name| of_moment(name, now).unwrap_or_default();
        assert_eq!(says("date_iso"), "2026-12-31");
        assert_eq!(says("day"), "31");
        assert_eq!(says("month_number"), "12");
        assert_eq!(says("year"), "2026");
        assert_eq!(says("week"), "53");
        assert!(says("tomorrow").contains("2027"), "{}", says("tomorrow"));
    }

    #[test]
    fn a_first_name_is_found_beside_titles_and_in_either_order() {
        for name in [
            "Ana Lima",
            "Lima, Ana",
            "Garcia Lima, Ana",
            "Dr. Ana Lima",
            "Ana Lima, PhD",
            "Ana Lima, Ph.D.",
            "Ana Lima,",
        ] {
            assert_eq!(first_name(name).as_deref(), Some("Ana"), "{name}");
        }
        assert_eq!(first_name("J. Smith").as_deref(), Some("J."));
        assert_eq!(first_name("Acme, Inc.").as_deref(), Some("Acme"));
        assert_eq!(first_name(" "), None);
    }
}

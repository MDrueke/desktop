//! Smart mailboxes: searches kept under a name in the sidebar, made of conditions as Apple
//! Mail's are. Nothing is moved or copied: each lists the mail its conditions take, wherever
//! it is. `search` is what the accounts are asked, which may find more than the conditions
//! take (no server looks for "begins with"); `takes` settles each row.

use nimbra_core::listing::{Header, Row};
use nimbra_core::query::{Flag, Group, Place, Query, Term, What, When, haystack, starts_a_word};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, PoisonError};

use crate::store::Store;

/// The mailboxes every account has, as a condition keeps their names.
pub const PLACES: [&str; 5] = ["Inbox", "Sent", "Drafts", "Trash", "Spam"];

/// What a condition looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Message,
    From,
    Recipient,
    Subject,
    Received,
    Account,
    Flagged,
    Unflagged,
    Read,
    Unread,
    InMailbox,
    NotInMailbox,
    Attachments,
    AttachmentName,
}

/// How it matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum How {
    Contains,
    ContainsNot,
    Begins,
    Ends,
    Is,
    IsNot,
    Today,
    /// In the last so many days.
    Within,
    NotWithin,
}

impl Field {
    /// In the order they are offered.
    pub const ALL: [Field; 14] = [
        Field::Message,
        Field::From,
        Field::Recipient,
        Field::Subject,
        Field::Received,
        Field::Account,
        Field::Flagged,
        Field::Unflagged,
        Field::Read,
        Field::Unread,
        Field::InMailbox,
        Field::NotInMailbox,
        Field::Attachments,
        Field::AttachmentName,
    ];

    /// The ways it can match, the first one it starts with; none where there is no choice.
    pub fn hows(self) -> &'static [How] {
        match self {
            Field::From | Field::Recipient | Field::Subject | Field::AttachmentName => &[
                How::Contains,
                How::ContainsNot,
                How::Begins,
                How::Ends,
                How::Is,
            ],
            // Its whole text is only the servers' to look through.
            Field::Message => &[How::Contains, How::ContainsNot],
            Field::Received => &[How::Today, How::Within, How::NotWithin],
            Field::Account => &[How::Is, How::IsNot],
            _ => &[],
        }
    }

    /// Whether its value is one of a list (an account, a mailbox) rather than typed.
    pub fn chosen(self) -> bool {
        matches!(
            self,
            Field::Account | Field::InMailbox | Field::NotInMailbox
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub field: Field,
    pub how: How,
    /// The words, the days, or the account or mailbox chosen.
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartMailbox {
    pub id: String,
    pub name: String,
    /// Any one of the conditions is enough; false for all of them.
    pub any: bool,
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub trash: bool,
    #[serde(default)]
    pub sent: bool,
}

/// What of a row's account its conditions are read with.
pub struct About<'a> {
    pub account: &'a str,
    pub own: &'a [String],
    pub state: State<'a>,
    /// The id a mailbox of this name has on it.
    pub label: &'a dyn Fn(&str) -> Option<String>,
}

/// What reading, starring or filing a row changes. Apart from the row, so that one listed is
/// still judged as it was then (`Nimbra::smart_takes`).
#[derive(Clone, Copy)]
pub struct State<'a> {
    pub unread: bool,
    pub starred: bool,
    pub labels: &'a [String],
}

impl<'a> State<'a> {
    pub fn of(row: &'a Row) -> Self {
        State {
            unread: row.unread,
            starred: row.starred,
            labels: &row.labels,
        }
    }
}

fn term(what: What) -> Term {
    Term { not: false, what }
}

fn not(what: What) -> Term {
    Term { not: true, what }
}

/// Three answers as `Query::matches` gives them: None where what is known cannot tell.
fn any_of(answers: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut unsure = false;
    for answer in answers {
        match answer {
            Some(true) => return Some(true),
            Some(false) => {}
            None => unsure = true,
        }
    }
    (!unsure).then_some(false)
}

fn place(name: &str) -> Place {
    match name.to_lowercase().as_str() {
        "inbox" => Place::Inbox,
        "sent" => Place::Sent,
        "drafts" => Place::Drafts,
        "trash" => Place::Trash,
        "spam" => Place::Spam,
        _ => Place::Named(name.to_string()),
    }
}

fn headers(row: &Row) -> impl Iterator<Item = &Header> {
    std::iter::once(&row.header).chain(row.earlier.iter().map(|e| &e.header))
}

impl Condition {
    pub fn blank(field: Field) -> Self {
        Condition {
            field,
            how: field.hows().first().copied().unwrap_or(How::Is),
            value: String::new(),
        }
    }

    pub fn has_value(&self) -> bool {
        match self.field {
            Field::Received => self.how != How::Today,
            field => field.chosen() || !field.hows().is_empty(),
        }
    }

    fn words(&self) -> String {
        self.value.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn days(&self) -> Option<u32> {
        self.value
            .trim()
            .parse()
            .ok()
            .filter(|n| (1..=3650).contains(n))
    }

    /// Whether there is enough of it to look for.
    pub fn ready(&self) -> bool {
        match self.field {
            _ if !self.has_value() => true,
            Field::Received => self.days().is_some(),
            _ => !self.words().is_empty(),
        }
    }

    /// Whether a search can name its mailbox: `in:Archive` or `in:Starred` is read as
    /// something else, not as a mailbox of that name.
    fn nameable(&self) -> bool {
        let query = Query {
            groups: vec![Group(vec![term(What::In(place(&self.value)))])],
        };
        Query::parse(&query.to_string()).is_ok_and(|read| read == query)
    }

    /// The searches that together find what it takes (each all of its terms), and maybe more.
    fn searches(&self) -> Vec<Vec<Term>> {
        let words = self.words();
        let out = self.how == How::ContainsNot;
        let text = |what: fn(String) -> What| {
            let what = what(words.clone());
            vec![vec![if out { not(what) } else { term(what) }]]
        };
        match self.field {
            Field::Message => text(What::Text),
            Field::From => text(What::From),
            Field::Subject => text(What::Subject),
            Field::AttachmentName => text(What::Filename),
            Field::Recipient if out => {
                vec![vec![not(What::To(words.clone())), not(What::Cc(words))]]
            }
            Field::Recipient => vec![
                vec![term(What::To(words.clone()))],
                vec![term(What::Cc(words))],
            ],
            Field::Received => {
                let day = When::Ago(self.days().unwrap_or(0), 'd');
                vec![vec![term(match self.how {
                    How::Today => What::Since(When::Ago(0, 'd')),
                    How::NotWithin => What::Before(day),
                    _ => What::Since(day),
                })]]
            }
            // No search says which account: everything, settled row by row.
            Field::Account => vec![Vec::new()],
            // Nor names every mailbox.
            Field::Flagged => vec![vec![term(What::Is(Flag::Starred))]],
            Field::Unflagged => vec![vec![not(What::Is(Flag::Starred))]],
            Field::Read => vec![vec![term(What::Is(Flag::Read))]],
            Field::Unread => vec![vec![term(What::Is(Flag::Unread))]],
            Field::InMailbox | Field::NotInMailbox if !self.nameable() => vec![Vec::new()],
            Field::InMailbox => vec![vec![term(What::In(place(&self.value)))]],
            Field::NotInMailbox => vec![vec![not(What::In(place(&self.value)))]],
            Field::Attachments => vec![vec![term(What::Attachment)]],
        }
    }

    /// Whether it can take mail of the account with this address.
    fn asks(&self, email: &str) -> bool {
        self.field != Field::Account
            || email.eq_ignore_ascii_case(self.value.trim()) == (self.how == How::Is)
    }

    /// Whether `row` matches; None where what is known of it here cannot tell.
    fn holds(&self, row: &Row, about: &About) -> Option<bool> {
        let asked = self.words().to_lowercase();
        let fits = |text: &str| {
            let text = text.trim().to_lowercase();
            match self.how {
                How::Begins => text.starts_with(&asked),
                How::Ends => text.ends_with(&asked),
                How::Is => text == asked,
                _ => text.contains(&asked),
            }
        };
        let out = self.how == How::ContainsNot;
        // Found is sure; not found only once every message's headers are here (the sample's
        // always are).
        let known = |found: bool| (found || row.loaded || row.id.is_none()).then_some(found != out);
        let person = |p: &nimbra_core::mail::Person| {
            fits(&p.address) || (!p.name.is_empty() && fits(&p.name))
        };
        let today = nimbra_core::query::today();
        let day = || {
            chrono::DateTime::from_timestamp_millis(row.timestamp_ms)
                .map(|t| t.with_timezone(&chrono::Local).date_naive())
        };
        match self.field {
            Field::Message => starts_a_word(&haystack(row), &asked).then_some(!out),
            Field::From => known(
                fits(&row.sender)
                    || (!row.sender_address.is_empty() && fits(&row.sender_address))
                    || headers(row).any(|h| person(&h.from)),
            ),
            Field::Recipient => known(headers(row).any(|h| h.to.iter().chain(&h.cc).any(person))),
            Field::Subject => Some(fits(&row.subject) != out),
            Field::Received => {
                let since = |n: u32| Some(day()? >= When::Ago(n, 'd').day(today)?);
                match self.how {
                    How::Today => since(0),
                    How::NotWithin => since(self.days()?).map(|yes| !yes),
                    _ => since(self.days()?),
                }
            }
            Field::Account => Some(self.asks(about.account)),
            Field::Flagged => Some(about.state.starred),
            Field::Unflagged => Some(!about.state.starred),
            Field::Read => Some(!about.state.unread),
            Field::Unread => Some(about.state.unread),
            Field::InMailbox | Field::NotInMailbox => {
                let id = match place(&self.value) {
                    Place::Inbox => Some("INBOX".to_string()),
                    Place::Sent => Some("SENT".to_string()),
                    Place::Drafts => Some("DRAFT".to_string()),
                    Place::Trash => Some("TRASH".to_string()),
                    Place::Spam => Some("SPAM".to_string()),
                    // An account without it has nothing in it.
                    _ => (about.label)(self.value.trim()),
                };
                let inside = id.is_some_and(|id| about.state.labels.contains(&id));
                Some(inside == (self.field == Field::InMailbox))
            }
            Field::Attachments => match (row.has_attachments, row.has_invite) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (files, _) => files,
            },
            Field::AttachmentName => known(
                headers(row)
                    .flat_map(|h| &h.attachments)
                    .any(|file| fits(&file.name)),
            ),
        }
    }
}

/// The most searches a mailbox is split in to be counted.
const MOST_SEARCHES: usize = 48;

/// Added to a mailbox's search for its unread alone.
pub const UNREAD: &str = " is:unread";

impl SmartMailbox {
    pub fn ready(&self) -> bool {
        !self.name.trim().is_empty()
            && !self.conditions.is_empty()
            && self.conditions.iter().all(Condition::ready)
    }

    /// Whether its search is one the engine takes, its unread ones alone too: past so many
    /// conditions or characters it is refused, and the mailbox could not open.
    pub fn fits(&self) -> bool {
        Query::parse(&(self.search() + UNREAD)).is_ok()
    }

    /// Whether it can take mail of the account with this address: the others need not be asked.
    pub fn asks(&self, email: &str) -> bool {
        self.any || self.conditions.iter().all(|c| c.asks(email))
    }

    /// The searches that together find all it takes, for the kept mail: its index answers no
    /// search whose every word is in an `OR` of people. Empty when that would be too many.
    pub fn searches(&self) -> Vec<Query> {
        let each = self.conditions.iter().map(Condition::searches);
        let all: Vec<Vec<Term>> = if self.any {
            each.flatten().collect()
        } else {
            each.fold(vec![Vec::new()], |so_far, next| {
                so_far
                    .iter()
                    .flat_map(|a| next.iter().map(move |b| [a.clone(), b.clone()].concat()))
                    .take(MOST_SEARCHES + 1)
                    .collect()
            })
        };
        if all.len() > MOST_SEARCHES {
            return Vec::new();
        }
        all.into_iter()
            .map(|terms| {
                self.placed(Query {
                    groups: terms.into_iter().map(|t| Group(vec![t])).collect(),
                })
            })
            .collect()
    }

    /// The one search every account is asked, as the search field has it.
    pub fn search(&self) -> String {
        let either = |ways: Vec<Vec<Term>>| -> Vec<Group> {
            ways.into_iter()
                .fold(vec![Group(Vec::new())], |so_far, way| {
                    so_far
                        .iter()
                        .flat_map(|g| {
                            way.iter()
                                .map(move |t| Group([g.0.clone(), vec![t.clone()]].concat()))
                        })
                        // Fewer groups find more, which `takes` settles.
                        .take(MOST_SEARCHES)
                        .collect()
                })
        };
        let groups = if self.any {
            either(
                self.conditions
                    .iter()
                    .flat_map(Condition::searches)
                    .collect(),
            )
        } else {
            (self.conditions.iter())
                .flat_map(|condition| either(condition.searches()))
                .collect()
        };
        self.placed(Query { groups }).to_string()
    }

    /// `query` with where it looks: a search that says so itself, or has nothing else to go
    /// by, is asked to leave out Trash and Spam, which others do unasked.
    fn placed(&self, mut query: Query) -> Query {
        let empty = query.groups.is_empty();
        let mut add = |terms: &[Term]| {
            let groups = terms.iter().map(|t| Group(vec![t.clone()]));
            query.groups.extend(groups)
        };
        if self.trash {
            add(&[term(What::In(Place::Anywhere)), not(What::In(Place::Spam))]);
        } else if empty {
            add(&[
                term(What::In(Place::Anywhere)),
                not(What::In(Place::Trash)),
                not(What::In(Place::Spam)),
            ]);
        } else if query.has_place() {
            let asked = |query: &Query, place: Place| {
                query
                    .terms()
                    .any(|t| !t.not && t.what == What::In(place.clone()))
            };
            for place in [Place::Trash, Place::Spam] {
                if !asked(&query, place.clone()) {
                    query.groups.push(Group(vec![not(What::In(place))]));
                }
            }
        }
        query
    }

    /// Whether it lists `row`; None where what is known of it here cannot tell.
    pub fn takes(&self, row: &Row, about: &About) -> Option<bool> {
        // Only what was written here: a conversation with one's own reply in it is not, nor
        // mail to oneself, which came in as any other.
        let came = about.state.labels.iter().any(|l| l == "INBOX");
        if !self.sent && !came && (row.loaded || row.thread.is_none()) {
            let own = |address: &str| about.own.iter().any(|o| o.eq_ignore_ascii_case(address));
            let mut from = headers(row).map(|h| h.from.address.as_str());
            if from.all(|address| !address.is_empty() && own(address)) {
                return Some(false);
            }
        }
        let each = self.conditions.iter().map(|c| c.holds(row, about));
        if self.any {
            any_of(each)
        } else {
            any_of(each.map(|yes| yes.map(|yes| !yes))).map(|yes| !yes)
        }
    }
}

/// Their store, and the record in it. Lowercase letters only, 16 at most: the engine opens
/// no other name.
const RECORD: &str = "smartmailboxes";

struct Kept {
    /// None in test copies and screenshots, which keep theirs in memory only.
    store: Option<Arc<Store>>,
    list: Vec<SmartMailbox>,
}

/// None until read from the store: nothing is saved before, so a saved list is never
/// overwritten by an empty one.
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn kept<T>(f: impl FnOnce(&mut Option<Kept>) -> T) -> T {
    f(&mut KEPT.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Reads them from their store, once. Blocking (the keychain): off the main thread.
pub fn load() {
    let store = if crate::window_frame::kept() && !cfg!(test) {
        match Store::open_shared(RECORD) {
            Ok(store) => Some(Arc::new(store)),
            Err(error) => {
                eprintln!("nimbra: the smart mailboxes could not be opened: {error:#}");
                return;
            }
        }
    } else {
        None
    };
    let list = store
        .as_ref()
        .and_then(|s| s.load::<Vec<SmartMailbox>>(RECORD))
        .unwrap_or_default();
    kept(|k| {
        k.get_or_insert(Kept { store, list });
    });
    crate::integration::post(crate::integration::Event::SmartMailboxes);
}

/// The smart mailboxes, in the sidebar's order; none before they are read.
pub fn all() -> Vec<SmartMailbox> {
    kept(|k| k.as_ref().map(|k| k.list.clone()).unwrap_or_default())
}

/// The one kept under `id`.
pub fn with_id(id: String) -> Option<SmartMailbox> {
    all().into_iter().find(|mailbox| mailbox.id == id)
}

/// Whether there is any, without copying them.
pub fn any() -> bool {
    kept(|k| k.as_ref().is_some_and(|k| !k.list.is_empty()))
}

/// Them all, for a backup; None before they are read.
pub fn for_backup() -> Option<Vec<SmartMailbox>> {
    kept(|k| k.as_ref().map(|k| k.list.clone()))
}

/// Changes the list with `f` and keeps it. Whether it did: never before it is read.
pub fn change(f: impl FnOnce(&mut Vec<SmartMailbox>)) -> bool {
    let changed = kept(|k| {
        let k = k.as_mut()?;
        f(&mut k.list);
        Some(k.store.clone().map(|store| (store, k.list.clone())))
    });
    let Some(to_save) = changed else {
        return false;
    };
    if let Some((store, list)) = to_save {
        store.save_soon(RECORD, list);
    }
    crate::integration::post(crate::integration::Event::SmartMailboxes);
    true
}

/// `list`, in memory, in place of what is kept (screenshots).
pub fn show_sample(list: Vec<SmartMailbox>) {
    kept(|k| *k = Some(Kept { store: None, list }));
}

/// The screenshots', on the sample mail.
pub fn samples() -> Vec<SmartMailbox> {
    let mailbox = |id: &str, name: &str, any, conditions: &[(Field, How, &str)]| SmartMailbox {
        id: id.into(),
        name: name.into(),
        any,
        conditions: conditions
            .iter()
            .map(|(field, how, value)| Condition {
                field: *field,
                how: *how,
                value: value.to_string(),
            })
            .collect(),
        trash: false,
        sent: false,
    };
    use Field::{Attachments, From, Recipient, Subject, Unread};
    vec![
        mailbox(
            "launch",
            "Launch",
            true,
            &[
                (Recipient, How::Contains, "launch@northwind.studio"),
                (Subject, How::Contains, "launch"),
            ],
        ),
        mailbox(
            "studio",
            "Northwind Studio",
            false,
            &[(From, How::Ends, "@northwind.studio")],
        ),
        mailbox(
            "payouts",
            "Payouts",
            false,
            &[(Subject, How::Ends, "payout"), (Unread, How::Is, "")],
        ),
        mailbox("files", "With files", false, &[(Attachments, How::Is, "")]),
    ]
}

pub fn new_id() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    format!("{:x}", now.as_nanos())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nimbra_core::mail::Person;

    fn condition(field: Field, how: How, value: &str) -> Condition {
        Condition {
            field,
            how,
            value: value.into(),
        }
    }

    fn mailbox(any: bool, conditions: Vec<Condition>) -> SmartMailbox {
        SmartMailbox {
            id: "1".into(),
            name: "Emailings".into(),
            any,
            conditions,
            trash: false,
            sent: false,
        }
    }

    fn person(address: &str) -> Person {
        Person {
            address: address.into(),
            ..Default::default()
        }
    }

    fn row(from: &str, to: &str, cc: &str) -> Row {
        let mut row = Row {
            loaded: true,
            subject: "Weekly report".into(),
            ..Default::default()
        };
        row.header.from = person(from);
        row.header.to = vec![person(to)];
        row.header.cc = vec![person(cc)];
        row
    }

    fn takes(mailbox: &SmartMailbox, row: &Row) -> Option<bool> {
        mailbox.takes(
            row,
            &About {
                account: "me@example.com",
                own: &["me@example.com".into()],
                state: State::of(row),
                label: &|_| None,
            },
        )
    }

    fn emailings() -> SmartMailbox {
        mailbox(
            true,
            vec![
                condition(Field::Recipient, How::Contains, "emailings@example.com"),
                condition(Field::Recipient, How::Contains, "emailings@example.org"),
            ],
        )
    }

    #[test]
    fn any_recipient_is_looked_for_in_to_and_cc() {
        let mailbox = emailings();
        assert_eq!(
            mailbox.search(),
            "to:emailings@example.com OR cc:emailings@example.com \
             OR to:emailings@example.org OR cc:emailings@example.org"
        );
        let other = "x@example.com";
        assert_eq!(
            takes(&mailbox, &row(other, "emailings@example.org", other)),
            Some(true)
        );
        assert_eq!(
            takes(&mailbox, &row(other, other, "emailings@example.com")),
            Some(true)
        );
        assert_eq!(takes(&mailbox, &row(other, other, other)), Some(false));
    }

    #[test]
    fn the_kept_mail_can_answer_each_of_its_searches() {
        use nimbra_core::mailstore::can_search;
        let searches = emailings().searches();
        assert_eq!(searches.len(), 4);
        assert!(searches.iter().all(can_search));
    }

    #[test]
    fn its_search_reads_back_as_it_was_written() {
        let mailbox = mailbox(
            false,
            vec![
                condition(Field::Subject, How::Contains, "weekly report"),
                condition(Field::Received, How::Within, "7"),
                condition(Field::Recipient, How::ContainsNot, "ana"),
            ],
        );
        let search = mailbox.search();
        assert_eq!(Query::parse(&search).unwrap().to_string(), search);
    }

    #[test]
    fn begins_ends_and_equals_are_settled_on_the_row() {
        let row = row("ana@example.com", "b@example.com", "c@example.com");
        let holds = |how, words: &str| {
            takes(
                &mailbox(false, vec![condition(Field::Subject, how, words)]),
                &row,
            )
        };
        assert_eq!(holds(How::Begins, "weekly"), Some(true));
        assert_eq!(holds(How::Begins, "report"), Some(false));
        assert_eq!(holds(How::Ends, "REPORT"), Some(true));
        assert_eq!(holds(How::Is, "weekly"), Some(false));
        assert_eq!(holds(How::Is, "weekly report"), Some(true));
        assert_eq!(holds(How::ContainsNot, "invoice"), Some(true));
    }

    #[test]
    fn all_needs_every_condition() {
        let row = row("ana@example.com", "b@example.com", "c@example.com");
        let both = |second: &str| {
            vec![
                condition(Field::From, How::Contains, "ana"),
                condition(Field::Subject, How::Contains, second),
            ]
        };
        assert_eq!(takes(&mailbox(false, both("report")), &row), Some(true));
        assert_eq!(takes(&mailbox(false, both("invoice")), &row), Some(false));
        assert_eq!(takes(&mailbox(true, both("invoice")), &row), Some(true));
    }

    #[test]
    fn only_ones_own_mail_is_left_out_as_sent() {
        let mut mailbox = emailings();
        let mine = row("me@example.com", "emailings@example.com", "c@example.com");
        assert_eq!(takes(&mailbox, &mine), Some(false));
        // Sent to oneself, it came in too.
        let mut came = mine.clone();
        came.labels = vec!["INBOX".into(), "SENT".into()];
        assert_eq!(takes(&mailbox, &came), Some(true));
        mailbox.sent = true;
        assert_eq!(takes(&mailbox, &mine), Some(true));
    }

    #[test]
    fn trash_and_spam_are_left_out_unless_asked() {
        let mut mailbox = mailbox(false, vec![condition(Field::InMailbox, How::Is, "Work")]);
        assert_eq!(mailbox.search(), "in:Work -in:trash -in:spam");
        mailbox.trash = true;
        assert_eq!(mailbox.search(), "in:Work in:anywhere -in:spam");
        mailbox.conditions = vec![condition(Field::Account, How::Is, "me@example.com")];
        mailbox.trash = false;
        assert_eq!(mailbox.search(), "in:anywhere -in:trash -in:spam");
    }

    #[test]
    fn a_mailbox_no_search_can_name_is_settled_on_the_row() {
        for name in ["Archive", "Starred", "Important"] {
            let mailbox = mailbox(false, vec![condition(Field::InMailbox, How::Is, name)]);
            assert_eq!(mailbox.search(), "in:anywhere -in:trash -in:spam", "{name}");
            let takes = |labels: &[&str]| {
                let mut row = row("ana@example.com", "b@example.com", "c@example.com");
                row.labels = labels.iter().map(|l| l.to_string()).collect();
                let about = About {
                    account: "me@example.com",
                    own: &[],
                    state: State::of(&row),
                    label: &|asked| (asked == name).then(|| "Label_1".into()),
                };
                mailbox.takes(&row, &about)
            };
            assert_eq!(takes(&["Label_1"]), Some(true), "{name}");
            assert_eq!(takes(&["INBOX"]), Some(false), "{name}");
        }
        let work = mailbox(
            false,
            vec![condition(Field::InMailbox, How::Is, "Work stuff")],
        );
        assert_eq!(work.search(), "in:\"Work stuff\" -in:trash -in:spam");
    }

    #[test]
    fn a_condition_on_the_account_leaves_the_others_unasked() {
        let account = |how| condition(Field::Account, how, "Me@example.com");
        let one = mailbox(
            false,
            vec![account(How::Is), Condition::blank(Field::Unread)],
        );
        assert!(one.asks("me@example.com") && !one.asks("work@example.com"));
        let not = mailbox(false, vec![account(How::IsNot)]);
        assert!(!not.asks("me@example.com") && not.asks("work@example.com"));
        // With any of them enough, the other condition may take it.
        let any = mailbox(
            true,
            vec![account(How::Is), Condition::blank(Field::Unread)],
        );
        assert!(any.asks("work@example.com"));
    }

    #[test]
    fn a_blank_condition_is_not_ready() {
        assert!(!Condition::blank(Field::Recipient).ready());
        assert!(Condition::blank(Field::Unread).ready());
        assert!(Condition::blank(Field::Received).ready());
        assert!(!condition(Field::Received, How::Within, "soon").ready());
        assert!(emailings().ready());
    }

    #[test]
    fn fits_leaves_room_for_unread_and_refuses_too_many_conditions() {
        let base = mailbox(false, vec![condition(Field::Subject, How::Contains, "a")]);
        let overhead = base.search().len() - 1;
        let max_value = nimbra_core::query::MAX_LEN - UNREAD.len() - overhead;
        let at_limit = mailbox(
            false,
            vec![condition(
                Field::Subject,
                How::Contains,
                &"a".repeat(max_value),
            )],
        );
        assert_eq!(
            at_limit.search().len() + UNREAD.len(),
            nimbra_core::query::MAX_LEN
        );
        assert!(at_limit.fits());

        let past_unread = mailbox(
            false,
            vec![condition(
                Field::Subject,
                How::Contains,
                &"a".repeat(max_value + 1),
            )],
        );
        assert!(Query::parse(&past_unread.search()).is_ok());
        assert!(!past_unread.fits());

        let many = mailbox(
            false,
            vec![condition(Field::Message, How::Contains, "a"); 65],
        );
        assert!(many.search().len() + UNREAD.len() <= nimbra_core::query::MAX_LEN);
        assert!(!many.fits());
    }
}

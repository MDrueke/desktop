//! Colour rules: tints for the conversations a list shows, by who wrote them, what they are
//! about and so on. This is the rules and their exact conditions only (no window, setting
//! or global), so it can move to the engine as it is.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use nimbra_core::query::{self, DateWords, Flag, Group, Place, Query, Term, What};

use crate::data::{Header, Row};
use crate::mail::{Authenticity, Bin, Person, ascii_domain};

/// The form the rules are kept in, for a later version to tell an old list by. It is not
/// read: rules from a newer version are taken one by one, as far as they read here.
const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tint {
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}

impl Tint {
    pub const ALL: [Tint; 8] = [
        Tint::Red,
        Tint::Orange,
        Tint::Yellow,
        Tint::Green,
        Tint::Teal,
        Tint::Blue,
        Tint::Purple,
        Tint::Pink,
    ];

    /// As it is kept.
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        match self {
            Tint::Red => "red",
            Tint::Orange => "orange",
            Tint::Yellow => "yellow",
            Tint::Green => "green",
            Tint::Teal => "teal",
            Tint::Blue => "blue",
            Tint::Purple => "purple",
            Tint::Pink => "pink",
        }
    }
}

/// One thing a conversation is judged by. `is`, `has`: whether it holds, or (false) does not.
/// One with more to it than is known here does not read: without that it would match more.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "field", rename_all = "lowercase", deny_unknown_fields)]
pub enum Condition {
    Sender {
        is: bool,
        #[serde(rename = "value")]
        address: String,
    },
    Domain {
        is: bool,
        #[serde(rename = "value")]
        domain: String,
    },
    Subject {
        #[serde(rename = "is")]
        has: bool,
        #[serde(rename = "value")]
        text: String,
    },
    Label {
        is: bool,
        #[serde(rename = "value")]
        name: String,
    },
    Attachment {
        #[serde(rename = "is")]
        has: bool,
    },
    /// Unread, or (false) read.
    Unread { is: bool },
}

/// When a rule applies: all its conditions hold, or a search finds the conversation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum When {
    All(Vec<Condition>),
    Search(String),
}

/// A rule with more to it than this version knows is not read: without it, the rule could
/// tint more than was meant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub on: bool,
    pub tint: Tint,
    pub when: When,
}

/// The rules in order: the first that matches a conversation tints it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColorRules {
    pub rules: Vec<Rule>,
}

impl Serialize for ColorRules {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Wire<'a> {
            version: u32,
            rules: &'a [Rule],
        }
        Wire {
            version: VERSION,
            rules: &self.rules,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ColorRules {
    /// A rule that does not read (a tint or field this version lacks) is skipped and the
    /// others stay. Anything but an object with a list of rules is an error, and so is a list
    /// of which none reads: that is not the same as having no rules.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Wire {
            rules: Vec<serde_json::Value>,
        }
        let wire = Wire::deserialize(deserializer)?;
        let some = !wire.rules.is_empty();
        let mut rules: Vec<Rule> = wire
            .rules
            .into_iter()
            .filter_map(|rule| serde_json::from_value(rule).ok())
            .collect();
        if some && rules.is_empty() {
            return Err(serde::de::Error::custom("no rule that reads"));
        }
        // A rule is changed and deleted by its id: in a file written by hand two may share one.
        let mut ids = std::collections::HashSet::new();
        for rule in &mut rules {
            if rule.id.is_empty() || !ids.insert(rule.id.clone()) {
                rule.id = new_id();
            }
        }
        Ok(ColorRules { rules })
    }
}

/// What a row is judged with. `label`: the id a label name has on the row's account.
pub struct About<'a> {
    pub own: &'a [String],
    /// Sent and Drafts, which list who a conversation is to, not who it is from.
    pub lists_recipients: bool,
    pub today: chrono::NaiveDate,
    pub label: &'a dyn Fn(&str) -> Option<String>,
}

impl Condition {
    /// The condition as it is kept: its value tidied (an address or domain in lower case,
    /// a domain without what surrounds it in a pasted link or address), or `None` when the
    /// value is blank.
    pub fn clean(self) -> Option<Condition> {
        let kept = |text: &str| Some(text.trim().to_string()).filter(|t| !t.is_empty());
        match self {
            Condition::Sender { is, address } => {
                let address = bare_address(&address);
                (!address.is_empty()).then_some(Condition::Sender { is, address })
            }
            Condition::Domain { is, domain } => {
                let domain = bare_domain(&domain);
                (!domain.is_empty()).then_some(Condition::Domain { is, domain })
            }
            Condition::Subject { has, text } => {
                kept(&text).map(|text| Condition::Subject { has, text })
            }
            Condition::Label { is, name } => kept(&name).map(|name| Condition::Label { is, name }),
            whole @ (Condition::Attachment { .. } | Condition::Unread { .. }) => Some(whole),
        }
    }

    /// Whether its value, once cleaned, is one mail can have: a sender one whole address, a
    /// domain one domain. Anything else is no one's, so "is" would match no mail and "is not"
    /// that of every sender.
    pub fn can_match(&self) -> bool {
        let one = |text: &str| {
            !text.is_empty() && !text.contains(|c: char| c.is_whitespace() || ",;<>@".contains(c))
        };
        match self {
            Condition::Sender { address, .. } => address
                .rsplit_once('@')
                .is_some_and(|(name, host)| one(name) && one(host)),
            Condition::Domain { domain, .. } => one(domain),
            _ => true,
        }
    }
}

/// An address as typed, in lower case: what is between `<` and `>` when it has them.
fn bare_address(typed: &str) -> String {
    let typed = typed.trim();
    let typed = match (typed.rfind('<'), typed.rfind('>')) {
        (Some(open), Some(close)) if open < close => &typed[open + 1..close],
        _ => typed,
    };
    typed.trim().to_lowercase()
}

/// A domain from what was typed or pasted: an address, a link or the domain itself.
fn bare_domain(typed: &str) -> String {
    let typed = typed.trim();
    let typed = typed.split_once("://").map_or(typed, |(_, rest)| rest);
    let typed = typed.split(['/', '?', '#']).next().unwrap_or_default();
    let typed = typed.rsplit('@').next().unwrap_or_default();
    let typed = typed.split(':').next().unwrap_or_default();
    typed.trim().trim_matches('.').to_lowercase()
}

/// A domain as domains are compared: in lower case, an international one in its ASCII form
/// ("bücher.de" and "xn--bcher-kva.de" are one). One that has no such form is no domain, and
/// stays as it is.
fn plain_domain(domain: &str) -> String {
    let domain = domain.trim().trim_end_matches('.');
    if domain.is_ascii() {
        return domain.to_ascii_lowercase();
    }
    // An ending alone ("рф") is read only below another name.
    ascii_domain(domain)
        .or_else(|| {
            Some(
                ascii_domain(&format!("x.{domain}"))?
                    .strip_prefix("x.")?
                    .to_owned(),
            )
        })
        .unwrap_or_else(|| domain.to_lowercase())
}

/// An address as addresses are compared, its domain as `plain_domain`.
fn plain_address(address: &str) -> String {
    match address.trim().rsplit_once('@') {
        Some((name, domain)) => format!("{}@{}", name.to_lowercase(), plain_domain(domain)),
        None => address.trim().to_lowercase(),
    }
}

fn same_address(a: &str, b: &str) -> bool {
    let (a, b) = (a.trim(), b.trim());
    a.eq_ignore_ascii_case(b)
        || !(a.is_ascii() && b.is_ascii()) && plain_address(a) == plain_address(b)
}

/// Whether `address` is at `domain` (as `plain_domain` writes it) or one of its subdomains.
/// Only the address is read, never the name beside it. `None` when either is not one that
/// domains can be compared by (`plain_domain`).
fn domain_is(domain: &str, address: &str) -> Option<bool> {
    let Some((_, host)) = address.trim().rsplit_once('@') else {
        return Some(false);
    };
    let host = plain_domain(host);
    if !(host.is_ascii() && domain.is_ascii()) {
        return None;
    }
    let below = |rest: &str| rest.ends_with('.');
    Some(!domain.is_empty() && (host == domain || host.strip_suffix(domain).is_some_and(below)))
}

/// Who a conversation is judged as being from: the newest sender that is not the account
/// itself, with the header of their message when the row has its messages. `None` when
/// there is none, or none that can be trusted: a forged sender never matches a rule, and a
/// message forged as one's own does not leave the row to whoever wrote before it.
pub fn newest_sender<'a>(row: &'a Row, about: &About) -> Option<(Person, Option<&'a Header>)> {
    let is_own = |address: &str| about.own.iter().any(|own| same_address(own, address));
    if row.loaded {
        // The row is listed again more often than its messages are read, so it may know of a
        // forgery that the kept header does not say yet.
        let forged = |h: &Header| match h.authenticity {
            Authenticity::Unknown => {
                row.authenticity == Authenticity::Fail
                    && same_address(&h.from.address, &row.sender_address)
            }
            verdict => verdict == Authenticity::Fail,
        };
        let headers = std::iter::once(&row.header).chain(row.earlier.iter().map(|e| &e.header));
        let mut named = headers
            .filter(|h| !h.from.address.trim().is_empty())
            .peekable();
        // With no address in any of them, the row's cast is all there is to go by.
        if named.peek().is_some() {
            return named
                // Mail set aside is left out, as the list leaves it out.
                .filter(|h| !h.own_copy && !h.draft && h.bin == row.listed_in)
                .find(|h| forged(h) || !is_own(&h.from.address))
                .filter(|h| !forged(h))
                .map(|h| (h.from.clone(), Some(h)));
        }
    }
    if row.authenticity == Authenticity::Fail && is_own(&row.sender_address) {
        return None;
    }
    // Without its messages, the labels tell whether some of them are set aside.
    let listed = |labels: &Vec<String>| Bin::of_labels(labels) == row.listed_in;
    if row.message_labels.iter().any(listed) && !row.message_labels.iter().all(listed) {
        return None;
    }
    let person = match row
        .cast
        .senders
        .iter()
        .find(|p| !p.address.trim().is_empty() && !is_own(&p.address))
    {
        Some(person) => person.clone(),
        None if row.cast.senders.is_empty() => {
            let address = &row.sender_address;
            if address.trim().is_empty() || is_own(address) || about.lists_recipients {
                return None;
            }
            Person {
                name: row.sender.clone(),
                address: address.clone(),
            }
        }
        None => return None,
    };
    if same_address(&person.address, &row.sender_address) && row.authenticity == Authenticity::Fail
    {
        return None;
    }
    Some((person, None))
}

/// Whether the row meets `condition`; `None` when that is not known (no trusted sender, a
/// label the account lacks, attachments not told yet), which never matches, "is not" too.
/// `sender`: `newest_sender`'s.
fn holds(condition: &Condition, row: &Row, sender: Option<&Person>, about: &About) -> Option<bool> {
    let polarity = |wanted: bool, found: bool| found == wanted;
    match condition {
        Condition::Sender { is, address } => {
            Some(polarity(*is, same_address(&sender?.address, address)))
        }
        Condition::Domain { is, domain } => {
            Some(polarity(*is, domain_is(domain, &sender?.address)?))
        }
        Condition::Subject { has, text } => {
            let found = row.subject.to_lowercase().contains(&text.to_lowercase());
            Some(polarity(*has, found))
        }
        Condition::Label { is, name } => {
            let id = (about.label)(name)?;
            Some(polarity(*is, row.labels.contains(&id)))
        }
        Condition::Attachment { has } => {
            // An invitation is a file too, as a search reads it. A row told it has no
            // files has no invitation either (rows kept before invitations were told
            // apart counted one as a file), so an unknown invitation leaves that known.
            let found = match (row.has_attachments, row.has_invite) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (files, _) => files,
            }?;
            Some(polarity(*has, found))
        }
        Condition::Unread { is } => Some(polarity(*is, row.unread)),
    }
}

/// Whether two conditions say the same: words in a subject are looked for in any case, and an
/// international domain has two forms.
fn same_condition(a: &Condition, b: &Condition) -> bool {
    match (a, b) {
        (Condition::Subject { has, text }, Condition::Subject { has: h, text: t }) => {
            has == h && text.to_lowercase() == t.to_lowercase()
        }
        (Condition::Sender { is, address }, Condition::Sender { is: i, address: a }) => {
            is == i && same_address(address, a)
        }
        (Condition::Domain { is, domain }, Condition::Domain { is: i, domain: d }) => {
            is == i && plain_domain(domain) == plain_domain(d)
        }
        _ => a == b,
    }
}

/// Whether two rules would match the same mail: the same conditions in any order, or the
/// same search, exactly but for the spaces around it.
fn same_match(a: &When, b: &When) -> bool {
    match (a, b) {
        (When::All(a), When::All(b)) => {
            let within = |a: &[Condition], b: &[Condition]| {
                a.iter().all(|a| b.iter().any(|b| same_condition(a, b)))
            };
            within(a, b) && within(b, a)
        }
        (When::Search(a), When::Search(b)) => a.trim() == b.trim(),
        _ => false,
    }
}

/// A new rule id: 16 hex characters.
fn new_id() -> String {
    let mut bytes = [0u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        bytes = (now as u64).to_le_bytes();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl ColorRules {
    /// Puts a rule on top and returns its id. A rule with the same match is that one
    /// instead: switched on, recoloured, worded as now and moved to the top.
    pub fn add(&mut self, tint: Tint, when: When) -> String {
        if let Some(at) = self.rules.iter().position(|r| same_match(&r.when, &when)) {
            let mut rule = self.rules.remove(at);
            rule.on = true;
            rule.tint = tint;
            rule.when = when;
            let id = rule.id.clone();
            self.rules.insert(0, rule);
            return id;
        }
        let id = new_id();
        self.rules.insert(
            0,
            Rule {
                id: id.clone(),
                on: true,
                tint,
                when,
            },
        );
        id
    }

    /// Rewrites a rule where it is. Another rule with the same match goes, so one match
    /// never has two rules. Whether `id` is a rule.
    pub fn change(&mut self, id: &str, tint: Tint, when: When) -> bool {
        if !self.rules.iter().any(|r| r.id == id) {
            return false;
        }
        self.rules
            .retain(|r| r.id == id || !same_match(&r.when, &when));
        if let Some(rule) = self.rules.iter_mut().find(|r| r.id == id) {
            rule.tint = tint;
            rule.when = when;
        }
        true
    }

    pub fn set_on(&mut self, id: &str, on: bool) -> bool {
        let Some(rule) = self.rules.iter_mut().find(|r| r.id == id) else {
            return false;
        };
        rule.on = on;
        true
    }

    /// Moves a rule to place `to` (the last place when that is past the end).
    pub fn move_to(&mut self, id: &str, to: usize) -> bool {
        let Some(at) = self.rules.iter().position(|r| r.id == id) else {
            return false;
        };
        let rule = self.rules.remove(at);
        self.rules.insert(to.min(self.rules.len()), rule);
        true
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.rules.len();
        self.rules.retain(|r| r.id != id);
        self.rules.len() != before
    }

    /// The rule with this match, if there is one.
    pub fn same(&self, when: &When) -> Option<&Rule> {
        self.rules.iter().find(|r| same_match(&r.when, when))
    }
}

/// What a search cannot do as a colour rule.
#[derive(Default, Debug, PartialEq)]
pub struct Caveats {
    /// Part of it can never be sure, so the rule never matches.
    pub never: bool,
    /// Part of it waits until a conversation's messages are fetched.
    pub later: bool,
    /// A word may be found in the text, which is not read, so it matches less than it says.
    pub partial: bool,
}

/// A search read for a rule, with what it cannot do. `None` when there is nothing in it to
/// save (blank, too long or no term).
pub fn read_search(text: &str, words: &DateWords) -> Option<(Query, Caveats)> {
    let query = Query::parse_with(text, words)
        .ok()
        .filter(|q| !q.is_empty())?;
    // A word or a file not found may be in what is not read; the others are never known.
    let never = |Term { not, what }: &Term| match what {
        What::Gmail(_)
        | What::Bcc(_)
        | What::In(Place::Done)
        | What::List(_)
        | What::DeliveredTo(_)
        | What::Larger(_)
        | What::Smaller(_) => true,
        What::Text(_) | What::Word(_) | What::Filename(_) => *not,
        _ => false,
    };
    let mut caveats = Caveats {
        // All the groups have to match, each by any one of its terms.
        never: query.groups.iter().any(|Group(any)| any.iter().all(never)),
        ..Caveats::default()
    };
    for term in query.terms().filter(|term| !never(term)) {
        match term.what {
            What::Text(_) | What::Word(_) => caveats.partial = true,
            What::Filename(_) | What::To(_) | What::Cc(_) | What::With(_) => caveats.later = true,
            _ => {}
        }
    }
    Some((query, caveats))
}

/// The conditions of a form as the search that says the same. Only from the form's own
/// words, so a sender and a domain both read as `from:`.
pub fn as_search(conditions: &[Condition]) -> String {
    let one = |not: bool, what: What| {
        Query {
            groups: vec![Group(vec![Term { not, what }])],
        }
        .to_string()
    };
    conditions
        .iter()
        .map(|condition| match condition {
            Condition::Sender { is, address } => one(!is, What::From(address.clone())),
            Condition::Domain { is, domain } => one(!is, What::From(domain.clone())),
            Condition::Subject { has, text } => one(!has, What::Subject(text.clone())),
            Condition::Label { is, name } => {
                let not = if *is { "" } else { "-" };
                format!("{not}in:\"{}\"", name.replace('"', ""))
            }
            Condition::Attachment { has } => one(!has, What::Attachment),
            Condition::Unread { is: true } => one(false, What::Is(Flag::Unread)),
            Condition::Unread { is: false } => one(false, What::Is(Flag::Read)),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a term is about who wrote the mail.
fn names_sender(what: &What) -> bool {
    matches!(what, What::From(_) | What::With(_))
}

/// Whether a term is about the account's own addresses (`from:me`).
fn names_me(what: &What) -> bool {
    matches!(what, What::From(v) | What::To(v) | What::Cc(v) | What::Bcc(v)
        if v.eq_ignore_ascii_case("me"))
}

/// `query` without the terms that are `unknown`, which match nothing, "not" ones too: the
/// others beside them (`from:dana OR is:unread`) still can. `None` when a group has no other,
/// so the whole search matches nothing.
fn without(query: &Query, unknown: impl Fn(&What) -> bool) -> Option<Query> {
    let groups = query.groups.iter().map(|Group(any)| {
        let known = any.iter().filter(|term| !unknown(&term.what)).cloned();
        Some(Group(known.collect())).filter(|Group(known)| !known.is_empty())
    });
    Some(Query {
        groups: groups.collect::<Option<_>>()?,
    })
}

/// A rule's way of matching, read once.
enum Test {
    /// Cleaned, the domains as they are compared (`plain_domain`).
    All(Vec<Condition>),
    Search {
        query: Query,
        /// It names a sender, which a conversation without a trusted one cannot be judged by.
        needs_sender: bool,
        /// It has a word, so the row's text is read.
        needs_text: bool,
        /// It asks about recipients, so it waits for the messages.
        needs_headers: bool,
        /// It has `from:me` or the like: the addresses of the row's own account.
        has_me: bool,
    },
}

impl Test {
    /// `None` for a rule that can match nothing. One read from a file may have a value that
    /// the form never keeps: "domain is not" nothing would be true of all mail.
    fn new(when: &When, words: &DateWords) -> Option<Test> {
        match when {
            When::All(conditions) => {
                let ready = |c: &Condition| {
                    Some(match c.clone().clean().filter(Condition::can_match)? {
                        Condition::Sender { is, address } => Condition::Sender {
                            is,
                            address: plain_address(&address),
                        },
                        Condition::Domain { is, domain } => Condition::Domain {
                            is,
                            domain: plain_domain(&domain),
                        },
                        other => other,
                    })
                };
                let conditions: Vec<_> = conditions.iter().map(ready).collect::<Option<_>>()?;
                (!conditions.is_empty()).then_some(Test::All(conditions))
            }
            When::Search(text) => {
                let (query, _) = read_search(text, words)?;
                let has = |f: fn(&What) -> bool| query.terms().any(|t| f(&t.what));
                Some(Test::Search {
                    needs_sender: has(names_sender),
                    needs_text: has(|w| matches!(w, What::Text(_) | What::Word(_))),
                    needs_headers: has(|w| matches!(w, What::To(_) | What::Cc(_) | What::With(_))),
                    has_me: has(names_me),
                    query,
                })
            }
        }
    }

    fn uses_labels(&self) -> bool {
        match self {
            Test::All(conditions) => conditions
                .iter()
                .any(|c| matches!(c, Condition::Label { .. })),
            Test::Search { query, .. } => query.terms().any(|t| matches!(t.what, What::In(_))),
        }
    }

    /// Whether the row surely matches. `sender`: `newest_sender`'s.
    fn matches(
        &self,
        row: &Row,
        sender: &Option<(Person, Option<&Header>)>,
        about: &About,
    ) -> bool {
        match self {
            Test::All(conditions) => {
                let person = sender.as_ref().map(|(person, _)| person);
                conditions
                    .iter()
                    .all(|c| holds(c, row, person, about) == Some(true))
            }
            Test::Search {
                query,
                needs_sender,
                needs_text,
                needs_headers,
                has_me,
            } => {
                let no_sender = *needs_sender && sender.is_none();
                let no_me = *has_me && about.own.is_empty();
                let known;
                let query = if no_sender || no_me {
                    let unknown =
                        |what: &What| no_sender && names_sender(what) || no_me && names_me(what);
                    let Some(rest) = without(query, unknown) else {
                        return false;
                    };
                    known = rest;
                    &known
                } else {
                    query
                };
                let query = if *has_me {
                    let own: Vec<&str> = about.own.iter().map(String::as_str).collect();
                    &query.with_me(&own)
                } else {
                    query
                };
                // A search sees only the newest other sender, not everyone in the thread.
                // Recipients are read from their message: without it (not fetched, or only
                // one's own mail) they are not known, rather than none.
                let header = sender.as_ref().and_then(|(_, header)| *header);
                let mut seen = Row {
                    subject: row.subject.clone(),
                    snippet: row.snippet.clone(),
                    unread: row.unread,
                    starred: row.starred,
                    labels: row.labels.clone(),
                    account: row.account.clone(),
                    timestamp_ms: row.timestamp_ms,
                    has_attachments: row.has_attachments,
                    has_invite: row.has_invite,
                    loaded: header.is_some() || !needs_headers,
                    ..Row::default()
                };
                if let Some((person, _)) = sender {
                    // The sender writes the name too: an address in it is not to pass for theirs.
                    let mut person = person.clone();
                    if person.name.contains('@') {
                        person.name.clear();
                    }
                    seen.sender = person.name.clone();
                    seen.sender_address = person.address.clone();
                    seen.header = header.cloned().unwrap_or_default();
                    seen.header.from = person;
                }
                let text = if *needs_text {
                    query::haystack(&seen)
                } else {
                    String::new()
                };
                query.matches(&seen, &text, about.today, |name| (about.label)(name)) == Some(true)
            }
        }
    }
}

/// The rules that are on, their searches parsed once.
pub struct Ready {
    rules: Vec<(Tint, Test)>,
}

impl Ready {
    /// A rule that is off or can match nothing is left out.
    pub fn new(rules: &ColorRules, words: &DateWords) -> Ready {
        let rules = rules
            .rules
            .iter()
            .filter(|r| r.on)
            .filter_map(|r| Some((r.tint, Test::new(&r.when, words)?)))
            .collect();
        Ready { rules }
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Whether a rule reads the row's labels (so the list must know their ids).
    pub fn uses_labels(&self) -> bool {
        self.rules.iter().any(|(_, test)| test.uses_labels())
    }

    /// The tint of the first rule that surely matches the row.
    pub fn tint(&self, row: &Row, about: &About) -> Option<Tint> {
        let sender = newest_sender(row, about);
        self.rules
            .iter()
            .find(|(_, test)| test.matches(row, &sender, about))
            .map(|(tint, _)| *tint)
    }

    /// One match, not yet saved, read once to look for the rows it takes (`takes`: the
    /// editor's preview).
    pub fn one(when: &When, words: &DateWords) -> Ready {
        let test = Test::new(when, words).map(|test| (Tint::Red, test));
        Ready {
            rules: test.into_iter().collect(),
        }
    }

    /// Whether any of its rules surely matches the row.
    pub fn takes(&self, row: &Row, about: &About) -> bool {
        self.tint(row, about).is_some()
    }

    #[cfg(test)]
    fn would_match(when: &When, words: &DateWords, row: &Row, about: &About) -> bool {
        Ready::one(when, words).takes(row, about)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Earlier, Header, Row};
    use crate::mail::{Authenticity, Bin, Cast, Person};
    use serde_json::json;

    fn person(address: &str) -> Person {
        Person {
            name: String::new(),
            address: address.into(),
        }
    }

    fn row(senders: &[&str], subject: &str) -> Row {
        Row {
            subject: subject.into(),
            cast: Cast {
                senders: senders.iter().map(|a| person(a)).collect(),
                recipients: Vec::new(),
                written_to: Vec::new(),
            },
            ..Row::default()
        }
    }

    fn sender(address: &str) -> Condition {
        Condition::Sender {
            is: true,
            address: address.into(),
        }
    }

    fn domain(domain: &str) -> Condition {
        Condition::Domain {
            is: true,
            domain: domain.into(),
        }
    }

    fn subject(text: &str) -> Condition {
        Condition::Subject {
            has: true,
            text: text.into(),
        }
    }

    fn not(condition: Condition) -> Condition {
        match condition {
            Condition::Sender { address, .. } => Condition::Sender { is: false, address },
            Condition::Domain { domain, .. } => Condition::Domain { is: false, domain },
            Condition::Subject { text, .. } => Condition::Subject { has: false, text },
            Condition::Label { name, .. } => Condition::Label { is: false, name },
            Condition::Attachment { .. } => Condition::Attachment { has: false },
            Condition::Unread { .. } => Condition::Unread { is: false },
        }
    }

    fn none(_: &str) -> Option<String> {
        None
    }

    fn about<'a>(own: &'a [String], label: &'a dyn Fn(&str) -> Option<String>) -> About<'a> {
        About {
            own,
            lists_recipients: false,
            today: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            label,
        }
    }

    fn own(addresses: &[&str]) -> Vec<String> {
        addresses.iter().map(|a| a.to_string()).collect()
    }

    fn header(address: &str) -> Header {
        Header {
            from: person(address),
            ..Header::default()
        }
    }

    fn earlier(header: Header) -> Earlier {
        Earlier {
            sender: String::new(),
            snippet: String::new(),
            blocks: Vec::new(),
            expanded: false,
            header,
            html: None,
        }
    }

    fn found(row: &Row, about: &About) -> Option<String> {
        newest_sender(row, about).map(|(person, _)| person.address)
    }

    #[test]
    fn a_domain_takes_its_subdomains_and_never_a_lookalike() {
        for (address, yes) in [
            ("a@acme.com", true),
            ("a@ACME.com", true),
            ("a@mail.acme.com", true),
            ("a@notacme.com", false),
            ("a@acme.com.evil.example", false),
        ] {
            assert_eq!(domain_is("acme.com", address), Some(yes), "{address}");
        }
        // The name is never read: "acme.com <x@evil.example>" is not Acme's.
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&[], "");
        r.cast.senders = vec![Person {
            name: "acme.com".into(),
            address: "x@evil.example".into(),
        }];
        let (who, _) = newest_sender(&r, &about).unwrap();
        assert_eq!(
            holds(&domain("acme.com"), &r, Some(&who), &about),
            Some(false)
        );
    }

    #[test]
    fn values_are_cleaned_as_they_are_saved() {
        for typed in [
            "@Acme.COM ",
            "billing@acme.com",
            "https://acme.com/x",
            "acme.com.",
        ] {
            assert_eq!(domain(typed).clean(), Some(domain("acme.com")), "{typed}");
        }
        assert_eq!(domain(" @ ").clean(), None);
        assert_eq!(subject("  ").clean(), None);
        assert_eq!(
            sender(" Dana@Example.com ").clean(),
            Some(sender("dana@example.com"))
        );
        assert_eq!(sender("  ").clean(), None);
        assert_eq!(subject("  Invoice ").clean(), Some(subject("Invoice")));
        assert_eq!(
            Condition::Label {
                is: true,
                name: " ".into()
            }
            .clean(),
            None
        );
        let attachment = Condition::Attachment { has: true };
        assert_eq!(attachment.clone().clean(), Some(attachment));
    }

    #[test]
    fn a_sender_or_domain_no_mail_could_be_from_is_told_apart() {
        let can = |c: Condition| c.clean().expect("not blank").can_match();
        for address in ["dana@example.com", "Dana <Dana@Example.com>"] {
            assert!(can(sender(address)), "{address}");
        }
        for address in [
            "dana",
            "example.com",
            "@example.com",
            "dana@",
            "dana@example.com, raj@example.com",
            "dana@@example.com",
            "a@b@example.com",
        ] {
            assert!(!can(sender(address)), "{address}");
            assert!(!can(not(sender(address))), "not {address}");
        }
        assert!(can(domain("@mail.example.com")));
        for typed in ["example.com, example.org", "Example Inc"] {
            assert!(!can(domain(typed)), "{typed}");
        }
        assert!(can(subject("a, b")) && can(has_files()));
    }

    #[test]
    fn the_newest_other_sender_counts() {
        let own = own(&["me@example.com", "alias@example.com"]);
        let about = about(&own, &none);
        let r = row(
            &["me@example.com", "dana@example.com", "raj@example.com"],
            "",
        );
        assert_eq!(found(&r, &about).as_deref(), Some("dana@example.com"));
        let r = row(&["ALIAS@example.com", "raj@example.com"], "");
        assert_eq!(found(&r, &about).as_deref(), Some("raj@example.com"));
        let r = row(&["me@example.com"], "");
        assert_eq!(found(&r, &about), None);
    }

    #[test]
    fn no_or_forged_sender_never_matches_even_is_not() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let conditions = [
            sender("dana@example.com"),
            domain("example.com"),
            not(sender("dana@example.com")),
            not(domain("example.com")),
        ];
        let r = row(&["me@example.com"], "");
        for c in &conditions {
            assert_eq!(holds(c, &r, None, &about), None, "{c:?}");
        }
        let mut forged = row(&["dana@example.com"], "");
        forged.sender_address = "dana@example.com".into();
        forged.authenticity = Authenticity::Fail;
        assert_eq!(found(&forged, &about), None);
        // A subject has nothing to do with the sender.
        assert_eq!(holds(&subject(""), &r, None, &about), Some(true));
    }

    #[test]
    fn a_forged_message_is_known_again_once_fetched_after_a_reply() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let mut r = row(&["me@example.com", "dana@example.com"], "");
        r.sender_address = "dana@example.com".into();
        r.authenticity = Authenticity::Unknown;
        assert_eq!(found(&r, &about).as_deref(), Some("dana@example.com"));

        // Row-level forgery is judged only while unloaded.
        r.authenticity = Authenticity::Fail;
        assert_eq!(found(&r, &about), None);

        r.loaded = true;
        r.header = header("me@example.com");
        let mut forged = header("dana@example.com");
        forged.authenticity = Authenticity::Fail;
        r.earlier = vec![earlier(forged)].into();
        assert_eq!(found(&r, &about), None);

        let mut vouched = header("dana@example.com");
        vouched.authenticity = Authenticity::Pass;
        r.earlier = vec![earlier(vouched)].into();
        let (who, from) = newest_sender(&r, &about).unwrap();
        assert_eq!(who.address, "dana@example.com");
        assert!(from.is_some());
    }

    #[test]
    fn a_forged_own_address_keeps_no_one_elses_color() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let mut r = row(&["me@example.com", "dana@example.com"], "");
        r.sender_address = "Me@example.com".into();
        assert_eq!(found(&r, &about).as_deref(), Some("dana@example.com"));
        r.authenticity = Authenticity::Fail;
        assert_eq!(found(&r, &about), None, "not fetched");

        let mut r = Row {
            loaded: true,
            header: header("me@example.com"),
            earlier: vec![earlier(header("dana@example.com"))].into(),
            ..Row::default()
        };
        assert_eq!(found(&r, &about).as_deref(), Some("dana@example.com"));
        r.header.authenticity = Authenticity::Fail;
        assert_eq!(found(&r, &about), None, "fetched");
        // One's own copy is one's own, whatever a check says.
        r.header.own_copy = true;
        assert_eq!(found(&r, &about).as_deref(), Some("dana@example.com"));
    }

    #[test]
    fn a_row_that_knows_of_a_forgery_is_believed_over_an_older_header() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        for address in ["dana@example.com", "me@example.com"] {
            let mut r = Row {
                loaded: true,
                sender_address: address.into(),
                authenticity: Authenticity::Fail,
                header: header(address),
                earlier: vec![earlier(header("raj@example.com"))].into(),
                ..Row::default()
            };
            assert_eq!(found(&r, &about), None, "{address}");
            // Of someone else, it says nothing about this one.
            r.sender_address = "sam@example.com".into();
            assert!(found(&r, &about).is_some(), "{address}");
        }
    }

    #[test]
    fn own_mail_from_an_address_not_known_here_is_no_ones() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let mut r = row(&["old-me@example.org"], "");
        r.loaded = true;
        r.header = header("old-me@example.org");
        r.header.own_copy = true;
        assert_eq!(found(&r, &about), None);
        // With no address in any header, its cast is all there is.
        r.header = Header::default();
        assert_eq!(found(&r, &about).as_deref(), Some("old-me@example.org"));
    }

    #[test]
    fn mail_set_aside_in_trash_or_spam_does_not_count() {
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&["dana@example.com"], "");
        r.message_labels = vec![vec!["INBOX".into()], vec!["SPAM".into()]];
        assert_eq!(found(&r, &about), None);

        r.loaded = true;
        r.header = header("spam@example.com");
        r.header.bin = Some(Bin::Spam);
        r.earlier = vec![earlier(header("raj@example.com"))].into();
        assert_eq!(found(&r, &about).as_deref(), Some("raj@example.com"));

        // Listed in Spam, only its spam counts.
        r.listed_in = Some(Bin::Spam);
        assert_eq!(found(&r, &about).as_deref(), Some("spam@example.com"));
    }

    #[test]
    fn a_sent_row_without_cast_has_no_sender() {
        let own = own(&["me@example.com"]);
        let mut about = about(&own, &none);
        about.lists_recipients = true;
        let mut r = row(&[], "");
        r.sender_address = "dana@example.com".into();
        r.sender = "Dana".into();
        assert_eq!(found(&r, &about), None);
        // Elsewhere that same row's sender is the one it names.
        about.lists_recipients = false;
        assert_eq!(found(&r, &about).as_deref(), Some("dana@example.com"));
        r.sender_address = "me@example.com".into();
        assert_eq!(found(&r, &about), None);
    }

    #[test]
    fn a_label_the_account_lacks_never_matches() {
        let own = own(&[]);
        let has = |name: &str| (name == "Bills").then(|| "Label_7".to_string());
        let about = about(&own, &has);
        let mut r = row(&[], "");
        r.labels = vec!["Label_7".into()];
        let label = |is, name: &str| Condition::Label {
            is,
            name: name.into(),
        };
        assert_eq!(holds(&label(true, "Bills"), &r, None, &about), Some(true));
        assert_eq!(holds(&label(false, "Bills"), &r, None, &about), Some(false));
        assert_eq!(holds(&label(true, "Trips"), &r, None, &about), None);
        assert_eq!(holds(&label(false, "Trips"), &r, None, &about), None);
        r.labels.clear();
        assert_eq!(holds(&label(false, "Bills"), &r, None, &about), Some(true));
    }

    #[test]
    fn attachments_not_known_yet_never_match() {
        let own = own(&[]);
        let about = about(&own, &none);
        let has = Condition::Attachment { has: true };
        let has_none = Condition::Attachment { has: false };
        let mut r = row(&[], "");
        assert_eq!(holds(&has, &r, None, &about), None);
        assert_eq!(holds(&has_none, &r, None, &about), None);
        r.has_attachments = Some(false);
        assert_eq!(holds(&has, &r, None, &about), Some(false));
        assert_eq!(holds(&has_none, &r, None, &about), Some(true));
        r.has_invite = Some(true);
        assert_eq!(holds(&has, &r, None, &about), Some(true));
        assert_eq!(holds(&has_none, &r, None, &about), Some(false));
    }

    #[test]
    fn a_known_sender_matches_by_address_and_domain() {
        let own = own(&[]);
        let about = about(&own, &none);
        let r = row(&[], "");
        let dana = person("Dana@Example.com");
        let sub = person("raj@mail.example.com");
        let check = |c: &Condition, who: &Person| holds(c, &r, Some(who), &about);
        assert_eq!(check(&sender("dana@example.com"), &dana), Some(true));
        assert_eq!(check(&not(sender("dana@example.com")), &dana), Some(false));
        assert_eq!(check(&sender("raj@example.com"), &dana), Some(false));
        assert_eq!(check(&not(sender("raj@example.com")), &dana), Some(true));
        assert_eq!(check(&domain("example.com"), &sub), Some(true));
        assert_eq!(check(&not(domain("example.com")), &sub), Some(false));
        assert_eq!(check(&domain("other.example"), &sub), Some(false));
        assert_eq!(check(&not(domain("other.example")), &sub), Some(true));
    }

    #[test]
    fn a_rule_made_from_a_sender_matches_that_sender_in_any_script() {
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&["\u{c9}mile@Example.com"], "");
        let made = |c: Condition| all(c.clean().expect("not blank"));
        let matches = |when: &When, r: &Row| Ready::would_match(when, &words(), r, &about);
        assert!(matches(&made(sender("\u{c9}mile@Example.com")), &r));
        assert!(!matches(&made(not(sender("\u{c9}mile@Example.com"))), &r));
        assert!(!matches(&made(sender("emile@example.com")), &r));

        // One domain, in either of its forms.
        let forms = ["B\u{fc}cher.de", "xn--bcher-kva.de"];
        for (rule, theirs) in [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(a, b)| (forms[a], forms[b])) {
            let from = |address: String, r: &mut Row| r.cast.senders = vec![person(&address)];
            from(format!("dana@{theirs}"), &mut r);
            assert!(matches(&made(domain(rule)), &r), "{rule} {theirs}");
            assert!(!matches(&made(not(domain(rule))), &r), "{rule} {theirs}");
            let whole = made(sender(&format!("Dana@{rule}")));
            assert!(matches(&whole, &r), "{rule} {theirs}");
            from(format!("dana@post.{theirs}"), &mut r);
            assert!(matches(&made(domain(rule)), &r), "under {rule} {theirs}");
            assert!(!matches(&whole, &r), "{rule} {theirs}");
            for other in ["ein-", "not"] {
                from(format!("dana@{other}{theirs}"), &mut r);
                assert!(!matches(&made(domain(rule)), &r), "{other} {rule} {theirs}");
            }
            from(format!("dana@{theirs}.evil.example"), &mut r);
            assert!(!matches(&made(domain(rule)), &r), "{rule} {theirs}");
        }
        // So one rule, too.
        let mut rules = ColorRules::default();
        rules.add(Tint::Red, made(domain(forms[0])));
        assert!(rules.same(&made(domain(forms[1]))).is_some());
        assert!(rules.same(&made(domain("bucher.de"))).is_none());
        rules.add(Tint::Red, made(sender("dana@b\u{fc}cher.de")));
        assert!(rules.same(&made(sender("dana@xn--bcher-kva.de"))).is_some());
    }

    #[test]
    fn an_international_ending_matches_and_a_domain_that_cannot_be_read_is_unknown() {
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&[], "");
        let mut matches = |c: Condition, address: &str| {
            r.cast.senders = vec![person(address)];
            let when = all(c.clean().expect("not blank"));
            Ready::would_match(&when, &words(), &r, &about)
        };
        for (rule, theirs) in [
            ("рф", "dana@пример.рф"),
            ("рф", "dana@xn--e1afmkfd.xn--p1ai"),
            ("xn--p1ai", "dana@пример.рф"),
            ("中国", "dana@例子.中国"),
        ] {
            assert!(matches(domain(rule), theirs), "{rule} {theirs}");
            assert!(!matches(not(domain(rule)), theirs), "not {rule} {theirs}");
            assert!(!matches(domain(rule), "dana@example.com"), "{rule}");
            assert!(matches(not(domain(rule)), "dana@example.com"), "not {rule}");
        }
        // Not a domain at all, so neither at that one nor surely elsewhere.
        for rule in ["bücher.de", "example.com"] {
            assert!(!matches(domain(rule), "dana@%.bücher.de"), "{rule}");
            assert!(
                !matches(not(domain(rule)), "dana@%.bücher.de"),
                "not {rule}"
            );
        }
    }

    #[test]
    fn subjects_match_in_any_case() {
        let own = own(&[]);
        let about = about(&own, &none);
        let r = row(&[], "Your INVOICE is ready");
        assert_eq!(holds(&subject("invoice"), &r, None, &about), Some(true));
        assert_eq!(
            holds(&not(subject("invoice")), &r, None, &about),
            Some(false)
        );
        assert_eq!(holds(&subject("receipt"), &r, None, &about), Some(false));
    }

    fn ids(rules: &ColorRules) -> Vec<&str> {
        rules.rules.iter().map(|r| r.id.as_str()).collect()
    }

    fn all(c: Condition) -> When {
        When::All(vec![c])
    }

    #[test]
    fn adding_goes_on_top_and_the_same_rule_twice_is_one() {
        let mut rules = ColorRules::default();
        let a = rules.add(Tint::Red, all(domain("acme.com")));
        let b = rules.add(Tint::Blue, all(sender("dana@example.com")));
        assert_eq!(ids(&rules), [b.as_str(), a.as_str()]);
        assert_ne!(a, b);
        assert_eq!(a.len(), 16);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));

        rules.set_on(&a, false);
        let again = rules.add(Tint::Green, all(domain("acme.com")));
        assert_eq!(again, a);
        assert_eq!(ids(&rules), [a.as_str(), b.as_str()]);
        assert!(rules.rules[0].on);
        assert_eq!(rules.rules[0].tint, Tint::Green);
        assert_eq!(
            rules.same(&all(domain("acme.com"))).map(|r| &r.id),
            Some(&a)
        );
        assert!(rules.same(&all(domain("other.example"))).is_none());
    }

    #[test]
    fn changing_a_rule_keeps_its_place_and_leaves_no_twin() {
        let mut rules = ColorRules::default();
        let a = rules.add(Tint::Red, all(domain("a.example")));
        let b = rules.add(Tint::Blue, all(domain("b.example")));
        let c = rules.add(Tint::Pink, all(domain("c.example")));
        assert!(rules.change(&b, Tint::Teal, all(domain("b2.example"))));
        assert_eq!(ids(&rules), [c.as_str(), b.as_str(), a.as_str()]);
        assert_eq!(rules.rules[1].tint, Tint::Teal);
        // Taking another's conditions replaces that one.
        assert!(rules.change(&a, Tint::Teal, all(domain("c.example"))));
        assert_eq!(ids(&rules), [b.as_str(), a.as_str()]);
        assert!(!rules.change("nope", Tint::Red, all(domain("x.example"))));
    }

    #[test]
    fn one_match_has_one_rule_whatever_the_case_or_order() {
        let mut rules = ColorRules::default();
        let a = rules.add(
            Tint::Red,
            When::All(vec![domain("a.example"), subject("Invoice")]),
        );
        let turned = When::All(vec![subject("INVOICE"), domain("a.example")]);
        assert_eq!(rules.same(&turned).map(|r| &r.id), Some(&a));
        assert_eq!(rules.add(Tint::Blue, turned.clone()), a);
        assert_eq!(ids(&rules), [a.as_str()]);
        assert_eq!(rules.rules[0].when, turned, "as typed last");
        // Said twice is said once.
        let twice = When::All(vec![
            subject("invoice"),
            subject("Invoice"),
            domain("a.example"),
        ]);
        assert!(rules.same(&twice).is_some());

        for other in [
            all(subject("invoice")),
            When::All(vec![domain("a.example"), not(subject("invoice"))]),
            When::All(vec![domain("a.example"), subject("invoices")]),
            When::All(vec![domain("a.example"), subject("invoice"), has_files()]),
            When::Search("subject:invoice".into()),
        ] {
            assert!(rules.same(&other).is_none(), "{other:?}");
        }

        // Changed into another's match, one is left.
        let b = rules.add(Tint::Green, all(subject("receipt")));
        assert!(rules.change(&a, Tint::Pink, all(subject("Receipt"))));
        assert_eq!(ids(&rules), [a.as_str()]);
        assert_ne!(a, b);
        assert_eq!(rules.rules[0].when, all(subject("Receipt")));

        // A search is as typed, but for the spaces around it.
        let s = rules.add(Tint::Teal, When::Search("from:Dana".into()));
        let same = |text: &str| rules.same(&When::Search(text.into())).map(|r| &r.id);
        assert_eq!(same(" from:Dana "), Some(&s));
        assert_eq!(same("from:dana"), None);
    }

    #[test]
    fn rules_are_switched_moved_and_removed_by_id() {
        let mut rules = ColorRules::default();
        let a = rules.add(Tint::Red, all(domain("a.example")));
        let b = rules.add(Tint::Blue, all(domain("b.example")));
        let c = rules.add(Tint::Pink, all(domain("c.example")));
        assert!(rules.set_on(&b, false));
        assert!(!rules.rules[1].on);
        assert!(!rules.set_on("nope", true));
        assert!(rules.move_to(&c, 2));
        assert_eq!(ids(&rules), [b.as_str(), a.as_str(), c.as_str()]);
        assert!(rules.move_to(&c, 99));
        assert_eq!(ids(&rules), [b.as_str(), a.as_str(), c.as_str()]);
        assert!(rules.move_to(&c, 0));
        assert_eq!(ids(&rules), [c.as_str(), b.as_str(), a.as_str()]);
        assert!(!rules.move_to("nope", 0));
        assert!(rules.remove(&b));
        assert!(!rules.remove(&b));
        assert_eq!(ids(&rules), [c.as_str(), a.as_str()]);
    }

    #[test]
    fn a_rule_that_cannot_be_read_is_skipped_alone() {
        let value = json!({"version": 1, "rules": [
            {"id": "1", "on": true, "tint": "mauve", "when": {"search": "x"}},
            {"id": "2", "on": true, "tint": "red", "when": {"all": [{"field": "size", "is": true, "value": "1"}]}},
            {"id": "3", "on": true, "tint": "red", "when": {"search": "is:unread"}},
            "junk"
        ]});
        let rules: ColorRules = serde_json::from_value(value).unwrap();
        assert_eq!(ids(&rules), ["3"]);
    }

    #[test]
    fn a_condition_with_more_to_it_than_is_known_here_is_not_read_without_it() {
        let sender = |more: bool| {
            let mut c = json!({"field": "sender", "is": true, "value": "dana@example.com"});
            if more {
                c["to"] = json!("me@example.com");
            }
            c
        };
        let rule = |id: &str, c| json!({"id": id, "on": true, "tint": "red", "when": {"all": [c]}});
        let attachment = json!({"field": "attachment", "is": true, "kind": "pdf"});
        // The same for more to the rule itself.
        let mut of_account = rule("4", sender(false));
        of_account["account"] = json!("work");
        let value = json!({"version": 2, "rules": [
            rule("1", sender(true)), rule("2", sender(false)), rule("3", attachment), of_account
        ]});
        let rules: ColorRules = serde_json::from_value(value).unwrap();
        assert_eq!(ids(&rules), ["2"]);
    }

    #[test]
    fn a_list_of_rules_none_of_which_reads_is_an_error() {
        let mauve = json!({"id": "1", "on": true, "tint": "mauve", "when": {"search": "x"}});
        for rules in [json!([mauve]), json!(["junk", 3])] {
            let value = json!({"version": 2, "rules": rules});
            assert!(
                serde_json::from_value::<ColorRules>(value.clone()).is_err(),
                "{value}"
            );
        }
    }

    #[test]
    fn something_that_is_not_a_list_of_rules_is_an_error() {
        for value in [
            json!([]),
            json!("rules"),
            json!({"version": 1}),
            json!({"rules": 3}),
        ] {
            assert!(
                serde_json::from_value::<ColorRules>(value.clone()).is_err(),
                "{value}"
            );
        }
        let empty: ColorRules = serde_json::from_value(json!({"rules": []})).unwrap();
        assert!(empty.rules.is_empty());
    }

    #[test]
    fn rules_read_back_as_written() {
        let written = json!({"version": 1, "rules": [
            {"id": "a1", "on": true, "tint": "red", "when": {"all": [
                {"field": "domain", "is": true, "value": "acme.com"},
                {"field": "subject", "is": false, "value": "digest"},
                {"field": "attachment", "is": true}]}},
            {"id": "b2", "on": false, "tint": "purple", "when": {"search": "from:linear.app is:unread"}}]});
        let rules: ColorRules = serde_json::from_value(written.clone()).unwrap();
        assert_eq!(rules.rules.len(), 2);
        assert_eq!(rules.rules[0].tint, Tint::Red);
        assert_eq!(
            rules.rules[0].when,
            When::All(vec![
                domain("acme.com"),
                not(subject("digest")),
                Condition::Attachment { has: true },
            ])
        );
        assert_eq!(
            rules.rules[1].when,
            When::Search("from:linear.app is:unread".into())
        );
        assert_eq!(serde_json::to_value(&rules).unwrap(), written);
    }

    #[test]
    fn every_tint_has_its_name() {
        for tint in Tint::ALL {
            assert_eq!(
                serde_json::to_value(tint).unwrap(),
                json!(tint.name()),
                "{tint:?}"
            );
        }
        assert_eq!(Tint::ALL.len(), 8);
        assert_eq!(Tint::Red.name(), "red");
    }

    fn words() -> DateWords {
        DateWords::default()
    }

    fn matches(search: &str, row: &Row, about: &About) -> bool {
        Ready::would_match(&When::Search(search.into()), &words(), row, about)
    }

    fn has_files() -> Condition {
        Condition::Attachment { has: true }
    }

    fn not_subject(text: &str) -> Condition {
        not(subject(text))
    }

    /// Raj wrote last, Dana before.
    fn thread(loaded: bool) -> Row {
        let mut r = row(&["raj@example.com", "dana@example.com"], "Plans");
        r.sender_address = "raj@example.com".into();
        if loaded {
            r.loaded = true;
            r.header = header("raj@example.com");
            r.earlier = vec![earlier(header("dana@example.com"))].into();
        }
        r
    }

    #[test]
    fn from_reads_only_the_newest_sender() {
        // Loaded or not, Raj is who the row is from; Dana wrote earlier and does not count.
        let own = own(&[]);
        let about = about(&own, &none);
        for loaded in [true, false] {
            let r = thread(loaded);
            assert!(matches("from:raj", &r, &about), "loaded {loaded}");
            assert!(!matches("from:dana", &r, &about), "loaded {loaded}");
            assert!(matches("-from:dana", &r, &about), "loaded {loaded}");
            assert!(!matches("-from:raj", &r, &about), "loaded {loaded}");
        }
    }

    #[test]
    fn not_from_is_decided_before_a_conversation_is_fetched() {
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&["raj@example.com"], "");
        r.sender_address = "raj@example.com".into();
        assert!(!r.loaded);
        assert!(matches("-from:dana", &r, &about));
        assert!(matches("-from:dana is:read", &r, &about));
    }

    #[test]
    fn a_forged_sender_is_never_found_by_from() {
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&["x@example.com"], "");
        r.sender_address = "x@example.com".into();
        r.authenticity = Authenticity::Fail;
        for search in [
            "from:x",
            "-from:x",
            "with:x@example.com",
            "-with:x@example.com",
        ] {
            assert!(!matches(search, &r, &about), "{search}");
        }
        // What else would do still does.
        r.unread = true;
        assert!(matches("from:x OR is:unread", &r, &about));
        assert!(matches("-from:x OR is:unread", &r, &about));
        assert!(!matches("from:x is:unread", &r, &about));
        assert!(!matches("from:x OR is:read", &r, &about));
        // No sender at all is the same.
        let r = row(&[], "");
        assert!(!matches("-from:x", &r, &about));
    }

    #[test]
    fn an_address_in_the_name_is_not_the_senders() {
        let own = own(&[]);
        let about = about(&own, &none);
        let mut r = row(&["x@evil.example"], "");
        r.sender_address = "x@evil.example".into();
        r.cast.senders[0].name = "billing@bank.example".into();
        assert!(!matches("from:billing@bank.example", &r, &about));
        assert!(matches("from:x@evil.example", &r, &about));
        // Any other name is found, as in a search.
        r.cast.senders[0].name = "Dana Reed".into();
        assert!(matches("from:dana", &r, &about));
    }

    #[test]
    fn read_and_unread_are_told_apart() {
        let own = own(&[]);
        let about = about(&own, &none);
        let unread = |is| all(Condition::Unread { is });
        for is_unread in [true, false] {
            let r = Row {
                unread: is_unread,
                ..row(&["dana@example.com"], "")
            };
            let takes = |when: &When| Ready::would_match(when, &words(), &r, &about);
            assert_eq!(takes(&unread(true)), is_unread);
            assert_eq!(takes(&unread(false)), !is_unread);
            for is in [true, false] {
                // The search written from the form says the same, and it is kept whole.
                let search = as_search(&[Condition::Unread { is }]);
                assert_eq!(search, if is { "is:unread" } else { "is:read" });
                assert_eq!(takes(&When::Search(search)), takes(&unread(is)));
            }
        }
        let kept = serde_json::to_value(Condition::Unread { is: true }).unwrap();
        assert_eq!(kept, json!({"field": "unread", "is": true}));
        let back: Condition = serde_json::from_value(kept).unwrap();
        assert_eq!(back, Condition::Unread { is: true });
    }

    #[test]
    fn rules_that_share_an_id_get_their_own() {
        let rule = |id: &str, search: &str| json!({"id": id, "on": true, "tint": "red", "when": {"search": search}});
        let rules: ColorRules = serde_json::from_value(
            json!({"rules": [rule("1", "a"), rule("1", "b"), rule("", "c")]}),
        )
        .unwrap();
        let ids: std::collections::HashSet<_> = rules.rules.iter().map(|r| &r.id).collect();
        assert_eq!(ids.len(), 3);
        assert!(rules.rules[0].id == "1" && rules.rules.iter().all(|r| !r.id.is_empty()));
    }

    #[test]
    fn to_waits_for_the_fetched_headers() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let unloaded = thread(false);
        assert!(!matches("-to:me", &unloaded, &about));
        assert!(!matches("to:me", &unloaded, &about));

        let mut loaded = thread(true);
        assert!(matches("-to:me", &loaded, &about));
        assert!(!matches("to:me", &loaded, &about));
        loaded.header.to = vec![person("me@example.com")];
        assert!(matches("to:me", &loaded, &about));
        assert!(!matches("-to:me", &loaded, &about));
    }

    #[test]
    fn me_in_a_search_is_ones_own_addresses() {
        let mine = own(&["dana@example.com", "alias@example.org"]);
        let mut r = row(&["megan@example.net"], "");
        r.loaded = true;
        r.header = header("megan@example.net");
        for address in ["dana@example.com", "alias@example.org"] {
            r.header.to = vec![person(address)];
            assert!(matches("to:me", &r, &about(&mine, &none)), "{address}");
            assert!(!matches("-to:me", &r, &about(&mine, &none)), "{address}");
        }
        r.header.to = vec![person("melissa@example.net")];
        assert!(!matches("to:me", &r, &about(&mine, &none)));
        assert!(matches("-to:me", &r, &about(&mine, &none)));
        // Whoever is called Megan is not "me".
        assert!(!matches("from:me", &r, &about(&mine, &none)));
        assert!(matches("from:megan", &r, &about(&mine, &none)));
        // Who "me" is is not known: neither.
        let nobody = own(&[]);
        for search in ["from:me", "-from:me", "to:me", "-to:me"] {
            assert!(!matches(search, &r, &about(&nobody, &none)), "{search}");
        }
    }

    #[test]
    fn who_ones_own_mail_is_to_is_not_told_apart() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let mut r = row(&["me@example.com"], "");
        r.loaded = true;
        r.header = header("me@example.com");
        r.header.to = vec![person("dana@example.com")];
        for search in ["-to:dana", "-cc:dana", "to:dana", "-to:raj"] {
            assert!(!matches(search, &r, &about), "{search}");
        }
        // What does not need it is still seen.
        r.starred = true;
        assert!(matches("to:raj OR is:starred", &r, &about));
        assert!(!matches("-to:raj is:starred", &r, &about));
    }

    #[test]
    fn a_value_no_mail_can_have_colors_nothing_in_a_file_either() {
        let own = own(&[]);
        let about = about(&own, &none);
        let r = thread(false);
        let matches = |c| Ready::would_match(&all(c), &words(), &r, &about);
        for bad in ["", " ", "@", "a, b"] {
            assert!(!matches(not(domain(bad))), "domain {bad:?}");
            assert!(!matches(not(sender(bad))), "sender {bad:?}");
        }
        assert!(!matches(subject(" ")));
        // Beside one that is right, the rule is no wider for it.
        let when = When::All(vec![domain("example.com"), not(domain(""))]);
        assert!(!Ready::would_match(&when, &words(), &r, &about));
        // One that only has to be tidied is.
        assert!(matches(domain(" @Example.COM ")));
        let rules: ColorRules = serde_json::from_value(json!({"rules": [
            {"id": "1", "on": true, "tint": "red", "when": {"all": [
                {"field": "domain", "is": false, "value": ""}]}}]}))
        .unwrap();
        assert!(Ready::new(&rules, &words()).is_empty());
    }

    #[test]
    fn the_first_rule_that_surely_matches_wins() {
        let own = own(&["me@example.com"]);
        let about = about(&own, &none);
        let rule = |id: &str, on, tint, when| Rule {
            id: id.into(),
            on,
            tint,
            when,
        };
        let rules = ColorRules {
            rules: vec![
                rule("off", false, Tint::Red, all(domain("example.com"))),
                rule("later", true, Tint::Orange, When::Search("-to:me".into())),
                rule("no", true, Tint::Yellow, all(domain("other.example"))),
                rule("yes", true, Tint::Green, When::Search("from:raj".into())),
                rule("after", true, Tint::Blue, all(domain("example.com"))),
            ],
        };
        let ready = Ready::new(&rules, &words());
        assert_eq!(ready.tint(&thread(false), &about), Some(Tint::Green));
        // Once fetched, the earlier rule is decided and takes it.
        assert_eq!(ready.tint(&thread(true), &about), Some(Tint::Orange));
        assert!(!ready.is_empty());
        assert!(!ready.uses_labels());

        let nothing = Ready::new(
            &ColorRules {
                rules: vec![
                    rule("off", false, Tint::Red, all(domain("example.com"))),
                    rule("blank", true, Tint::Red, When::Search("  ".into())),
                    rule("none", true, Tint::Red, When::All(Vec::new())),
                ],
            },
            &words(),
        );
        assert!(nothing.is_empty());
        assert_eq!(nothing.tint(&thread(true), &about), None);

        let labelled = Ready::new(
            &ColorRules {
                rules: vec![rule("l", true, Tint::Red, When::Search("in:Bills".into()))],
            },
            &words(),
        );
        assert!(labelled.uses_labels());
    }

    #[test]
    fn relative_dates_follow_today() {
        use chrono::TimeZone;
        let own = own(&[]);
        let mut about = about(&own, &none);
        let noon = about.today.and_hms_opt(12, 0, 0).unwrap();
        let mut r = thread(false);
        r.timestamp_ms = chrono::Local
            .from_local_datetime(&noon)
            .unwrap()
            .timestamp_millis();
        assert!(matches("newer_than:7d", &r, &about));
        about.today += chrono::TimeDelta::days(10);
        assert!(!matches("newer_than:7d", &r, &about));
        assert!(matches("older_than:7d", &r, &about));
    }

    #[test]
    fn a_search_says_what_it_cannot_do() {
        let caveats = |s| read_search(s, &words()).unwrap().1;
        assert!(
            caveats("in:done").never
                && caveats("bcc:a").never
                && caveats("category:promotions").never
        );
        assert!(caveats("-invoice").never); // a word not found is never sure
        assert!(
            caveats("to:a").later
                && caveats("with:a@example.com").later
                && caveats("filename:pdf").later
        );
        assert!(caveats("invoice").partial);
        assert_eq!(caveats("from:a is:unread"), Caveats::default());
        assert!(read_search("  ", &words()).is_none());

        // Either side of OR is enough, so it takes both to be never sure.
        for (text, never) in [
            ("from:dana OR in:done", false),
            ("in:done OR -invoice", true),
            ("from:dana OR in:done bcc:a", true),
            ("from:dana in:done", true),
            ("from:dana OR in:done is:unread", false),
        ] {
            assert_eq!(caveats(text).never, never, "{text}");
        }
        // The side that never counts says no more.
        assert_eq!(caveats("from:dana OR -filename:pdf"), Caveats::default());
        let own = own(&[]);
        assert!(matches(
            "from:raj OR in:done",
            &thread(false),
            &about(&own, &none)
        ));
    }

    #[test]
    fn a_form_reads_as_search_text() {
        assert_eq!(
            as_search(&[
                domain("acme.com"),
                not_subject("weekly digest"),
                has_files()
            ]),
            "from:acme.com -subject:\"weekly digest\" has:attachment"
        );
        assert_eq!(
            as_search(&[
                sender("dana@example.com"),
                Condition::Label {
                    is: false,
                    name: "Bills".into()
                },
                not(has_files()),
            ]),
            "from:dana@example.com -in:\"Bills\" -has:attachment"
        );
    }
}

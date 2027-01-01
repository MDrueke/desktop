//! Who a list row names: up to two people, their pictures stacked in the avatar's room
//! with the first in front, and how many more there are ("Ana, Ben +2").

use gpui::{AnyElement, Hsla, IntoElement, ParentElement, SharedString, Styled, div};
use nimbra_core::accounts::Held;
use nimbra_core::mail::{Authenticity, Person, View};

use super::Nimbra;
use super::finder::related_person;
use super::pictures::held;
use crate::data::{Mail, initials, tone_for};
use crate::ui::dp;

/// How many people a row names and shows the faces of; the rest are counted.
const NAMED: usize = 2;

/// Someone a row names, and whether it is the user (one of the account's addresses).
struct Named {
    person: Person,
    own: bool,
}

/// What a row's sender line says: one person's whole name, or the first names of two
/// (the user as Me), and how many more there are.
fn names_of(named: &[Named], more: usize) -> (String, Option<String>) {
    let me = t!("list-me");
    let name = |n: &Named, whole: bool| -> String {
        if n.own {
            return me.to_string();
        }
        let label = n.person.label().trim();
        if whole {
            label.to_string()
        } else if n.person.name.trim().is_empty() {
            // An address alone: what is before the @.
            label.split('@').next().unwrap_or(label).to_string()
        } else {
            // "Lima, Ana" is Ana.
            let given = label.split_once(',').map_or(label, |(_, given)| given);
            given.split_whitespace().next().unwrap_or(label).to_string()
        }
    };
    let whole = named.len() < 2;
    let names = named
        .iter()
        .map(|n| name(n, whole))
        .collect::<Vec<_>>()
        .join(", ");
    (names, (more > 0).then(|| format!("+{more}")))
}

/// `person` with the name `known` has for their address when the mail gave none: Nimbra
/// sends to addresses alone, so its own mail names nobody in To. A name the mail has stays.
fn with_name(person: &Person, known: impl FnOnce(&str) -> Option<String>) -> Person {
    let mut person = person.clone();
    if person.name.trim().is_empty()
        && let Some(name) = known(&person.address)
    {
        person.name = name;
    }
    person
}

/// Each of two faces stacked in an avatar's room of `size` points (`stacked`).
fn stacked_face(size: f32) -> f32 {
    (size * 0.75).round()
}

/// In one avatar's room of `size` points, two faces (`stacked_face`): `front` at the
/// bottom right over `back` at the top left, parted by a ring of the row's colour.
fn stacked(front: AnyElement, back: AnyElement, size: f32, ring: Hsla) -> AnyElement {
    let gap = 1.5;
    div()
        .relative()
        .flex_none()
        .size(dp(size))
        .child(div().absolute().top_0().left_0().child(back))
        .child(
            div()
                .absolute()
                .right(dp(-gap))
                .bottom(dp(-gap))
                .p(dp(gap))
                .rounded_full()
                .bg(ring)
                .child(front),
        )
        .into_any_element()
}

impl Nimbra {
    /// Whether the open mailbox's rows name their recipients: Sent and Drafts.
    pub(super) fn lists_recipients(&self) -> bool {
        matches!(self.mailbox.base(), View::Sent | View::Drafts)
    }

    /// The name saved for `address` in Apple Contacts (while it is on), else the one learnt
    /// from the mail of row `m`'s account (`contacts.rs`). Shown only, never sent. Memory
    /// only.
    fn known_name(&self, m: &Mail, address: &str) -> Option<String> {
        crate::system_contacts::book()
            .and_then(|book| book.name_of(address))
            .or_else(|| {
                self.client_for(m.account.as_deref())?
                    .contacts()?
                    .name_of(address)
            })
    }

    /// Who row `m` names, in order, and how many more there are: its senders, newest
    /// first, or in Sent and Drafts its recipients (To, then Cc), from `Row::cast`, by the
    /// name known for them when the mail has only their address (`known_name`). The user
    /// comes after everyone else, so the row is about who they write with; alone, they are
    /// Me. Empty for a row that does not know them yet (kept before it did), which names
    /// its sender as before.
    fn named(&self, m: &Mail) -> (Vec<Named>, usize) {
        let recipients = self.lists_recipients();
        let people = if recipients {
            &m.cast.recipients
        } else {
            &m.cast.senders
        };
        let own = self.own_addresses(self.account_of(m));
        let is_own = |p: &Person| own.iter().any(|a| a.eq_ignore_ascii_case(&p.address));
        let (others, mine): (Vec<&Person>, Vec<&Person>) = people.iter().partition(|p| !is_own(p));
        let all = others.len() + mine.len().min(1);
        let named = others
            .into_iter()
            .map(|p| (p, false))
            .chain(mine.into_iter().take(1).map(|p| (p, true)))
            .take(NAMED)
            .map(|(person, own)| Named {
                // Recipients only: a sender shows as their own mail has them.
                person: if recipients && !own {
                    with_name(person, |address| self.known_name(m, address))
                } else {
                    person.clone()
                },
                own,
            })
            .collect::<Vec<_>>();
        let more = all - named.len();
        (named, more)
    }

    /// The face of someone row `m` names: as the row's sender's is drawn (`sender_face`)
    /// when they wrote its latest message; the user's own account's (picture, colour and
    /// initials) in Sent and Drafts or on their own copy; anyone else's as unvouched for.
    fn named_face(&self, m: &Mail, n: &Named, size: f32) -> AnyElement {
        let address = &n.person.address;
        let label = n.person.label();
        let own_mail = self.lists_recipients() || crate::data::own_copy(m);
        let held = if address.eq_ignore_ascii_case(m.sender_address.trim()) {
            held(own_mail, m.authenticity)
        } else if n.own && own_mail {
            Held::OwnCopy
        } else {
            Held::Received(Authenticity::Unknown)
        };
        // Through `face_held`: the user's own wears their account's look, as everywhere.
        self.face_held(address, held, tone_for(label), &initials(label), size)
    }

    /// Row `m`'s avatar: the first person it names in front of the second, if there is
    /// one other than the user, parted by `ring`; the sender's alone on a row that names
    /// no one yet.
    pub(super) fn row_faces(
        &self,
        t: &crate::theme::Theme,
        m: &Mail,
        size: f32,
        ring: Hsla,
    ) -> AnyElement {
        // A strong scam warning shows in the list too, as a shield (`scam_card`).
        if self.scam_warned(m) {
            return super::scam_card::shield_face(t, size);
        }
        let (mut named, _) = self.named(m);
        // The user's own face only when no one else is named: the row is about the others.
        if named.len() > 1 {
            named.retain(|n| !n.own);
        }
        match named.as_slice() {
            [] => self.sender_avatar(m, self.in_drafts(), size),
            [one] => self.named_face(m, one, size),
            [front, back, ..] => {
                let face = stacked_face(size);
                stacked(
                    self.named_face(m, front, face),
                    self.named_face(m, back, face),
                    size,
                    ring,
                )
            }
        }
    }

    /// Whom row `m`'s conversation is with (`related_person`), as its mail names them.
    pub(super) fn row_person(&self, m: &Mail) -> Person {
        let own = self.own_addresses(self.account_of(m));
        let address = related_person(&m.row, &own).unwrap_or(m.sender_address.trim());
        let wrote_it = address.eq_ignore_ascii_case(m.sender_address.trim());
        let name = if wrote_it && m.names_someone() {
            m.sender.trim()
        } else {
            m.header
                .to
                .iter()
                .chain(&m.header.cc)
                .chain(&m.cast.recipients)
                .chain(&m.cast.senders)
                .find(|p| p.address.trim().eq_ignore_ascii_case(address) && !p.name.is_empty())
                .map_or("", |p| p.name.trim())
        };
        Person {
            name: name.to_string(),
            address: address.to_string(),
        }
    }

    /// The face of `person`, whom row `m`'s conversation is with (`row_person`).
    pub(super) fn person_face(&self, m: &Mail, person: &Person, size: f32) -> AnyElement {
        let named = Named {
            person: person.clone(),
            own: false,
        };
        self.named_face(m, &named, size)
    }

    /// What row `m`'s sender line says (`names_of`): its sender's name on a row that names
    /// no one yet.
    pub(super) fn row_names(&self, m: &Mail) -> (SharedString, Option<String>) {
        let (named, more) = self.named(m);
        if named.is_empty() {
            return (m.shown_sender(self.in_drafts()), None);
        }
        let (names, more) = names_of(&named, more);
        (names.into(), more)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, address: &str, own: bool) -> Named {
        Named {
            person: Person {
                name: name.into(),
                address: address.into(),
            },
            own,
        }
    }

    #[test]
    fn a_recipient_with_an_address_alone_takes_the_name_known_for_it() {
        let person = |name: &str| Person {
            name: name.into(),
            address: "john@example.com".into(),
        };
        let known = |address: &str| (address == "john@example.com").then(|| "John Doe".to_string());
        assert_eq!(with_name(&person(""), known).label(), "John Doe");
        // The name the mail has stays.
        assert_eq!(with_name(&person("Johnny"), known).label(), "Johnny");
        // Nobody known: the address.
        assert_eq!(with_name(&person(""), |_| None).label(), "john@example.com");
    }

    #[test]
    fn one_person_is_named_whole_and_two_by_first_names_with_the_rest_counted() {
        let ana = named("Ana Lima", "ana@x.test", false);
        assert_eq!(names_of(&[ana], 0), ("Ana Lima".into(), None));
        let (ana, ben) = (
            named("Lima, Ana", "ana@x.test", false),
            named("", "ben@x.test", false),
        );
        assert_eq!(
            names_of(&[ana, ben], 3),
            ("Ana, ben".into(), Some("+3".into()))
        );
    }

    #[test]
    fn the_user_is_me() {
        let me = named("Dana Ruiz", "dana@x.test", true);
        assert_eq!(names_of(&[me], 0), ("Me".into(), None));
        let (ana, me) = (
            named("Ana Lima", "ana@x.test", false),
            named("Dana Ruiz", "dana@x.test", true),
        );
        assert_eq!(names_of(&[ana, me], 0), ("Ana, Me".into(), None));
    }
}

//! A person's card, under their name in the reader: the last conversations with them, whoever
//! wrote, and the last files that went either way. A click on the name of a message's sender
//! opens it, on an open message and on a folded one, as do their picture, the line under
//! their name (`person_line.rs`), the message's ⋯ menu and the command palette.
//!
//! It reads only the mail kept on this device (`MailStore`), in the background. Show all goes
//! to what lists the rest: the `with:` search, which asks the server too, or Files.
//!
//! It is a menu (`Menu::Person`): a window of its own over the emails' web views, or on Linux
//! drawn in the window that opened it.

use super::finder::Scope;
use super::menus::{Menu, MenuPopup, card_margin, popup_shadows};
use super::selection::{Layouts, Point};
use super::*;
use crate::theme::readable_text_on;
use crate::ui::Press as _;
use nimbra_core::listing::Row;
use nimbra_core::mail::{Attachment, Person};
use nimbra_core::mailstore::{FileFilter, FileFrom, MailStore};

pub(super) const CARD_WIDTH: f32 = 372.;
/// How many conversations and how many files it shows.
const SHOWN: usize = 3;
/// The newest conversations with someone looked through for the files sent to them.
pub(super) const LOOKED_THROUGH: usize = 40;
/// How long the card waits for what it shows, so it opens at its size. Past it, it opens and
/// is filled as the mail is read.
const WAITS: Duration = Duration::from_millis(200);

/// The card's edge and padding, and its parts' heights.
const EDGE: f32 = 1. + 6.;
const HEAD_H: f32 = 62.;
const TITLE_H: f32 = 28.;
const TALK_H: f32 = 50.;
const NOTE_H: f32 = 20.;
const LINE_H: f32 = 17.;
const FILE_H: f32 = 32.;
/// How long the colours take to slide in over the name, or out again.
const TURN: Duration = Duration::from_millis(200);
/// How long a line's Copy shows its check.
const COPIED: Duration = Duration::from_millis(1400);
/// The row of inbox categories, under "Always show in".
const SORTS_H: f32 = 34.;
/// The sides of its rows, and how far left of the name it opens: their words line up.
pub(super) const SIDE: f32 = 12.;

/// Who wrote a conversation's latest message, as its line says it.
#[derive(Clone, Debug, PartialEq)]
enum Writer {
    You,
    /// Whose card it is: the line is their words alone.
    Them,
    Other(String),
}

/// A conversation it lists.
#[derive(Clone)]
struct Talk {
    mail: Mail,
    writer: Writer,
    /// The first line of the user's note on it.
    note: Option<String>,
}

/// A file it lists, with the conversation it is in.
#[derive(Clone)]
struct Sent {
    file: Attachment,
    date_ms: i64,
    own: bool,
    mail: Mail,
}

/// The Space and the account shown, as they were.
#[derive(Clone, PartialEq)]
struct Place {
    space: String,
    account: String,
    generation: u64,
}

/// What the card shows, kept by the app and told to the menu that draws it.
#[derive(Clone)]
pub(super) struct PersonCard {
    /// The conversation it was opened from, which it leaves out.
    pub(super) open: ThreadKey,
    /// What was shown then: past it, the card is another place's, and is no longer told nor
    /// followed.
    place: Place,
    /// The accounts it covers.
    scope: Scope,
    pub(super) person: Person,
    picture: super::pictures::Shown,
    /// The automatic colour of their initials.
    tone: Tone,
    initials: SharedString,
    /// Whose avatar colour a click on their initials picks (`Nimbra::avatar_key`): None
    /// while a picture shows.
    pub(super) avatar: Option<String>,
    /// Where their mail can be put, on an account whose inbox is sorted (`category_choices`):
    /// Automatic and each category, by name; the one it goes to; and who and where it is.
    sorts: Vec<(Option<nimbra_core::sorting::Category>, SharedString)>,
    sorted: Option<usize>,
    sorter: Option<(String, Arc<mail::Client>)>,
    /// How tall it can be under the name (`Nimbra::person_card_room`): past it, it lists
    /// fewer files and conversations rather than leave the name.
    pub(super) room: Option<f32>,
    /// `None` while the mail is read.
    talks: Option<Vec<Talk>>,
    files: Option<Vec<Sent>>,
    /// Whether they sent any file, listed here or older.
    sent_files: bool,
    /// One per opening, and how many times it was told something since.
    serial: u64,
    pub(super) told: u64,
}

/// The card's name and address, as blocks of what can be picked.
const NAME: usize = 0;
const ADDRESS: usize = 1;

/// What a drag (or a double- or triple-click) picked of the card's name and address, as the
/// reader's header picks its sender's (`selection`). ⌘C copies it.
#[derive(Clone, Copy)]
pub(super) struct Pick {
    anchor: Point,
    head: Point,
    dragging: bool,
}

impl Pick {
    fn in_block(&self, block: usize, len: usize) -> Option<std::ops::Range<usize>> {
        let key = |p: Point| (p.block, p.offset);
        let (start, end) = if key(self.anchor) <= key(self.head) {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        };
        if block < start.block || block > end.block {
            return None;
        }
        let from = if start.block == block {
            start.offset
        } else {
            0
        };
        let to = if end.block == block { end.offset } else { len };
        let range = from.min(len)..to.min(len);
        (!range.is_empty()).then_some(range)
    }
}

/// Where `offset` of a line as `shown` is in `whole`, all of it: a line too long is cut short
/// with "…", and a pick that reaches the cut goes to its end, so what is copied is never part
/// of an address that looks like all of it.
pub(super) fn in_whole(whole: &str, shown: &str, offset: usize) -> usize {
    if shown == whole {
        return offset;
    }
    let same = whole.chars().zip(shown.chars());
    let cut: usize = same
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    if offset < cut { offset } else { whole.len() }
}

/// What a press on it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Press {
    /// Where their mail goes (`sorts`).
    Sort(usize),
    /// Their initials: slides their colours in, or out again.
    Color,
    AllMail,
    Talk(usize),
    AllFiles,
    File(usize),
}

impl PersonCard {
    /// What can be pressed, in the order the keys go through: top to bottom, then their
    /// initials, which are seldom what the card is opened for.
    pub(super) fn presses(&self) -> Vec<Press> {
        let (talks, files) = self.shown();
        let mut presses: Vec<Press> = (0..self.sorts.len()).map(Press::Sort).collect();
        if talks > 0 {
            presses.push(Press::AllMail);
            presses.extend((0..talks).map(Press::Talk));
        }
        if files > 0 {
            presses.push(Press::AllFiles);
            presses.extend((0..files).map(Press::File));
        }
        presses.extend(self.avatar.as_ref().map(|_| Press::Color));
        presses
    }

    pub(super) fn height(&self) -> f32 {
        let (talks, files) = self.shown();
        self.height_of(talks, files)
    }

    /// How many conversations and files it lists: all it has, or fewer to fit its `room`,
    /// files going first, down to one conversation.
    fn shown(&self) -> (usize, usize) {
        let mut talks = self.talks.as_ref().map_or(0, Vec::len);
        let mut files = self.files.as_ref().map_or(0, Vec::len);
        let Some(room) = self.room else {
            return (talks, files);
        };
        while self.height_of(talks, files) > room {
            if files > 1 {
                files -= 1;
            } else if talks > 1 {
                talks -= 1;
            } else if files > 0 {
                files = 0;
            } else {
                break;
            }
        }
        (talks, files)
    }

    /// How tall it is with one conversation, its note and no files.
    pub(super) fn least(&self) -> f32 {
        let sorts = if self.sorts.is_empty() { 0. } else { SORTS_H };
        2. * EDGE + HEAD_H + sorts + TITLE_H + TALK_H + NOTE_H
    }

    /// Where what was `at` in `before`'s presses is in this card's, told since: None once it
    /// is no longer listed.
    pub(super) fn press_now(&self, before: &PersonCard, at: usize) -> Option<usize> {
        let press = before.presses().get(at).copied()?;
        self.presses().iter().position(|p| *p == press)
    }

    /// Its height listing `talks` conversations and `files` files.
    fn height_of(&self, talks: usize, files: usize) -> f32 {
        let talks = match self.talks.as_deref() {
            // One line in their place: being read, or none.
            None | Some([]) => FILE_H,
            Some(all) => all
                .iter()
                .take(talks.max(1))
                .map(|talk| TALK_H + if talk.note.is_some() { NOTE_H } else { 0. })
                .sum(),
        };
        let files = match files {
            0 => 0.,
            n => LINE_H + TITLE_H + n as f32 * FILE_H,
        };
        let sorts = if self.sorts.is_empty() { 0. } else { SORTS_H };
        2. * EDGE + HEAD_H + sorts + TITLE_H + talks + files
    }

    /// Whether `other` is the same card, as it was told at another time.
    pub(super) fn same_opening(&self, other: &PersonCard) -> bool {
        self.serial == other.serial
    }

    #[cfg(test)]
    pub(super) fn listed(&self) -> (Vec<String>, Vec<String>) {
        let talks = self.talks.iter().flatten();
        let files = self.files.iter().flatten();
        (
            talks.map(|t| t.mail.subject.clone()).collect(),
            files.map(|f| f.file.name.clone()).collect(),
        )
    }

    /// Whether all it shows was read.
    #[cfg(test)]
    pub(super) fn is_full(&self) -> bool {
        self.talks.is_some() && self.files.is_some()
    }

    #[cfg(test)]
    pub(super) fn notes(&self) -> Vec<Option<String>> {
        let talks = self.talks.iter().flatten();
        talks.map(|t| t.note.clone()).collect()
    }
}

/// The headers of a conversation's messages, the latest first.
fn headers(row: &Row) -> impl Iterator<Item = &crate::data::Header> {
    std::iter::once(&row.header).chain(row.earlier.iter().map(|e| &e.header))
}

/// Whether a message went to `address`.
fn went_to(header: &crate::data::Header, address: &str) -> bool {
    header
        .to
        .iter()
        .chain(&header.cc)
        .chain(&header.bcc)
        .any(|p| p.address.trim().eq_ignore_ascii_case(address))
}

/// Whether `address` wrote one of its messages, or was sent one. The kept mail's search goes
/// by words: it finds other.ana@example.com for ana@example.com too.
fn is_with(row: &Row, address: &str) -> bool {
    let cast = row.cast.senders.iter().chain(&row.cast.recipients);
    row.sender_address.trim().eq_ignore_ascii_case(address)
        || cast
            .into_iter()
            .any(|p| p.address.trim().eq_ignore_ascii_case(address))
        || headers(row).any(|h| is_from(h, address) || went_to(h, address))
}

/// Whether `address` wrote a message: not when it failed the checks, as for the user's own
/// (`is_own`). Someone else's words and files are never listed as theirs.
fn wrote(header: &crate::data::Header, address: &str) -> bool {
    is_from(header, address) && header.authenticity != mail::Authenticity::Fail
}

fn is_from(header: &crate::data::Header, address: &str) -> bool {
    header.from.address.trim().eq_ignore_ascii_case(address)
}

/// A file with its message's Message-ID, which Gmail's come without: the same in every account
/// that has it (`newest`).
fn known(mut file: Attachment, message_id: &str) -> Attachment {
    if file.rfc_message_id.is_none() && !message_id.is_empty() {
        file.rfc_message_id = Some(message_id.to_string());
    }
    file
}

/// A message still being written, alone in its conversation: nothing was said yet.
fn only_a_draft(row: &Row) -> bool {
    row.earlier.is_empty() && (row.header.draft || row.labels.iter().any(|l| l == "DRAFT"))
}

/// Whether the user wrote a message, from one of `own`: not when it failed the checks, as
/// anyone can put the user's address in From (`scam_own`).
fn is_own(header: &crate::data::Header, own: &[String]) -> bool {
    let from = header.from.address.trim();
    header.own_copy
        || (header.authenticity != mail::Authenticity::Fail
            && own.iter().any(|o| o.trim().eq_ignore_ascii_case(from)))
}

fn writer(mail: &Mail, address: &str, own: &[String]) -> Writer {
    let from = match mail.header.from.address.trim() {
        "" => mail.sender_address.trim(),
        from => from,
    };
    if crate::data::own_copy(mail) || is_own(&mail.header, own) {
        Writer::You
    } else if from.eq_ignore_ascii_case(address) {
        Writer::Them
    } else {
        let name = match mail.header.from.label() {
            "" => mail.sender.as_str(),
            name => name,
        };
        Writer::Other(name.split_whitespace().next().unwrap_or(name).to_string())
    }
}

/// The files the user sent to `address` in a conversation.
fn sent_to(mail: &Mail, address: &str, own: &[String]) -> Vec<Sent> {
    headers(mail)
        .filter(|h| !h.draft && went_to(h, address) && is_own(h, own))
        .flat_map(|h| {
            h.attachments.iter().map(|file| Sent {
                file: known(file.clone(), &h.message_id),
                date_ms: if h.date_ms == 0 {
                    mail.timestamp_ms
                } else {
                    h.date_ms
                },
                own: true,
                mail: mail.clone(),
            })
        })
        .collect()
}

/// The newest of `files`, each once: one message in two accounts has the same file in both.
fn newest(mut files: Vec<Sent>) -> Vec<Sent> {
    files.sort_by_key(|f| std::cmp::Reverse(f.date_ms));
    let mut seen = HashSet::new();
    files.retain(|f| {
        let id = f.file.rfc_message_id.as_ref().filter(|id| !id.is_empty());
        id.is_none_or(|id| seen.insert((id.clone(), f.file.name.clone(), f.file.size)))
    });
    files.truncate(SHOWN);
    files
}

/// An account whose kept mail is read.
pub(super) struct Source {
    /// The mark its rows carry: none for the account shown.
    mark: Option<String>,
    db: Arc<MailStore>,
    pub(super) own: Vec<String>,
}

/// A conversation found, with its account's own addresses.
pub(super) type Found = (Mail, Vec<String>);

/// The newest conversations with `address` in every one of `sources`, `with` more words of a
/// search, and whether an account may have more than were looked through. Blocking (disk).
pub(super) fn read_talks(
    sources: &[Source],
    address: &str,
    with: &str,
) -> (Vec<(usize, Mail)>, bool) {
    let Some(query) = super::finder::read_query(&format!("with:{address} {with}")) else {
        return Default::default();
    };
    let query = kept::searchable(&query);
    let mut found: Vec<(usize, Mail)> = Vec::new();
    let mut over = false;
    for (at, source) in sources.iter().enumerate() {
        match source.db.search(&query, LOOKED_THROUGH, |_| None) {
            Ok(rows) => {
                over |= rows.len() >= LOOKED_THROUGH;
                found.extend(
                    rows.into_iter()
                        .filter(|row| {
                            kept::found_by_search(&row.labels, false)
                            && !only_a_draft(row)
                            && is_with(row, address)
                            // The line it shows would be a forger's words as theirs.
                            && (!is_from(&row.header, address) || wrote(&row.header, address))
                        })
                        .map(|row| (at, kept::kept_mail(row, source.mark.as_deref()))),
                )
            }
            Err(error) => eprintln!("nimbra: could not read the mail with someone: {error:#}"),
        }
    }
    found.sort_by_key(|(_, mail)| std::cmp::Reverse(mail.timestamp_ms));
    (found, over)
}

/// Whether a file is still one of a message of `address`'s that `row` shows, and not of a
/// draft: the list of files is behind for a message put in Trash since.
fn has_file(row: &Row, file: &Attachment, address: &str) -> bool {
    let of = |h: &&crate::data::Header| {
        !h.draft
            && wrote(h, address)
            && h.attachments
                .iter()
                .any(|a| a.message_id == file.message_id && a.attachment_id == file.attachment_id)
    };
    headers(row).any(|h| of(&h))
}

/// The newest files from `address` in an account: asked for more until enough are left, past
/// those of a shared mailbox or in Trash. Blocking (disk).
fn files_from(source: &Source, address: &str) -> anyhow::Result<Vec<Sent>> {
    super::files_view::settle(&source.db)?;
    let filter = FileFilter {
        from: Some(FileFrom::Address(address.to_string())),
        ..Default::default()
    };
    let (mut files, mut seen, mut most) = (Vec::new(), 0, 4 * SHOWN);
    loop {
        let kept = source.db.files(&filter, most)?;
        let found = kept.len();
        files.extend(kept.into_iter().skip(seen).filter_map(|kept| {
            let row = source.db.thread(&kept.thread_id).ok().flatten()?;
            // Some may be of a conversation gone since, or be there twice.
            if !kept::found_by_search(&row.labels, false)
                || !has_file(&row, &kept.attachment, address)
            {
                return None;
            }
            Some(Sent {
                file: known(kept.attachment, &kept.message_id),
                date_ms: kept.date_ms,
                own: false,
                mail: kept::kept_mail(row, source.mark.as_deref()),
            })
        }));
        files = newest(files);
        if files.len() == SHOWN || found < most {
            return Ok(files);
        }
        (seen, most) = (found, 4 * most);
    }
}

/// The newest files from `address`, and to them in the newest conversations with files, and
/// whether they sent any. Blocking (disk; the first time, once the kept mail's files are
/// indexed).
fn read_files(sources: &[Source], address: &str) -> (Vec<Sent>, bool) {
    let mut files: Vec<Sent> = read_talks(sources, address, "has:attachment")
        .0
        .iter()
        .flat_map(|(at, mail)| sent_to(mail, address, &sources[*at].own))
        .collect();
    for source in sources {
        match files_from(source, address) {
            Ok(theirs) => files.extend(theirs),
            Err(error) => eprintln!("nimbra: could not read the files from someone: {error:#}"),
        }
    }
    let theirs = files.iter().any(|f| !f.own);
    (newest(files), theirs)
}

impl Nimbra {
    /// Whether the name of a message's sender opens their card: someone else, with an
    /// address, whose mail an account keeps.
    pub(super) fn opens_person(&self, mail: &Mail, header: &crate::data::Header) -> bool {
        let address = header.from.address.trim();
        !header.own_copy
            && mail::is_address(address)
            && !self.owns(self.account_of(mail), address)
            && !crate::eml_files::is_file_mail(mail)
    }

    fn owns(&self, account: &str, address: &str) -> bool {
        match self.account_ref(account) {
            Some(account) => account.owns(address),
            None => self.shown_owns(address),
        }
    }

    /// Show history with the sender, from the command palette or its key: the card of the
    /// person the open conversation is with, under the latest message they wrote.
    pub(super) fn show_person(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(address) = self.sender_address_at(self.selected) else {
            return;
        };
        let Some(mail) = self.open_mail() else {
            return;
        };
        let theirs = |h: &crate::data::Header| is_from(h, &address);
        let at = headers(&mail).position(theirs);
        let person = match at {
            Some(_) => None,
            // They wrote none of it: whom the user wrote to.
            None => Some(
                headers(&mail)
                    .flat_map(|h| h.to.iter().chain(&h.cc))
                    .find(|p| p.address.trim().eq_ignore_ascii_case(&address))
                    .cloned()
                    .unwrap_or(Person {
                        name: String::new(),
                        address: address.clone(),
                    }),
            ),
        };
        let mail = mail.into_owned();
        self.open_person_card(mail, at.unwrap_or(0), person, window, cx);
    }

    /// The card of whoever wrote the message at `at` of the open conversation.
    pub(super) fn open_person(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mail) = self.open_mail().map(|mail| mail.into_owned()) {
            self.open_person_card(mail, at, None, window, cx);
        }
    }

    /// Opens the card under the name of message `at` of `mail`, the conversation `window`
    /// shows, for its sender or for `person`: once their mail is read, or after `WAITS` as it
    /// is by then.
    pub(super) fn open_person_card(
        &mut self,
        mail: Mail,
        at: usize,
        person: Option<Person>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Placed in the window that shows the name: never another that has the keyboard
        // (Settings, after a change there), where the name is not, nor its place.
        let shows_mail = window.root::<Nimbra>().flatten().is_some()
            || window.root::<MessageWindow>().flatten().is_some();
        if !shows_mail {
            if let Some(main) = crate::main_window(cx) {
                cx.defer(move |cx| {
                    main.update(cx, |this, window, cx| {
                        this.open_person_card(mail, at, person, window, cx)
                    })
                    .ok();
                });
            }
            return;
        }
        // The click on the name that just closed it, by its press outside the card.
        if self.menu_dismissed.is_some_and(|(closed, when)| {
            closed == Menu::Person(at) && when.elapsed() < Duration::from_millis(400)
        }) {
            self.menu_dismissed = None;
            return;
        }
        let Some(header) = headers(&mail).nth(at).cloned() else {
            return;
        };
        let sender = person.is_none();
        if sender && !self.opens_person(&mail, &header) {
            return;
        }
        let person = person.unwrap_or_else(|| header.from.clone());
        let address = person.address.trim().to_string();
        let label = person.label().to_string();
        // As beside the name: a message warned about shows no logo or picture.
        let warned = self.scam_place(&mail) == Some(at) && self.scam_verdict(&mail).is_some();
        let held = super::pictures::held(
            false,
            match (warned, sender) {
                (true, _) => mail::Authenticity::Fail,
                (false, true) => header.authenticity,
                (false, false) => mail::Authenticity::Unknown,
            },
        );
        // As beside the name too.
        let (tone, initials) = match (sender, at) {
            (false, _) => (
                crate::data::tone_for(&label),
                crate::data::initials(&label).into(),
            ),
            (true, 0) => self.latest_look(&mail),
            (true, at) => {
                let (tone, initials, _) = mail.earlier_look(at - 1);
                (tone, initials)
            }
        };
        let sorter = self.category_sender_of(&address, self.account_of(&mail));
        let (sorts, sorted) = match &sorter {
            Some((address, client)) => {
                let (choices, picked) =
                    self.category_choices(address, self.account_of(&mail), client);
                let sorts = choices.into_iter().map(|choice| match choice {
                    None => (None, t!("actions-menu-category-automatic")),
                    Some((category, view)) => (Some(category), self.title(view)),
                });
                (sorts.collect(), picked)
            }
            None => (Vec::new(), None),
        };
        let open = self.thread_key(&mail);
        let scope = self.person_scope(&mail);
        self.person_serial += 1;
        let serial = self.person_serial;
        self.person_card = Some(PersonCard {
            open: open.clone(),
            place: self.person_place(),
            scope: scope.clone(),
            picture: self.picture_held(&address, held),
            tone,
            initials,
            // Not where a warning alone hides their picture, which the colour is not for.
            avatar: self.avatar_key(&address, held).filter(|_| {
                let own = super::pictures::held(false, header.authenticity);
                !sender || self.picture_held(&address, own).is_none()
            }),
            sorts,
            sorted,
            sorter,
            room: None,
            person,
            talks: None,
            files: None,
            sent_files: false,
            serial,
            told: 0,
        });
        if self.is_demo() {
            self.fill_with_samples(&address, cx);
            self.toggle_menu(Menu::Person(at), window, cx);
            return;
        }
        // A message window goes on showing its own, whatever the main one opens.
        let own_window = window.root::<MessageWindow>().flatten().is_some();
        let (read, ready) = futures::channel::oneshot::channel::<()>();
        self.read_person(serial, address, scope, read, cx);
        cx.spawn_in(window, async move |this, cx| {
            let waits = cx.background_executor().timer(WAITS);
            futures::future::select(ready, waits).await;
            this.update_in(cx, |this, window, cx| {
                // Another one asked for since, or another conversation or place opened.
                let card = this.person_card.as_ref().filter(|c| c.serial == serial);
                let still = card.is_some_and(|c| c.place == this.person_place())
                    && (own_window
                        || !this.in_empty_space()
                            && this
                                .open_mail()
                                .is_some_and(|mail| this.thread_key(&mail) == open));
                if still {
                    this.toggle_menu(Menu::Person(at), window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether an email several accounts have is listed once in `scope`.
    pub(super) fn lists_once(&self, scope: &Scope) -> bool {
        matches!(scope, Scope::All) && self.look.deduplicate_mail
    }

    /// The accounts of `scope` whose kept mail is read: those a search from here looks in,
    /// as Show all does.
    pub(super) fn person_sources(&self, scope: &Scope) -> Vec<Source> {
        let accounts: Vec<String> = match scope {
            Scope::All => self
                .settings
                .space_accounts()
                .filter(|a| !self.settings.is_off(&a.id))
                .map(|a| a.id.clone())
                .collect(),
            Scope::Account(account) => vec![account.clone()],
        };
        accounts
            .into_iter()
            .filter_map(|account| {
                Some(Source {
                    db: self.db_of(&account)?,
                    own: self.own_addresses(&account),
                    mark: (account != self.account_id).then_some(account),
                })
            })
            .collect()
    }

    /// Reads what the card `serial` shows, in the background: the conversations, then the
    /// files, which can take longer the first time. `read` is told once all is there.
    fn read_person(
        &self,
        serial: u64,
        address: String,
        scope: Scope,
        read: futures::channel::oneshot::Sender<()>,
        cx: &mut Context<Self>,
    ) {
        let once = self.lists_once(&scope);
        let sources = Arc::new(self.person_sources(&scope));
        cx.spawn(async move |this, cx| {
            let (talks, over) = {
                let (sources, address) = (sources.clone(), address.clone());
                cx.background_spawn(async move { read_talks(&sources, &address, "") })
                    .await
            };
            let told = this.update(cx, |this, cx| {
                if let Some(card) = this.person_card.as_ref().filter(|c| c.serial == serial) {
                    let open = card.open.clone();
                    let address = card.person.address.trim().to_string();
                    this.count_talks(&open, &address, (&talks, over), &sources, once, cx);
                }
                let listed = talks
                    .iter()
                    .map(|(at, mail)| (mail.clone(), sources[*at].own.clone()))
                    .collect();
                this.tell_person(serial, cx, |this, card| {
                    card.talks = Some(this.person_talks(card, listed, once))
                })
            });
            if !matches!(told, Ok(true)) {
                return;
            }
            let (files, theirs) = cx
                .background_spawn(async move { read_files(&sources, &address) })
                .await;
            this.update(cx, |this, cx| {
                this.tell_person(serial, cx, |_, card| {
                    card.files = Some(files);
                    card.sent_files = theirs;
                })
            })
            .ok();
            read.send(()).ok();
        })
        .detach();
    }

    /// Changes the card `serial`, if it is still the one asked for; whether it is.
    fn tell_person(
        &mut self,
        serial: u64,
        cx: &mut Context<Self>,
        change: impl FnOnce(&Self, &mut PersonCard),
    ) -> bool {
        let Some(mut card) = self.person_card.take_if(|card| card.serial == serial) else {
            return false;
        };
        // Another place's now.
        if card.place != self.person_place() {
            return false;
        }
        change(self, &mut card);
        card.told += 1;
        self.person_card = Some(card);
        cx.notify();
        true
    }

    /// The accounts the card opened from `mail` covers: every one of the Space's in their
    /// common mailboxes, else the conversation's own. Not one picked in the search panel and
    /// left there.
    pub(super) fn person_scope(&self, mail: &Mail) -> Scope {
        let account = self.account_of(mail);
        match self.search_scope_here() {
            Scope::All if super::spaces::in_shown_space(&self.settings, account) => Scope::All,
            _ => Scope::Account(account.to_string()),
        }
    }

    fn person_place(&self) -> Place {
        Place {
            space: self.settings.active_space_id().to_string(),
            account: self.account_id.clone(),
            generation: self.account_gen,
        }
    }

    /// The conversations found besides the open one and its copies in other accounts. `once`:
    /// an email several accounts have is listed once.
    pub(super) fn other_talks(
        &self,
        open: &ThreadKey,
        found: Vec<Found>,
        once: bool,
    ) -> impl Iterator<Item = Found> + use<> {
        // A message listed on its own is of its conversation.
        let is_open = |mail: &Mail| {
            let (id, account) = self.thread_key(mail);
            account == open.1 && mail::thread_of_row(&id) == mail::thread_of_row(&open.0)
        };
        let copy = |mail: &Mail| mail.latest_message_id.clone().filter(|id| !id.is_empty());
        let mut seen: HashSet<String> = found
            .iter()
            .filter(|(mail, _)| is_open(mail))
            .filter_map(|(mail, _)| copy(mail))
            .collect();
        let others: Vec<Found> = found
            .into_iter()
            .filter(|(mail, _)| !is_open(mail))
            .filter(|(mail, _)| !once || copy(mail).is_none_or(|id| seen.insert(id)))
            .collect();
        others.into_iter()
    }

    /// The conversations the card lists of those found.
    fn person_talks(&self, card: &PersonCard, found: Vec<Found>, once: bool) -> Vec<Talk> {
        self.other_talks(&card.open, found, once)
            .take(SHOWN)
            .map(|(mail, own)| Talk {
                writer: writer(&mail, card.person.address.trim(), &own),
                note: self.note_of(&mail).and_then(|note| {
                    let line = note.text.lines().find(|line| !line.trim().is_empty())?;
                    Some(line.trim().to_string())
                }),
                mail,
            })
            .collect()
    }

    /// How many conversations of the sample mail are with `address`, besides `open`.
    pub(super) fn sample_talks(&self, open: &ThreadKey, address: &str) -> usize {
        self.mails
            .iter()
            .filter(|mail| is_with(mail, address) && !mail.is_sample_draft())
            .filter(|mail| self.thread_key(mail) != *open)
            .count()
    }

    /// The sample mail's, which is in no store.
    fn fill_with_samples(&mut self, address: &str, cx: &mut Context<Self>) {
        let own = self.own_addresses(&self.account_id);
        let mut found: Vec<Mail> = self
            .mails
            .iter()
            .filter(|mail| is_with(mail, address) && !mail.is_sample_draft())
            .cloned()
            .collect();
        found.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
        let files: Vec<Sent> = found
            .iter()
            .flat_map(|mail| {
                let theirs = headers(mail)
                    .filter(|h| wrote(h, address))
                    .flat_map(|h| &h.attachments)
                    .map(|file| Sent {
                        file: file.clone(),
                        date_ms: mail.timestamp_ms,
                        own: false,
                        mail: mail.clone(),
                    });
                theirs.chain(sent_to(mail, address, &own))
            })
            .collect();
        let found = found.into_iter().map(|m| (m, own.clone())).collect();
        self.tell_person(self.person_serial, cx, |this, card| {
            card.talks = Some(this.person_talks(card, found, false));
            card.sent_files = files.iter().any(|f| !f.own);
            card.files = Some(newest(files));
        });
    }

    /// A press on the card, which has closed.
    pub(super) fn person_press(&mut self, press: Press, cx: &mut Context<Self>) {
        let Some(card) = self.person_card.clone() else {
            return;
        };
        if card.place != self.person_place() {
            return;
        }
        let address = card.person.address.trim().to_string();
        let scope = card.scope.clone();
        let query = format!("with:{address}");
        self.person_file = None;
        match press {
            Press::Sort(at) => self.sort_person(at, cx),
            // The card's own (`MenuPopup::choose`).
            Press::Color => {}
            Press::AllMail => self.in_menu_host(cx, move |this, window, cx| {
                if window.root::<MessageWindow>().flatten().is_some() {
                    crate::show_main_window(cx);
                }
                this.search_person(scope, &query, None, cx)
            }),
            Press::Talk(at) => {
                if let Some(talk) = card.talks.iter().flatten().nth(at) {
                    self.open_talk(scope, query, talk.mail.clone(), None, cx)
                }
            }
            Press::File(at) => {
                if let Some(sent) = card.files.iter().flatten().nth(at) {
                    self.open_talk(scope, query, sent.mail.clone(), Some(sent.file.clone()), cx)
                }
            }
            Press::AllFiles => {
                // Files narrows by who sent them: when they sent none, the mail with files
                // is searched instead, for the user's to them alone.
                let theirs = card.sent_files;
                let name = card.person.label().to_string();
                self.in_menu_host(cx, move |this, window, cx| {
                    if window.root::<MessageWindow>().flatten().is_some() {
                        crate::show_main_window(cx);
                    }
                    if theirs {
                        this.show_files_from(FileFrom::Address(address), name, scope, cx)
                    } else {
                        this.search_person(scope, &format!("{query} has:attachment"), None, cx)
                    }
                });
            }
        }
    }

    /// Edit › Copy or ⌘C reaching the window under an open card: what is picked on it.
    pub(super) fn copy_card_pick(&self, cx: &mut App) -> bool {
        let popup = match (&self.menu_inline, self.menu_window) {
            (Some((view, ..)), _) => Some(view.clone()),
            (None, Some(window)) => window.entity(cx).ok(),
            _ => None,
        };
        let text = popup.and_then(|popup| popup.read(cx).person_picked());
        if let Some(text) = &text {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
        }
        text.is_some()
    }

    /// Puts their mail in choice `at` of the card's `sorts`: their threads are sorted again,
    /// as from "Always show in…".
    pub(super) fn sort_person(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(card) = self.person_card.as_ref() else {
            return;
        };
        let (Some((address, client)), Some((category, _))) =
            (card.sorter.clone(), card.sorts.get(at).cloned())
        else {
            return;
        };
        self.tell_person(self.person_serial, cx, |_, card| card.sorted = Some(at));
        // Picked here since, it is what holds: Undo of a menu's choice would not be.
        self.undo_category = None;
        self.sort_sender(address, client, category, cx);
    }

    /// Puts `address`'s mail in `category` (`None`: back to Automatic): their threads are
    /// sorted again, and the open mailbox and the counts checked.
    pub(super) fn sort_sender(
        &mut self,
        address: String,
        client: Arc<mail::Client>,
        category: Option<nimbra_core::sorting::Category>,
        cx: &mut Context<Self>,
    ) {
        // One at a time, the last choice for someone in place of one still to be made: two
        // at once could end with the first (each moves their mail on Gmail).
        self.person_sorts
            .retain(|(who, of, _)| *who != address || !Arc::ptr_eq(of, &client));
        self.person_sorts.push((address, client, category));
        if std::mem::replace(&mut self.person_sorting, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            while let Ok(Some((address, client, category))) = this.update(cx, |this, _| {
                let next = (!this.person_sorts.is_empty()).then(|| this.person_sorts.remove(0));
                this.person_sorting = next.is_some();
                next
            }) {
                let (sender, sorts) = (address.clone(), client.clone());
                cx.background_spawn(async move { sorts.choose_category(&sender, category) })
                    .await;
                this.update(cx, |this, cx| this.sender_sorted(&address, &client, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// The search for all mail with someone, in the accounts their card covers.
    fn search_person(
        &mut self,
        scope: Scope,
        query: &str,
        open: Option<Mail>,
        cx: &mut Context<Self>,
    ) {
        if let Scope::Account(account) = &scope {
            self.show_space_of(account, cx);
        }
        self.finder_scope = Some(scope);
        self.search_for(query, open, cx);
    }

    /// Opens a conversation the card lists, at the message `file` came in: among all mail
    /// with them (`query`), or from a message window in a window of its own.
    fn open_talk(
        &mut self,
        scope: Scope,
        query: String,
        mail: Mail,
        file: Option<Attachment>,
        cx: &mut Context<Self>,
    ) {
        self.in_menu_host(cx, move |this, window, cx| {
            if window.root::<MessageWindow>().flatten().is_some() {
                this.open_mail_window(mail, cx);
                return;
            }
            this.person_file = file.map(|file| (this.asked_for(&query), file));
            this.search_person(scope, &query, Some(mail), cx);
            if this.is_demo() {
                this.show_file(this.selected);
            }
        });
    }
}

impl MenuPopup {
    /// The card, drawn from what it was last told. A window of its own follows its height.
    pub(super) fn draw_person(
        &self,
        card: &PersonCard,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        if !self.inline {
            let size = gpui::size(
                to_screen(CARD_WIDTH + 2. * menus::MENU_MARGIN),
                to_screen(card.height() + 2. * menus::MENU_MARGIN),
            );
            if window.bounds().size != size {
                window.resize(size);
            }
        }
        let presses = card.presses();
        let place = |press: Press| presses.iter().position(|p| *p == press).unwrap_or(0);
        let small = |d: Div| {
            d.text_size(dp(12.))
                .line_height(dp(16.))
                .text_color(t.text3)
        };
        let name = card.person.label().to_string();
        let address = card.person.address.trim().to_string();
        let tone = card.avatar.as_deref().and_then(crate::data::picked_tone);
        let face = super::pictures::face_of(
            card.picture.clone(),
            tone.unwrap_or(card.tone),
            &card.initials,
            40.,
        );
        // Initials: a palette over them under the pointer, and a click slides the colours in
        // over the name (and out again), as the reader's opens its own.
        let face = div()
            .id("person-face")
            .relative()
            .flex_none()
            .rounded_full()
            .child(face);
        let face = if card.avatar.is_some() {
            let label = t!("actions-menu-avatar-color");
            let face = face
                .group("person-face")
                .tooltip(tip(t.dark, label.clone(), ""))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(gpui::black().opacity(0.5))
                        .opacity(0.)
                        .group_hover("person-face", |s| s.opacity(1.))
                        .child(icon("palette", 18., gpui::white())),
                );
            self.pressable(face, place(Press::Color), 20., t, cx)
                .aria_label(label)
                .aria_expanded(self.colors.is_some())
        } else {
            face
        };
        let layouts = Layouts::default();
        let pickable = |block: usize, text: &str, cx: &mut Context<Self>| {
            let whole = text.to_string();
            let styled = StyledText::new(text.to_string());
            let layout = styled.layout().clone();
            layouts.borrow_mut().push((block, layout.clone()));
            let picked = self.person_pick.and_then(|p| p.in_block(block, text.len()));
            div()
                .relative()
                .truncate()
                .cursor(gpui::CursorStyle::IBeam)
                .child(super::selection::wash(
                    layout.clone(),
                    picked,
                    t.violet.opacity(0.3),
                ))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        let offset = layout
                            .index_for_position(event.position)
                            .unwrap_or_else(|nearest| nearest);
                        let text = &whole;
                        let offset = in_whole(text, &layout.text(), offset);
                        let (from, to) = match event.click_count {
                            1 => (offset, offset),
                            2 => {
                                let word = super::selection::word_at(text, offset);
                                (word.start, word.end)
                            }
                            _ => (0, text.len()),
                        };
                        this.person_pick = Some(Pick {
                            anchor: Point {
                                block,
                                offset: from,
                            },
                            head: Point { block, offset: to },
                            dragging: event.click_count == 1,
                        });
                        cx.notify();
                    }),
                )
                .child(styled)
        };
        // A line, with a Copy for all of it at its end under the pointer (a check once used).
        let line = |block: usize, text: &str, cx: &mut Context<Self>| {
            let copied = self.person_copied == Some(block);
            let (glyph, words) = match copied {
                true => ("done", t!("reading-copied")),
                false => ("copy", t!("actions-menu-copy")),
            };
            let group: SharedString = format!("person-line-{block}").into();
            let all = text.to_string();
            div()
                .group(group.clone())
                .flex()
                .items_center()
                .gap(dp(4.))
                .child(pickable(block, text, cx).min_w(dp(0.)))
                .child(
                    div()
                        .id(("person-copy", block))
                        .flex_none()
                        .p(dp(2.))
                        .rounded(dp(4.))
                        .cursor_pointer()
                        .role(gpui::Role::Button)
                        .aria_label(words.clone())
                        .tooltip(crate::ui::tip(t.dark, words, ""))
                        .hover(|s| s.bg(t.hover))
                        .when(!copied, |d| {
                            d.opacity(0.).group_hover(group, |s| s.opacity(1.))
                        })
                        .child(icon(glyph, 12., t.text3))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_person_line(block, all.clone(), cx)
                        })),
                )
        };
        let who = div()
            .id("person-who")
            .role(gpui::Role::Heading)
            .aria_label(name.clone())
            .aria_description(address.clone())
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .child(
                line(NAME, &name, cx)
                    .text_size(dp(15.))
                    .line_height(dp(20.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            // Someone with no name is said once, by their address.
            .when(name != address, |d| {
                d.child(small(line(ADDRESS, &address, cx)))
            });
        // The colours slide in over the name and fade it, and back the same way.
        let (open, turned) = self.person_turn;
        let turning = turned.is_some_and(|at| at.elapsed() < TURN);
        let still = |open: bool| if open { 1. } else { 0. };
        let shown = move |delta: f32| {
            let eased = 1. - (1. - delta).powi(3);
            if open { eased } else { 1. - eased }
        };
        let turn_id = ("person-turn", self.person_turns);
        let motion = turning && !crate::system::reduces_motion();
        let who = match motion {
            true => who
                .with_animation(turn_id, Animation::new(TURN), move |d, delta| {
                    d.opacity(1. - shown(delta))
                })
                .into_any_element(),
            false => who.opacity(1. - still(open)).into_any_element(),
        };
        let colors = (open || turning).then(|| {
            let (_, picked, side) = self.colors.clone().unwrap_or_default();
            let strip = div()
                .absolute()
                .inset_0()
                // Over the name and its Copy: a press on a colour is not one on them.
                .occlude()
                .flex()
                .items_center()
                .child(self.swatches(picked.as_deref(), &side, 4., t, cx).w_full())
                .id("person-colors")
                .role(gpui::Role::RadioGroup)
                .aria_label(t!("actions-menu-avatar-color"));
            match motion {
                true => strip
                    .with_animation(turn_id, Animation::new(TURN), move |d, delta| {
                        let x = shown(delta);
                        d.opacity(x).left(dp(16. * (1. - x)))
                    })
                    .into_any_element(),
                false => strip.into_any_element(),
            }
        });
        let head = div()
            .flex()
            .items_center()
            .gap(dp(12.))
            .h(dp(HEAD_H))
            .pl(dp(SIDE))
            .pr(dp(SIDE))
            .child(face)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w(dp(0.))
                    .h_full()
                    .child(who)
                    .children(colors),
            );
        // A part's title, with Show all while it lists something.
        let title = |words: SharedString,
                     all: Option<(Press, SharedString, Option<SharedString>)>,
                     cx: &mut Context<Self>| {
            small(div())
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .h(dp(TITLE_H))
                .pl(dp(SIDE))
                .pr(dp(4.))
                .font_weight(FontWeight::MEDIUM)
                .child(
                    div()
                        .id(words.clone())
                        .role(gpui::Role::Heading)
                        .aria_label(words.clone())
                        .child(words),
                )
                .children(all.map(|(press, name, more)| {
                    let at = place(press);
                    let row = div()
                        .id(("menu-item", at))
                        .px(dp(8.))
                        .py(dp(4.))
                        .rounded(dp(7.))
                        .font_weight(FontWeight::NORMAL)
                        .hover(|s| s.bg(t.hover))
                        .child(t!("reading-person-show-all"));
                    self.pressable(row, at, 7., t, cx)
                        .aria_label(name)
                        .when_some(more, |d, more| d.aria_description(more))
                }))
        };
        let (talks_shown, files_shown) = card.shown();
        let talks = card.talks.as_deref();
        let some = talks.is_some_and(|talks| !talks.is_empty());
        let all_mail = some.then(|| {
            let more = t!("actions-menu-find-with", address = address.clone());
            (Press::AllMail, t!("reading-person-show-all"), Some(more))
        });
        let nothing = |words: SharedString| {
            let role = gpui::Role::Status;
            small(div())
                .id("person-state")
                .role(role)
                .aria_label(words.clone())
                .when_some(crate::a11y::live_of(role), |d, live| d.aria_live(live))
                .flex()
                .items_center()
                .h(dp(FILE_H))
                .px(dp(SIDE))
                .child(words)
        };
        let mut parts = vec![head.into_any_element()];
        if !card.sorts.is_empty() {
            let words = t!("reading-person-show-in");
            let chips = card.sorts.iter().enumerate().map(|(i, (_, name))| {
                let at = place(Press::Sort(i));
                let on = card.sorted == Some(i);
                let chip = div()
                    .id(("menu-item", at))
                    .flex_none()
                    .px(dp(10.))
                    .py(dp(3.))
                    .rounded(dp(13.))
                    .border_1()
                    .text_size(dp(12.))
                    .line_height(dp(18.))
                    .hover(|s| s.bg(t.hover))
                    .map(|d| match on {
                        true => d
                            .bg(t.hover)
                            .border_color(t.border_strong)
                            .text_color(t.text)
                            .font_weight(FontWeight::MEDIUM),
                        false => d.border_color(t.border).text_color(t.text2),
                    })
                    .child(name.clone());
                self.pressable(chip, at, 13., t, cx)
                    .role(gpui::Role::RadioButton)
                    .aria_label(name.clone())
                    .aria_selected(on)
            });
            // "Always show in", then the choices on the same line, sliding sideways where
            // they are too many to fit.
            parts.push(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(10.))
                    .h(dp(SORTS_H))
                    .pl(dp(SIDE))
                    .child(
                        small(div())
                            .flex_none()
                            .font_weight(FontWeight::MEDIUM)
                            .child(words.clone()),
                    )
                    .child(
                        div()
                            .id("person-sorts")
                            .role(gpui::Role::RadioGroup)
                            .aria_label(words)
                            .flex()
                            .flex_1()
                            .min_w(dp(0.))
                            .items_center()
                            .gap(dp(6.))
                            .pr(dp(SIDE))
                            .overflow_x_scroll()
                            .children(chips),
                    )
                    .into_any_element(),
            );
        }
        parts.push(title(t!("app-list-a11y"), all_mail, cx).into_any_element());
        match talks {
            None => parts.push(nothing(t!("search-searching")).into_any_element()),
            Some([]) => parts.push(nothing(t!("reading-person-none")).into_any_element()),
            Some(talks) => {
                for (i, talk) in talks.iter().take(talks_shown).enumerate() {
                    parts.push(self.talk_row(talk, place(Press::Talk(i)), t, cx));
                }
            }
        }
        if let Some(files) = card.files.as_deref().filter(|_| files_shown > 0) {
            parts.push(
                div()
                    .flex_none()
                    .mx(dp(SIDE))
                    .my(dp((LINE_H - 1.) / 2.))
                    .h(dp(1.))
                    .bg(t.border)
                    .into_any_element(),
            );
            let all = Some((Press::AllFiles, t!("files-show-all"), None));
            parts.push(title(t!("app-view-files"), all, cx).into_any_element());
            for (i, sent) in files.iter().take(files_shown).enumerate() {
                parts.push(self.sent_row(sent, place(Press::File(i)), t, cx));
            }
        }
        div()
            .size_full()
            .p(dp(card_margin(self.inline)))
            .text_color(t.text)
            // A drag goes on over the whole card, to the name or address nearest the pointer;
            // a press off them lets go of what was picked.
            .on_mouse_move(
                cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                    let Some(pick) = this.person_pick.as_mut().filter(|p| p.dragging) else {
                        return;
                    };
                    if event.pressed_button != Some(MouseButton::Left) {
                        pick.dragging = false;
                    } else if let Some(mut head) =
                        super::selection::point_at(&layouts.borrow(), event.position)
                    {
                        let whole = if head.block == NAME { &name } else { &address };
                        let layouts = layouts.borrow();
                        if let Some((_, line)) = layouts.iter().find(|(b, _)| *b == head.block) {
                            head.offset = in_whole(whole, &line.text(), head.offset);
                        }
                        pick.head = head;
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.person_pick.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            // Edit › Copy, where the card's window has the keyboard.
            .on_action(cx.listener(|this, _: &crate::input::Copy, _, cx| {
                this.copy_person_pick(cx);
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .p(dp(EDGE - 1.))
                    .rounded(dp(14.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(popup_shadows(t))
                    .font_family(crate::theme::SANS)
                    .text_size(dp(13.))
                    .line_height(dp(18.))
                    .children(parts),
            )
    }

    fn talk_row(&self, talk: &Talk, at: usize, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mail = &talk.mail;
        let title = mail.shown_subject().to_string();
        let when = said_when(mail.timestamp_ms, mail);
        let text = mail.snippet.trim().to_string();
        let line = match &talk.writer {
            Writer::Them => text,
            Writer::You => t!("reading-person-said", name = t!("files-you"), text = text).into(),
            Writer::Other(name) => t!("reading-person-said", name = name, text = text).into(),
        };
        let note = readable_text_on(t.amber, t.raised, t.dark);
        let said = crate::a11y::listening().then(|| {
            let note = talk.note.as_deref().unwrap_or_default();
            crate::a11y::spoken_join([line.as_str(), note, when.as_ref()])
        });
        let row = div()
            .id(("menu-item", at))
            .flex()
            .flex_none()
            .flex_col()
            .px(dp(SIDE))
            .py(dp(7.))
            .rounded(dp(10.))
            .hover(|s| s.bg(t.hover))
            .child(titled(title.clone(), when, t))
            .child(
                div()
                    .mt(dp(2.))
                    .text_size(dp(12.))
                    .line_height(dp(16.))
                    .text_color(t.text3)
                    .truncate()
                    .child(line),
            )
            .children(talk.note.clone().map(|words| {
                div()
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .mt(dp(4.))
                    .text_size(dp(12.))
                    .line_height(dp(16.))
                    .text_color(note)
                    .child(icon("sticky-note", 12., note).flex_none())
                    .child(div().min_w(dp(0.)).truncate().child(words))
            }));
        self.pressable(row, at, 10., t, cx)
            .aria_label(title)
            .when_some(said, |d, said| d.aria_description(said))
            .into_any_element()
    }

    fn sent_row(&self, sent: &Sent, at: usize, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let (glyph, (from, to)) = super::reading::file_look(&sent.file.name, &sent.file.mime);
        let when = said_when(sent.date_ms, &sent.mail);
        let name = sent.file.name.clone();
        let row = div()
            .id(("menu-item", at))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .h(dp(FILE_H))
            .px(dp(SIDE))
            .rounded(dp(10.))
            .hover(|s| s.bg(t.hover))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(22.))
                    .rounded(dp(6.))
                    .bg(gradient(135., c(from, 1.), c(to, 1.)))
                    .child(icon(glyph, 12., gpui::white())),
            )
            .child(titled(name.clone(), when.clone(), t).flex_1().min_w(dp(0.)));
        self.pressable(row, at, 10., t, cx)
            .aria_label(name)
            .aria_description(when)
            .into_any_element()
    }

    /// Slides the colours in over the name, at the one picked for them, or out again.
    pub(super) fn toggle_person_colors(&mut self, cx: &mut Context<Self>) {
        let Some(owner) = self.owner.upgrade() else {
            return;
        };
        let open = self.colors.is_none();
        if open {
            let key = self.person.as_ref().and_then(|card| card.avatar.as_deref());
            let picked = key.and_then(|key| owner.read(cx).settings.avatar_color(key));
            self.colors = Some((usize::MAX, picked.map(str::to_string), Default::default()));
        } else {
            // Kept while they slide out (`person_turn`).
            self.colors = None;
        }
        self.person_turn = (open, Some(std::time::Instant::now()));
        self.person_turns += 1;
        // Drawn once more as the turn ends: off the name, the colours are gone.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TURN).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        cx.notify();
    }

    /// A line's Copy: all of it, and a check there for a moment.
    fn copy_person_line(&mut self, block: usize, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.person_copied = Some(block);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED).await;
            this.update(cx, |this, cx| {
                if this.person_copied == Some(block) {
                    this.person_copied = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// ⌘C: what was picked of the name and address, a line each; whether there was any.
    pub(super) fn copy_person_pick(&self, cx: &mut App) -> bool {
        let text = self.person_picked();
        if let Some(text) = &text {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
        }
        text.is_some()
    }

    fn person_picked(&self) -> Option<String> {
        let (card, pick) = (self.person.as_ref()?, self.person_pick?);
        let name = card.person.label();
        let address = card.person.address.trim();
        let blocks = [(NAME, name), (ADDRESS, address)];
        let parts: Vec<&str> = blocks
            .iter()
            .filter(|(block, _)| *block == NAME || name != address)
            .filter_map(|(block, text)| text.get(pick.in_block(*block, text.len())?))
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n"))
    }

    /// Something of the card that can be pressed, `at` its place among them (`presses`): lit
    /// and edged once the keys are on it. What it does under the pointer is `row`'s own.
    fn pressable(
        &self,
        row: Stateful<Div>,
        at: usize,
        radius: f32,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        let lit = self.active == Some(at);
        row.relative()
            .role(gpui::Role::Button)
            .cursor_pointer()
            .press(t)
            .when(lit, |d| d.aria_active_descendant())
            .when(lit && crate::ui::keyboard_focus(), |d| {
                d.bg(hover).child(crate::ui::focus_edge(t, radius))
            })
            .on_click(cx.listener(move |this, _, window, cx| this.choose(at, window, cx)))
    }
}

/// When something came, as the list says it, but for last week: its day alone, without the
/// weekday, which takes a third of the row. The sample mail has its own words for it.
fn said_when(at_ms: i64, mail: &Mail) -> SharedString {
    use crate::when::{Age, DAY_MONTH, local, now_local, sent_briefly, week_start};
    let now = now_local();
    let last_week = chrono::DateTime::from_timestamp_millis(at_ms)
        .filter(|_| at_ms > 0)
        .map(|when| when.with_timezone(&chrono::Local))
        .filter(|when| matches!(Age::of(*when, now, week_start()), Age::LastWeek));
    match last_week {
        Some(when) => local(when, DAY_MONTH).into(),
        None => match sent_briefly(at_ms, now) {
            when if when.is_empty() => mail.time.clone(),
            when => when.into(),
        },
    }
}

/// A row's name, cut short to leave its date whole at the end.
fn titled(name: String, when: SharedString, t: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(dp(8.))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(name),
        )
        .child(mono(when, t.text3))
}

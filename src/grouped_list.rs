//! The inbox's rows once mail is grouped by sender (`ListLook::group_by_sender`): the
//! conversations with one person or service share a row. Which ones do, which keep one of
//! their own, and where the keys go among them. `visible` goes on being every conversation
//! the mailbox lists.

use super::date_folds::FoldedDates;
use super::list::Slot;
use super::*;
use crate::data::{Row, Shared};
use nimbra_core::grouping::{self, GroupOptions, entry_of, groups_senders};
use nimbra_core::mailstore::MailStore;
use std::cell::RefMut;
use std::collections::HashSet;
use std::rc::Rc;

/// A grouped sender's conversations in the list, two or more, in its order (newest first).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SenderGroup {
    /// The address they are all with, in lower case.
    pub entry: String,
    pub rows: Vec<usize>,
    /// Older ones of theirs may be further down than the mailbox is loaded.
    pub more: bool,
}

/// What the groups' kept mail was read for: the account session, whether mail is grouped, and
/// whether messages are listed as conversations.
pub(super) type ReadFor = (u64, bool, bool);

/// The groups as last worked out, kept from frame to frame. Whom a row is with is worked out
/// again only for one that changed: a row held here gets a copy of its own when it does.
#[derive(Default)]
pub(super) struct KeptGroups {
    /// The account shown, and each account's addresses, as the entries were worked out by.
    account: String,
    own: HashMap<String, Vec<String>>,
    /// Starred conversations have rows of their own.
    starred_apart: bool,
    /// Each of `mails`, by its place, with whom it is with (`None`: it shares no row).
    entries: Vec<(Shared<Row>, Option<Rc<str>>)>,
    /// The groups among the rows last asked about, and whether there may be older mail.
    made: Vec<(Vec<usize>, bool, Rc<[SenderGroup]>)>,
    /// While a frame is drawn, which asks many times over: checked once.
    in_frame: bool,
    checked: bool,
}

/// What a frame asks of the whole list many times over, worked out once for it: a list of
/// 100,000 conversations was walked through a dozen times a frame.
#[derive(Default)]
pub(super) struct FrameRows {
    visible: Option<(RowsOf, Rc<[usize]>, FoldedDates)>,
    unread: Option<(RowsOf, usize)>,
}

/// What the rows shown depend on that a frame might change as it is drawn: the open
/// conversation's row, the mailbox, the Unread filter, and how many are listed.
type RowsOf = (usize, View, bool, usize);

/// How many lists of rows have their groups kept: a frame asks about the rows shown, and
/// about them with the groups' mail beyond the list, or with the dates folded away.
const MADE_KEPT: usize = 4;

/// The rows the keys move along, in the list's order, and the groups among them.
pub(super) struct Stops {
    /// Each a `Slot::Row`, or a `Slot::Group` by its newest conversation.
    pub slots: Vec<Slot>,
    pub groups: Rc<[SenderGroup]>,
}

impl Stops {
    fn group_at(&self, slot: Slot) -> Option<&SenderGroup> {
        match slot {
            Slot::Group(newest) => self.groups.iter().find(|g| g.rows[0] == newest),
            _ => None,
        }
    }

    fn of_group(&self, entry: &str) -> Option<usize> {
        let group = self.groups.iter().find(|g| g.entry == entry)?;
        self.slots
            .iter()
            .position(|s| *s == Slot::Group(group.rows[0]))
    }
}

impl KeptGroups {
    fn entry(&self, row: usize) -> Option<&Rc<str>> {
        self.entries.get(row)?.1.as_ref()
    }
}

impl Nimbra {
    /// The groups among the `visible` rows, in the list's order. A sender with a single
    /// conversation keeps its plain row; with Starred first a starred one stands in Starred,
    /// out of its group.
    ///
    /// None while one is open: the list is its conversations, each with its row.
    pub(super) fn sender_groups_in(&self, visible: &[usize]) -> Rc<[SenderGroup]> {
        if self.open_entry().is_some() {
            return Rc::default();
        }
        self.groups_among(visible)
    }

    /// `sender_groups_in`, whether or not a group is open.
    fn groups_among(&self, rows: &[usize]) -> Rc<[SenderGroup]> {
        let Some(mut kept) = self.kept_groups() else {
            return Rc::default();
        };
        let more = self.next_pages.contains_key(&self.mailbox);
        let made = kept.made.iter().find(|(of, m, _)| *m == more && of == rows);
        if let Some((.., groups)) = made {
            return groups.clone();
        }
        let entries = rows
            .iter()
            .filter_map(|&i| Some((kept.entry(i)?.to_string(), i)));
        let groups: Rc<[SenderGroup]> = grouping::groups(entries)
            .into_iter()
            .map(|(entry, rows)| SenderGroup {
                more: more && self.may_have_older(&entry),
                entry,
                rows,
            })
            .collect();
        if kept.made.len() == MADE_KEPT {
            kept.made.remove(0);
        }
        kept.made.push((rows.to_vec(), more, groups.clone()));
        groups
    }

    /// Those of `rows` grouped under `entry`, in their order.
    pub(super) fn rows_of(&self, entry: &str, rows: &[usize]) -> Vec<usize> {
        let Some(kept) = self.kept_groups() else {
            return Vec::new();
        };
        rows.iter()
            .copied()
            .filter(|&i| kept.entry(i).is_some_and(|e| **e == *entry))
            .collect()
    }

    /// The groups are to be made again: which of them are whole has changed.
    pub(super) fn forget_made_groups(&self) {
        self.kept_groups.borrow_mut().made.clear();
    }

    /// Until what is being drawn is done, the groups are checked once.
    pub(super) fn keep_groups_for_frame(&self, cx: &mut Context<Self>) {
        let mut kept = self.kept_groups.borrow_mut();
        if kept.in_frame {
            return;
        }
        (kept.in_frame, kept.checked) = (true, false);
        self.frame_rows.replace(Some(FrameRows::default()));
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            this.update(cx, |this, _| {
                this.frame_rows.replace(None);
                let mut kept = this.kept_groups.borrow_mut();
                (kept.in_frame, kept.checked) = (false, false);
            })
            .ok();
        });
    }

    fn rows_of_now(&self) -> RowsOf {
        let listed = self.mails.len();
        (self.selected, self.mailbox, self.unread_only, listed)
    }

    /// `visible`, worked out once a frame.
    pub(super) fn visible(&self) -> Vec<usize> {
        let of = self.rows_of_now();
        if let Some(frame) = &*self.frame_rows.borrow()
            && let Some((kept_of, rows, _)) = &frame.visible
            && *kept_of == of
        {
            return rows.to_vec();
        }
        let (rows, folded) = self.work_out_visible();
        if let Some(frame) = &mut *self.frame_rows.borrow_mut() {
            frame.visible = Some((of, rows.as_slice().into(), folded));
        }
        rows
    }

    /// The dates folded away among `visible`, worked out with it.
    pub(super) fn folded_dates(&self) -> FoldedDates {
        if !self.folds_dates() {
            return FoldedDates::default();
        }
        let of = self.rows_of_now();
        if let Some(frame) = &*self.frame_rows.borrow()
            && let Some((kept_of, _, folded)) = &frame.visible
            && *kept_of == of
        {
            return folded.clone();
        }
        let (rows, folded) = self.work_out_visible();
        if let Some(frame) = &mut *self.frame_rows.borrow_mut() {
            frame.visible = Some((of, rows.as_slice().into(), folded.clone()));
        }
        folded
    }

    /// How many listed threads are unread, a folded section's too. Worked out once a frame.
    pub(super) fn unread_listed(&self) -> usize {
        let of = self.rows_of_now();
        if let Some(frame) = &*self.frame_rows.borrow()
            && let Some((kept_of, unread)) = frame.unread
            && kept_of == of
        {
            return unread;
        }
        let query = self.demo_query();
        let unread = (0..self.mails.len())
            .filter(|&i| self.mails[i].unread && !self.mails[i].beyond)
            .filter(|&i| self.shows(i, &query))
            .count();
        if let Some(frame) = &mut *self.frame_rows.borrow_mut() {
            frame.unread = Some((of, unread));
        }
        unread
    }

    /// Whom each row is with, as the mail is now. None where mail is not grouped.
    fn kept_groups(&self) -> Option<RefMut<'_, KeptGroups>> {
        if !self.look.group_by_sender || !groups_senders(self.mailbox) {
            return None;
        }
        let mut kept = self.kept_groups.borrow_mut();
        if !kept.checked {
            self.check_groups(&mut kept);
            kept.checked = kept.in_frame;
        }
        Some(kept)
    }

    fn check_groups(&self, kept: &mut KeptGroups) {
        let starred_apart = self.look.starred_first && inbox_like(self.mailbox);
        if kept.starred_apart != starred_apart
            || kept.account != self.account_id
            || kept
                .own
                .iter()
                .any(|(id, own)| self.own_addresses(id) != *own)
        {
            kept.starred_apart = starred_apart;
            kept.account = self.account_id.clone();
            kept.own.clear();
            kept.entries.clear();
        }
        let mut same = kept.entries.len() == self.mails.len();
        kept.entries.truncate(self.mails.len());
        for (i, mail) in self.mails.iter().enumerate() {
            let known = kept.entries.get(i);
            if known.is_some_and(|(row, _)| row.as_ptr() == mail.row.as_ptr()) {
                continue;
            }
            same = false;
            let account = self.account_of(mail);
            if !kept.own.contains_key(account) {
                kept.own
                    .insert(account.to_string(), self.own_addresses(account));
            }
            let entry = (!(starred_apart && mail.starred))
                .then(|| entry_of(mail, &kept.own[account]).map(Rc::from))
                .flatten();
            let now = (mail.row.clone(), entry);
            match kept.entries.get_mut(i) {
                Some(slot) => *slot = now,
                None => kept.entries.push(now),
            }
        }
        if !same {
            kept.made.clear();
        }
    }

    /// The conversations with a row of their own: `shown_rows` without those in a group, nor
    /// an open one hidden inside a folded date. Only these are selected by themselves, picked,
    /// or read ahead.
    pub(super) fn own_rows(&self) -> Vec<usize> {
        let visible = self.shown_rows();
        let open = self.folded_dates().open;
        let grouped: HashSet<usize> = self
            .sender_groups_in(&visible)
            .iter()
            .flat_map(|g| g.rows.iter().copied())
            .collect();
        visible
            .into_iter()
            .filter(|i| open != Some(*i) && !grouped.contains(i))
            .collect()
    }

    pub(super) fn stops(&self) -> Stops {
        let visible = self.shown_rows();
        let groups = self.sender_groups_in(&visible);
        Stops {
            slots: stops_of(&visible, &groups),
            groups,
        }
    }

    /// Where the keys are among `stops`: on the group lit, else on the selected row, or the
    /// group it is in.
    pub(super) fn cursor_in(&self, stops: &Stops) -> Option<usize> {
        if let Some(at) = self
            .group_cursor
            .as_ref()
            .and_then(|entry| stops.of_group(entry))
        {
            return Some(at);
        }
        let row = stops
            .slots
            .iter()
            .position(|s| *s == Slot::Row(self.selected));
        row.or_else(|| {
            let holds = |g: &&SenderGroup| g.rows.contains(&self.selected);
            stops.of_group(&stops.groups.iter().find(holds)?.entry)
        })
    }

    /// Lights the group's row `slot`, as the keys come to it: nothing opens, and the reader
    /// keeps what it shows. Whether it is a group's.
    pub(super) fn light_group(&mut self, slot: Slot, stops: &Stops) -> bool {
        let Some(group) = stops.group_at(slot) else {
            return false;
        };
        self.group_cursor = Some(group.entry.clone());
        self.picked.clear();
        self.pick_end = None;
        self.list_cursor = true;
        self.open_when_listed = None;
        self.reveal_row.set(true);
        true
    }

    /// The first key with nothing open: lights a group when it is what the key would come to
    /// first (the first unread one with Space for the next unread on, else the top one).
    /// Whether it did.
    pub(super) fn aim_at_group(&mut self) -> bool {
        let stops = self.stops();
        let first = self
            .space_lights()
            .then(|| self.first_unread_in(&stops))
            .flatten()
            .or_else(|| {
                // With no split the row under the keys stays the one selected.
                let at = if self.list_fills() {
                    self.cursor_in(&stops)?
                } else {
                    0
                };
                stops.slots.get(at).copied()
            });
        first.is_some_and(|slot| self.light_group(slot, &stops))
    }

    /// The conversation the reader shows has no row here to go on from: a group was opened
    /// beside it, or it is further down than the list is loaded. The keys start at the top.
    pub(super) fn off_the_list(&self) -> bool {
        self.open_entry().is_some() || self.mails.get(self.selected).is_some_and(|m| m.beyond)
    }

    /// The next stop below the keys with unread mail, in the list's order: a conversation,
    /// or a group with any. None at the end of the list: it does not wrap.
    pub(super) fn next_unread_in(&self, stops: &Stops) -> Option<Slot> {
        let from = match self.cursor_in(stops) {
            Some(at) => at + 1,
            None if self.off_the_list() => 0,
            None => return None,
        };
        stops.slots[from..]
            .iter()
            .copied()
            .find(|&slot| self.unread_at(slot, stops))
    }

    /// The first stop with unread mail, for Space with nothing open.
    pub(super) fn first_unread_in(&self, stops: &Stops) -> Option<Slot> {
        let mut slots = stops.slots.iter().copied();
        slots.find(|&slot| self.unread_at(slot, stops))
    }

    fn unread_at(&self, slot: Slot, stops: &Stops) -> bool {
        match slot {
            Slot::Row(i) => self.mails[i].unread,
            slot => stops
                .group_at(slot)
                .is_some_and(|g| g.rows.iter().any(|&i| self.mails[i].unread)),
        }
    }

    /// The selection on the first row of its own. With only groups listed the reader waits:
    /// nothing of a group opens by itself. Whether the selected one may open.
    pub(super) fn select_first(&mut self) -> bool {
        if let Some(&first) = self.own_rows().first() {
            self.selected = first;
            return true;
        }
        let visible = self.shown_rows();
        self.selected = visible.first().copied().unwrap_or(0);
        if visible.is_empty() {
            return true;
        }
        self.reader_idle = true;
        false
    }

    /// The row that takes the place of `index` once it leaves the list: the next one of its
    /// own, else the one before. None when only groups are left.
    pub(super) fn row_after(&self, index: usize) -> Option<usize> {
        let visible = self.shown_rows();
        let own: HashSet<usize> = self.own_rows().into_iter().collect();
        let at = visible.iter().position(|i| *i == index)?;
        let is_own = |i: &&usize| own.contains(i);
        visible[at + 1..]
            .iter()
            .find(is_own)
            .or_else(|| visible[..at].iter().rev().find(is_own))
            .copied()
    }

    /// Before each frame, as mail comes and goes: a group no longer listed is not lit, and a
    /// conversation that joined a group is not picked, nor under the keys by itself.
    pub(super) fn tend_groups(&mut self, cx: &mut Context<Self>) {
        self.read_group_mail(cx);
        self.tend_older();
        self.leave_gone_group();
        if !self.look.group_by_sender && self.group_cursor.is_none() {
            return;
        }
        let groups = self.sender_groups_in(&self.shown_rows());
        self.group_cursor
            .take_if(|lit| !groups.iter().any(|g| g.entry == *lit));
        let picked = self.picked.len();
        if picked > 0 {
            let grouped: HashSet<usize> = groups.iter().flat_map(|g| g.rows.clone()).collect();
            self.picked.retain(|i| !grouped.contains(i));
        }
        if self.picked.len() < picked && self.picked.len() < 2 {
            self.picked.clear();
        }
        if self.list_fills() && self.list_cursor && self.group_cursor.is_none() {
            let holds = |g: &&SenderGroup| g.rows.contains(&self.selected);
            self.group_cursor = groups.iter().find(holds).map(|g| g.entry.clone());
        }
    }

    /// Adds to a listing the groups' conversations it has not come to yet,
    /// each at its date (`Mail::beyond`), so that a group is whole however
    /// little of the mailbox is loaded.
    pub(super) fn add_whole_groups(&self, list: &mut Vec<Mail>) {
        for mail in list.iter_mut() {
            mail.beyond = false;
        }
        let read = self.group_mail_for == Some(self.groups_read_for());
        let kept = self.group_mail.get(&self.mailbox).filter(|_| read);
        let mut late = kept.cloned().unwrap_or_default();
        late.extend(self.found_mail_now());
        // One open in the reader that has left its group stays open.
        if let Some(open) = self.mails.get(self.selected).filter(|m| m.beyond)
            && self.done.get(self.selected) == Some(&false)
            && !self.reader_waits()
            && (!read || !self.in_kept_group(self.selected, &late))
        {
            late.extend(open.raw_copies());
        }
        // A copy a row already stands for gets no row. Another account's copy of an email here
        // does: they are combined after this (`deduplicate_rows`), so that what is done to
        // the row is done to each.
        let mut copies: HashSet<(String, String)> = list
            .iter()
            .flat_map(|mail| mail.all_copy_keys(&self.account_id))
            .collect();
        late.retain(|mail| copies.insert(self.thread_key(mail)));
        let key = |mail: &Mail| self.thread_key(mail);
        crate::listing::insert_by_date(list, late, key, |mail| mail.timestamp_ms);
    }

    /// Whether the group of the conversation in `row` is among the `kept` mail: what was
    /// read of it then says what is in it.
    fn in_kept_group(&self, row: usize, kept: &[Mail]) -> bool {
        let entry = self.kept_groups().and_then(|k| k.entry(row).cloned());
        let Some(entry) = entry else {
            return false;
        };
        kept.iter().any(|mail| {
            let own = self.own_addresses(self.account_of(mail));
            entry_of(&mail.row, &own).is_some_and(|with| *with == *entry)
        })
    }

    /// `add_whole_groups` for a list just put on screen: with what was changed here since
    /// the groups' mail was read, and copies combined, as `install` has them.
    pub(super) fn list_whole_groups(&mut self) {
        if !self.look.group_by_sender {
            return;
        }
        let mut mails = crate::data::flatten_mails(std::mem::take(&mut self.mails));
        self.add_whole_groups(&mut mails);
        let (view, shown) = (self.mailbox, self.account_id.clone());
        self.pending.apply(
            view,
            &shown,
            &mut mails,
            false,
            |_| false,
            |m| m.account.clone().unwrap_or_else(|| shown.clone()),
            |a| super::mailbox::takes_pending(&self.settings, view, a),
        );
        self.leave_out_gone(&mut mails);
        let (mails, overlap) = self.deduplicate_rows(view, mails);
        if view == View::ALL_INBOXES {
            self.duplicate_unread_overlap = overlap;
        }
        self.mails = mails;
    }

    fn groups_read_for(&self) -> ReadFor {
        (
            self.account_gen,
            self.look.group_by_sender,
            self.settings.conversations,
        )
    }

    /// The label a label's mailbox is of: mailboxes are told apart by its position, which
    /// moves as labels come and go. `None` for any other mailbox.
    fn label_at(&self, view: View) -> Option<String> {
        let View::Label(index) = view.base() else {
            return None;
        };
        match view.is_every() {
            true => self
                .every_labels
                .get(index)
                .map(super::sidebar::every_label_key),
            false => Some(self.labels.get(index)?.id.clone()),
        }
    }

    /// The labels mail is kept for the groups of, before the labels change.
    pub(super) fn grouped_labels(&self) -> Vec<(View, Option<String>)> {
        let views = self.group_mail.keys().copied();
        views.map(|view| (view, self.label_at(view))).collect()
    }

    /// After the labels changed: what was kept at a position another label has now goes.
    pub(super) fn forget_moved_groups(&mut self, before: Vec<(View, Option<String>)>) {
        for (view, label) in before {
            if self.label_at(view) != label {
                self.group_mail.remove(&view);
            }
        }
    }

    /// A row there for its group alone whose group has no row yet: none of it is loaded, and
    /// a row there would leave out all the mail between.
    pub(super) fn is_beyond_the_list(&self, i: usize) -> bool {
        if !self.mails[i].beyond {
            return false;
        }
        let query = self.demo_query();
        let mut rows: Vec<usize> = (0..self.mails.len())
            .filter(|&i| self.shows(i, &query))
            .collect();
        self.drop_unshown_beyond(&mut rows, true);
        !rows.contains(&i)
    }

    /// Leaves out of `rows` those `is_beyond_the_list` says are. `open`: the open group's
    /// stay, and so does the conversation in the reader.
    pub(super) fn drop_unshown_beyond(&self, rows: &mut Vec<usize>, open: bool) {
        if !rows.iter().any(|&i| self.mails[i].beyond) {
            return;
        }
        let mut shown: HashSet<usize> = self
            .groups_among(rows)
            .iter()
            .filter(|g| g.rows.iter().any(|&i| !self.mails[i].beyond))
            .flat_map(|g| g.rows.iter().copied())
            .collect();
        if open {
            if let Some(entry) = self.open_entry() {
                shown.extend(self.rows_of(entry, rows));
            }
            if !self.reader_waits() {
                shown.insert(self.selected);
            }
        }
        rows.retain(|i| !self.mails[*i].beyond || shown.contains(i));
    }

    /// Reads the groups' conversations from the mail kept on this Mac, when it
    /// may have changed since: never the network. What is not kept, or not downloaded yet, is
    /// not in.
    fn read_group_mail(&mut self, cx: &mut Context<Self>) {
        let read_for = self.groups_read_for();
        if self.group_mail_for != Some(read_for) {
            self.group_mail_for = Some(read_for);
            self.group_mail.clear();
            self.groups_due = true;
        }
        let view = self.mailbox;
        if self.reading_groups
            || !groups_senders(view)
            || self.status != Status::Ready
            || !(self.groups_due || !self.group_mail.contains_key(&view))
        {
            return;
        }
        self.groups_due = false;
        let accounts: Vec<KeptMailbox> = if view.is_every() {
            let every = self.every_accounts(view).into_iter();
            every
                .filter_map(|(id, _, label)| self.kept_mailbox(id, label, true))
                .collect()
        } else {
            self.kept_label(view)
                .and_then(|label| self.kept_mailbox(self.account_id.clone(), label, false))
                .into_iter()
                .collect()
        };
        if accounts.is_empty() || !self.look.group_by_sender {
            self.group_mail.insert(view, Vec::new());
            return;
        }
        self.reading_groups = true;
        let label = self.label_at(view);
        let messages = self.messages_in(view);
        let known = self.group_mail.get(&view).cloned().unwrap_or_default();
        cx.spawn(async move |this, cx| {
            let read = cx.background_executor().spawn(async move {
                let accounts = accounts.iter();
                let found: Vec<(String, Mail)> = accounts
                    .flat_map(|kept| kept.grouped(view.base(), messages, &known))
                    .collect();
                // One alone with its sender makes no group: it waits for the list to come
                // to it.
                let mut mails: Vec<Mail> = grouping::groups(found)
                    .into_iter()
                    .flat_map(|(_, mails)| mails)
                    .collect();
                mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                mails
            });
            let mails = read.await;
            this.update(cx, |this, cx| {
                this.reading_groups = false;
                cx.notify(); // drawing it reads again what changed meanwhile
                // The labels moved meanwhile: this may be another one's mailbox now.
                if this.groups_read_for() != read_for || this.label_at(view) != label {
                    return;
                }
                let before = this.group_mail.get(&view).map(Vec::as_slice);
                let same = as_listed(before.unwrap_or_default()).eq(as_listed(&mails));
                this.group_mail.insert(view, mails);
                if !same && this.mailbox == view && this.status == Status::Ready {
                    this.put_on_screen(this.listed(), false, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Where an account keeps the open mailbox. `None` until its database is open.
    fn kept_mailbox(
        &self,
        account: String,
        label: Option<String>,
        mixed: bool,
    ) -> Option<KeptMailbox> {
        Some(KeptMailbox {
            db: self.db_of(&account)?,
            store: self.store_of(&account),
            own: self.own_addresses(&account),
            account: mixed.then_some(account),
            label,
        })
    }
}

/// A mailbox as one account keeps it on this Mac.
struct KeptMailbox {
    db: Arc<MailStore>,
    store: Option<Arc<crate::store::Store>>,
    own: Vec<String>,
    /// Said on its rows where the list mixes accounts.
    account: Option<String>,
    label: Option<String>,
}

impl KeptMailbox {
    /// Its conversations that fall in a group, down to where it is kept. While
    /// the mailbox is checked against the server again, the store lists it only as far as the check is:
    /// those of `known` further down stay, as long as they are still in it, so a group's
    /// number does not drop and climb again. Blocking (disk).
    fn grouped(&self, view: View, messages: bool, known: &[Mail]) -> Vec<(String, Mail)> {
        let rows = grouping::sender_rows(
            &self.db,
            self.store.as_deref(),
            view,
            self.label.as_deref(),
            &self.own,
            messages,
            GroupOptions::default(),
        );
        // A mailbox that cannot be read leaves the groups with what is loaded.
        let rows = rows.unwrap_or_default().into_iter();
        let mut found: Vec<(String, Mail)> = rows
            .map(|(entry, row)| (entry, self.kept_row(row)))
            .collect();
        found.extend(self.still_there(view, known, &found));
        found
    }

    fn kept_row(&self, row: Row) -> Mail {
        let mut mail = kept::kept_mail(row, self.account.as_deref());
        mail.beyond = true;
        mail
    }

    /// Those of `known` not `found` that the store still has in the mailbox, as it has them.
    fn still_there(
        &self,
        view: View,
        known: &[Mail],
        found: &[(String, Mail)],
    ) -> Vec<(String, Mail)> {
        let listed: HashSet<&str> = found.iter().filter_map(|(_, m)| m.id.as_deref()).collect();
        let mut rows: Vec<Row> = known
            .iter()
            .filter(|mail| mail.account == self.account)
            .filter_map(|mail| mail.id.as_deref())
            .filter(|id| !listed.contains(id))
            .filter_map(|id| self.db.thread(id).ok().flatten())
            .filter(|row| view.holds(&row.labels, self.label.as_deref()) == Some(true))
            .collect();
        super::mailbox::screened(self.store.as_deref(), view, &mut rows);
        rows.into_iter()
            .filter_map(|row| Some((entry_of(&row, &self.own)?, self.kept_row(row))))
            .collect()
    }
}

/// What tells one reading of the groups' mail from another: which threads, and what their
/// rows show.
fn as_listed(
    mails: &[Mail],
) -> impl Iterator<
    Item = (
        &Option<String>,
        &Option<String>,
        i64,
        &str,
        &[String],
        bool,
        bool,
    ),
> {
    mails.iter().map(|m| {
        let row: &Row = m;
        let (at, labels) = (row.timestamp_ms, row.labels.as_slice());
        (
            &row.id,
            &row.account,
            at,
            &*row.snippet,
            labels,
            row.unread,
            row.starred,
        )
    })
}

/// The `visible` rows with each group's drawn as one, where its newest conversation is.
pub(super) fn stops_of(visible: &[usize], groups: &[SenderGroup]) -> Vec<Slot> {
    let grouped: HashSet<usize> = groups.iter().flat_map(|g| g.rows.iter().copied()).collect();
    let newest: HashSet<usize> = groups.iter().map(|g| g.rows[0]).collect();
    visible
        .iter()
        .filter_map(|&i| {
            if newest.contains(&i) {
                Some(Slot::Group(i))
            } else {
                (!grouped.contains(&i)).then_some(Slot::Row(i))
            }
        })
        .collect()
}

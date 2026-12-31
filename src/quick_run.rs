//! Running a quick action (`quick_actions.rs`) on the open or picked conversations, from its
//! key or the command palette: what it does to each is known first (`quick_actions::plan`),
//! then all of it is done at once, as one action in the queue with one Undo. Each step is
//! the one its own key or menu does, sent the same way.

use super::labels::{in_scope, moved_to_as_built_in, shared_group_of};
use super::mailbox::{BATCH, Gathered, Going, Over};
use super::queue::Kind;
use super::*;
use crate::outbox;
use futures::FutureExt as _;
use nimbra_core::snooze::Snooze;

use crate::quick_actions::{Left, Now, Places, Plan, QuickAction, plan};

/// What Undo takes back after a quick action, besides the rows it took off the list (those
/// are a group of `Nimbra::history`): only what the run changed.
#[derive(Clone)]
pub(super) struct UndoQuick {
    rows: Vec<Changed>,
    /// The rows it took off the list, as `undo_key` names them.
    left: Vec<ThreadKey>,
    /// Over once each account has its answer to all of it: Undo goes out after that.
    pub(super) over: HashMap<String, Over>,
}

impl UndoQuick {
    /// Something of it still has no answer.
    fn going(&self) -> bool {
        let waits = |over: &Over| over.clone().now_or_never().is_none();
        self.over.values().any(waits)
    }

    /// Whether the conversation left the list for the open label alone (`Changed`).
    pub(super) fn unlabelled(&self, key: &ThreadKey) -> bool {
        let is = |was: &Changed| was.unlabelled && was.id == key.0 && was.account == key.1;
        self.rows.iter().any(is)
    }
}

/// Every quick action that can still be taken back, the oldest first.
fn kept<'a>(
    going: &'a mut [UndoQuick],
    behind: &'a mut [UndoQuick],
    last: &'a mut Option<UndoQuick>,
) -> impl DoubleEndedIterator<Item = &'a mut UndoQuick> {
    going.iter_mut().chain(behind).chain(last)
}

/// A read or star state a run changed in one account's copy of an email.
#[derive(Clone)]
struct Flag {
    account: String,
    /// The copy as it was.
    mail: Mail,
    change: mail::Change,
}

/// What a run changed in one conversation.
#[derive(Clone)]
struct Changed {
    account: String,
    id: String,
    /// The conversation as it was, for when the list no longer has it.
    mail: Mail,
    /// The copies it marked or starred: not those that were so already.
    flags: Vec<Flag>,
    /// Labels it put on and took off, by id (not the folder it left the list for: that is
    /// `Nimbra::moved`).
    added: Vec<String>,
    removed: Vec<String>,
    /// It was in its inbox, and left it while it stays listed.
    inbox: bool,
    /// It left its inbox, listed still or not.
    archived: bool,
    /// It left the list as the open label came off it, so Undo has no Archive to take back
    /// with its row: what is above says all there is.
    unlabelled: bool,
    /// It was snoozed: over again, or as it was snoozed before.
    remind: bool,
    snoozed: Option<Snooze>,
}

/// Labels put on and taken off a conversation, to be sent (`Nimbra::send_relabels`).
struct Relabelling {
    client: Arc<mail::Client>,
    account: String,
    id: String,
    add: Vec<String>,
    remove: Vec<String>,
    /// It leaves the inbox after this: not when the server refuses the folder.
    leaves: bool,
    /// The folder of a quick action: refused, its other steps are taken back.
    folder: bool,
    /// Some of the conversation had the folder already, so it keeps it when this is refused.
    partly: bool,
}

/// A batch of them on its way (`Nimbra::prepare_relabels`).
struct Relabels {
    change: Relabelling,
    ids: Vec<String>,
    /// One of them follows a change that waits for the connection.
    waits: bool,
}

impl Relabelling {
    fn action(&self) -> outbox::Action {
        outbox::Action::Relabel {
            add: self.add.clone(),
            remove: self.remove.clone(),
        }
    }
}

/// `list` by account, each in the order given.
fn by_account<T>(list: Vec<T>, account: impl Fn(&T) -> &String) -> HashMap<String, Vec<T>> {
    let mut parts: HashMap<String, Vec<T>> = HashMap::new();
    for one in list {
        parts.entry(account(&one).clone()).or_default().push(one);
    }
    parts
}

impl Nimbra {
    /// Whether a quick action has something to act on here: not in Drafts, Scheduled, Spam
    /// or Trash.
    pub(super) fn quick_ready(&self) -> bool {
        self.quick_here() && !self.targets().is_empty()
    }

    /// Whether the toolbars show the quick actions' button: once there is one.
    pub(super) fn quick_button(&self) -> bool {
        self.quick_here() && crate::quick_actions::any()
    }

    fn quick_here(&self) -> bool {
        !matches!(
            self.mailbox.base(),
            View::Drafts | View::Scheduled | View::Spam | View::Trash
        ) && !self.in_scheduled()
    }

    /// Whether the open mailbox lists what is in the inbox, so what is archived or moved
    /// leaves it: the Screener's rows are in the inbox too.
    fn leaves_inbox(&self) -> bool {
        inbox_like(self.mailbox) || self.in_screener() || self.in_shared_inbox()
    }

    /// The copies `mail` stands for that can be changed, each with its account: its own, and
    /// the other accounts' (Combine duplicate emails).
    fn copies(&self, mail: &Mail) -> Vec<(String, Mail)> {
        let others = mail.duplicates.iter().cloned();
        std::iter::once(mail.raw_primary())
            .chain(others.filter(|copy| self.client_for(copy.account.as_deref()).is_some()))
            .map(|copy| (self.account_of(&copy).to_string(), copy))
            .collect()
    }

    /// What `plan` changes in the read and star state of each copy of `mail`.
    fn flags(&self, mail: &Mail, plan: &Plan) -> Vec<Flag> {
        let mut flags = Vec::new();
        for (account, mut copy) in self.copies(mail) {
            copy.html = None;
            let read = plan.unread.filter(|on| copy.unread != *on);
            let star = plan.starred.filter(|on| copy.starred != *on);
            let changes = [
                read.map(|unread| match unread {
                    true => mail::Change::MarkUnread,
                    false => mail::Change::MarkRead,
                }),
                star.map(|starred| match starred {
                    true => mail::Change::Star,
                    false => mail::Change::Unstar,
                }),
            ];
            flags.extend(changes.into_iter().flatten().map(|change| Flag {
                account: account.clone(),
                mail: copy.clone(),
                change,
            }));
        }
        flags
    }

    /// Takes back one `Flag`, in its own copy alone.
    fn unflag(&mut self, flag: &Flag, cx: &mut Context<Self>) {
        let Some(back) = super::kept::opposite(flag.change) else {
            return;
        };
        let is_so = |mail: &Mail| match back {
            mail::Change::MarkUnread => mail.unread,
            mail::Change::MarkRead => !mail.unread,
            mail::Change::Star => mail.starred,
            _ => !mail.starred,
        };
        let reads = matches!(back, mail::Change::MarkUnread | mail::Change::MarkRead);
        let id = message_window::key_of(&flag.mail);
        let row = if let Some(row) = self.row_of(&id, &flag.account) {
            if reads && row == self.selected {
                self.keep_unread(back == mail::Change::MarkUnread);
            }
            let own = self.mails[row].raw_primary();
            if is_so(&own) {
                return;
            }
            if reads {
                self.recount_mail(&own, back);
            }
            self.mails[row].flag_copy(None, back);
            self.sync(row, back, false, cx);
            row
        } else if let Some((row, at)) = self.copy_at(&id, &flag.account) {
            let copy = self.mails[row].duplicates[at].clone();
            if is_so(&copy) || !self.change_copy(&copy, back, cx) {
                return;
            }
            self.mails[row].flag_copy(Some(at), back);
            row
        } else {
            // No longer listed: by its id.
            self.change_unlisted(&flag.mail, &flag.account, back, cx);
            return;
        };
        if self.mailbox == View::ALL_INBOXES && !self.mails[row].duplicates.is_empty() {
            self.refresh_duplicate_overlap();
        }
    }

    /// The row standing for `account`'s copy `id` of an email, and which of its copies it is.
    fn copy_at(&self, id: &str, account: &str) -> Option<(usize, usize)> {
        self.mails.iter().enumerate().find_map(|(row, mail)| {
            let is =
                |copy: &Mail| copy.id.as_deref() == Some(id) && self.account_of(copy) == account;
            Some((row, mail.duplicates.iter().position(is)?))
        })
    }

    /// Runs the quick action `id` on the open or picked conversations.
    pub(super) fn run_quick_action(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.quick_ready() {
            return;
        }
        if let Some(action) = crate::quick_actions::find(id) {
            self.run_quick(&action, self.targets(), &[], cx);
        }
    }

    /// The folders and tags `mail` of `account` can go to, by the names the sidebar shows:
    /// those of the shared mailbox it is in, else the account's own.
    fn quick_places(&self, account: &str, mail: &Mail) -> Places {
        let labels = self.labels_of(account);
        self.places_of(
            account,
            &in_scope(labels, shared_group_of(labels, &mail.labels)),
        )
    }

    /// `labels` of `account` as the folders and tags a quick action can name. Gmail's labels
    /// are both; Blocked is neither, as only Block puts mail there.
    pub(super) fn places_of(&self, account: &str, labels: &[mail::Label]) -> Places {
        let folders = self.has_folders(account);
        let (mut all, mut tags) = (Vec::new(), Vec::new());
        for label in labels {
            if moved_to_as_built_in(label) || crate::blocking::is_label(&label.name) {
                continue;
            }
            let shown = match self.shared_folder_name(label) {
                Some(name) => name.to_string(),
                None => self.label_shown(account, &label.name).to_string(),
            };
            let whole = shown == label.name;
            let place = (shown, label.id.clone());
            let tag = crate::keyboard::is_tag(label);
            if tag || !folders {
                tags.push((whole, place.clone()));
            }
            if !tag {
                all.push((whole, place));
            }
        }
        // Two can show the same name ("Work", and "Work" in the inbox): the one whose whole
        // name it is comes first, whatever the server's order.
        let sorted = |mut list: Vec<(bool, (String, String))>| {
            list.sort_by_key(|(whole, _)| !whole);
            list.into_iter().map(|(_, place)| place).collect()
        };
        Places {
            folders: sorted(all),
            tags: sorted(tags),
        }
    }

    /// Runs `action` on the conversations in `rows`.
    pub(super) fn run_quick(
        &mut self,
        action: &QuickAction,
        rows: Vec<usize>,
        only_remind: &[usize],
        cx: &mut Context<Self>,
    ) {
        self.run_quick_saved(action, rows, only_remind, None, cx);
    }

    /// `run_quick`, once the attachments are `saved` when it saves them (`save_then_run`).
    pub(super) fn run_quick_saved(
        &mut self,
        action: &QuickAction,
        rows: Vec<usize>,
        only_remind: &[usize],
        saved: Option<super::quick_save::Saved>,
        cx: &mut Context<Self>,
    ) {
        let given = rows.clone();
        // Everything there is to do, before anything changes.
        let from_inbox = self.leaves_inbox();
        // A message listed on its own is snoozed with its conversation, as Snooze does.
        // Only the snooze is for the whole conversation, the other steps for those picked.
        let picked: Vec<usize> = (rows.iter().copied())
            .filter(|row| !only_remind.contains(row))
            .collect();
        let rows = match action.remind {
            Some(_) => self.with_their_conversations(rows),
            None => rows,
        };
        // Those the save left alone stay so, though one may be in a conversation that goes.
        let barred = |row: &usize| {
            let key = self.undo_key(*row);
            (saved.as_ref().zip(key)).is_some_and(|(saved, key)| saved.barred.contains(&key))
        };
        let rows: Vec<usize> = rows.into_iter().filter(|row| !barred(row)).collect();
        let only_reminded = QuickAction {
            remind: action.remind,
            ..Default::default()
        };
        let mut plans: Vec<(usize, Plan)> = Vec::new();
        let mut left = saved.as_ref().map_or(Vec::new(), |s| s.left.clone());
        let mut left_keys: HashSet<ThreadKey> = HashSet::new();
        for row in rows {
            let Some(mail) = self.mails.get(row) else {
                continue;
            };
            let action = match picked.contains(&row) {
                true => action,
                false => &only_reminded,
            };
            let account = self.account_of(mail).to_string();
            // A combined row shows what its copies add up to: one that is not as wanted yet
            // is a step to do.
            let copies = match mail.duplicates.is_empty() {
                true => Vec::new(),
                false => self.copies(mail),
            };
            let unread = match action.read {
                Some(read) if copies.iter().any(|(_, copy)| copy.unread == read) => read,
                _ => mail.unread,
            };
            let starred = match action.star {
                Some(star) if copies.iter().any(|(_, copy)| copy.starred != star) => !star,
                _ => mail.starred,
            };
            let now = Now {
                unread,
                starred,
                labels: &mail.labels,
                in_inbox: from_inbox || mail.labels.iter().any(|l| l == "INBOX"),
                from_inbox,
            };
            let planned = if !self.is_demo() && self.client_for(Some(&account)).is_none() {
                Err(Left::NotConnected)
            } else if self.is_put_away(mail) {
                Err(Left::PutAway)
            } else if action.remind.is_some() && self.connection.is_some() && self.store.is_none() {
                Err(Left::NoReminders)
            } else if action.names_places()
                && account != self.account_id
                && self.labels_of(&account).is_empty()
            {
                Err(Left::NotListed)
            } else if action.copy_to.is_some() && self.one_folder(&account) {
                Err(Left::OneFolder)
            } else {
                plan(action, &self.quick_places(&account, mail), now)
            };
            match planned {
                Ok(plan) => plans.push((row, plan)),
                Err(why) => {
                    left.push((why, account));
                    left_keys.extend(self.undo_key(row));
                }
            }
        }
        let why = self.quick_left(&left);
        if plans.is_empty() {
            if let Some(why) = why {
                self.notice = Some(why);
                cx.notify();
            }
            return;
        }
        if let (Some(folder), None, false) = (&action.save_to, &saved, self.is_demo()) {
            let saves: Vec<usize> = (plans.iter().map(|(row, _)| *row))
                .filter(|row| picked.contains(row))
                .collect();
            let saved = super::quick_save::Saved::to(folder.clone(), left, left_keys);
            return self.save_then_run(action, saved, &saves, &given, only_remind, cx);
        }
        // What was saved, before what was left.
        let why = match (&saved, why) {
            (Some(saved), Some(why)) => Some(format!("{} {why}", saved.said()).into()),
            (Some(saved), None) => Some(saved.said()),
            (None, why) => why,
        };
        if saved.is_some() && plans.iter().all(|(_, plan)| plan.is_empty()) {
            self.notice = why;
            cx.notify();
            return;
        }
        let said = if plans.iter().all(|(_, plan)| plan.is_empty()) {
            t!("quick-nothing", name = action.name.as_str())
        } else {
            let done = |(row, plan): &&(usize, Plan)| picked.contains(row) && !plan.is_empty();
            let n = plans.iter().filter(done).count();
            t!("quick-done", name = action.name.as_str(), n = n)
        };
        if plans.iter().all(|(_, plan)| plan.is_empty()) {
            self.notice = Some(match why {
                Some(why) => format!("{said} {why}").into(),
                None => said,
            });
            cx.notify();
            return;
        }
        self.do_quick(action, plans, &picked, said.clone(), cx);
        self.offer_undo(said, cx);
        // Over the Undo pill: what was left as it was, and why.
        if why.is_some() {
            self.notice = why;
        }
        cx.notify();
    }

    /// Whether the server of `account` keeps each email in one folder, where a copy would
    /// move it: as it says, or is seen to do, and Proton Mail Bridge with its folders.
    fn one_folder(&self, account: &str) -> bool {
        crate::keyboard::on_bridge(self.labels_of(account))
            || self
                .client_for(Some(account))
                .is_some_and(|client| client.folders_only())
    }

    /// Whether `mail` is a draft, or in Spam or Trash, listed elsewhere (a search, Starred).
    /// A conversation has the labels of all its messages, so one with a deleted message or a
    /// reply being written is not, where the inbox or a folder has another of them. On Gmail
    /// a deleted message keeps its labels, so only the inbox says so there.
    fn is_put_away(&self, mail: &Mail) -> bool {
        const ANYWHERE: [&str; 4] = ["DRAFT", "UNREAD", "STARRED", "IMPORTANT"];
        let has = |label: &str| mail.labels.iter().any(|l| l == label);
        let binned = has("TRASH") || has("SPAM");
        let draft = has("DRAFT") && mail.labels.iter().all(|l| ANYWHERE.contains(&l.as_str()));
        let account = self.account_of(mail);
        let filed = matches!(self.mailbox.base(), View::Label(_))
            || self.kind_of(account) != Some(AccountKind::Gmail)
                && (self.labels_of(account).iter())
                    .any(|label| !crate::keyboard::is_tag(label) && has(&label.id));
        !has("INBOX") && (draft || binned && !filed)
    }

    /// "2 left as they were: gmx.ch has no folder GitHub.", a sentence for each reason.
    pub(super) fn quick_left(&self, left: &[(Left, String)]) -> Option<SharedString> {
        let mut reasons: Vec<(&Left, usize, Vec<String>)> = Vec::new();
        for (why, account) in left {
            let name = self
                .settings
                .accounts
                .iter()
                .find(|a| a.id == *account)
                .map(|a| a.shown_name().to_string())
                // The sample account is in no settings.
                .or_else(|| self.is_demo().then(|| "luan@example.com".to_string()))
                .unwrap_or_else(|| account.clone());
            let at = match reasons.iter().position(|(r, _, _)| *r == why) {
                Some(at) => at,
                None => {
                    reasons.push((why, 0, Vec::new()));
                    reasons.len() - 1
                }
            };
            reasons[at].1 += 1;
            if !reasons[at].2.contains(&name) {
                reasons[at].2.push(name);
            }
        }
        let lines: Vec<String> = reasons
            .into_iter()
            .map(|(why, n, accounts)| {
                let count = accounts.len();
                let accounts = match accounts.as_slice() {
                    [one, two] => t!("quick-two", one = one, two = two).to_string(),
                    [one, two, rest @ ..] => {
                        t!("quick-more", one = one, two = two, n = rest.len()).to_string()
                    }
                    few => few.concat(),
                };
                let why = match why {
                    Left::NoFolder(folder) => t!(
                        "quick-no-folder",
                        accounts = accounts,
                        count = count,
                        folder = folder
                    ),
                    Left::NoTag(tag) => {
                        t!(
                            "quick-no-tag",
                            accounts = accounts,
                            count = count,
                            tag = tag
                        )
                    }
                    Left::NotConnected => {
                        t!("quick-not-connected", accounts = accounts, count = count)
                    }
                    Left::NotListed => {
                        t!("quick-not-listed", accounts = accounts, count = count)
                    }
                    Left::OneFolder => {
                        t!("quick-one-folder", accounts = accounts, count = count)
                    }
                    Left::NoReminders => t!("quick-no-reminders"),
                    Left::NoSaveFolder(folder) => t!("quick-no-save-folder", folder = folder),
                    Left::NotSaved(file, error) => {
                        t!("quick-not-saved", file = file, error = error)
                    }
                    Left::NotRead(error) => t!("quick-not-read", error = error),
                    Left::Locked => t!("quick-locked"),
                    Left::PutAway => t!("quick-put-away"),
                };
                t!("quick-left", n = n, why = why.as_ref()).to_string()
            })
            .collect();
        (!lines.is_empty()).then(|| lines.join(" ").into())
    }

    /// Does what was planned, in the order the steps have: read, star, tags, then the copy
    /// and the move, as a moved conversation leaves the list. `said` is what the Undo pill says.
    pub(super) fn do_quick(
        &mut self,
        action: &QuickAction,
        plans: Vec<(usize, Plan)>,
        picked: &[usize],
        said: SharedString,
        cx: &mut Context<Self>,
    ) {
        let from_inbox = self.leaves_inbox();
        // Where to go once the open one leaves: never to one in a group (`row_after`).
        let own: HashSet<usize> = self.own_rows().into_iter().collect();
        let mut visible = self.shown_rows();
        visible.retain(|row| own.contains(row) || *row == self.selected);
        self.put_quick_behind();
        let mut changed: Vec<Changed> = Vec::new();
        for (row, plan) in &plans {
            // The account's own copy, where the row stands for others' too.
            let mut mail = self.mails[*row].raw_primary();
            mail.html = None;
            changed.push(Changed {
                account: self.account_of(&mail).to_string(),
                id: message_window::key_of(&mail),
                flags: self.flags(&self.mails[*row], plan),
                added: Vec::new(),
                removed: Vec::new(),
                inbox: plan.archive && !from_inbox,
                archived: plan.archive,
                unlabelled: false,
                remind: plan.remind,
                snoozed: self.snooze_of(&mail).filter(|_| plan.remind),
                mail,
            });
        }
        // Kept to go out together, as a selection's changes are (`gather`).
        let outer = self.gathering.replace(Vec::new());
        self.reflecting.get_or_insert_default();
        for (row, plan) in &plans {
            if let Some(unread) = plan.unread {
                self.put_unread(*row, unread, cx);
            }
        }
        for (row, plan) in &plans {
            if let Some(starred) = plan.starred {
                self.set_row_starred(*row, starred, cx);
            }
        }
        let mut gathered = self.gathering.replace(Vec::new()).unwrap_or_default();
        let marked = gathered.len();
        // Tags, then the folder: each sent before the conversations leave the inbox.
        let mut tagging: Vec<Relabelling> = Vec::new();
        let mut moving: Vec<Relabelling> = Vec::new();
        let mut leaving: Vec<usize> = Vec::new();
        for ((row, plan), changed) in plans.iter().zip(&mut changed) {
            let row = *row;
            let before = self.mails[row].labels.clone();
            tagging.extend(self.relabel_row(row, &plan.add, &plan.remove, cx));
            // Out of the open folder on a server that keeps each message in one: the row
            // leaves it at once, as out of the inbox (`move_selected`).
            let open = plan
                .folder
                .as_ref()
                .filter(|_| !from_inbox)
                .and_then(|folder| self.folder_it_leaves(row, folder));
            // On any other server the open label is taken off in the same change, unless a
            // copy is kept there.
            let (left, off) = match open {
                Some((open, true)) => (Some(open), None),
                Some((open, false)) if plan.copy.as_ref() != Some(&open) => (None, Some(open)),
                _ => (None, None),
            };
            let mut tagged = self.mails[row].labels.clone();
            // The copy with the folder: refused, the other steps are taken back too. Off the
            // list or not, Undo takes the copy away by itself, once the mail is back.
            tagged.extend(plan.copy.iter().cloned());
            let mut into: Vec<Relabelling> = Vec::new();
            match &plan.folder {
                Some(folder) if before.contains(folder) => {
                    let copy = plan.copy.as_slice();
                    into.extend(self.relabel_row(row, copy, &[], cx));
                    into.extend(self.rest_into(row, folder));
                    // Last, so that none of it is in no folder on the way.
                    into.extend(self.relabel_row(row, &[], off.as_slice(), cx));
                }
                _ => {
                    let new: Vec<String> = plan.copy.iter().chain(&plan.folder).cloned().collect();
                    into.extend(self.relabel_row(row, &new, off.as_slice(), cx));
                }
            }
            // Out of the inbox, IMAP mail that is in another folder too is only gone from the
            // inbox: beside its copy, it is put in Archive here.
            if plan.copy.is_some()
                && plan.archive
                && plan.folder.is_none()
                && self.has_folders(&changed.account)
                && let Some(first) = into.first_mut()
            {
                first.add.push("ARCHIVE".into());
            }
            moving.extend(into.into_iter().map(|into| Relabelling {
                leaves: plan.archive,
                folder: true,
                ..into
            }));
            let leaves = left.is_some() || (plan.archive && from_inbox);
            // Off the list, its folder is taken back with its row (`undo_one`).
            let now = if leaves {
                &tagged
            } else {
                &self.mails[row].labels
            };
            changed.added = now
                .iter()
                .filter(|l| !before.contains(l))
                .cloned()
                .collect();
            changed.removed = before
                .iter()
                .filter(|l| !now.contains(l))
                .cloned()
                .collect();
            // Out of the open label as well: off the list too, wherever else it goes.
            changed.unlabelled = !leaves
                && self
                    .open_label(&changed.account)
                    .is_some_and(|open| changed.removed.iter().any(|l| l == open));
            if leaves || changed.unlabelled {
                leaving.push(row);
            }
            if leaves && let (Some(folder), Some(key)) = (&plan.folder, self.undo_key(row)) {
                // One that had the label already keeps it when undone.
                // What an earlier move put there is not this one's.
                self.moved_part.remove(&key);
                if before.contains(folder) {
                    self.moved.remove(&key);
                } else {
                    self.moved.insert(key.clone(), folder.clone());
                }
                if let Some(left) = left {
                    self.left_folder.insert(key, left);
                }
            }
        }
        // In line now where something waits for the connection already: ahead of what takes
        // them out of the inbox.
        let tagging = self.prepare_relabels(tagging, cx);
        let moving = self.prepare_relabels(moving, cx);
        // Snoozed before it leaves the inbox, as what is kept of it is its row.
        let mut gone: Vec<usize> = Vec::new();
        if let Some(remind) = action.remind {
            let rows: Vec<usize> = plans.iter().map(|(row, _)| *row).collect();
            let until = remind.when(chrono::Local::now()).timestamp_millis();
            self.put_snoozes(&rows, until, remind.no_reply());
            self.watch_schedule(cx);
            // Again from Snoozed or Reminders: the new time, or off to the other.
            if let base @ (View::Snoozed | View::Reminders) = self.mailbox.base() {
                for row in rows.into_iter().filter(|row| !leaving.contains(row)) {
                    if (base == View::Reminders) == remind.no_reply() {
                        self.mails[row].time = super::threads::snooze_time(until);
                    } else {
                        self.done[row] = true;
                        gone.push(row);
                    }
                }
            }
        }
        for ((row, plan), changed) in plans.iter().zip(&changed) {
            let row = *row;
            if changed.unlabelled {
                self.done[row] = true;
                self.history.push(row);
            }
            if leaving.contains(&row) && !changed.unlabelled {
                if plan.archive {
                    self.recount(row, mail::Change::Archive);
                }
                self.done[row] = true;
                self.history.push(row);
                if let Some(key) = self.undo_key(row) {
                    self.removed_by.insert(key, mail::Change::Archive);
                }
                if plan.archive {
                    // The other accounts' copies too (Combine duplicate emails), as Done
                    // does; not when it is snoozed, as Snooze leaves them.
                    if !plan.remind {
                        let key = self.undo_key(row);
                        self.sync_duplicate_copies(row, mail::Change::Archive, key, cx);
                    }
                    self.sync(row, mail::Change::Archive, true, cx);
                }
            } else if plan.archive {
                self.recount(row, mail::Change::Archive);
                self.mails[row].labels.retain(|l| l != "INBOX");
                self.sync(row, mail::Change::Archive, false, cx);
            }
        }
        gathered.extend(std::mem::replace(&mut self.gathering, outer).unwrap_or_default());
        let together = self.reflecting.take().unwrap_or_default();
        self.reflect_kept(&together);

        // One action in the queue, whatever its steps.
        self.jobs.naming = Some(Kind::Quick {
            action: Box::new(action.clone()),
            said: said.to_string(),
            moves: !leaving.is_empty(),
            reminded: (plans.iter())
                .filter(|(row, _)| !picked.contains(row))
                .filter_map(|(row, _)| self.undo_key(*row))
                .map(|(id, account)| (account, id))
                .collect(),
        });
        let job = self.begin_job(&gathered, cx);
        self.jobs.naming = None;
        // Each waits for the one before: a copy into a folder made before its message is
        // marked read would stay unread there. One account never waits for another.
        let archived = gathered.split_off(marked);
        let mut marked = by_account(gathered, |g| &g.account);
        let mut tagging = by_account(tagging, |(r, _)| &r.change.account);
        let mut moving = by_account(moving, |(r, _)| &r.change.account);
        let mut archived = by_account(archived, |g| &g.account);
        // A combined row's copies are in other accounts, which may have no row of their own.
        let accounts: HashSet<String> = (changed.iter().map(|was| &was.account))
            .chain(marked.keys())
            .chain(archived.keys())
            .cloned()
            .collect();
        let mut over = HashMap::new();
        for account in &accounts {
            let take = |of: &mut HashMap<String, Vec<Gathered>>| of.remove(account);
            let (marked, archived) = (take(&mut marked), take(&mut archived));
            let after = self.start_in_order(marked.unwrap_or_default(), None, job, cx);
            let tags = tagging.remove(account).unwrap_or_default();
            let after = self.send_relabels(tags, after, job, cx);
            let folder = moving.remove(account).unwrap_or_default();
            let after = self.send_relabels(folder, after, job, cx);
            let last = self.start_in_order(archived.unwrap_or_default(), after, job, cx);
            over.extend(last.map(|last| (account.clone(), last)));
        }

        if !leaving.is_empty() {
            self.history_groups.push(leaving.len());
        }
        self.undo_in_place = None;
        self.undo_nested = None;
        self.undo_quick = Some(UndoQuick {
            rows: changed,
            left: leaving
                .iter()
                .filter_map(|row| self.undo_key(*row))
                .collect(),
            over,
        });
        if self.mailbox == View::ALL_INBOXES {
            self.refresh_duplicate_overlap();
        }
        leaving.extend(gone);
        self.after_quick(&visible, &leaving, cx);
    }

    /// `start_steps`, one kind of change after the other.
    fn start_in_order(
        &mut self,
        gathered: Vec<Gathered>,
        mut after: Option<Over>,
        job: Option<u64>,
        cx: &mut Context<Self>,
    ) -> Option<Over> {
        let mut kinds: Vec<Vec<Gathered>> = Vec::new();
        for step in gathered {
            match kinds.iter_mut().find(|k| k[0].change == step.change) {
                Some(kind) => kind.push(step),
                None => kinds.push(vec![step]),
            }
        }
        for kind in kinds {
            after = self.start_steps(kind, after, job, cx);
        }
        after
    }

    /// The list and the reader once `leaving` are off the list: on to the next conversation
    /// that stays, when the open one left. `visible` is what the list showed before.
    fn after_quick(&mut self, visible: &[usize], leaving: &[usize], cx: &mut Context<Self>) {
        if leaving.is_empty() {
            return;
        }
        // From a row's menu on that row alone: nothing else opens (`aside`). Asked
        // before the picked ones that leave too (a reminder's whole conversation) are dropped.
        let aside = self.aside().is_some();
        self.picked.retain(|row| !leaving.contains(row));
        if self.picked.len() < 2 {
            self.picked.clear();
        }
        if !leaving.contains(&self.selected) {
            self.load_selected(cx);
            return;
        }
        let at = visible.iter().position(|row| *row == self.selected);
        let (before, after) = visible.split_at(at.unwrap_or(0));
        let stays = |row: &&usize| !leaving.contains(row);
        let next = after
            .iter()
            .find(stays)
            .or_else(|| before.iter().rev().find(stays));
        match next {
            Some(&next) => self.selected = next,
            None => {
                self.select_first();
            }
        }
        match aside {
            true => self.load_selected(cx),
            false => self.after_removed(cx),
        }
    }

    /// The snooze `mail` has now.
    pub(super) fn snooze_of(&self, mail: &Mail) -> Option<Snooze> {
        let account = self.account_of(mail);
        let thread = mail::thread_of_row(mail.id.as_deref()?);
        self.kept_snooze(account, thread)
    }

    /// Takes back the snoozes a quick action set: those before it are there again.
    fn unremind(&mut self, rows: &[Changed], cx: &mut Context<Self>) {
        let rows = || rows.iter().filter(|was| was.remind);
        let threads: Vec<(String, String)> = rows()
            .map(|was| {
                let thread = mail::thread_of_row(&was.id).to_string();
                (was.account.clone(), thread)
            })
            .collect();
        if threads.is_empty() {
            return;
        }
        self.forget_snoozes_of(&threads);
        for was in rows() {
            if let Some(snooze) = was.snoozed.clone() {
                let keeper = self.keeper_of(&was.account);
                let kept_by = keeper.clone();
                self.change_snoozed_in(&keeper, move |list| {
                    super::threads::put_owned(list, &kept_by, std::slice::from_ref(&snooze))
                });
            }
            // Listed in Snoozed or Reminders: with its time from before.
            if matches!(self.mailbox.base(), View::Snoozed | View::Reminders)
                && let Some(row) = self.row_of(&was.id, &was.account)
            {
                self.mails[row].time = was.mail.time.clone();
                self.done[row] = false;
            }
        }
        self.watch_schedule(cx);
    }

    /// The open folder, when moving the conversation in `row` to `folder` takes it out of
    /// there, and whether the server does that by itself, as it keeps each message in one.
    fn folder_it_leaves(&self, row: usize, folder: &str) -> Option<(String, bool)> {
        let account = self.account_of(self.mails.get(row)?);
        let open = self.open_label_left(account, folder)?;
        let only = self
            .client_for(Some(account))
            .is_some_and(|client| client.folders_only());
        Some((open, only))
    }

    /// Puts labels on the conversation in `row` and takes others off, here only: what is
    /// left to send. Those it has (or has not) already are left alone, so this also undoes
    /// itself with the two the other way round. One that left the list with the open label
    /// is listed again with it.
    fn relabel_row(
        &mut self,
        row: usize,
        add: &[String],
        remove: &[String],
        cx: &mut Context<Self>,
    ) -> Option<Relabelling> {
        let open = self.open_label(self.account_of(self.mails.get(row)?));
        if open.is_some_and(|open| add.iter().any(|l| l == open)) {
            self.list_again(row, cx);
            // Taken off the list again, that is not the action's to undo.
            let key = self.undo_key(row)?;
            let quicks = kept(
                &mut self.quick_going,
                &mut self.quick_behind,
                &mut self.undo_quick,
            );
            for quick in quicks {
                quick.left.retain(|left| *left != key);
            }
        }
        let mail = self.mails.get(row)?;
        let on = |label: &String| mail.labels.contains(label);
        let add: Vec<String> = add.iter().filter(|l| !on(l)).cloned().collect();
        let remove: Vec<String> = remove.iter().filter(|l| on(l)).cloned().collect();
        if add.is_empty() && remove.is_empty() {
            return None;
        }
        let account = self.account_of(mail).to_string();
        let id = mail.id.clone();
        let counted = mail.raw_unread() && mail.labels.iter().any(|l| l == "INBOX");
        for label in &remove {
            self.mails[row].labels.retain(|l| l != label);
            if counted {
                self.shift_counts(&account, &[(label.clone(), -1, 0)]);
            }
            if account == self.account_id
                && let Some(id) = &id
                && let Some(position) = self.labels.iter().position(|l| l.id == *label)
            {
                self.pending.remove(View::Label(position), &account, id);
            }
        }
        // Shown and counted as a selection's labels are, and sent with the others.
        let outer = self.labelling.replace(Vec::new());
        for label in &add {
            drop(self.label_row(row, label.clone(), None, cx));
        }
        self.labelling = outer;
        Some(Relabelling {
            client: self.client_at(row)?,
            account,
            id: id?,
            add,
            remove,
            leaves: false,
            folder: false,
            partly: false,
        })
    }

    /// The conversation in `row` into a folder it shows already. A conversation has the
    /// labels of all its messages, so those still in the inbox (a reply to one filed before)
    /// may not be in it: without this they would leave the inbox for nowhere, so for Archive.
    fn rest_into(&self, row: usize, folder: &str) -> Option<Relabelling> {
        let mail = self.mails.get(row)?;
        Some(Relabelling {
            client: self.client_at(row)?,
            account: self.account_of(mail).to_string(),
            id: mail.id.clone()?,
            add: vec![folder.to_string()],
            remove: Vec::new(),
            leaves: false,
            folder: true,
            partly: true,
        })
    }

    /// Labels put on and taken off in batches of the conversations with the same change, in
    /// the order given. Those that follow a change waiting for the connection are put in
    /// line after it now, on their own, and need no sending.
    fn prepare_relabels(
        &mut self,
        changes: Vec<Relabelling>,
        cx: &mut Context<Self>,
    ) -> Vec<(Relabels, Going)> {
        let mut batches: Vec<Relabels> = Vec::new();
        for change in changes {
            let waits = change.account == self.account_id
                && (self.outbox.changes.iter()).any(|(queued, _)| *queued == change.id);
            let same = batches.iter_mut().find(|batch| {
                let first = &batch.change;
                first.account == change.account
                    && first.add == change.add
                    && first.remove == change.remove
                    && first.leaves == change.leaves
                    && first.folder == change.folder
                    && first.partly == change.partly
                    && batch.waits == waits
                    && batch.ids.len() < BATCH
            });
            match same {
                Some(batch) => batch.ids.push(change.id),
                None => batches.push(Relabels {
                    ids: vec![change.id.clone()],
                    change,
                    waits,
                }),
            }
        }
        batches
            .into_iter()
            .filter_map(|batch| {
                let action = batch.change.action();
                let going = self.going_out(&batch.change.account, &batch.ids, action, cx)?;
                Some((batch, going))
            })
            .collect()
    }

    /// Sends what `prepare_relabels` made, once `after` is over. Over once every batch has
    /// its answer. One the server refuses is put back here, and said; so is one of `job`
    /// cancelled before its turn, which is not said.
    fn send_relabels(
        &mut self,
        batches: Vec<(Relabels, Going)>,
        after: Option<Over>,
        job: Option<u64>,
        cx: &mut Context<Self>,
    ) -> Option<Over> {
        if batches.is_empty() {
            return after;
        }
        let (end, over) = super::mailbox::over();
        let waits: Vec<_> = batches
            .into_iter()
            .map(|(Relabels { change, ids, .. }, mut going)| {
                let action = change.action();
                let working = self.writes.begin();
                // In line behind `after`, which is so never kept waiting by it.
                let turn = self.turns.wait(&change.account);
                let after = after.clone();
                cx.spawn(async move |this, cx| {
                    let turn = turn.await;
                    if let Some(after) = after {
                        after.await.ok();
                    }
                    let (ids, cancelled): (Vec<String>, Vec<String>) = this
                        .update(cx, |this, _| {
                            let goes = |id: &String| {
                                job.is_none_or(|job| this.jobs.goes(job, (&change.account, id)))
                            };
                            ids.into_iter().partition(goes)
                        })
                        .unwrap_or_default();
                    if !cancelled.is_empty() {
                        going.only(&ids);
                        this.update(cx, |this, cx| {
                            for id in &cancelled {
                                this.relabel_back(id, &change, cx);
                                this.quick_not_reminded(&change.account, id, cx);
                            }
                        })
                        .ok();
                    }
                    if ids.is_empty() {
                        return None;
                    }
                    let write_down = going.write_down();
                    let client = change.client.clone();
                    let sent = ids.clone();
                    let results = cx
                        .background_executor()
                        .spawn(async move {
                            let _working = working;
                            write_down();
                            action.make_many(&*client, &sent)
                        })
                        .await;
                    drop(turn);
                    this.update(cx, |this, cx| {
                        this.tally.touch(&change.account);
                        let failed = results.iter().find_map(|r| r.as_ref().err());
                        if this.came_back(going, failed, cx) {
                            return None;
                        }
                        let mut said = None;
                        for (id, result) in ids.into_iter().zip(results) {
                            let Err(error) = result else {
                                continue;
                            };
                            this.relabel_back(&id, &change, cx);
                            if change.leaves {
                                // It stays in the inbox, and says why there.
                                this.unfiled.insert((id, change.account.clone()), error);
                            } else {
                                if change.folder {
                                    this.quick_unfiled(&id, &change, cx);
                                }
                                said.get_or_insert(error);
                            }
                        }
                        said
                    })
                    .ok()
                    .flatten()
                })
            })
            .collect();
        cx.spawn(async move |this, cx| {
            let mut failed = None;
            for wait in waits {
                if let Some(error) = wait.await {
                    failed.get_or_insert(error);
                }
            }
            if let Some(error) = failed {
                this.update(cx, |this, cx| this.fail_change(error, cx)).ok();
            }
            end.send(()).ok();
        })
        .detach();
        Some(over)
    }

    /// Puts back here a change of labels that was refused or cancelled, and the row, when it
    /// left an open folder for the one refused.
    fn relabel_back(&mut self, id: &str, change: &Relabelling, cx: &mut Context<Self>) {
        let key = (id.to_string(), change.account.clone());
        let row = self.row_of(id, &change.account);
        if let Some(row) = row
            && !change.partly
        {
            self.relabel_row(row, &change.remove, &change.add, cx);
        }
        let moved = |label: &String| change.add.contains(label);
        if !self.moved.get(&key).is_some_and(moved) {
            return;
        }
        self.moved.remove(&key);
        if let Some(from) = self.left_folder.remove(&key)
            && let Some(row) = row
        {
            if !self.mails[row].labels.contains(&from) {
                self.mails[row].labels.push(from);
            }
            self.list_again(row, cx);
        }
    }

    /// The row back in the list, with nothing left of it for Undo to bring back.
    pub(super) fn list_again(&mut self, row: usize, cx: &mut Context<Self>) {
        self.done[row] = false;
        if let Some(position) = self.history.iter().rposition(|i| *i == row) {
            self.forget_cleared(position, cx);
        }
    }

    /// The server refused the folder of a conversation that was in no inbox to leave: the
    /// action's other steps are taken back, as it is done whole or not at all.
    fn quick_unfiled(&mut self, id: &str, change: &Relabelling, cx: &mut Context<Self>) {
        let account = &change.account;
        let all = kept(
            &mut self.quick_going,
            &mut self.quick_behind,
            &mut self.undo_quick,
        );
        for quick in all.rev() {
            let of = |was: &&mut Changed| was.id == id && was.account == *account;
            if let Some(was) = quick.rows.iter_mut().find(of) {
                // The folder is off already (`relabel_back`), and the row in the list.
                was.added.retain(|label| !change.add.contains(label));
                quick.left.retain(|(i, a)| i != id || a != account);
                break;
            }
        }
        self.take_back_steps(id, account, cx);
    }

    /// The conversation did not leave the inbox after all (refused, or cancelled): its
    /// reminder is taken back and the other accounts' copies are back in their inboxes.
    /// Refused, its other steps are taken back too: an action is done whole or not at all.
    /// `job` is the action's in the queue.
    pub(super) fn quick_stayed(
        &mut self,
        account: &str,
        id: &str,
        job: Option<u64>,
        cancelled: bool,
        cx: &mut Context<Self>,
    ) {
        let key: ThreadKey = (id.to_string(), account.to_string());
        // Another account's copy that stayed itself: nothing of it to put back.
        for copies in self.removed_duplicates.values_mut() {
            copies.retain(|copy| copy.account != account || copy.mail.id.as_deref() != Some(id));
        }
        let quicks = kept(
            &mut self.quick_going,
            &mut self.quick_behind,
            &mut self.undo_quick,
        );
        let found = quicks.rev().find_map(|quick| {
            let at = quick.left.iter().position(|k| *k == key);
            let was = (quick.rows.iter_mut())
                .find(|was| was.id == id && was.account == account)
                .filter(|was| at.is_some() || was.inbox)?;
            if let Some(at) = at {
                quick.left.remove(at);
            }
            Some(was)
        });
        let Some(was) = found else {
            return;
        };
        let in_place = std::mem::take(&mut was.inbox);
        self.left_folder.remove(&key);
        was.added.extend(self.moved.remove(&key));
        let reminded = was.clone();
        was.remind = false;
        self.unremind(std::slice::from_ref(&reminded), cx);
        self.copies_stay(&key, job, cx);
        if in_place
            && let Some(row) = self.row_of(id, account)
            && !self.mails[row].labels.iter().any(|l| l == "INBOX")
        {
            self.mails[row].labels.push("INBOX".into());
        }
        if !cancelled {
            self.take_back_steps(id, account, cx);
        }
    }

    /// Takes back what the last quick action on this conversation did to it, which Undo then
    /// no longer has to.
    fn take_back_steps(&mut self, id: &str, account: &str, cx: &mut Context<Self>) {
        let quicks = kept(
            &mut self.quick_going,
            &mut self.quick_behind,
            &mut self.undo_quick,
        );
        let Some(was) = quicks.rev().find_map(|quick| {
            let of = |was: &Changed| was.id == id && was.account == account;
            let at = quick.rows.iter().position(of)?;
            Some(quick.rows.remove(at))
        }) else {
            return;
        };
        if (self.undo_quick.as_ref()).is_some_and(|quick| quick.rows.is_empty()) {
            self.undo_quick = None;
            self.close_undo(cx);
        }
        let steps = UndoQuick {
            rows: vec![was],
            left: Vec::new(),
            over: HashMap::new(),
        };
        self.undo_quick_steps(steps, |_, _| None, cx);
    }

    /// Puts the other accounts' copies of `key`, archived with it, back in their inboxes. One
    /// cancelled before it went out is there still.
    fn copies_stay(&mut self, key: &ThreadKey, job: Option<u64>, cx: &mut Context<Self>) {
        for mut copy in self.removed_duplicates.remove(key).unwrap_or_default() {
            let id = copy.mail.id.clone().unwrap_or_default();
            let unsent = |job| self.jobs.ends_unsent(job, (&copy.account, &id));
            if let Some(inverse) = copy.change.inverse()
                && !job.is_some_and(unsent)
            {
                copy.mail.account = Some(copy.account);
                self.change_copy(&copy.mail, inverse, cx);
            }
        }
        if self.mailbox == View::ALL_INBOXES {
            self.refresh_duplicate_overlap();
        }
    }

    /// The conversation's part of a quick action was cancelled: its reminder is taken back.
    pub(super) fn quick_not_reminded(&mut self, account: &str, id: &str, cx: &mut Context<Self>) {
        let quicks = kept(
            &mut self.quick_going,
            &mut self.quick_behind,
            &mut self.undo_quick,
        );
        let was = (quicks.rev().flat_map(|quick| &mut quick.rows))
            .find(|was| was.remind && was.id == id && was.account == account);
        if let Some(was) = was {
            let reminded = was.clone();
            was.remind = false;
            self.unremind(std::slice::from_ref(&reminded), cx);
        }
    }

    /// Before other rows leave the list, or another quick action runs: what the last one
    /// changed stays with the rows it took, as long as Undo can bring those back.
    pub(super) fn put_quick_behind(&mut self) {
        self.quick_behind.extend(self.undo_quick.take());
        if self.quick_behind.is_empty() {
            return;
        }
        let there: HashSet<ThreadKey> = (self.history.iter())
            .filter_map(|row| self.undo_key(*row))
            .collect();
        let reached = |quick: &UndoQuick| quick.left.iter().any(|key| there.contains(key));
        let (behind, gone) = std::mem::take(&mut self.quick_behind)
            .into_iter()
            .partition(reached);
        self.quick_behind = behind;
        self.keep_going(gone);
    }

    /// Those of `quicks` still being sent are kept for what is refused or cancelled, though
    /// Undo no longer reaches them.
    fn keep_going(&mut self, quicks: Vec<UndoQuick>) {
        self.quick_going.extend(quicks);
        self.quick_going.retain(UndoQuick::going);
    }

    /// Undo has nothing of the list any more: its rows are other ones now.
    pub(super) fn forget_undo(&mut self) {
        self.history.clear();
        self.history_groups.clear();
        let mut quicks = std::mem::take(&mut self.quick_behind);
        quicks.extend(self.undo_quick.take());
        self.keep_going(quicks);
    }

    /// `account`'s mail goes from what quick actions can take back. Whether that was all the
    /// last one did.
    pub(super) fn forget_quick_of(&mut self, account: &str) -> bool {
        let all = kept(
            &mut self.quick_going,
            &mut self.quick_behind,
            &mut self.undo_quick,
        );
        for quick in all {
            quick.rows.retain(|was| was.account != account);
            quick.left.retain(|(_, of)| of != account);
            for was in &mut quick.rows {
                was.flags.retain(|flag| flag.account != account);
            }
        }
        self.quick_going.retain(|quick| !quick.rows.is_empty());
        self.quick_behind.retain(|quick| !quick.left.is_empty());
        self.undo_quick
            .take_if(|quick| quick.rows.is_empty())
            .is_some()
    }

    /// The quick action, not the last one, that took these `rows` off the list.
    pub(super) fn take_quick_behind(&mut self, rows: &[usize]) -> Option<UndoQuick> {
        let keys: Vec<ThreadKey> = rows.iter().filter_map(|row| self.undo_key(*row)).collect();
        let took = |quick: &UndoQuick| quick.left.iter().any(|key| keys.contains(key));
        let at = self.quick_behind.iter().rposition(took)?;
        Some(self.quick_behind.remove(at))
    }

    /// Whether a quick action took the conversation off the list, and can bring it back.
    pub(super) fn quick_took(&self, key: &ThreadKey) -> bool {
        let quicks = self.undo_quick.iter().chain(&self.quick_behind);
        quicks.into_iter().any(|quick| quick.left.contains(key))
    }

    /// Whether Undo has rows of `quick` to bring back to the list: not when it took none, nor
    /// once the server refused them all and they are back already.
    pub(super) fn quick_took_rows(&self, quick: &UndoQuick) -> bool {
        (self.history.iter())
            .filter_map(|row| self.undo_key(*row))
            .any(|key| quick.left.contains(&key))
    }

    /// Undo for a quick action: its rows back in the list (`back`), then read, star and tags
    /// as they were, and in the inbox again what left it while it stayed listed. All of it is
    /// one action in the queue, sent once the action itself has its answers and what `back`
    /// returns is over.
    pub(super) fn undo_quick_steps(
        &mut self,
        quick: UndoQuick,
        back: impl FnOnce(&mut Self, &mut Context<Self>) -> Option<Over>,
        cx: &mut Context<Self>,
    ) {
        self.unremind(&quick.rows, cx);
        let mut relabelled = Vec::new();
        let mut filed = None;
        let outer = self.gathering.replace(Vec::new());
        self.gather(cx, |this, cx| {
            filed = back(this, cx);
            for mut was in quick.rows {
                // It left the list, and `back` had no row for it (listed anew meanwhile):
                // back by its id, with all that its row would have brought back.
                let key: ThreadKey = (was.id.clone(), was.account.clone());
                // Not one that left with the open label alone: what else is kept of it is an
                // earlier move's, which is not this one's to undo.
                if !was.unlabelled
                    && quick.left.contains(&key)
                    && this.removed_by.remove(&key).is_some()
                {
                    was.inbox = was.archived;
                    was.added.extend(this.moved.remove(&key));
                    was.removed.extend(this.left_folder.remove(&key));
                    this.copies_stay(&key, None, cx);
                }
                match this.row_of(&was.id, &was.account) {
                    Some(row) => {
                        // The labels last, as they went first: they count what is in the inbox.
                        if was.inbox {
                            this.done[row] = false;
                            if !this.mails[row].labels.iter().any(|l| l == "INBOX") {
                                this.recount(row, mail::Change::Unarchive);
                                this.mails[row].labels.push("INBOX".into());
                            }
                        }
                        relabelled.extend(this.relabel_row(row, &was.removed, &was.added, cx));
                        if was.inbox {
                            this.sync(row, mail::Change::Unarchive, false, cx);
                        }
                    }
                    // No longer listed: by its id.
                    None => {
                        if was.inbox {
                            let back = mail::Change::Unarchive;
                            this.change_unlisted(&was.mail, &was.account, back, cx);
                        }
                        if !(was.added.is_empty() && was.removed.is_empty())
                            && let Some(client) = this.client_for(Some(&was.account))
                        {
                            relabelled.push(Relabelling {
                                client,
                                account: was.account.clone(),
                                id: was.id.clone(),
                                add: was.removed,
                                remove: was.added,
                                leaves: false,
                                folder: false,
                                partly: false,
                            });
                        }
                    }
                }
                for flag in was.flags.iter().rev() {
                    this.unflag(flag, cx);
                }
            }
        });
        let gathered = std::mem::replace(&mut self.gathering, outer).unwrap_or_default();
        let job = self.begin_job(&gathered, cx);
        let relabelled = self.prepare_relabels(relabelled, cx);
        // After what the action itself still sends, or that would be the last word. One
        // account never waits for another.
        let mut gathered = by_account(gathered, |g| &g.account);
        let mut relabelled = by_account(relabelled, |(r, _)| &r.change.account);
        let accounts: HashSet<String> = (gathered.keys().chain(relabelled.keys()))
            .cloned()
            .collect();
        for account in &accounts {
            let after = filed.clone().or_else(|| quick.over.get(account).cloned());
            let steps = gathered.remove(account).unwrap_or_default();
            let after = self.start_in_order(steps, after, job, cx);
            let labels = relabelled.remove(account).unwrap_or_default();
            self.send_relabels(labels, after, job, cx);
        }
        cx.notify();
    }
}

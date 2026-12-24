//! The sidebar's counts kept in step with the lists. What the user does here moves them at
//! once, as it moves the rows (`moves`); a mailbox listed whole is counted from its rows
//! (`listed`); and the server's own numbers, which correct what changed elsewhere, are taken
//! only when they are newer than the last change made here (`Tally`).

use std::collections::HashMap;

use crate::data::Mail;
use crate::mail::Change;

/// The sidebar counts of one account, by label id: (unread threads, every thread for Drafts).
/// The inbox and its tabs count their unread threads in the inbox; a label or folder of the
/// user's its unread threads wherever they are (not in Spam or Trash), on every kind of
/// account; Spam its unread threads.
pub type Counts = HashMap<String, (u32, u32)>;

/// When each account's counts were last changed here, so that an answer to a count asked
/// for before that is dropped: it is older than what the sidebar shows.
#[derive(Default)]
pub struct Tally {
    serial: u64,
    touched: HashMap<String, u64>,
}

impl Tally {
    /// Taken when the counts are asked for, and handed to `fresh` with the answer.
    pub fn stamp(&self) -> u64 {
        self.serial
    }

    /// `account`'s counts were changed here, or a change of its own was settled by the
    /// server: answers to counts asked for before now are old.
    pub fn touch(&mut self, account: &str) {
        self.serial += 1;
        self.touched.insert(account.to_string(), self.serial);
    }

    /// The account is gone (removed, signed out): its changes no longer hold answers up.
    pub fn forget(&mut self, account: &str) {
        self.touched.remove(account);
    }

    /// Whether an answer for `account` asked for at `stamp` may be taken.
    pub fn fresh(&self, account: &str, stamp: u64) -> bool {
        self.touched.get(account).is_none_or(|at| *at <= stamp)
    }
}

/// What `change` to a thread does to its account's counts: (label id, unread, total), each
/// +1 or -1. `messages`: each of its messages' own labels, when known, for Drafts
/// (`drafts`). `inbox`: it is in the inbox now (before the change). `folders`: the account
/// is on its own servers (IMAP, JMAP), where archiving moves a thread out of its folders;
/// on Gmail it keeps its labels.
pub fn moves(
    labels: &[String],
    messages: &[Vec<String>],
    unread: bool,
    inbox: bool,
    folders: bool,
    change: Change,
) -> Vec<(String, i32, i32)> {
    let spam = labels.iter().any(|l| l == "SPAM");
    let away = spam || labels.iter().any(|l| l == "TRASH");
    let mut moves = Vec::new();
    // The inbox and its tabs count a thread only while it is both unread and there.
    let in_inbox = |delta: i32, moves: &mut Vec<(String, i32, i32)>| {
        moves.push(("INBOX".to_string(), delta, 0));
        for label in labels.iter().filter(|l| l.starts_with("CATEGORY_")) {
            moves.push((label.clone(), delta, 0));
        }
    };
    match change {
        Change::Archive | Change::Trash | Change::Spam => {
            if unread && inbox {
                in_inbox(-1, &mut moves);
            }
        }
        Change::Unarchive | Change::Untrash | Change::NotSpam => {
            // Back in the inbox: Unarchive puts it there, the others where it was.
            let back = change == Change::Unarchive || inbox;
            if unread && back {
                in_inbox(1, &mut moves);
            }
        }
        Change::MarkRead if unread && inbox => in_inbox(-1, &mut moves),
        Change::MarkUnread if !unread && inbox => in_inbox(1, &mut moves),
        _ => {}
    }
    // The user's own labels and folders count it while it is unread and not in Spam or
    // Trash, in the inbox or not.
    let in_own = |delta: i32, moves: &mut Vec<(String, i32, i32)>| {
        for label in labels.iter().filter(|l| own_label(l)) {
            moves.push((label.clone(), delta, 0));
        }
    };
    match change {
        Change::Trash | Change::Spam if unread && !away => in_own(-1, &mut moves),
        Change::Archive if folders && unread && !away => in_own(-1, &mut moves),
        Change::Untrash | Change::NotSpam if unread && away => in_own(1, &mut moves),
        Change::MarkRead if unread && !away => in_own(-1, &mut moves),
        Change::MarkUnread if !unread && !away => in_own(1, &mut moves),
        _ => {}
    }
    // Spam counts its unread threads: one goes in or out with Spam and Not spam (or Trash,
    // or Archive, from there), and is read or unread there.
    let spam_unread = |delta: i32| ("SPAM".to_string(), delta, 0);
    match change {
        Change::Spam if unread && !spam => moves.push(spam_unread(1)),
        Change::NotSpam | Change::Trash | Change::Archive if unread && spam => {
            moves.push(spam_unread(-1))
        }
        Change::MarkRead if unread && spam => moves.push(spam_unread(-1)),
        Change::MarkUnread if !unread && spam => moves.push(spam_unread(1)),
        _ => {}
    }
    // Drafts counts every thread with a draft out of Trash and Spam.
    let drafts = drafts(labels, messages, change);
    if drafts != 0 {
        moves.push(("DRAFT".to_string(), 0, drafts));
    }
    moves
}

/// What `change` to a thread does to Drafts' count: -1, 0 or +1. Drafts counts a thread
/// while one of its messages is a draft in neither Trash nor Spam (`in_drafts`), as the
/// server lists it, so a draft deleted before is not taken off again with its conversation.
/// Out of Trash (or Spam) every message of the thread comes back, a draft deleted before
/// too. Without its messages' labels (`messages` empty), the thread's decide: a draft goes
/// out with Trash and Spam and comes back with Restore and Not spam.
pub fn drafts(labels: &[String], messages: &[Vec<String>], change: Change) -> i32 {
    if messages.is_empty() {
        let draft = labels.iter().any(|l| l == "DRAFT");
        return match change {
            Change::Trash | Change::Spam if draft => -1,
            Change::Untrash | Change::NotSpam if draft => 1,
            _ => 0,
        };
    }
    let before = in_drafts(messages, &["TRASH", "SPAM"]);
    let after = match change {
        Change::Trash | Change::Spam => false,
        Change::Untrash => in_drafts(messages, &["SPAM"]),
        Change::NotSpam => in_drafts(messages, &["TRASH"]),
        _ => before,
    };
    i32::from(after) - i32::from(before)
}

/// Whether one of a thread's messages (`messages`, each one's labels) is a draft with
/// none of `away`: `["TRASH", "SPAM"]` for whether Drafts lists the thread.
pub fn in_drafts(messages: &[Vec<String>], away: &[&str]) -> bool {
    messages.iter().any(|labels| {
        labels.iter().any(|l| l == "DRAFT") && !labels.iter().any(|l| away.contains(&l.as_str()))
    })
}

/// Whether the latest of a thread's messages (`messages`, each one's labels, oldest first)
/// was written but never sent: it is in Drafts and has no copy in Sent. A row shows its date
/// and how it starts as it would a sent message's. Those in Trash or Spam count only where
/// the thread is listed there (`listed_in`), as in its row.
pub fn latest_is_draft(messages: &[Vec<String>], listed_in: Option<crate::mail::Bin>) -> bool {
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    messages
        .iter()
        .rfind(|labels| crate::mail::Bin::of_labels(labels) == listed_in)
        .is_some_and(|labels| has(labels, "DRAFT") && !has(labels, "SENT"))
}

/// How many of a thread's messages (`messages`, each one's labels) were written but never
/// sent, answered since or not. Those in Trash or Spam count as in `latest_is_draft`.
pub fn drafts_in(messages: &[Vec<String>], listed_in: Option<crate::mail::Bin>) -> usize {
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    messages
        .iter()
        .filter(|labels| crate::mail::Bin::of_labels(labels) == listed_in)
        .filter(|labels| has(labels, "DRAFT") && !has(labels, "SENT"))
        .count()
}

/// What `change` to a thread does to its account's unread outside the inbox (the badge's
/// Count: All folders, `listing::unread_elsewhere`): -1, 0 or +1. Counted there while it is
/// unread, in one of the user's own folders or labels, and not in the inbox, Spam or Trash;
/// never from a shared mailbox (`mail::SHARED`). `inbox`: it is in the inbox now (before the change). `folders`: the account keeps each
/// message in one folder (IMAP, JMAP), so archiving moves it out of the user's folder; on
/// Gmail it keeps its labels and so is counted from then.
pub fn elsewhere(
    labels: &[String],
    unread: bool,
    inbox: bool,
    folders: bool,
    change: Change,
) -> i32 {
    if labels.iter().any(|l| l == crate::mail::SHARED) {
        return 0;
    }
    let own = labels.iter().any(|l| own_label(l));
    let away = labels.iter().any(|l| l == "SPAM" || l == "TRASH");
    let before = own && unread && !inbox && !away;
    let after = match change {
        Change::MarkRead | Change::Unarchive | Change::Trash | Change::Spam => false,
        Change::MarkUnread => own && !inbox && !away,
        Change::Archive => !folders && own && unread && !away,
        // Back where it was, its labels with it.
        Change::Untrash | Change::NotSpam => own && unread && !inbox,
        Change::Star | Change::Unstar => before,
    };
    i32::from(after) - i32::from(before)
}

/// One of the user's own labels or folders (or a shared mailbox's), not one the mail
/// server keeps for itself nor the mark of a shared mailbox's rows (`mail::SHARED`).
fn own_label(id: &str) -> bool {
    id != crate::mail::SHARED
        && !matches!(
            id,
            "INBOX"
                | "UNREAD"
                | "DRAFT"
                | "SPAM"
                | "TRASH"
                | "SENT"
                | "STARRED"
                | "IMPORTANT"
                | "CHAT"
        )
        && !id.starts_with("CATEGORY_")
}

/// An account's counts as the server found them (`found`, for the mailboxes asked about)
/// put where the sidebar reads them: the account shown's into `counts`, another's into its
/// own in `others`. Merged: only the labels answered for change, so a label not asked
/// about (or whose count could not be read this time) keeps its last count. An empty
/// answer (it failed) changes nothing.
pub fn keep(
    shown: &str,
    account: &str,
    found: Counts,
    counts: &mut Counts,
    others: &mut HashMap<String, Counts>,
) {
    if found.is_empty() {
        return;
    }
    if account == shown {
        counts.extend(found);
    } else {
        others.entry(account.to_string()).or_default().extend(found);
    }
}

/// The record in each account's store that keeps what its sidebar counts and the Dock
/// badge last knew (`Kept`).
pub const RECORD: &str = "tally";

/// An account's counts as last known, kept in its store (`RECORD`) whenever the server
/// answers, so that from launch the sidebar, the account's row and the Dock badge show them
/// until the first check brings new ones.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Kept {
    /// Its sidebar counts (`Counts`).
    #[serde(default)]
    pub counts: Counts,
    /// Its unread in the inbox, as All inboxes and the badge count them.
    #[serde(default)]
    pub inbox: Option<u32>,
    /// Its unread in its own folders and labels outside the inbox
    /// (`listing::unread_elsewhere`), when the badge counted them.
    #[serde(default)]
    pub elsewhere: Option<u32>,
}

impl Kept {
    /// Fills in what is not known yet from what was kept: a count found this session is
    /// newer, and stays.
    pub fn restore(
        self,
        counts: &mut Counts,
        inbox: Option<&mut Option<u32>>,
        elsewhere: Option<&mut Option<u32>>,
    ) {
        for (label, count) in self.counts {
            counts.entry(label).or_insert(count);
        }
        if let Some(inbox) = inbox
            && inbox.is_none()
        {
            *inbox = self.inbox;
        }
        if let Some(elsewhere) = elsewhere
            && elsewhere.is_none()
        {
            *elsewhere = self.elsewhere;
        }
    }
}

/// Moves one count, never below zero. A count not known yet stays unknown. What it moved
/// by, (unread, total): less than asked at zero, nothing for a count not known, so that
/// Undo takes back no more than this put in (`Nimbra::recount`).
pub fn shift(counts: &mut Counts, label: &str, unread: i32, total: i32) -> (i32, i32) {
    let Some((u, t)) = counts.get_mut(label) else {
        return (0, 0);
    };
    let moved = |count: &mut u32, by: i32| {
        let was = *count;
        *count = count.saturating_add_signed(by);
        i32::try_from(i64::from(*count) - i64::from(was)).unwrap_or(by)
    };
    (moved(u, unread), moved(t, total))
}

/// A mailbox listed whole, counted from its rows: every row for Drafts (`total`), else the
/// unread ones (a label's own count has its archived threads too, as its list has).
pub fn listed<'a>(rows: impl IntoIterator<Item = &'a Mail>, total: bool) -> u32 {
    let count = rows.into_iter().filter(|m| total || m.unread).count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Sets a count found from a list. Whether it changed.
pub fn set(counts: &mut Counts, label: &str, total: bool, value: u32) -> bool {
    let entry = counts.entry(label.to_string()).or_insert((0, 0));
    let slot = if total { &mut entry.1 } else { &mut entry.0 };
    let changed = *slot != value;
    *slot = value;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    fn row(unread: bool, ids: &[&str]) -> Mail {
        Mail {
            row: crate::data::Row {
                unread,
                labels: labels(ids),
                ..Default::default()
            }
            .into(),
            ..Default::default()
        }
    }

    #[test]
    fn an_answer_asked_for_before_a_change_here_is_dropped() {
        let mut tally = Tally::default();
        let before = tally.stamp();
        assert!(tally.fresh("a", before));
        tally.touch("a");
        // Asked before the change: older than the sidebar.
        assert!(!tally.fresh("a", before));
        // Another account's answer is not held up by it.
        assert!(tally.fresh("b", before));
        // Asked after it: taken.
        let after = tally.stamp();
        assert!(tally.fresh("a", after));
        tally.touch("b");
        assert!(tally.fresh("a", after));
        assert!(!tally.fresh("b", after));
    }

    #[test]
    fn trashing_a_draft_takes_it_off_drafts_and_undo_puts_back_only_what_it_took() {
        let draft = labels(&["DRAFT"]);
        let out = moves(&draft, &[], false, false, false, Change::Trash);
        assert_eq!(out, vec![("DRAFT".to_string(), 0, -1)]);
        let back = moves(&draft, &[], false, false, false, Change::Untrash);
        assert_eq!(back, vec![("DRAFT".to_string(), 0, 1)]);
        let mut counts = Counts::from([("DRAFT".to_string(), (0, 2))]);
        for _ in 0..2 {
            assert_eq!(shift(&mut counts, "DRAFT", 0, -1), (0, -1));
        }
        assert_eq!(counts["DRAFT"], (0, 0));
        // Never below zero: at zero, nothing moved, so Undo puts nothing back.
        let moved = shift(&mut counts, "DRAFT", 0, -1);
        assert_eq!(moved, (0, 0));
        shift(&mut counts, "DRAFT", -moved.0, -moved.1);
        assert_eq!(counts["DRAFT"], (0, 0));
        // Moved down from one: Undo puts it back.
        counts.insert("DRAFT".into(), (0, 1));
        let moved = shift(&mut counts, "DRAFT", 0, -1);
        assert_eq!(counts["DRAFT"], (0, 0));
        shift(&mut counts, "DRAFT", -moved.0, -moved.1);
        assert_eq!(counts["DRAFT"], (0, 1));
    }

    #[test]
    fn drafts_counts_a_thread_by_its_messages_so_a_draft_deleted_before_is_not_taken_off_again() {
        let thread = labels(&["INBOX", "DRAFT", "TRASH"]);
        let draft = |of: &[Vec<String>], change| drafts(&thread, of, change);
        // A reply's draft deleted before, the conversation in the inbox: not in Drafts.
        let deleted = [labels(&["INBOX"]), labels(&["DRAFT", "TRASH"])];
        assert!(!in_drafts(&deleted, &["TRASH", "SPAM"]));
        assert_eq!(draft(&deleted, Change::Trash), 0);
        assert_eq!(draft(&deleted, Change::Spam), 0);
        assert!(
            !moves(&thread, &deleted, false, true, false, Change::Trash)
                .iter()
                .any(|(l, _, _)| l == "DRAFT")
        );
        // Marked not spam, it stays in Trash.
        let spam = [labels(&["SPAM"]), labels(&["DRAFT", "TRASH", "SPAM"])];
        assert_eq!(draft(&spam, Change::NotSpam), 0);
        // A draft not deleted goes with its conversation, and comes back with it.
        let live = [labels(&["INBOX"]), labels(&["DRAFT"])];
        assert_eq!(draft(&live, Change::Trash), -1);
        assert_eq!(draft(&live, Change::Spam), -1);
        let binned = [labels(&["TRASH"]), labels(&["DRAFT", "TRASH"])];
        assert_eq!(draft(&binned, Change::Untrash), 1);
        let spammed = [labels(&["SPAM"]), labels(&["DRAFT", "SPAM"])];
        assert_eq!(draft(&spammed, Change::NotSpam), 1);
        // Restored from Trash, a draft still in Spam stays out of Drafts.
        let both = [labels(&["TRASH"]), labels(&["DRAFT", "SPAM"])];
        assert_eq!(draft(&both, Change::Untrash), 0);
        // Nothing else moves Drafts.
        for change in [Change::Archive, Change::MarkRead, Change::Star] {
            assert_eq!(draft(&live, change), 0);
        }
        // Without its messages' labels, the thread's decide, as before.
        assert_eq!(drafts(&thread, &[], Change::Trash), -1);
        assert_eq!(drafts(&thread, &[], Change::Untrash), 1);
    }

    #[test]
    fn spam_counts_its_unread_threads_in_and_out() {
        let inbox = labels(&["INBOX", "UNREAD", "Label_7"]);
        let spam = labels(&["SPAM", "UNREAD"]);
        let has = |moves: &[(String, i32, i32)], want: (&str, i32)| {
            moves.iter().any(|(l, u, _)| l == want.0 && *u == want.1)
        };
        // Marked spam from the inbox: out of the inbox and its labels, into Spam.
        let out = moves(&inbox, &[], true, true, false, Change::Spam);
        assert!(has(&out, ("INBOX", -1)) && has(&out, ("Label_7", -1)));
        assert!(has(&out, ("SPAM", 1)));
        // A read one moves nothing in Spam.
        assert!(!has(
            &moves(&inbox, &[], false, true, false, Change::Spam),
            ("SPAM", 1)
        ));
        // Not spam, deleted or archived from there, read or unread there.
        for change in [
            Change::NotSpam,
            Change::Trash,
            Change::Archive,
            Change::MarkRead,
        ] {
            assert_eq!(
                moves(&spam, &[], true, false, false, change),
                [("SPAM".to_string(), -1, 0)]
            );
        }
        assert_eq!(
            moves(&spam, &[], false, false, false, Change::MarkUnread),
            [("SPAM".to_string(), 1, 0)]
        );
        // Starring there changes no count.
        assert!(moves(&spam, &[], true, false, false, Change::Star).is_empty());
    }

    #[test]
    fn an_unread_inbox_thread_leaving_takes_the_inbox_and_its_tab_down() {
        let ids = labels(&["INBOX", "UNREAD", "CATEGORY_UPDATES", "Label_7"]);
        // On Gmail an archived thread keeps its label, still unread there.
        let out = moves(&ids, &[], true, true, false, Change::Archive);
        assert_eq!(
            out,
            vec![
                ("INBOX".to_string(), -1, 0),
                ("CATEGORY_UPDATES".to_string(), -1, 0),
            ]
        );
        // Undo is the same, the other way.
        let back = moves(&ids, &[], true, true, false, Change::Unarchive);
        assert!(
            back.iter()
                .zip(&out)
                .all(|(b, o)| b.0 == o.0 && b.1 == -o.1)
        );
        // Read already: no unread count moves.
        assert!(moves(&ids, &[], false, true, false, Change::Archive).is_empty());
        // Deleted: out of the inbox, its tab and its label.
        assert_eq!(moves(&ids, &[], true, true, false, Change::Trash).len(), 3);
        // Marking read and unread.
        assert_eq!(
            moves(&ids, &[], true, true, false, Change::MarkRead).len(),
            3
        );
        assert!(moves(&ids, &[], false, true, false, Change::MarkRead).is_empty());
        assert_eq!(
            moves(&ids, &[], false, true, false, Change::MarkUnread)[0].1,
            1
        );
        // Starring changes no count.
        assert!(moves(&ids, &[], true, true, false, Change::Star).is_empty());
    }

    #[test]
    fn a_label_counts_its_unread_wherever_they_are_on_every_kind_of_account() {
        let ids = labels(&["Receipts", "SENT"]);
        for folders in [false, true] {
            // Read or unread out of the inbox: the label's count moves, Sent has none.
            assert_eq!(
                moves(&ids, &[], true, false, folders, Change::MarkRead),
                [("Receipts".to_string(), -1, 0)]
            );
            assert_eq!(
                moves(&ids, &[], false, false, folders, Change::MarkUnread)[0].1,
                1
            );
            assert!(moves(&ids, &[], false, false, folders, Change::MarkRead).is_empty());
            // Deleted, and back from Trash.
            assert_eq!(
                moves(&ids, &[], true, false, folders, Change::Trash)[0].1,
                -1
            );
            let binned = labels(&["Receipts", "TRASH"]);
            assert_eq!(
                moves(&binned, &[], true, false, folders, Change::Untrash)[0].1,
                1
            );
        }
        // Archived: Gmail keeps the label; one-folder servers move it out of the folder.
        assert!(moves(&ids, &[], true, false, false, Change::Archive).is_empty());
        assert_eq!(
            moves(&ids, &[], true, false, true, Change::Archive)[0].1,
            -1
        );
        // In the inbox, the inbox and its folders move once each.
        let inbox = labels(&["INBOX", "Receipts"]);
        assert_eq!(
            moves(&inbox, &[], true, true, true, Change::MarkRead).len(),
            2
        );
        assert_eq!(
            moves(&inbox, &[], true, true, false, Change::MarkRead).len(),
            2
        );
    }

    #[test]
    fn a_shared_mailboxs_folder_counts_its_unread_but_never_the_badge() {
        let shared = labels(&["SHARED", "S1"]);
        // Its folder's count moves as a folder's does; the mark has none.
        assert_eq!(
            moves(&shared, &[], true, false, true, Change::MarkRead),
            [("S1".to_string(), -1, 0)]
        );
        assert_eq!(
            moves(&shared, &[], true, false, true, Change::Archive),
            [("S1".to_string(), -1, 0)]
        );
        // The badge never counts it.
        for change in [Change::MarkRead, Change::MarkUnread, Change::Untrash] {
            assert_eq!(elsewhere(&shared, true, false, true, change), 0);
            assert_eq!(elsewhere(&shared, false, false, true, change), 0);
        }
    }

    #[test]
    fn the_unread_in_the_users_own_labels_and_out_of_the_inbox_move_at_once() {
        let work = labels(&["Label_1", "UNREAD"]);
        let delta = |labels: &[String], unread, inbox, folders, change| {
            elsewhere(labels, unread, inbox, folders, change)
        };
        // Read and unread where it is counted.
        assert_eq!(delta(&work, true, false, false, Change::MarkRead), -1);
        assert_eq!(delta(&work, false, false, false, Change::MarkUnread), 1);
        // Already read, or in the inbox (counted there): nothing.
        assert_eq!(delta(&work, false, false, false, Change::MarkRead), 0);
        assert_eq!(delta(&work, true, true, false, Change::MarkRead), 0);
        // Gmail: archiving an unread labelled inbox thread leaves it in its label, counted
        // now; on one-folder servers it goes to Archive, not counted.
        assert_eq!(delta(&work, true, true, false, Change::Archive), 1);
        assert_eq!(delta(&work, true, true, true, Change::Archive), 0);
        assert_eq!(delta(&work, true, false, true, Change::Archive), -1);
        // Moved to the inbox, Trash or Spam: no longer counted; back from Trash: again.
        assert_eq!(delta(&work, true, false, false, Change::Unarchive), -1);
        assert_eq!(delta(&work, true, false, false, Change::Trash), -1);
        assert_eq!(delta(&work, true, false, false, Change::Spam), -1);
        let binned = labels(&["Label_1", "TRASH"]);
        assert_eq!(delta(&binned, true, false, false, Change::Untrash), 1);
        // Stars change nothing; nor does anything to a thread with none of the user's labels.
        assert_eq!(delta(&work, true, false, false, Change::Star), 0);
        let system = labels(&["CATEGORY_UPDATES", "IMPORTANT", "STARRED"]);
        assert_eq!(delta(&system, true, false, false, Change::MarkRead), 0);
        assert_eq!(delta(&system, false, false, false, Change::MarkUnread), 0);
    }

    #[test]
    fn every_accounts_counts_are_merged_so_a_label_not_answered_keeps_its_count() {
        let mut counts = Counts::from([
            ("DRAFT".to_string(), (0, 1)),
            ("Label_1".to_string(), (3, 0)),
        ]);
        let mut others = HashMap::from([(
            "b".to_string(),
            Counts::from([
                ("DRAFT".to_string(), (0, 5)),
                ("Label_9".to_string(), (1, 0)),
            ]),
        )]);
        // The shown account's stale Drafts count corrected; its label's count stays.
        let found = Counts::from([("DRAFT".to_string(), (0, 0))]);
        keep("a", "a", found, &mut counts, &mut others);
        assert_eq!(counts["DRAFT"], (0, 0));
        assert_eq!(counts["Label_1"], (3, 0));
        // Another account's too: its label, not in this answer, keeps its count.
        let found = Counts::from([("DRAFT".to_string(), (0, 2))]);
        keep("a", "b", found, &mut counts, &mut others);
        assert_eq!(others["b"]["DRAFT"], (0, 2));
        assert_eq!(others["b"]["Label_9"], (1, 0));
        assert_eq!(counts.len(), 2);
        // An account not counted before gets what was found.
        let found = Counts::from([("Label_2".to_string(), (4, 0))]);
        keep("a", "c", found, &mut counts, &mut others);
        assert_eq!(others["c"]["Label_2"], (4, 0));
        // A failed answer changes nothing.
        keep("a", "a", Counts::new(), &mut counts, &mut others);
        keep("a", "b", Counts::new(), &mut counts, &mut others);
        assert_eq!(counts["DRAFT"], (0, 0));
        assert_eq!(others["b"]["DRAFT"], (0, 2));
    }

    #[test]
    fn kept_counts_fill_in_only_what_this_session_has_not_found() {
        let kept = Kept {
            counts: Counts::from([
                ("INBOX".to_string(), (4, 0)),
                ("Label_1".to_string(), (2, 0)),
            ]),
            inbox: Some(4),
            elsewhere: Some(7),
        };
        // Through the store's JSON, as at the next launch.
        let kept: Kept = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        let mut counts = Counts::from([("Label_1".to_string(), (1, 0))]);
        let (mut inbox, mut elsewhere) = (None, Some(3));
        kept.clone()
            .restore(&mut counts, Some(&mut inbox), Some(&mut elsewhere));
        assert_eq!(counts["INBOX"], (4, 0));
        // Found this session: kept as it is.
        assert_eq!(counts["Label_1"], (1, 0));
        assert_eq!((inbox, elsewhere), (Some(4), Some(3)));
        // A record from before it kept anything reads as nothing known.
        let empty: Kept = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, Kept::default());
    }

    #[test]
    fn an_unknown_count_stays_unknown() {
        let mut counts = Counts::new();
        assert_eq!(shift(&mut counts, "DRAFT", 0, -1), (0, 0));
        assert!(counts.is_empty());
    }

    #[test]
    fn a_mailbox_listed_whole_is_counted_from_its_rows() {
        let rows = [
            row(true, &["INBOX", "Label_7"]),
            row(true, &["Label_7"]),
            row(false, &["INBOX", "Label_7"]),
        ];
        // Drafts: every row.
        assert_eq!(listed(&rows, true), 3);
        // The inbox and its tabs, or a label: the unread rows (a label's archived too).
        assert_eq!(listed(&rows, false), 2);
        let mut counts = Counts::from([("DRAFT".to_string(), (0, 2))]);
        assert!(set(&mut counts, "DRAFT", true, 0));
        assert!(!set(&mut counts, "DRAFT", true, 0));
        assert_eq!(counts["DRAFT"], (0, 0));
        assert!(set(&mut counts, "INBOX", false, 4));
        assert_eq!(counts["INBOX"], (4, 0));
    }

    #[test]
    fn a_thread_ends_on_a_draft_only_when_its_latest_message_never_went() {
        use crate::mail::Bin;
        let ends = |messages: &[&[&str]], listed_in: Option<Bin>| {
            let messages: Vec<Vec<String>> = messages.iter().map(|ids| labels(ids)).collect();
            latest_is_draft(&messages, listed_in)
        };
        assert!(ends(&[&["INBOX"], &["DRAFT"]], None));
        assert!(ends(&[&["INBOX"], &["SENT"], &["DRAFT", "Label_1"]], None));
        assert!(!ends(&[&["INBOX"], &["SENT"]], None), "sent");
        assert!(!ends(&[&["DRAFT"], &["INBOX"]], None), "answered since");
        assert!(
            !ends(&[&["INBOX"], &["DRAFT", "SENT"]], None),
            "sent, its draft left behind"
        );
        // A deleted draft is not what the row shows, but in Trash.
        let deleted: &[&[&str]] = &[&["INBOX"], &["DRAFT", "TRASH"]];
        assert!(!ends(deleted, None));
        assert!(ends(deleted, Some(Bin::Trash)));
        assert!(!ends(&[], None), "a row kept before it knew");
    }

    #[test]
    fn a_threads_drafts_count_answered_since_or_not_until_they_are_sent_or_deleted() {
        use crate::mail::Bin;
        let drafts = |messages: &[&[&str]], listed_in: Option<Bin>| {
            let messages: Vec<Vec<String>> = messages.iter().map(|ids| labels(ids)).collect();
            drafts_in(&messages, listed_in)
        };
        assert_eq!(drafts(&[&["INBOX"], &["DRAFT"]], None), 1);
        let answered: &[&[&str]] = &[&["INBOX"], &["DRAFT"], &["INBOX"]];
        assert_eq!(drafts(answered, None), 1, "answered since");
        assert_eq!(drafts(&[&["DRAFT"], &["DRAFT"]], None), 2);
        assert_eq!(drafts(&[&["INBOX"], &["SENT"]], None), 0, "sent");
        let left_behind: &[&[&str]] = &[&["INBOX"], &["DRAFT", "SENT"]];
        assert_eq!(drafts(left_behind, None), 0, "sent, its draft left behind");
        // A deleted draft is not in the conversation, but in Trash.
        let deleted: &[&[&str]] = &[&["DRAFT", "TRASH"], &["INBOX"]];
        assert_eq!(drafts(deleted, None), 0);
        assert_eq!(drafts(deleted, Some(Bin::Trash)), 1);
        assert_eq!(drafts(&[], None), 0, "a row kept before it knew");
    }
}

//! What the menu of a group's row does: the usual actions, on every conversation the row
//! stands for. Those that take them away ask first; one Undo brings the whole group back.

use super::grouped_list::SenderGroup;
use super::*;
use crate::quick_actions::{Plan, QuickAction};
use std::collections::HashSet;

/// A group's conversations as they were when its question opened: mail that comes while it
/// is open is not touched.
#[derive(Clone)]
pub(super) struct GroupAsk {
    pub mailbox: View,
    pub threads: Vec<ThreadKey>,
    pub starred: usize,
    /// There may be older ones (`SenderGroup::more`), which stay.
    pub more: bool,
}

impl GroupAsk {
    /// What the question says under its title.
    pub(super) fn said(&self) -> SharedString {
        let starred = (self.starred > 0).then(|| t!("list-group-ask-starred", n = self.starred));
        let older = self.more.then(|| t!("list-group-ask-older"));
        let lines: Vec<_> = starred.into_iter().chain(older).collect();
        lines.join(" ").into()
    }

    /// The same before they are deleted for good.
    pub(super) fn said_forever(&self) -> SharedString {
        let forever = t!("app-delete-forever-body");
        match self.said() {
            said if said.is_empty() => forever,
            said => format!("{said} {forever}").into(),
        }
    }
}

impl Nimbra {
    /// The group whose row stands for the conversation at `index`, if one does.
    pub(super) fn group_at(&self, index: usize) -> Option<SenderGroup> {
        let groups = self.sender_groups_in(&self.shown_rows());
        groups.iter().find(|g| g.rows.contains(&index)).cloned()
    }

    /// What the menu of a group's row offers for these conversations of its.
    pub(super) fn group_menu(&self, rows: &[usize]) -> Vec<RowAction> {
        let mails = || rows.iter().map(|&i| &self.mails[i]);
        let base = self.mailbox.base();
        let mut actions = Vec::new();
        if mails().any(|m| m.unread) {
            actions.push(RowAction::MarkRead);
        }
        if inbox_like(self.mailbox) || self.in_shared_inbox() {
            actions.push(RowAction::Done);
        }
        // Folders and labels are each account's own.
        let first = self.account_of(&self.mails[rows[0]]);
        if !matches!(base, View::Trash | View::Spam) && mails().all(|m| self.account_of(m) == first)
        {
            actions.push(RowAction::MoveTo);
        }
        actions.push(match base {
            View::Trash => RowAction::DeleteForever,
            _ => RowAction::Trash,
        });
        actions
    }

    /// Whether what is done now is for a group: only its menu acts on several rows without
    /// picking them.
    pub(super) fn acts_on_group(&self) -> bool {
        self.targets_for.as_ref().is_some_and(|rows| rows.len() > 1)
    }

    /// Whether what is done now is for several conversations, picked or a group's.
    pub(super) fn acts_on_many(&self) -> bool {
        self.picked.len() >= 2 || self.acts_on_group()
    }

    /// An action chosen in a group's menu, on those of its conversations still listed.
    pub(super) fn group_action(
        &mut self,
        action: RowAction,
        meant: &MeantFor,
        cx: &mut Context<Self>,
    ) {
        let rows = self.still_listed(&meant.threads);
        if rows.is_empty() {
            return self.list_changed(cx);
        }
        let ask = GroupAsk {
            mailbox: self.mailbox,
            threads: rows
                .iter()
                .map(|&i| self.thread_key(&self.mails[i]))
                .collect(),
            starred: rows.iter().filter(|&&i| self.mails[i].starred).count(),
            more: self.group_at(rows[0]).is_some_and(|group| group.more),
        };
        self.confirm = match action {
            RowAction::MarkRead => return self.read_group(rows, cx),
            RowAction::Done => Some(Ask::DoneGroup(ask)),
            RowAction::Trash => Some(Ask::TrashGroup(ask)),
            RowAction::DeleteForever => Some(Ask::DeleteGroupForever(GroupAsk {
                threads: self.delete_keys(&rows),
                ..ask
            })),
            // Move to opens beside the menu (`row_sub`).
            _ => return,
        };
        cx.notify();
    }

    /// Every account's copy of the conversations that a group's open question is about.
    pub(super) fn asked_of_group(&self) -> HashSet<ThreadKey> {
        let Some(Ask::DoneGroup(ask) | Ask::TrashGroup(ask) | Ask::DeleteGroupForever(ask)) =
            &self.confirm
        else {
            return HashSet::new();
        };
        let rows = ask.threads.iter();
        let rows: Vec<usize> = rows.filter_map(|(id, of)| self.row_of(id, of)).collect();
        self.delete_keys(&rows).into_iter().collect()
    }

    fn still_listed(&self, threads: &[ThreadKey]) -> Vec<usize> {
        let mut rows: Vec<usize> = threads
            .iter()
            .filter_map(|(key, account)| self.row_of(key, account))
            .filter(|&i| !self.done[i])
            .collect();
        rows.sort_unstable();
        rows
    }

    /// Marks the unread ones of `rows` read, as one action with one Undo.
    fn read_group(&mut self, rows: Vec<usize>, cx: &mut Context<Self>) {
        let read = Plan {
            unread: Some(false),
            ..Default::default()
        };
        let unread: Vec<usize> = rows.into_iter().filter(|&i| self.mails[i].unread).collect();
        if unread.is_empty() {
            return;
        }
        let action = QuickAction {
            name: t!("actions-menu-mark-read").to_string(),
            read: Some(true),
            ..Default::default()
        };
        let said = t!("quick-done", name = action.name.as_str(), n = unread.len());
        let plans = unread.iter().map(|&i| (i, read.clone())).collect();
        self.do_quick(&action, plans, &unread, said.clone(), cx);
        self.offer_undo(said, cx);
        cx.notify();
    }

    /// Yes, to a group's Done or Delete.
    pub(super) fn remove_group(
        &mut self,
        ask: GroupAsk,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) {
        let rows = self.still_listed(&ask.threads);
        if self.mailbox != ask.mailbox || rows.is_empty() {
            return self.list_changed(cx);
        }
        if let [row] = rows[..] {
            return self.remove_thread(row, change, cx);
        }
        self.targets_for = Some(rows);
        self.remove_picked(change, cx);
        self.targets_for = None;
    }

    /// Deletes for good those of the group that are still listed: one restored elsewhere
    /// while the question was open stays.
    pub(super) fn delete_group_forever(&mut self, ask: GroupAsk, cx: &mut Context<Self>) {
        let rows: Vec<usize> = (0..self.mails.len()).filter(|&i| !self.done[i]).collect();
        let listed: HashSet<ThreadKey> = self.delete_keys(&rows).into_iter().collect();
        let mut threads = ask.threads;
        threads.retain(|key| listed.contains(key));
        if self.mailbox != ask.mailbox || threads.is_empty() {
            return self.list_changed(cx);
        }
        self.delete_forever(threads, cx);
    }

    /// After a group's `rows` left the list: what is open and picked stays, unless it was
    /// one of them. Nothing is marked read, as nobody opened it.
    pub(super) fn group_removed(&mut self, rows: &[usize], cx: &mut Context<Self>) {
        if rows.contains(&self.selected) {
            self.select_first();
            self.load_selected(cx);
        }
    }

    /// After `rows` came back into the list: a group's do not open, nor do those that are
    /// not in the group open now. Whether none of them is to open.
    pub(super) fn group_came_back(&mut self, rows: &[usize]) -> bool {
        if self.open_group.is_some() {
            let shown = self.shown_rows();
            return !rows.iter().any(|i| shown.contains(i));
        }
        let groups = self.sender_groups_in(&self.shown_rows());
        let grouped: HashSet<usize> = groups.iter().flat_map(|g| g.rows.clone()).collect();
        let group = rows.len() > 1 && rows.iter().all(|i| grouped.contains(i));
        if group && rows.contains(&self.selected) {
            self.select_first();
        }
        group
    }
}

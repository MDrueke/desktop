//! What an account still has to do that signing out of it loses: messages not sent, changes
//! the server has not had, and messages to send later. Settings says so before it signs out
//! (`SettingsWindow::remove_dialog`).

use super::*;
use crate::outbox;
use nimbra_core::store::Store;

/// How many of each an account has waiting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Unsent {
    /// Messages not sent, or not known to be.
    pub messages: usize,
    /// Changes (Done, a star) the server has not had yet.
    pub changes: usize,
    /// Messages to send later: signed out, they stay in Drafts.
    pub scheduled: usize,
}

impl Unsent {
    /// What to say of each there is any of.
    pub fn lines(self) -> Vec<SharedString> {
        let mut lines = Vec::new();
        if self.messages > 0 {
            lines.push(t!("settings-sign-out-unsent", n = self.messages));
        }
        if self.changes > 0 {
            lines.push(t!("settings-sign-out-changes", n = self.changes));
        }
        if self.scheduled > 0 {
            lines.push(t!("settings-sign-out-scheduled", n = self.scheduled));
        }
        lines
    }

    /// The more of each: what is in memory is on disk too, when there is a store to keep it.
    fn or_more(self, other: Self) -> Self {
        Self {
            messages: self.messages.max(other.messages),
            changes: self.changes.max(other.changes),
            scheduled: self.scheduled.max(other.scheduled),
        }
    }

    /// What `store` keeps of its account's. Only the account shown has it all in memory.
    /// Blocking (disk).
    fn kept(store: &Store) -> Self {
        let record = |name: &String| store.load::<serde_json::Value>(name);
        // `sending::Job`'s records: not those done with, or discarded.
        let sending = store.names("sending-").into_iter().filter(|name| {
            record(name).is_some_and(|record| {
                !matches!(record["stage"].as_str(), None | Some("Over" | "Discarded"))
            })
        });
        let on_the_way = store.load::<Vec<serde_json::Value>>(outbox::ON_THE_WAY);
        // One it keeps for another account goes to that one (`hand_over`).
        let own = |item: &Scheduled| item.account.is_none();
        Self {
            messages: sending.count(),
            changes: outbox::load(store).changes.len() + on_the_way.map_or(0, |on| on.len()),
            scheduled: scheduled::list(store).into_iter().filter(own).count(),
        }
    }
}

impl Nimbra {
    /// What `account` has waiting, as far as memory knows, and the rest to run off the main
    /// thread: one turned off, or not shown, has it on disk alone.
    pub(super) fn unsent(&self, account: &str) -> (Unsent, impl FnOnce() -> Unsent + Send + use<>) {
        let own = |job: &&Arc<Job>| job.account == account;
        let shown = account == self.account_id;
        let known = Unsent {
            messages: self.queue.iter().chain(&self.stranded).filter(own).count(),
            changes: self.homeless.get(account).map_or(0, Vec::len)
                + if shown { self.outbox.changes.len() } else { 0 },
            scheduled: (self.waiting(true).iter())
                .filter(|w| w.account == account)
                .count(),
        };
        let (store, account, demo) = (self.store_of(account), account.to_string(), self.is_demo());
        let rest = move || {
            if demo {
                return known;
            }
            let open = || Store::open_quietly(&account).map(Arc::new).ok();
            let store = store.or_else(open);
            store.map_or(known, |store| known.or_more(Unsent::kept(&store)))
        };
        (known, rest)
    }
}

#[cfg(test)]
#[path = "unsent_tests.rs"]
mod tests;

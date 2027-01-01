//! The action queue: what an action on a selection (Done, a move, read, star) is up to
//! while the server catches up. The list changes at once; the server is told a batch at a
//! time (`start_steps`). The list header's pill says how far it is, offline or what could
//! not move, and opens Actions (`Menu::Queue`), where an action is cancelled, retried or
//! undone. Offline, what waits to go out is listed there by kind, for every account
//! (`Waiting`, `waiting_rows`).

use super::*;
use crate::outbox;

/// Why a change did not go out: its action was cancelled before its turn came. Its thread
/// is put back as it was, and nothing is said.
#[derive(Debug)]
pub(super) struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// What an action does to its threads, which names it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Kind {
    Change(mail::Change),
    /// Into a label or folder (by id, and its name): put on, then out of the inbox.
    Move {
        label: String,
        name: String,
    },
    /// A quick action (`quick_run.rs`), several changes at once under its own name.
    Quick {
        action: Box<crate::quick_actions::QuickAction>,
        /// What it did, as its Undo pill says it.
        said: String,
        /// It took threads out of the list.
        moves: bool,
        /// Those that went along with a message of their conversation, to be reminded of only
        /// (account and id): Retry does no more to them either.
        reminded: Vec<(String, String)>,
    },
}

/// How one of an action's changes to a thread ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Outcome {
    Through,
    /// Offline: in the offline queue, to go out once the connection is back.
    Kept,
    Cancelled,
    Failed,
}

/// One thread of an action: its changes still on their way, and the worst end of those
/// that came back.
#[derive(Debug, Default)]
struct Thread {
    pending: u32,
    end: Option<Outcome>,
    /// Out with the server now: its batch had its turn.
    sending: bool,
    /// Cancelled on its own (its ✕ in the action's threads) before its turn.
    cancelled: bool,
    /// Why the server said no to it.
    reason: Option<String>,
    /// Who it is from and its subject, as the action's threads list it.
    from: String,
    subject: String,
}

/// Where one thread of an action is, as its threads list it: those that need a look
/// first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ItemState {
    /// The server said no, and why.
    Failed(String),
    Sending,
    /// Not sent yet: its ✕ cancels it alone.
    Waiting,
    /// Stopped before it went out, and put back.
    Cancelled,
    Sent,
}

/// One thread of an action, as its threads list it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Item {
    pub(super) key: (String, String),
    pub(super) from: String,
    pub(super) subject: String,
    pub(super) state: ItemState,
}

/// Where an action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    /// In line behind another: nothing of it has gone out yet.
    Waiting,
    Running,
    /// Some of it waits in the offline queue (listed there, by kind).
    Kept,
    /// Some threads could not move: they are back where they were, until Retry.
    Failed,
    Finished,
    /// Cancelled before any of it went out.
    Cancelled,
}

/// An action on a selection, from the moment it is made until its threads have their
/// answers.
pub(super) struct Job {
    pub(super) id: u64,
    pub(super) kind: Kind,
    /// By account and thread id, in the order they were acted on.
    threads: Vec<((String, String), Thread)>,
    started: bool,
    pub(super) cancelled: bool,
    /// Why the server said no, the first time it did.
    reason: Option<String>,
    pub(super) ended: Option<std::time::Instant>,
    /// How many Undo groups there were before it: Undo takes it back while it is the last.
    undo_at: usize,
}

impl Job {
    pub(super) fn phase(&self) -> Phase {
        let ends = || self.threads.iter().filter_map(|(_, t)| t.end);
        if self.threads.iter().any(|(_, t)| t.pending > 0) {
            return if self.started {
                Phase::Running
            } else {
                Phase::Waiting
            };
        }
        if ends().any(|end| end == Outcome::Failed) {
            Phase::Failed
        } else if ends().any(|end| end == Outcome::Kept) {
            Phase::Kept
        } else if ends().all(|end| end == Outcome::Cancelled) {
            Phase::Cancelled
        } else {
            Phase::Finished
        }
    }

    pub(super) fn total(&self) -> usize {
        self.threads.len()
    }

    /// How many of its threads have their answer.
    pub(super) fn settled(&self) -> usize {
        self.threads.iter().filter(|(_, t)| t.pending == 0).count()
    }

    fn with(&self, outcome: Outcome) -> impl Iterator<Item = &(String, String)> {
        self.threads
            .iter()
            .filter(move |(_, t)| t.pending == 0 && t.end == Some(outcome))
            .map(|(key, _)| key)
    }

    pub(super) fn failed(&self) -> Vec<(String, String)> {
        self.with(Outcome::Failed).cloned().collect()
    }

    /// The threads that went through (or are kept to), for a finished action's count.
    pub(super) fn went(&self) -> usize {
        self.with(Outcome::Through).count() + self.with(Outcome::Kept).count()
    }

    pub(super) fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    /// Its threads, those that need a look first (could not move, on their way, waiting),
    /// then those that are over.
    pub(super) fn items(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .threads
            .iter()
            .map(|(key, t)| {
                let state = if t.pending > 0 {
                    if t.sending {
                        ItemState::Sending
                    } else if t.cancelled || self.cancelled {
                        ItemState::Cancelled
                    } else {
                        ItemState::Waiting
                    }
                } else {
                    match t.end {
                        Some(Outcome::Failed) => {
                            ItemState::Failed(t.reason.clone().unwrap_or_default())
                        }
                        Some(Outcome::Cancelled) => ItemState::Cancelled,
                        _ => ItemState::Sent,
                    }
                };
                Item {
                    key: key.clone(),
                    from: t.from.clone(),
                    subject: t.subject.clone(),
                    state,
                }
            })
            .collect();
        // Stable: in each state, in the order they were acted on.
        items.sort_by_key(|item| item.state.rank());
        items
    }

    /// Threads by where they are: through, waiting their turn, refused, cancelled.
    fn counts(&self) -> (usize, usize, usize, usize) {
        let (mut went, mut waiting, mut failed, mut cancelled) = (0, 0, 0, 0);
        for item in self.items() {
            match item.state {
                ItemState::Sent => went += 1,
                ItemState::Sending | ItemState::Waiting => waiting += 1,
                ItemState::Failed(_) => failed += 1,
                ItemState::Cancelled => cancelled += 1,
            }
        }
        (went, waiting, failed, cancelled)
    }
}

impl ItemState {
    fn rank(&self) -> u8 {
        match self {
            ItemState::Failed(_) => 0,
            ItemState::Sending => 1,
            ItemState::Waiting => 2,
            ItemState::Cancelled => 3,
            ItemState::Sent => 4,
        }
    }
}

/// The actions made since the app started, as long as they are worth showing: those on
/// their way or that could not finish, and the last few that did.
#[derive(Default)]
pub(super) struct Jobs {
    list: Vec<Job>,
    next: u64,
    /// The name the next action takes, set by what makes it when its changes alone don't
    /// say (a move archives its threads): taken by `begin`.
    pub(super) naming: Option<Kind>,
    /// The action whose threads Actions shows, in place of the list.
    pub(super) open: Option<u64>,
    /// An action just begun, for the Undo pill shown for the same command to follow
    /// (`Nimbra::begin_job`); cleared once that command is over.
    pub(super) fresh: Option<u64>,
    /// The actions cancelled, and the threads of one cancelled alone (by account and id): a
    /// cancelled action may have left the list before its last steps ask (`goes`).
    stopped: HashSet<(u64, Option<(String, String)>)>,
}

/// The most finished actions kept, and for how long.
const FINISHED_KEPT: usize = 3;
const FINISHED_FOR: std::time::Duration = std::time::Duration::from_secs(10 * 60);

impl Jobs {
    /// An action on `threads` (account and id; one each per change): `None` for a single
    /// thread, which needs no queue.
    pub(super) fn begin<'a>(
        &mut self,
        kind: Kind,
        threads: impl IntoIterator<Item = (&'a str, &'a str)>,
        undo_at: usize,
    ) -> Option<u64> {
        let mut counted: Vec<((String, String), Thread)> = Vec::new();
        let mut places: HashMap<(&str, &str), usize> = HashMap::new();
        for (account, id) in threads {
            let at = *places.entry((account, id)).or_insert(counted.len());
            match counted.get_mut(at) {
                Some((_, thread)) => thread.pending += 1,
                None => counted.push((
                    (account.to_string(), id.to_string()),
                    Thread {
                        pending: 1,
                        ..Thread::default()
                    },
                )),
            }
        }
        if counted.len() < 2 {
            return None;
        }
        self.next += 1;
        self.list.push(Job {
            id: self.next,
            kind,
            threads: counted,
            started: false,
            cancelled: false,
            reason: None,
            ended: None,
            undo_at,
        });
        Some(self.next)
    }

    /// The oldest action listed.
    pub(super) fn first(&self) -> Option<u64> {
        self.list.first().map(|job| job.id)
    }

    pub(super) fn get(&self, id: u64) -> Option<&Job> {
        self.list.iter().find(|job| job.id == id)
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut Job> {
        self.list.iter_mut().find(|job| job.id == id)
    }

    /// Who each of its threads is from and its subject (`describe` gives them by account
    /// and thread id), for its threads' list.
    pub(super) fn describe(
        &mut self,
        id: u64,
        describe: impl Fn(&str, &str) -> Option<(String, String)>,
    ) {
        if let Some(job) = self.get_mut(id) {
            for ((account, thread), t) in &mut job.threads {
                if let Some((from, subject)) = describe(account, thread) {
                    (t.from, t.subject) = (from, subject);
                }
            }
        }
    }

    /// A batch of it has its turn: for each of `threads`, whether to send it (not once the
    /// action, or that thread alone, is cancelled). Those sent are on their way now.
    pub(super) fn turn(&mut self, id: u64, threads: &[(&str, &str)]) -> Vec<bool> {
        let Some(job) = self.get_mut(id) else {
            return vec![true; threads.len()];
        };
        job.started = true;
        let cancelled = job.cancelled;
        threads
            .iter()
            .map(|(account, thread)| {
                let t = job
                    .threads
                    .iter_mut()
                    .find(|((a, i), _)| a == account && i == thread)
                    .map(|(_, t)| t);
                match t {
                    Some(t) => {
                        let send = !cancelled && !t.cancelled;
                        t.sending = send;
                        send
                    }
                    None => !cancelled,
                }
            })
            .collect()
    }

    /// Whether a thread of it still goes out: not once the action, or it alone, is cancelled.
    pub(super) fn goes(&self, id: u64, (account, thread): (&str, &str)) -> bool {
        let alone = Some((account.to_string(), thread.to_string()));
        !self.stopped.contains(&(id, None)) && !self.stopped.contains(&(id, alone))
    }

    /// Whether a thread of it was cancelled with changes still waiting: they end unsent.
    pub(super) fn ends_unsent(&self, id: u64, (account, thread): (&str, &str)) -> bool {
        self.get(id).is_some_and(|job| {
            (job.threads.iter())
                .find(|((a, i), _)| a == account && i == thread)
                .is_some_and(|(_, t)| t.pending > 0 && !t.sending && (job.cancelled || t.cancelled))
        })
    }

    /// The ✕ on a thread of an action that has not gone out: it is not sent when its turn
    /// comes, and is put back then. Whether it was still waiting.
    pub(super) fn cancel_thread(&mut self, id: u64, (account, thread): (&str, &str)) -> bool {
        let Some(job) = self.get_mut(id) else {
            return false;
        };
        match job
            .threads
            .iter_mut()
            .find(|((a, i), _)| a == account && i == thread)
        {
            Some((_, t)) if t.pending > 0 && !t.sending && !t.cancelled => {
                t.cancelled = true;
                let key = (account.to_string(), thread.to_string());
                self.stopped.insert((id, Some(key)));
                true
            }
            _ => false,
        }
    }

    /// One of its changes to a thread came back. Whether it is the first of the action's
    /// to fail, which is said (the rest are counted, not said).
    pub(super) fn ended(
        &mut self,
        id: u64,
        (account, thread): (&str, &str),
        outcome: Outcome,
        reason: Option<String>,
    ) -> bool {
        let Some(job) = self.get_mut(id) else {
            return false;
        };
        let first_failure = outcome == Outcome::Failed && job.reason.is_none();
        if let Some((_, t)) = job
            .threads
            .iter_mut()
            .find(|((a, i), _)| a == account && i == thread)
        {
            t.pending = t.pending.saturating_sub(1);
            t.end = t.end.max(Some(outcome));
            t.sending &= t.pending > 0;
            if outcome == Outcome::Failed && t.reason.is_none() {
                t.reason = reason.clone();
            }
        }
        if first_failure {
            job.reason = reason;
        }
        if job.threads.iter().all(|(_, t)| t.pending == 0) {
            job.ended = Some(std::time::Instant::now());
        }
        self.prune();
        first_failure
    }

    /// Stops what of it has not gone out yet. Whether there was anything to stop.
    pub(super) fn cancel(&mut self, id: u64) -> bool {
        match self.get_mut(id) {
            Some(job) if matches!(job.phase(), Phase::Waiting | Phase::Running) => {
                job.cancelled = true;
                self.stopped.insert((id, None));
                true
            }
            _ => false,
        }
    }

    pub(super) fn forget(&mut self, id: u64) {
        self.list.retain(|job| job.id != id);
    }

    /// `account` was signed out or turned off: none of its threads is listed any more. One
    /// still on its way only loses its name, as its answer (or cancel) is yet to come.
    pub(super) fn forget_account(&mut self, account: &str) {
        for job in &mut self.list {
            job.threads.retain_mut(|((of, _), thread)| {
                if of == account {
                    thread.from.clear();
                    thread.subject.clear();
                }
                of != account || thread.pending > 0
            });
        }
        self.list.retain(|job| !job.threads.is_empty());
    }

    /// Those on their way or waiting their turn.
    pub(super) fn active(&self) -> impl Iterator<Item = &Job> {
        self.list
            .iter()
            .filter(|job| matches!(job.phase(), Phase::Waiting | Phase::Running))
    }

    /// Those with threads that could not move.
    pub(super) fn failing(&self) -> impl Iterator<Item = &Job> {
        self.list.iter().filter(|job| job.phase() == Phase::Failed)
    }

    /// The last that finished first.
    pub(super) fn finished(&self) -> impl Iterator<Item = &Job> {
        self.list
            .iter()
            .rev()
            .filter(|job| job.phase() == Phase::Finished)
    }

    /// The latest action, if it is still the last Undo group: Undo takes it back.
    pub(super) fn undoable(&self, groups: usize) -> Option<u64> {
        let last = self.list.last()?;
        let removes = match &last.kind {
            Kind::Change(change) => removes(*change),
            Kind::Move { .. } => true,
            Kind::Quick { moves, .. } => *moves,
        };
        // While it runs too: Undo waits for its changes, then takes them back.
        let phase = last.phase();
        let over_or_going = matches!(phase, Phase::Finished | Phase::Running | Phase::Waiting);
        (removes && over_or_going && !last.cancelled && groups == last.undo_at + 1)
            .then_some(last.id)
    }

    /// The one in line before `id`, which it starts after.
    pub(super) fn before(&self, id: u64) -> Option<&Job> {
        self.active().take_while(|job| job.id != id).last()
    }

    /// Finished ones go after a while, and past the last few; cancelled ones at once.
    fn prune(&mut self) {
        let mut kept = 0;
        for index in (0..self.list.len()).rev() {
            let job = &self.list[index];
            let gone = match job.phase() {
                Phase::Cancelled => true,
                Phase::Finished => {
                    kept += 1;
                    kept > FINISHED_KEPT || job.ended.is_some_and(|at| at.elapsed() > FINISHED_FOR)
                }
                _ => false,
            };
            if gone {
                self.list.remove(index);
            }
        }
    }
}

impl Jobs {
    /// NIMBRA_SCREEN=queue and queue-offline: the design's queue (screenshots). Offline,
    /// only the move is on its way; the rest waits in the offline queue (`sample_waiting`).
    pub(super) fn sample(offline: bool) -> Jobs {
        let mut jobs = Jobs::default();
        let mut add = |kind: Kind, total: usize, through: usize, failed: usize, started: bool| {
            let ids: Vec<String> = (0..total)
                .map(|n| format!("sample-{}-{n}", jobs.next))
                .collect();
            let id = jobs
                .begin(kind, ids.iter().map(|id| ("", id.as_str())), 0)
                .expect("a sample of many");
            jobs.describe(id, |_, thread| {
                let n: usize = thread.rsplit('-').next()?.parse().ok()?;
                let (from, subject) = SAMPLE_THREADS[n % SAMPLE_THREADS.len()];
                Some((from.to_string(), subject.to_string()))
            });
            if started {
                // The next few are on their way.
                let next: Vec<(&str, &str)> = ids
                    .iter()
                    .skip(through + failed)
                    .take(2)
                    .map(|id| ("", id.as_str()))
                    .collect();
                jobs.turn(id, &next);
            }
            let reasons = ["Already deleted", "Server timed out"];
            for (n, thread) in ids.iter().enumerate().take(through + failed) {
                let (outcome, reason) = if n < through {
                    (Outcome::Through, None)
                } else {
                    (Outcome::Failed, Some(reasons[n % 2].to_string()))
                };
                jobs.ended(id, ("", thread), outcome, reason);
            }
        };
        let receipts = Kind::Move {
            label: "receipts".into(),
            name: "Receipts".into(),
        };
        add(receipts, 600, 412, 0, true);
        if !offline {
            add(Kind::Change(mail::Change::MarkRead), 300, 0, 0, false);
            let projects = Kind::Move {
                label: "projects".into(),
                name: "Projects".into(),
            };
            add(projects, 120, 117, 3, true);
            add(Kind::Change(mail::Change::Archive), 580, 580, 0, true);
        }
        // One of the move's threads cancelled on its own.
        if let Some(job) = jobs.list.first() {
            let (id, (account, thread)) = (job.id, job.threads[598].0.clone());
            jobs.cancel_thread(id, (&account, &thread));
        }
        jobs
    }

    /// NIMBRA_SCREEN=queue: the first action in line moves on by `step` threads, as the
    /// server would answer them (cancelled ones end cancelled). Whether any is still on
    /// its way.
    pub(super) fn sample_tick(&mut self, step: usize) -> bool {
        let Some(job) = self
            .list
            .iter_mut()
            .find(|job| matches!(job.phase(), Phase::Waiting | Phase::Running))
        else {
            return false;
        };
        job.started = true;
        let cancelled = job.cancelled;
        for (_, thread) in job
            .threads
            .iter_mut()
            .filter(|(_, t)| t.pending > 0)
            .take(step)
        {
            let outcome = if cancelled || thread.cancelled {
                Outcome::Cancelled
            } else {
                Outcome::Through
            };
            thread.pending = 0;
            thread.sending = false;
            thread.end = thread.end.max(Some(outcome));
        }
        // The next few are on their way.
        for (_, thread) in job
            .threads
            .iter_mut()
            .filter(|(_, t)| t.pending > 0 && !t.cancelled)
            .take(2)
        {
            thread.sending = !cancelled;
        }
        if job.threads.iter().all(|(_, t)| t.pending == 0) {
            job.ended = Some(std::time::Instant::now());
        }
        self.prune();
        true
    }

    /// NIMBRA_SCREEN=queue-offline: what waits in the offline queue.
    pub(super) fn sample_waiting() -> Vec<(String, outbox::Action)> {
        (0..300)
            .map(|n| (format!("waiting-{n}"), mail::Change::MarkRead.into()))
            .collect()
    }
}

/// NIMBRA_SCREEN=queue: who the sample threads are from, and their subjects.
const SAMPLE_THREADS: [(&str, &str); 12] = [
    ("Spotify", "Premium receipt for November"),
    ("Uber", "Your Tuesday evening trip"),
    ("Figma", "Invoice for December"),
    ("Notion", "Your Plus plan receipt"),
    ("Vercel", "Receipt #4471"),
    ("Apple", "Your receipt from Apple"),
    ("Airbnb", "Payment confirmed, Lisbon"),
    ("Stripe", "Your receipt from Stripe #2210"),
    ("GitHub", "Payment receipt for Copilot"),
    ("Bolt", "Your ride on Friday"),
    ("Wolt", "Order from Time Out Market"),
    ("Linear", "Receipt for Linear Standard"),
];

/// Whether a change takes its threads out of the list (Undo puts them back).
fn removes(change: mail::Change) -> bool {
    use mail::Change::*;
    matches!(
        change,
        Archive | Unarchive | Trash | Untrash | Spam | NotSpam
    )
}

/// What the pill says.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Pill {
    /// Actions on their way: the one's name (when there is one), how many there are, and
    /// their threads answered of all.
    Running {
        title: Option<String>,
        actions: usize,
        done: usize,
        total: usize,
    },
    /// Offline, with what the pill says (`offline_label`).
    Offline(String),
    /// The same, but not offline as far as is known: a server slow to answer, or a try not
    /// made yet.
    Waiting(String),
    /// Threads that could not move, until they are retried.
    Failed { threads: usize, moves: bool },
}

impl Pill {
    pub(super) fn of(jobs: &Jobs, waiting: Option<Pill>) -> Option<Pill> {
        if waiting.is_some() {
            return waiting;
        }
        let active: Vec<&Job> = jobs.active().collect();
        if !active.is_empty() {
            return Some(Pill::Running {
                title: (active.len() == 1).then(|| title(&active[0].kind)),
                actions: active.len(),
                done: active.iter().map(|job| job.settled()).sum(),
                total: active.iter().map(|job| job.total()).sum(),
            });
        }
        let failing: Vec<&Job> = jobs.failing().collect();
        let threads: usize = failing.iter().map(|job| job.failed().len()).sum();
        (threads > 0).then(|| Pill::Failed {
            threads,
            moves: failing.iter().all(|job| moves(&job.kind)),
        })
    }

    pub(super) fn label(&self) -> String {
        match self {
            Pill::Running {
                title: Some(title),
                done,
                total,
                ..
            } => t!(
                "queue-pill-one",
                title = title.clone(),
                done = *done,
                total = *total
            ),
            Pill::Running {
                actions,
                done,
                total,
                ..
            } => t!(
                "queue-pill-several",
                n = *actions,
                done = *done,
                total = *total
            ),
            Pill::Offline(label) | Pill::Waiting(label) => label.clone().into(),
            Pill::Failed { threads, moves } => failed_line(*threads, *moves),
        }
        .to_string()
    }

    /// How far it is, 0 to 1 (the ring).
    pub(super) fn progress(&self) -> f32 {
        match self {
            Pill::Running { done, total, .. } if *total > 0 => *done as f32 / *total as f32,
            _ => 0.,
        }
    }
}

/// Whether an action takes its threads somewhere ("couldn't move"), rather than changing
/// them where they are ("couldn't be changed").
fn moves(kind: &Kind) -> bool {
    match kind {
        Kind::Change(change) => removes(*change),
        Kind::Move { .. } => true,
        Kind::Quick { moves, .. } => *moves,
    }
}

fn failed_line(threads: usize, moves: bool) -> SharedString {
    if moves {
        t!("queue-failed-move", n = threads)
    } else {
        t!("queue-failed-change", n = threads)
    }
}

/// An action's name, as its menu item says it.
pub(super) fn title(kind: &Kind) -> String {
    use mail::Change::*;
    match kind {
        Kind::Change(change) => match change {
            Archive => t!("actions-menu-mark-done"),
            Unarchive | NotSpam | Untrash => t!("actions-menu-move-to-inbox"),
            Trash => t!("actions-menu-move-to-trash"),
            Spam => t!("actions-menu-report-spam"),
            MarkRead => t!("actions-menu-mark-read"),
            MarkUnread => t!("actions-menu-mark-unread"),
            Star => t!("actions-menu-star"),
            Unstar => t!("actions-menu-unstar"),
        },
        Kind::Move { name, .. } => t!("queue-move-to", name = name.clone()),
        Kind::Quick { action, .. } => action.name.clone().into(),
    }
    .to_string()
}

/// An action's icon, as the toolbar draws it.
pub(super) fn kind_icon(kind: &Kind) -> &'static str {
    use mail::Change::*;
    match kind {
        Kind::Change(change) => match change {
            Archive => "done",
            Unarchive | NotSpam | Untrash => "inbox",
            Trash => "trash",
            Spam => "ban",
            MarkRead => "mail-open",
            MarkUnread => "mail-dot",
            Star => crate::flags::icon("star"),
            Unstar => crate::flags::icon("star-minus"),
        },
        Kind::Move { .. } => "folder-input",
        Kind::Quick { .. } => "zap",
    }
}

/// The name and icon of a kind of change waiting offline, as an action's.
fn waiting_kind(
    action: &outbox::Action,
    folders: bool,
    name: impl Fn(&str) -> String,
) -> Option<(String, &'static str)> {
    match action {
        outbox::Action::Change(change) => {
            let kind = Kind::Change(*change);
            Some((title(&kind), kind_icon(&kind)))
        }
        outbox::Action::Relabel { add, remove } => Some(match add.first() {
            Some(label) if label == "INBOX" => {
                let kind = Kind::Change(mail::Change::Unarchive);
                (title(&kind), kind_icon(&kind))
            }
            Some(label) if folders || !remove.is_empty() => (
                t!("queue-move-to", name = name(label)).to_string(),
                "folder-input",
            ),
            Some(label) => (t!("queue-label", name = name(label)).to_string(), "tag"),
            None => (
                t!(
                    "queue-unlabel",
                    name = remove.first().map_or_else(String::new, |l| name(l))
                )
                .to_string(),
                "tag",
            ),
        }),
        // Not put back from here: Delete forever and Empty wait as they are.
        outbox::Action::Delete | outbox::Action::Empty(_) => None,
    }
}

/// An account's offline queue as Actions lists it (`Waiting::of`): kept for each account
/// not shown (`Nimbra::away_queue`), read again from its store after each change to it, so
/// it never drifts from what will go out.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Waiting {
    /// How many changes wait, as the Offline pill counts them.
    pub(super) changes: usize,
    /// Each kind of change waiting, the latest first, with how many threads it is for.
    pub(super) kinds: Vec<(outbox::Action, usize)>,
}

/// The changes of an offline queue that still change something: one and its Undo, both
/// waiting, come to nothing. For what is shown only; the queue itself sends them all.
pub(super) fn still_waiting(
    waiting: &[(String, outbox::Action)],
) -> Vec<&(String, outbox::Action)> {
    let undoes = |a: &outbox::Action, b: &outbox::Action| match (a, b) {
        (outbox::Action::Change(a), outbox::Action::Change(b)) => {
            super::kept::opposite(*a) == Some(*b)
        }
        (
            outbox::Action::Relabel { add, remove },
            outbox::Action::Relabel {
                add: added,
                remove: removed,
            },
        ) => add == removed && remove == added,
        _ => false,
    };
    // Where each thread's changes left so far are.
    let mut left: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut stays = vec![true; waiting.len()];
    for (at, (id, action)) in waiting.iter().enumerate() {
        let of = left.entry(id).or_default();
        match of
            .iter()
            .rposition(|before| undoes(&waiting[*before].1, action))
        {
            Some(undone) => {
                stays[of.remove(undone)] = false;
                stays[at] = false;
            }
            None => of.push(at),
        }
    }
    let kept = waiting.iter().zip(stays);
    kept.filter(|(_, stays)| *stays)
        .map(|(change, _)| change)
        .collect()
}

impl Waiting {
    pub(super) fn of(waiting: &[(String, outbox::Action)]) -> Waiting {
        let waiting = still_waiting(waiting);
        let mut kinds: Vec<(&outbox::Action, Vec<&str>)> = Vec::new();
        for (id, action) in waiting.iter().rev() {
            match kinds.iter_mut().find(|(kind, _)| *kind == action) {
                Some((_, ids)) if ids.contains(&id.as_str()) => {}
                Some((_, ids)) => ids.push(id),
                None => kinds.push((action, vec![id])),
            }
        }
        Waiting {
            changes: waiting.len(),
            kinds: kinds
                .into_iter()
                .map(|(action, ids)| (action.clone(), ids.len()))
                .collect(),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.changes == 0
    }
}

/// Actions' rows for what waits in `account`'s offline queue: one for each kind of change,
/// as the Offline pill's tooltip listed them. `folders` and `name`: its labels; `whose`:
/// the account's address, said under each when more than one account has something waiting;
/// `catching_up`: it is being sent now, so nothing is taken out of it.
pub(super) fn waiting_rows(
    account: &str,
    waiting: &Waiting,
    folders: bool,
    name: impl Fn(&str) -> String,
    whose: Option<&str>,
    catching_up: bool,
) -> Vec<Row> {
    // Actions' header says they wait to go online, so a row needs no line of its own.
    let line = whose.map_or(Line::None, |whose| Line::Note(whose.to_string()));
    waiting
        .kinds
        .iter()
        .filter_map(|(action, threads)| {
            let (title, icon) = waiting_kind(action, folders, &name)?;
            Some(Row {
                icon,
                alert: false,
                title,
                count: t!("queue-count", done = 0, total = *threads).to_string(),
                line: line.clone(),
                press: (!catching_up)
                    .then(|| Press::CancelWaiting(account.to_string(), action.clone())),
                job: None,
            })
        })
        .collect()
}

/// The messages waiting to be sent, in one row. `cancel`: some can still be called back.
fn waiting_mail_row(messages: usize, cancel: bool, whose: Option<&str>) -> Option<Row> {
    (messages > 0).then(|| Row {
        icon: "send",
        alert: false,
        title: t!("compose-send").to_string(),
        count: t!("queue-count", done = 0, total = messages).to_string(),
        line: whose.map_or(Line::None, |whose| Line::Note(whose.to_string())),
        press: cancel.then_some(Press::CancelMail),
        job: None,
    })
}

/// The drafts that wait to be saved, in one row: they are saved by themselves once online,
/// so there is nothing to press.
fn waiting_drafts_row(drafts: usize, whose: Option<&str>) -> Option<Row> {
    (drafts > 0).then(|| Row {
        icon: "draft",
        alert: false,
        title: t!("compose-save-draft").to_string(),
        count: t!("queue-count", done = 0, total = drafts).to_string(),
        line: whose.map_or(Line::None, |whose| Line::Note(whose.to_string())),
        press: None,
        job: None,
    })
}

/// What a row's second line is.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Line {
    /// Only the title: it waits to go online, as Actions' header says.
    None,
    Progress(f32),
    Note(String),
    Alert(String),
}

/// What a row's button does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Press {
    Cancel(u64),
    Retry(u64),
    Undo,
    /// Takes a kind of change out of an account's offline queue, and puts its threads back.
    CancelWaiting(String, outbox::Action),
    /// Calls back the shown account's messages waiting to be sent: they go to Drafts.
    CancelMail,
    CancelAll,
    /// Shows an action's threads in place of the list.
    Open(u64),
    /// Back from an action's threads to the list.
    Back,
    /// The ✕ on one thread of an action, still waiting its turn.
    CancelThread(u64, (String, String)),
}

/// One row of Actions.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) icon: &'static str,
    pub(super) alert: bool,
    pub(super) title: String,
    pub(super) count: String,
    pub(super) line: Line,
    pub(super) press: Option<Press>,
    /// The action it is, whose threads it opens (offline rows have none).
    pub(super) job: Option<u64>,
}

/// An action's threads, shown in Actions in place of the list (the row's chevron).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Detail {
    pub(super) id: u64,
    pub(super) title: String,
    /// Cancel while it is on its way, Retry once some could not move.
    pub(super) press: Option<Press>,
    pub(super) progress: f32,
    /// Where its threads are ("412 moved", "182 waiting", …); true for those refused.
    pub(super) summary: Vec<(String, bool)>,
    pub(super) count: String,
    pub(super) items: Vec<Item>,
    /// What Cancel and Undo do, under the threads.
    pub(super) footer: String,
    pub(super) undo: bool,
}

/// What Actions lists: what is on its way and what could not move, what waits offline,
/// and, under a line, the last that finished.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Rows {
    pub(super) now: Vec<Row>,
    pub(super) done: Vec<Row>,
    /// Offline: the header says why these wait (`why`).
    pub(super) offline: bool,
    /// What these wait for; empty when it is not known.
    pub(super) why: SharedString,
    /// An action's threads, shown in place of the rest.
    pub(super) detail: Option<Detail>,
}

impl Rows {
    /// `offline`: the shown account is; `waiting`: the rows of what waits offline, every
    /// account's (`waiting_rows`); `groups`: how many Undo groups there are.
    pub(super) fn of(jobs: &Jobs, offline: bool, waiting: Vec<Row>, groups: usize) -> Rows {
        let count =
            |done: usize, total: usize| t!("queue-count", done = done, total = total).to_string();
        let mut now: Vec<Row> = Vec::new();
        for job in jobs.active() {
            let (done, total) = (job.settled(), job.total());
            let line = match (job.phase(), jobs.before(job.id)) {
                (Phase::Waiting, Some(before)) => {
                    Line::Note(t!("queue-starts-after", name = title(&before.kind)).to_string())
                }
                (Phase::Waiting, None) if offline => Line::None,
                _ => Line::Progress(if total == 0 {
                    0.
                } else {
                    done as f32 / total as f32
                }),
            };
            now.push(Row {
                icon: kind_icon(&job.kind),
                alert: false,
                title: title(&job.kind),
                count: count(done, total),
                line,
                press: Some(Press::Cancel(job.id)),
                job: Some(job.id),
            });
        }
        for job in jobs.failing() {
            let failed = job.failed().len();
            now.push(Row {
                icon: "alert",
                alert: true,
                title: title(&job.kind),
                count: count(job.went(), job.total()),
                line: Line::Alert(match job.reason() {
                    Some(reason) => format!("{} · {reason}", failed_line(failed, moves(&job.kind))),
                    None => failed_line(failed, moves(&job.kind)).to_string(),
                }),
                press: Some(Press::Retry(job.id)),
                job: Some(job.id),
            });
        }
        let offline = offline || !waiting.is_empty();
        now.extend(waiting);
        let undoable = jobs.undoable(groups);
        let done = jobs
            .finished()
            .map(|job| Row {
                icon: "done",
                alert: false,
                title: title(&job.kind),
                count: job.went().to_string(),
                line: Line::Note(match job.ended {
                    Some(at) => format!(
                        "{} · {}",
                        finished_line(&job.kind, job.went()),
                        ago(at.elapsed())
                    ),
                    None => finished_line(&job.kind, job.went()),
                }),
                press: (undoable == Some(job.id)).then_some(Press::Undo),
                job: Some(job.id),
            })
            .collect();
        let detail = jobs
            .open
            .and_then(|id| jobs.get(id))
            .map(|job| Detail::of(job, undoable == Some(job.id)));
        Rows {
            now,
            done,
            offline,
            why: t!("queue-waiting-online"),
            detail,
        }
    }

    /// Whether anything can be cancelled (Cancel all).
    pub(super) fn cancellable(&self) -> bool {
        self.now.iter().any(|row| {
            matches!(
                row.press,
                Some(
                    Press::Cancel(_)
                        | Press::CancelWaiting(..)
                        | Press::CancelMail
                        | Press::Retry(_)
                )
            )
        })
    }
}

impl Detail {
    fn of(job: &Job, undo: bool) -> Detail {
        let (went, waiting, failed, cancelled) = job.counts();
        let mut summary = vec![(
            if moves(&job.kind) {
                t!("queue-sum-moved", n = went)
            } else {
                t!("queue-sum-done", n = went)
            }
            .to_string(),
            false,
        )];
        if waiting > 0 {
            summary.push((t!("queue-sum-waiting", n = waiting).to_string(), false));
        }
        if failed > 0 {
            summary.push((failed_line(failed, moves(&job.kind)).to_string(), true));
        }
        if cancelled > 0 {
            summary.push((t!("queue-sum-cancelled", n = cancelled).to_string(), false));
        }
        let (done, total) = (job.settled(), job.total());
        let phase = job.phase();
        let active = matches!(phase, Phase::Waiting | Phase::Running) && !job.cancelled;
        let press = if active {
            Some(Press::Cancel(job.id))
        } else if phase == Phase::Failed {
            Some(Press::Retry(job.id))
        } else {
            None
        };
        let mut footer = Vec::new();
        if active {
            footer.push(t!("queue-footer-cancel").to_string());
        }
        if undo {
            footer.push(t!("queue-footer-undo", n = total).to_string());
        }
        Detail {
            id: job.id,
            title: title(&job.kind),
            press,
            progress: if total == 0 {
                0.
            } else {
                done as f32 / total as f32
            },
            summary,
            count: t!("queue-count", done = done, total = total).to_string(),
            items: job.items(),
            footer: footer.join(" "),
            undo,
        }
    }
}

/// How long ago an action finished, for its row: Actions keeps them for minutes.
fn ago(elapsed: std::time::Duration) -> String {
    match elapsed.as_secs() / 60 {
        0 => t!("queue-ago-now"),
        n => t!("queue-ago-minutes", n = n),
    }
    .to_string()
}

/// What a finished action did, as the Undo pill says it.
pub(super) fn finished_line(kind: &Kind, n: usize) -> String {
    use mail::Change::*;
    match kind {
        Kind::Change(change) => match change {
            Archive => t!("actions-removed-many-done", n = n),
            Unarchive | NotSpam => t!("actions-removed-many-inbox", n = n),
            Untrash => t!("actions-removed-many-restored", n = n),
            Trash => t!("actions-removed-many-trash", n = n),
            Spam => t!("actions-removed-many-spam", n = n),
            MarkRead => t!("queue-done-read", n = n),
            MarkUnread => t!("queue-done-unread", n = n),
            Star => t!("queue-done-starred", n = n),
            Unstar => t!("queue-done-unstarred", n = n),
        },
        Kind::Move { name, .. } => t!("queue-done-moved", n = n, name = name.clone()),
        Kind::Quick { said, .. } => said.clone().into(),
    }
    .to_string()
}

// Sizes from the design (Figma "Action queue").
/// Actions' width, and its card's padding and border.
pub(super) const QUEUE_WIDTH: f32 = 380.;
const CARD_PAD: f32 = 6.;
const HEADER_H: f32 = 36.;
const DIVIDER_H: f32 = 9.;
/// A row of only its title (as tall as its 28 icon), one with a progress bar (18 + 6 + 4),
/// and one with a second line of text (18 + 2 + 16), with the row's padding (10) above and
/// below.
const ROW_TITLE_H: f32 = 48.;
const ROW_BAR_H: f32 = 48.;
const ROW_LINE_H: f32 = 56.;
/// The most Actions grows before it scrolls.
const QUEUE_MAX_H: f32 = 440.;
/// An action's threads: its header, its summary, a thread, its footer, and the most it
/// grows before its threads scroll.
const DETAIL_HEADER_H: f32 = 32.;
const DETAIL_SUMMARY_H: f32 = 42.;
const ITEM_H: f32 = 32.;
const DETAIL_FOOTER_H: f32 = 34.;
const DETAIL_MAX_H: f32 = 524.;

fn row_height(row: &Row) -> f32 {
    match row.line {
        Line::None => ROW_TITLE_H,
        Line::Progress(_) => ROW_BAR_H,
        _ => ROW_LINE_H,
    }
}

impl Rows {
    /// Actions' height for these rows.
    pub(super) fn height(&self) -> f32 {
        if let Some(detail) = &self.detail {
            let footer = if detail.footer.is_empty() && !detail.undo {
                0.
            } else {
                DIVIDER_H + DETAIL_FOOTER_H
            };
            return (2.
                + 2. * CARD_PAD
                + DETAIL_HEADER_H
                + DETAIL_SUMMARY_H
                + DIVIDER_H
                + ITEM_H * detail.items.len() as f32
                + footer)
                .min(DETAIL_MAX_H);
        }
        let rows: f32 = self.now.iter().chain(&self.done).map(row_height).sum();
        let done_line = if self.done.is_empty() || self.now.is_empty() {
            0.
        } else {
            DIVIDER_H
        };
        let empty = if self.now.is_empty() && self.done.is_empty() {
            ROW_BAR_H
        } else {
            0.
        };
        (2. + 2. * CARD_PAD + HEADER_H + DIVIDER_H + rows + done_line + empty).min(QUEUE_MAX_H)
    }
}

/// The pill's width for its words: icon, gap, padding and border around them.
pub(super) fn pill_width(label: &str, cx: &App) -> f32 {
    16. + 6. + 8. + 10. + 2. + text_width(label, 12., crate::theme::SANS, cx)
}

/// Without words, the pill is a circle this wide.
pub(super) const PILL_ICON_W: f32 = 26.;

impl Nimbra {
    /// What the pill says, if it shows: offline, actions on their way, or threads that
    /// could not move.
    pub(super) fn queue_pill(&self) -> Option<Pill> {
        let offline = self.offline || self.away_changes() > 0;
        let waiting = offline.then(|| {
            let label = self.offline_label();
            let nothing = self.outbox.changes.is_empty()
                && self.mail_to_go() + self.drafts_to_go() == 0
                && self.away_changes() == 0;
            match self.why_waiting() {
                Some(Unreached::Offline) => Pill::Offline(label),
                None if nothing => Pill::Offline(label),
                _ => Pill::Waiting(label),
            }
        });
        Pill::of(&self.jobs, waiting)
    }

    /// How many changes wait in the offline queues of the accounts not shown.
    pub(super) fn away_changes(&self) -> usize {
        self.away_queue
            .iter()
            .filter(|(account, _)| **account != self.account_id)
            .map(|(_, waiting)| waiting.changes)
            .sum()
    }

    pub(super) fn queue_rows(&self) -> Rows {
        // The accounts not shown with something waiting, in the sidebar's order.
        let away: Vec<(&str, &str, &Waiting)> = self
            .settings
            .accounts
            .iter()
            .filter(|account| account.id != self.account_id)
            .filter_map(|account| {
                let waiting = self.away_queue.get(&account.id)?;
                (!waiting.is_empty()).then_some((
                    account.id.as_str(),
                    account.email.as_str(),
                    waiting,
                ))
            })
            .collect();
        let mut waiting = Vec::new();
        if self.offline {
            // Said whose only when another account has something waiting too.
            let whose = (!away.is_empty())
                .then(|| {
                    self.settings
                        .accounts
                        .iter()
                        .find(|account| account.id == self.account_id)
                        .map(|account| account.email.as_str())
                })
                .flatten();
            let shown = Waiting::of(&self.outbox.changes);
            // Messages first, as the Offline pill counts them.
            let cancel = self.can_cancel_mail();
            waiting.extend(waiting_mail_row(self.mail_to_go(), cancel, whose));
            waiting.extend(waiting_drafts_row(self.drafts_to_go(), whose));
            waiting.extend(self.waiting_rows_of(&self.account_id, &shown, whose));
        }
        for (account, email, queued) in away {
            waiting.extend(self.waiting_rows_of(account, queued, Some(email)));
        }
        let mut rows = Rows::of(&self.jobs, self.offline, waiting, self.history_groups.len());
        match self.unreached.get(&self.account_id) {
            Some(Unreached::Offline) => {}
            Some(Unreached::Slow(name)) => rows.why = t!("sidebar-slow", name = name.as_str()),
            None => rows.why = SharedString::default(),
        }
        rows
    }

    fn waiting_rows_of(&self, account: &str, waiting: &Waiting, whose: Option<&str>) -> Vec<Row> {
        let labels = self.labels_of(account);
        let name = |id: &str| {
            labels.iter().find(|l| l.id == id).map_or_else(
                || id.to_string(),
                |l| crate::keyboard::label_said(&l.name).into_owned(),
            )
        };
        waiting_rows(
            account,
            waiting,
            self.only_folders(account),
            name,
            whose,
            self.catching_up.contains(account),
        )
    }

    /// Reads again what waits in the offline queue of `account`, not shown, after a change
    /// to it: after what was handed to its store's writer before, so the copy Actions lists
    /// (`away_queue`) is what will go out.
    pub(super) fn refresh_away(&mut self, account: &str, cx: &mut Context<Self>) {
        let Some(store) = self.other_stores.get(account).cloned() else {
            self.away_queue.remove(account);
            return;
        };
        let read = store.read_soon::<outbox::Outbox>("outbox");
        let account = account.to_string();
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                // Not if it is shown by now, or gone: its store is another's then.
                let same = this
                    .other_stores
                    .get(&account)
                    .is_some_and(|now| Arc::ptr_eq(now, &store));
                if !same {
                    return;
                }
                let Ok(read) = read else {
                    eprintln!("nimbra: could not read another account's offline queue");
                    return;
                };
                let waiting = Waiting::of(&read.map(|outbox| outbox.changes).unwrap_or_default());
                if waiting.is_empty() {
                    this.away_queue.remove(&account);
                } else {
                    this.away_queue.insert(account, waiting);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// An action on a selection is being made (`gather_after`): one for the queue when it
    /// is about two threads or more. Its name is what made it said (`naming`), or its
    /// first change's.
    pub(super) fn begin_job(
        &mut self,
        gathered: &[mailbox::Gathered],
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        let naming = self.jobs.naming.take();
        let first = gathered.first()?;
        let kind = naming.unwrap_or(Kind::Change(first.change));
        let undo_at = self.history_groups.len();
        let job = self.jobs.begin(
            kind,
            gathered.iter().map(|g| (g.account.as_str(), g.id.as_str())),
            undo_at,
        )?;
        // Who each is from and its subject, while their rows are still at hand (the first
        // row of each).
        let mut rows: HashMap<(&str, &str), Option<&Mail>> = gathered
            .iter()
            .map(|g| ((g.account.as_str(), g.id.as_str()), None))
            .collect();
        for mail in &self.mails {
            let account = mail.account.as_deref().unwrap_or(&self.account_id);
            let key = (account, message_window::key(mail));
            if let Some(row @ None) = rows.get_mut(&key) {
                *row = Some(mail);
            }
        }
        self.jobs.describe(job, |account, thread| {
            let mail = (*rows.get(&(account, thread))?)?;
            Some((mail.sender.clone(), mail.subject.clone()))
        });
        self.queue_changed();
        self.toast_job(job, cx);
        Some(job)
    }

    /// One of a job's changes came back (`step_ended`). Whether to say its error: only the
    /// first of the action's that failed is said.
    pub(super) fn job_step_ended(
        &mut self,
        job: u64,
        thread: (&str, &str),
        result: &anyhow::Result<()>,
        kept: bool,
    ) -> bool {
        let (outcome, reason) = match result {
            Ok(()) => (Outcome::Through, None),
            Err(error) if error.is::<Cancelled>() => (Outcome::Cancelled, None),
            Err(error) if error.is::<mail::Offline>() && kept => (Outcome::Kept, None),
            Err(error) if mail::is_gone(error) => (Outcome::Through, None),
            Err(error) => (Outcome::Failed, Some(error_text(error))),
        };
        let say = self.jobs.ended(job, thread, outcome, reason);
        self.queue_changed();
        say
    }

    /// A row's button.
    pub(super) fn queue_press(&mut self, press: Press, cx: &mut Context<Self>) {
        match press {
            Press::Cancel(job) => {
                self.jobs.cancel(job);
            }
            Press::Retry(job) => self.retry_job(job, cx),
            Press::Undo => {
                self.close_menu_window(cx);
                self.undo(cx);
            }
            Press::CancelWaiting(account, action) => self.cancel_waiting(account, &action, cx),
            Press::CancelMail => self.cancel_mail(cx),
            Press::Open(job) => self.jobs.open = Some(job),
            Press::Back => self.jobs.open = None,
            Press::CancelThread(job, (account, thread)) => {
                self.jobs.cancel_thread(job, (&account, &thread));
            }
            Press::CancelAll => {
                let rows = self.queue_rows();
                for row in rows.now {
                    match row.press {
                        Some(Press::Cancel(job)) => {
                            self.jobs.cancel(job);
                        }
                        Some(Press::Retry(job)) => self.jobs.forget(job),
                        Some(Press::CancelWaiting(account, action)) => {
                            self.cancel_waiting(account, &action, cx)
                        }
                        Some(Press::CancelMail) => self.cancel_mail(cx),
                        _ => {}
                    }
                }
            }
        }
        // The Undo pill of an action cancelled goes with it.
        let pill_job = self
            .undo_window
            .as_ref()
            .and_then(|floating| floating.update(cx, |toast, _| toast.job))
            .flatten();
        if let Some(job) = pill_job
            && self.jobs.get(job).is_none_or(|job| job.cancelled)
        {
            self.close_undo(cx);
        }
        self.queue_changed();
        cx.notify();
    }

    /// Retry: the threads that could not move are picked again and the action is made on
    /// them once more, as an action of its own.
    fn retry_job(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(job) = self.jobs.get(id) else {
            return;
        };
        let kind = job.kind.clone();
        let failed = job.failed();
        let count = failed.len();
        let rows: Vec<usize> = failed
            .iter()
            .filter_map(|(account, thread)| self.row_of(thread, account))
            .filter(|row| !self.done[*row])
            .collect();
        // Those not in the list shown (another mailbox is open by now) go by their id; a
        // move's have their label already (it went first), and only leave the inbox.
        let away: Vec<(String, String)> = failed
            .into_iter()
            .filter(|(account, thread)| self.row_of(thread, account).is_none())
            .collect();
        // A quick action sets what is not so already: run again on those listed. With one
        // that is not, it stays in the queue, to be tried again where all of them are.
        if let Kind::Quick {
            action, reminded, ..
        } = &kind
        {
            if rows.len() < count {
                self.notice = Some(t!("actions-not-in-mailbox"));
                cx.notify();
                return;
            }
            self.jobs.forget(id);
            let only: Vec<usize> = reminded
                .iter()
                .filter_map(|(account, thread)| self.row_of(thread, account))
                .collect();
            if !rows.is_empty() {
                self.run_quick(action, rows, &only, cx);
            }
            return;
        }
        self.jobs.forget(id);
        if !away.is_empty() {
            let change = match &kind {
                Kind::Change(change) => *change,
                Kind::Move { .. } | Kind::Quick { .. } => mail::Change::Archive,
            };
            if matches!(kind, Kind::Move { .. }) {
                self.jobs.naming = Some(kind.clone());
            }
            self.gather(cx, |this, cx| {
                for (account, thread) in away {
                    if let Some(client) = this.client_for(Some(&account)) {
                        this.sync_thread(client, account, thread, change, false, cx);
                    }
                }
            });
        }
        if rows.is_empty() {
            return;
        }
        // A removal or a move takes the picked threads out and clears what was picked;
        // read and star leave the list as it was, and what was picked before.
        let restore = !moves(&kind);
        let (picked, selected) = (std::mem::take(&mut self.picked), self.selected);
        self.picked = rows.iter().copied().collect();
        self.selected = rows[0];
        match kind {
            Kind::Change(change) if removes(change) => self.remove_picked(change, cx),
            Kind::Change(mail::Change::MarkRead | mail::Change::MarkUnread) => {
                let unread = kind == Kind::Change(mail::Change::MarkUnread);
                self.gather(cx, |this, cx| {
                    for row in rows {
                        this.set_unread(row, unread, cx);
                    }
                });
            }
            Kind::Change(change) => {
                let starred = change == mail::Change::Star;
                self.gather(cx, |this, cx| {
                    for row in rows {
                        this.set_row_starred(row, starred, cx);
                    }
                });
            }
            Kind::Move { label, .. } => {
                self.move_selected(MoveTarget::Label(label), cx);
            }
            Kind::Quick { .. } => {}
        }
        if restore {
            self.picked = picked;
            self.selected = selected;
        }
    }

    /// Cancel on a kind of change waiting offline: it is taken out of its account's queue,
    /// and its threads go back as they were.
    fn cancel_waiting(&mut self, account: String, action: &outbox::Action, cx: &mut Context<Self>) {
        if self.catching_up.contains(&account) {
            return;
        }
        if account != self.account_id {
            self.cancel_away(account, action.clone(), cx);
            return;
        }
        let mut taken: Vec<String> = Vec::new();
        self.outbox.changes.retain(|(id, waiting)| {
            if waiting == action {
                taken.push(id.clone());
                false
            } else {
                true
            }
        });
        if taken.is_empty() {
            return;
        }
        self.save_outbox();
        eprintln!(
            "nimbra: took {} waiting change(s) out of the offline queue",
            taken.len()
        );
        self.put_back_waiting(&account, taken, action, cx);
    }

    /// `cancel_waiting` for an account not shown: taken out of its store's queue by the
    /// store's writer, so nothing queued meanwhile is lost, then its threads put back.
    fn cancel_away(&mut self, account: String, action: outbox::Action, cx: &mut Context<Self>) {
        let Some(store) = self.other_stores.get(&account).cloned() else {
            eprintln!("nimbra: could not cancel: another account's offline queue is not open");
            return;
        };
        let taken = {
            let action = action.clone();
            store.update_soon("outbox", move |outbox: &mut outbox::Outbox| {
                let mut taken = Vec::new();
                outbox.changes.retain(|(id, waiting)| {
                    if *waiting == action {
                        taken.push(id.clone());
                        false
                    } else {
                        true
                    }
                });
                taken
            })
        };
        cx.spawn(async move |this, cx| {
            let taken = taken.await;
            this.update(cx, |this, cx| {
                match taken {
                    Ok(Ok(taken)) if taken.is_empty() => {}
                    Ok(Ok(taken)) => {
                        eprintln!(
                            "nimbra: took {} waiting change(s) out of another account's offline queue",
                            taken.len()
                        );
                        this.put_back_waiting(&account, taken, &action, cx);
                    }
                    // Its writer said why (`Store::update_soon`).
                    Ok(Err(_)) => eprintln!(
                        "nimbra: could not take changes out of another account's offline queue"
                    ),
                    Err(_) => eprintln!(
                        "nimbra: another account's offline queue did not answer a cancel"
                    ),
                }
                this.refresh_away(&account, cx);
            })
            .ok();
        })
        .detach();
    }

    /// The threads of changes taken out of `account`'s offline queue, back as they were.
    fn put_back_waiting(
        &mut self,
        account: &str,
        mut taken: Vec<String>,
        action: &outbox::Action,
        cx: &mut Context<Self>,
    ) {
        taken.dedup();
        // Moves are kept for the account shown only (`moved`).
        let shown = account == self.account_id;
        for id in taken {
            match action {
                outbox::Action::Change(change) => {
                    self.put_back(account, &id, *change, removes(*change), cx);
                }
                outbox::Action::Relabel { add, remove } => {
                    // Out of the inbox into a label: back in the inbox, the label off.
                    if let Some(row) = self.row_of(&id, account) {
                        // Not for a tag a quick action put on beside the move.
                        let moved = shown
                            && self
                                .moved
                                .get(&(id.clone(), account.to_string()))
                                .is_some_and(|label| add.contains(label));
                        if remove.iter().any(|l| l == "INBOX") || moved {
                            self.done[row] = false;
                        }
                        self.mails[row].labels.retain(|l| !add.contains(l));
                        for label in remove {
                            if label != "INBOX" && !self.mails[row].labels.contains(label) {
                                self.mails[row].labels.push(label.clone());
                            }
                        }
                    }
                    let key = (id.clone(), account.to_string());
                    if shown && self.moved.get(&key).is_some_and(|l| add.contains(l)) {
                        self.moved.remove(&key);
                    }
                }
                outbox::Action::Delete | outbox::Action::Empty(_) => {}
            }
        }
        cx.notify();
    }

    /// A change that did not go out (cancelled, or refused) is undone here: the kept mail
    /// as it was, and the thread back in the list wherever it is by now.
    pub(super) fn put_back(
        &mut self,
        account: &str,
        id: &str,
        change: mail::Change,
        removed: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(undo) = super::kept::opposite(change) {
            self.relabel_kept(account, id, undo);
        }
        if removed {
            self.unreflect(account, id, change);
            let Some(row) = self.row_of(id, account) else {
                return;
            };
            self.done[row] = false;
            if let Some(position) = self.history.iter().rposition(|i| *i == row) {
                self.forget_cleared(position, cx);
            }
        } else if let Some(row) = self
            .mails
            .iter()
            .position(|m| m.matches_copy(&self.account_id, account, id))
        {
            self.mails[row].take_back(&self.account_id, account, id, change);
        }
    }

    /// The queue changed: Actions, if open, shows it (its size too).
    pub(super) fn queue_changed(&mut self) {
        self.queue_gen = self.queue_gen.wrapping_add(1);
    }
}

/// The progress ring: a faint circle and, over it, the arc done so far.
pub(super) fn ring(t: &Theme, progress: f32, size: f32) -> impl IntoElement {
    let (track, fill) = (t.text.opacity(0.18), t.violet);
    let progress = progress.clamp(0., 1.);
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let stroke = window.rem_size() * (1.75 / 16.);
            let r = (bounds.size.width.min(bounds.size.height) - stroke) / 2.;
            let center = bounds.center();
            let arc = |from: f32, to: f32| {
                let mut path = gpui::PathBuilder::stroke(stroke);
                let steps = ((to - from) * 48.).ceil().max(1.) as usize;
                for step in 0..=steps {
                    let turn = from + (to - from) * step as f32 / steps as f32;
                    let angle = turn * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    let p = gpui::point(center.x + r * angle.cos(), center.y + r * angle.sin());
                    if step == 0 {
                        path.move_to(p);
                    } else {
                        path.line_to(p);
                    }
                }
                path.build().ok()
            };
            if let Some(path) = arc(0., 1.) {
                window.paint_path(path, track);
            }
            if progress > 0.
                && let Some(path) = arc(0., progress.max(0.04))
            {
                window.paint_path(path, fill);
            }
        },
    )
    .size(dp(size))
    .flex_none()
}

/// "Mark done · 2 waiting": an action on `n` threads that waits for the connection.
fn kept_line(kind: &Kind, n: usize) -> String {
    format!("{} · {}", title(kind), t!("queue-sum-waiting", n = n))
}

/// The longest of what `job`'s Undo pill says, for its width: how far it is, that it waits
/// for the connection, or what it did.
pub(super) fn widest_line(job: &Job) -> String {
    let total = job.total();
    let running = t!(
        "queue-pill-one",
        title = title(&job.kind),
        done = total,
        total = total
    );
    [
        running.to_string(),
        kept_line(&job.kind, total),
        finished_line(&job.kind, total),
    ]
    .into_iter()
    .max_by_key(String::len)
    .unwrap_or_default()
}

/// The Undo pill of a bulk action (`UndoToast`): how far it is, and Cancel while it runs.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Toast {
    lead: ToastLead,
    pub(super) text: String,
    /// The action to cancel, while it runs.
    pub(super) cancel: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
enum ToastLead {
    Ring(f32),
    Done,
    Failed,
}

impl Toast {
    pub(super) fn of(job: &Job) -> Toast {
        let (done, total) = (job.settled(), job.total());
        match job.phase() {
            // Not done: it goes out once the connection is back.
            Phase::Kept if !job.cancelled => Toast {
                lead: ToastLead::Ring(job.with(Outcome::Through).count() as f32 / total as f32),
                text: kept_line(&job.kind, job.with(Outcome::Kept).count()),
                cancel: None,
            },
            Phase::Waiting | Phase::Running if !job.cancelled => Toast {
                lead: ToastLead::Ring(if total == 0 {
                    0.
                } else {
                    done as f32 / total as f32
                }),
                text: t!(
                    "queue-pill-one",
                    title = title(&job.kind),
                    done = done,
                    total = total
                )
                .to_string(),
                cancel: Some(job.id),
            },
            Phase::Failed => Toast {
                lead: ToastLead::Failed,
                text: failed_line(job.failed().len(), moves(&job.kind)).to_string(),
                cancel: None,
            },
            _ => Toast {
                lead: ToastLead::Done,
                text: finished_line(&job.kind, job.went()),
                cancel: None,
            },
        }
    }

    pub(super) fn lead(&self, t: &Theme) -> AnyElement {
        match self.lead {
            ToastLead::Ring(progress) => ring(t, progress, 14.).into_any_element(),
            ToastLead::Done => icon("done", 16., t.mint).into_any_element(),
            ToastLead::Failed => icon("alert", 16., t.rose).into_any_element(),
        }
    }
}

/// The list header's pill: amber offline, rose for what could not move, else the ring and
/// how far the actions are. `words` false: only its icon, in a circle.
pub(super) fn pill_view(t: &Theme, pill: &Pill, words: bool) -> Div {
    let (bg, border, color) = match pill {
        Pill::Offline(_) | Pill::Waiting(_) => {
            (t.amber.opacity(0.12), t.amber.opacity(0.3), t.amber)
        }
        Pill::Failed { .. } => (t.rose.opacity(0.12), t.rose.opacity(0.3), t.rose),
        Pill::Running { .. } => (t.hover, t.border_strong, t.text2),
    };
    let lead: AnyElement = match pill {
        Pill::Offline(_) => icon("wifi-off", 16., color).into_any_element(),
        Pill::Waiting(_) => icon("clock", 16., color).into_any_element(),
        Pill::Failed { .. } => icon("alert", 16., color).into_any_element(),
        Pill::Running { .. } => ring(t, pill.progress(), 14.).into_any_element(),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(6.))
        .h(dp(26.))
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .when(words, |d| d.pl(dp(8.)).pr(dp(10.)))
        .when(!words, |d| d.w(dp(PILL_ICON_W)).justify_center())
        .child(lead)
        .when(words, |d| {
            d.child(
                div()
                    .text_size(dp(12.))
                    .line_height(dp(16.))
                    .whitespace_nowrap()
                    .text_color(color)
                    .child(pill.label()),
            )
        })
}

/// Actions: the card the pill opens (`Menu::Queue`), drawn from `rows`. `press` is called
/// with a row's button.
pub(super) fn queue_card(
    t: &Theme,
    rows: &Rows,
    press: impl Fn(Press, &mut App) + Clone + 'static,
) -> Div {
    let button = |t: &Theme, id: (&'static str, usize), label: SharedString, what: Press| {
        let press = press.clone();
        crate::ui::button(t, ButtonKind::Secondary, &label, None)
            .id(id)
            .a11y_button(label.clone())
            .pl(dp(10.))
            .pr(dp(10.))
            .py(dp(4.))
            .text_size(dp(13.))
            .line_height(dp(18.))
            .on_click(move |_, _, cx| {
                // Not the row's click (which opens its threads) as well.
                cx.stop_propagation();
                press(what.clone(), cx)
            })
    };
    // Words only a screen reader needs are built only while one listens (no window here).
    let listening = crate::a11y::listening();
    if let Some(detail) = &rows.detail {
        return card(t).child(detail_view(t, detail, listening, press.clone(), &button));
    }
    let row_view = |t: &Theme, index: usize, row: &Row| {
        let (badge_bg, badge_icon) = if row.alert {
            (t.rose.opacity(0.12), t.rose)
        } else {
            (t.hover, t.text2)
        };
        let second: Option<AnyElement> = match &row.line {
            Line::None => None,
            Line::Progress(done) => Some(
                div()
                    .h(dp(4.))
                    .w_full()
                    .rounded(dp(2.))
                    .bg(t.text.opacity(0.1))
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .rounded(dp(2.))
                            .bg(t.violet)
                            .w(gpui::relative(done.clamp(0., 1.))),
                    )
                    .into_any_element(),
            ),
            Line::Note(text) | Line::Alert(text) => Some(
                div()
                    .w_full()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(dp(12.))
                    .line_height(dp(16.))
                    .text_color(if row.alert { t.error } else { t.text3 })
                    .child(text.clone())
                    .into_any_element(),
            ),
        };
        let action = row.press.clone().map(|what| {
            let label = match what {
                Press::Retry(_) => t!("queue-retry"),
                Press::Undo => t!("actions-menu-undo"),
                _ => t!("queue-cancel"),
            };
            button(t, ("queue-row", index), label, what)
        });
        // An action's row opens its threads (the chevron says so).
        let opens = row.job.map(|job| {
            let press = press.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| press(Press::Open(job), cx)
        });
        let hover = t.hover;
        // For a screen reader, only while one listens: the action, then its line and how
        // far it is. One that failed says so at once.
        let said = listening.then(|| {
            let line = match &row.line {
                Line::Note(text) | Line::Alert(text) => text.as_str(),
                Line::None | Line::Progress(_) => "",
            };
            crate::a11y::spoken_join([line, row.count.as_str()])
        });
        div()
            .id(("queue-job", index))
            .role(gpui::Role::ListItem)
            .when_some(said, |d, said| {
                d.aria_label(row.title.clone())
                    .when(!said.is_empty(), |d| d.aria_description(said))
                    .when(row.alert, |d| d.aria_live(gpui::Live::Assertive))
            })
            .aria_position_in_set(index + 1)
            .aria_size_of_set(rows.now.len() + rows.done.len())
            .group("queue-row")
            .flex()
            .items_center()
            .gap(dp(12.))
            .pl(dp(10.))
            .pr(dp(8.))
            .py(dp(10.))
            .rounded(dp(8.))
            .when_some(opens, |d, opens| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .on_click(opens)
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(28.))
                    .rounded(dp(8.))
                    .bg(badge_bg)
                    .border_1()
                    .border_color(t.border)
                    .child(icon(row.icon, 16., badge_icon)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    // Two lines of text sit close; the progress bar keeps its room.
                    .gap(dp(if matches!(row.line, Line::Progress(_)) {
                        6.
                    } else {
                        2.
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(2.))
                            .child(
                                div()
                                    .min_w(dp(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text)
                                    .child(row.title.clone()),
                            )
                            // The row opens its threads: a chevron after the title, on hover.
                            .when(row.job.is_some(), |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .invisible()
                                        .group_hover("queue-row", |s| s.visible())
                                        .child(icon("next", 14., t.text3)),
                                )
                            }),
                    )
                    .children(second),
            )
            // In the middle of the row, as its button is.
            .child(mono(row.count.clone(), t.text3).flex_none())
            .children(action)
    };
    let divider = |t: &Theme| div().p(dp(4.)).child(div().h(dp(1.)).w_full().bg(t.border));
    let now: Vec<AnyElement> = rows
        .now
        .iter()
        .enumerate()
        .map(|(i, row)| row_view(t, i, row).into_any_element())
        .collect();
    let done: Vec<AnyElement> = rows
        .done
        .iter()
        .enumerate()
        .map(|(i, row)| row_view(t, rows.now.len() + i, row).into_any_element())
        .collect();
    let has_now = !now.is_empty();
    let has_done = !done.is_empty();
    let cancel_all = rows.cancellable().then(|| {
        let press = press.clone();
        div()
            .id("queue-cancel-all")
            .a11y_button(t!("queue-cancel-all"))
            .px(dp(8.))
            .py(dp(5.))
            .rounded(dp(6.))
            .cursor_pointer()
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.text2)
            .hover({
                let (hover, bright) = (t.hover, t.text);
                move |s| s.bg(hover).text_color(bright)
            })
            .child(t!("queue-cancel-all"))
            .on_click(move |_, _, cx| press(Press::CancelAll, cx))
    });
    card(t)
        .max_h(dp(QUEUE_MAX_H))
        .child(
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .h(dp(HEADER_H))
                .pl(dp(10.))
                .pr(dp(2.))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w(dp(0.))
                        .gap(dp(5.))
                        .child(
                            div()
                                .id("queue-title")
                                .role(gpui::Role::Heading)
                                .aria_label(t!("queue-title"))
                                .when(rows.offline && !rows.why.is_empty(), |d| {
                                    d.aria_description(rows.why.clone())
                                })
                                .flex_none()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text)
                                .child(t!("queue-title")),
                        )
                        // Said once here, rather than under each row that waits.
                        .when(rows.offline && !rows.why.is_empty(), |d| {
                            d.child(
                                div()
                                    .min_w(dp(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_color(t.text3)
                                    .child(format!("· {}", rows.why)),
                            )
                        }),
                )
                .children(cancel_all),
        )
        .child(divider(t))
        .child(
            div()
                .id("queue-rows")
                .role(gpui::Role::List)
                .aria_label(t!("queue-title"))
                .flex()
                .flex_col()
                .flex_1()
                .min_h(dp(0.))
                .overflow_y_scroll()
                .children(now)
                .when(has_now && has_done, |d| d.child(divider(t)))
                .children(done)
                .when(!has_now && !has_done, |d| {
                    d.child(
                        div()
                            .id("queue-empty")
                            .role(gpui::Role::Label)
                            .aria_label(t!("queue-empty"))
                            .h(dp(ROW_BAR_H))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(t.text3)
                            .child(t!("queue-empty")),
                    )
                }),
        )
}

/// Actions' card, around the list or an action's threads.
fn card(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .w(dp(QUEUE_WIDTH))
        .p(dp(CARD_PAD))
        .rounded(dp(12.))
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        .shadow(popup_shadows(t))
        .font_family(crate::theme::SANS)
        .text_size(dp(13.))
        .line_height(dp(18.))
}

/// A thread being sent: a part of a circle.
fn loader(t: &Theme, size: f32) -> impl IntoElement {
    let fill = t.violet;
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let stroke = window.rem_size() * (1.75 / 16.);
            let r = (bounds.size.width.min(bounds.size.height) - stroke * 2.) / 2.;
            let center = bounds.center();
            let mut path = gpui::PathBuilder::stroke(stroke);
            let steps = 36;
            for step in 0..=steps {
                let turn = 0.05 + 0.7 * step as f32 / steps as f32;
                let angle = turn * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let p = gpui::point(center.x + r * angle.cos(), center.y + r * angle.sin());
                if step == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .size(dp(size))
    .flex_none()
}

/// An action's threads (`Detail`): back to the list, its name and Cancel or Retry, how
/// far it is, each thread with where it is, and what Cancel and Undo do.
fn detail_view<B: IntoElement>(
    t: &Theme,
    detail: &Detail,
    listening: bool,
    press: impl Fn(Press, &mut App) + Clone + 'static,
    button: &impl Fn(&Theme, (&'static str, usize), SharedString, Press) -> B,
) -> impl IntoElement {
    let divider = |t: &Theme| div().p(dp(4.)).child(div().h(dp(1.)).w_full().bg(t.border));
    let hover = t.hover;
    let back = {
        let press = press.clone();
        let label = t!("queue-back");
        div()
            .id("queue-back")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(26.))
            .rounded(dp(8.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, label, "")
            .child(icon("back", 16., t.text2))
            .on_click(move |_, _, cx| press(Press::Back, cx))
    };
    let header = div()
        .flex()
        .items_center()
        .gap(dp(6.))
        .h(dp(DETAIL_HEADER_H))
        .p(dp(2.))
        .child(back)
        .child(
            div()
                .id("queue-detail-title")
                .role(gpui::Role::Heading)
                .aria_label(detail.title.clone())
                .flex_1()
                .min_w(dp(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text)
                .child(detail.title.clone()),
        )
        .children(detail.press.clone().map(|what| {
            let label = match what {
                Press::Retry(_) => t!("queue-retry"),
                _ => t!("queue-cancel"),
            };
            button(t, ("queue-detail", 0), label, what)
        }));
    let mut counts = div()
        .flex()
        .items_center()
        .gap(dp(4.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(dp(12.))
        .line_height(dp(16.));
    let parts = detail.summary.len();
    for (index, (part, alert)) in detail.summary.iter().enumerate() {
        let text = if index + 1 < parts {
            format!("{part} ·")
        } else {
            part.clone()
        };
        counts = counts.child(
            div()
                .flex_none()
                .text_color(if *alert { t.error } else { t.text2 })
                .child(text),
        );
    }
    let summary = div()
        .flex()
        .flex_col()
        .gap(dp(8.))
        .h(dp(DETAIL_SUMMARY_H))
        .pt(dp(6.))
        .pb(dp(8.))
        .px(dp(10.))
        .child(
            div()
                // How far it is, and where its threads are, for a screen reader.
                .id("queue-progress")
                .role(gpui::Role::ProgressIndicator)
                .aria_label(detail.title.clone())
                .when(listening, |d| {
                    d.aria_value(crate::a11y::spoken_join(
                        detail
                            .summary
                            .iter()
                            .map(|(part, _)| part.as_str())
                            .chain([detail.count.as_str()]),
                    ))
                    // Said as it moves on, without taking over.
                    .aria_live(gpui::Live::Polite)
                })
                .aria_numeric_value(f64::from(detail.progress.clamp(0., 1.)) * 100.)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(100.)
                .h(dp(4.))
                .w_full()
                .rounded(dp(2.))
                .bg(t.text.opacity(0.1))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .rounded(dp(2.))
                        .bg(t.violet)
                        .w(gpui::relative(detail.progress.clamp(0., 1.))),
                ),
        )
        .child(
            counts
                .child(div().flex_1())
                .child(mono(detail.count.clone(), t.text3).flex_none()),
        );
    let total = detail.items.len();
    let items: Vec<AnyElement> = detail
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let over = matches!(item.state, ItemState::Sent | ItemState::Cancelled);
            let (from_color, subject_color) = if over {
                (t.text3, t.text3)
            } else {
                (t.text, t.text2)
            };
            let state: AnyElement = match &item.state {
                ItemState::Waiting => div()
                    .size(dp(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(dp(5.)).rounded_full().bg(t.text3))
                    .into_any_element(),
                ItemState::Sending => loader(t, 16.).into_any_element(),
                ItemState::Sent => icon("done", 16., t.mint).into_any_element(),
                ItemState::Failed(_) => icon("alert", 16., t.rose).into_any_element(),
                ItemState::Cancelled => icon("undo", 16., t.text3).into_any_element(),
            };
            let note = match &item.state {
                ItemState::Failed(reason) if !reason.is_empty() => Some((reason.clone(), t.error)),
                ItemState::Cancelled => Some((t!("queue-put-back").to_string(), t.faint)),
                _ => None,
            };
            let waiting = item.state == ItemState::Waiting;
            let cancel = waiting.then(|| {
                let press = press.clone();
                let what = Press::CancelThread(detail.id, item.key.clone());
                div()
                    .id(("queue-thread-cancel", index))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(24.))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .role(gpui::Role::Button)
                    .labelled_tip(t.dark, t!("queue-thread-cancel"), "")
                    .child(icon("x", 16., t.text3))
                    .on_click(move |_, _, cx| press(what.clone(), cx))
            });
            // For a screen reader, only while one listens: who, what, and where it is (with
            // why it failed).
            let said = listening.then(|| {
                let state = match &item.state {
                    ItemState::Waiting => t!("queue-item-waiting-a11y"),
                    ItemState::Sending => t!("queue-item-sending-a11y"),
                    ItemState::Sent => t!("queue-item-done-a11y"),
                    ItemState::Failed(_) => t!("queue-item-failed-a11y"),
                    ItemState::Cancelled => t!("queue-put-back"),
                };
                let reason = match &item.state {
                    ItemState::Failed(reason) => reason.as_str(),
                    _ => "",
                };
                crate::a11y::spoken_join([
                    item.from.as_str(),
                    item.subject.as_str(),
                    &state,
                    reason,
                ])
            });
            div()
                .id(("queue-thread", index))
                .role(gpui::Role::ListItem)
                .when_some(said, |d, said| d.aria_label(said))
                .aria_position_in_set(index + 1)
                .aria_size_of_set(total)
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .h(dp(ITEM_H))
                .pl(dp(10.))
                .pr(dp(if waiting { 4. } else { 10. }))
                .rounded(dp(6.))
                .child(state)
                .child(
                    div()
                        .flex_none()
                        .w(dp(104.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(from_color)
                        .child(item.from.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_color(subject_color)
                        .child(item.subject.clone()),
                )
                .children(note.map(|(note, color)| {
                    div()
                        .flex_none()
                        .max_w(dp(120.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(dp(12.))
                        .line_height(dp(16.))
                        .text_color(color)
                        .child(note)
                }))
                .children(cancel)
                .into_any_element()
        })
        .collect();
    let footer = (!detail.footer.is_empty() || detail.undo).then(|| {
        div()
            .flex()
            .items_center()
            .gap(dp(10.))
            .h(dp(DETAIL_FOOTER_H))
            .pt(dp(4.))
            .pb(dp(2.))
            .pl(dp(10.))
            .pr(dp(2.))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .text_size(dp(12.))
                    .line_height(dp(16.))
                    .text_color(t.text3)
                    .child(detail.footer.clone()),
            )
            .when(detail.undo, |d| {
                d.child(button(
                    t,
                    ("queue-detail", 1),
                    t!("actions-menu-undo"),
                    Press::Undo,
                ))
            })
    });
    div()
        .flex()
        .flex_col()
        .max_h(dp(DETAIL_MAX_H - 2. - 2. * CARD_PAD))
        .child(header)
        .child(summary)
        .child(divider(t))
        .child(
            div()
                .id("queue-threads")
                .role(gpui::Role::List)
                .aria_label(detail.title.clone())
                .flex()
                .flex_col()
                .flex_1()
                .min_h(dp(0.))
                .overflow_y_scroll()
                .children(items),
        )
        .when_some(footer, |d, footer| d.child(divider(t)).child(footer))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn threads<'a>(ids: &'a [&'a str]) -> impl Iterator<Item = (&'a str, &'a str)> {
        ids.iter().map(|id| ("", *id))
    }

    #[test]
    fn a_single_thread_is_no_job() {
        let mut jobs = Jobs::default();
        let kind = Kind::Change(mail::Change::Archive);
        assert_eq!(jobs.begin(kind.clone(), threads(&["a"]), 0), None);
        // A thread with two changes (a move's label and archive) is still one.
        assert_eq!(jobs.begin(kind, [("", "a"), ("", "a")], 0), None);
    }

    #[test]
    fn a_job_runs_then_finishes_with_its_threads_counted_once() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(
                Kind::Change(mail::Change::MarkRead),
                threads(&["a", "b", "c"]),
                0,
            )
            .unwrap();
        let job = |jobs: &Jobs| {
            (
                jobs.get(id).unwrap().phase(),
                jobs.get(id).unwrap().settled(),
            )
        };
        assert_eq!(job(&jobs), (Phase::Waiting, 0));
        assert_eq!(jobs.turn(id, &[("", "a")]), [true]);
        jobs.ended(id, ("", "a"), Outcome::Through, None);
        assert_eq!(job(&jobs), (Phase::Running, 1));
        jobs.ended(id, ("", "b"), Outcome::Through, None);
        jobs.ended(id, ("", "c"), Outcome::Through, None);
        assert_eq!(job(&jobs), (Phase::Finished, 3));
        assert_eq!(jobs.get(id).unwrap().went(), 3);
    }

    #[test]
    fn a_job_left_in_the_offline_queue_says_it_waits_not_that_it_is_done() {
        let mut jobs = Jobs::default();
        let kind = Kind::Change(mail::Change::Archive);
        let id = jobs.begin(kind.clone(), threads(&["a", "b"]), 0).unwrap();
        jobs.turn(id, &[("", "a"), ("", "b")]);
        jobs.ended(id, ("", "a"), Outcome::Kept, None);
        jobs.ended(id, ("", "b"), Outcome::Kept, None);
        let toast = Toast::of(jobs.get(id).unwrap());
        assert_eq!(toast.text, format!("{} · 2 waiting", title(&kind)));
        assert_eq!(toast.lead, ToastLead::Ring(0.));
        assert_eq!(toast.cancel, None);
    }

    #[test]
    fn a_change_and_its_undo_both_waiting_count_for_nothing() {
        let change = |id: &str, change: mail::Change| (id.to_string(), change.into());
        let moved = |add: &str, remove: &str| {
            let (add, remove) = (vec![add.to_string()], vec![remove.to_string()]);
            ("a".to_string(), outbox::Action::Relabel { add, remove })
        };
        let waiting = [
            change("a", mail::Change::Archive),
            change("b", mail::Change::Archive),
            change("a", mail::Change::MarkRead),
            change("a", mail::Change::Unarchive),
        ];
        let left: Vec<_> = still_waiting(&waiting).into_iter().cloned().collect();
        assert_eq!(left, [waiting[1].clone(), waiting[2].clone()]);
        assert_eq!(Waiting::of(&waiting).changes, 2);
        assert!(still_waiting(&[moved("L1", "INBOX"), moved("INBOX", "L1")]).is_empty());
        // Done, undone, done again: once.
        let again = [
            change("a", mail::Change::Archive),
            change("a", mail::Change::Unarchive),
            change("a", mail::Change::Archive),
        ];
        assert_eq!(still_waiting(&again).len(), 1);
    }

    #[test]
    fn cancelled_turns_send_nothing_and_a_cancelled_job_goes() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(Kind::Change(mail::Change::Archive), threads(&["a", "b"]), 0)
            .unwrap();
        assert!(jobs.cancel(id));
        assert_eq!(
            jobs.turn(id, &[("", "a"), ("", "b")]),
            [false, false],
            "its batches are not sent"
        );
        jobs.ended(id, ("", "a"), Outcome::Cancelled, None);
        jobs.ended(id, ("", "b"), Outcome::Cancelled, None);
        assert!(jobs.get(id).is_none(), "nothing left to show");
    }

    #[test]
    fn what_went_out_before_a_cancel_stays_and_the_job_finishes() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(Kind::Change(mail::Change::Archive), threads(&["a", "b"]), 0)
            .unwrap();
        assert_eq!(jobs.turn(id, &[("", "a")]), [true]);
        jobs.ended(id, ("", "a"), Outcome::Through, None);
        assert!(jobs.cancel(id));
        jobs.ended(id, ("", "b"), Outcome::Cancelled, None);
        assert_eq!(jobs.get(id).unwrap().phase(), Phase::Finished);
        assert_eq!(jobs.get(id).unwrap().went(), 1);
    }

    #[test]
    fn only_the_first_failure_is_said_and_the_pill_counts_them() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(
                Kind::Change(mail::Change::Trash),
                threads(&["a", "b", "c"]),
                0,
            )
            .unwrap();
        jobs.turn(id, &[]);
        assert!(jobs.ended(id, ("", "a"), Outcome::Failed, Some("no".into())));
        assert!(!jobs.ended(id, ("", "b"), Outcome::Failed, Some("no".into())));
        jobs.ended(id, ("", "c"), Outcome::Through, None);
        assert_eq!(jobs.get(id).unwrap().phase(), Phase::Failed);
        assert_eq!(
            Pill::of(&jobs, None),
            Some(Pill::Failed {
                threads: 2,
                moves: true
            })
        );
        assert_eq!(jobs.get(id).unwrap().reason(), Some("no"));
    }

    #[test]
    fn the_pill_shows_offline_first_then_progress() {
        let mut jobs = Jobs::default();
        assert_eq!(Pill::of(&jobs, None), None);
        let a = jobs
            .begin(Kind::Change(mail::Change::Archive), threads(&["a", "b"]), 0)
            .unwrap();
        jobs.begin(Kind::Change(mail::Change::Star), threads(&["c", "d"]), 0);
        jobs.turn(a, &[]);
        jobs.ended(a, ("", "a"), Outcome::Through, None);
        assert_eq!(
            Pill::of(&jobs, None),
            Some(Pill::Running {
                title: None,
                actions: 2,
                done: 1,
                total: 4
            })
        );
        assert!(matches!(
            Pill::of(&jobs, Some(Pill::Offline("Offline".into()))),
            Some(Pill::Offline(_))
        ));
    }

    #[test]
    fn a_waiting_job_starts_after_the_one_before_it() {
        let mut jobs = Jobs::default();
        let first = jobs
            .begin(Kind::Change(mail::Change::Archive), threads(&["a", "b"]), 0)
            .unwrap();
        let second = jobs
            .begin(
                Kind::Change(mail::Change::MarkRead),
                threads(&["c", "d"]),
                1,
            )
            .unwrap();
        jobs.turn(first, &[]);
        assert_eq!(jobs.before(second).map(|job| job.id), Some(first));
        assert_eq!(jobs.before(first).map(|job| job.id), None);
    }

    #[test]
    fn undo_is_offered_for_the_last_removal_while_it_is_the_last_group() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(Kind::Change(mail::Change::Archive), threads(&["a", "b"]), 4)
            .unwrap();
        jobs.turn(id, &[]);
        jobs.ended(id, ("", "a"), Outcome::Through, None);
        // While it runs too, as ⌘Z: Undo waits for its changes, then takes them back.
        assert_eq!(jobs.undoable(5), Some(id), "while it runs");
        jobs.ended(id, ("", "b"), Outcome::Through, None);
        assert_eq!(jobs.undoable(5), Some(id));
        assert_eq!(jobs.undoable(6), None, "another action came after");
        let read = jobs
            .begin(
                Kind::Change(mail::Change::MarkRead),
                threads(&["c", "d"]),
                5,
            )
            .unwrap();
        jobs.turn(read, &[]);
        jobs.ended(read, ("", "c"), Outcome::Through, None);
        jobs.ended(read, ("", "d"), Outcome::Through, None);
        assert_eq!(jobs.undoable(5), None, "read is no Undo group");
    }

    #[test]
    fn a_thread_cancelled_alone_is_not_sent_and_the_rest_are() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(
                Kind::Change(mail::Change::Archive),
                threads(&["a", "b", "c"]),
                0,
            )
            .unwrap();
        assert!(jobs.cancel_thread(id, ("", "b")));
        assert!(!jobs.cancel_thread(id, ("", "b")), "once");
        assert_eq!(
            jobs.turn(id, &[("", "a"), ("", "b"), ("", "c")]),
            [true, false, true]
        );
        // On their way now: too late for their ✕.
        assert!(!jobs.cancel_thread(id, ("", "a")));
        let states = |jobs: &Jobs| {
            jobs.get(id)
                .unwrap()
                .items()
                .into_iter()
                .map(|item| (item.key.1, item.state))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            states(&jobs),
            [
                ("a".to_string(), ItemState::Sending),
                ("c".to_string(), ItemState::Sending),
                ("b".to_string(), ItemState::Cancelled),
            ]
        );
        jobs.ended(id, ("", "a"), Outcome::Through, None);
        jobs.ended(id, ("", "b"), Outcome::Cancelled, None);
        jobs.ended(
            id,
            ("", "c"),
            Outcome::Failed,
            Some("Already deleted".into()),
        );
        assert_eq!(
            states(&jobs),
            [
                ("c".to_string(), ItemState::Failed("Already deleted".into())),
                ("b".to_string(), ItemState::Cancelled),
                ("a".to_string(), ItemState::Sent),
            ]
        );
        assert_eq!(jobs.get(id).unwrap().phase(), Phase::Failed);
    }

    #[test]
    fn an_open_action_shows_its_threads_with_where_they_are() {
        let mut jobs = Jobs::default();
        let id = jobs
            .begin(
                Kind::Move {
                    label: "r".into(),
                    name: "Receipts".into(),
                },
                threads(&["a", "b", "c", "d"]),
                0,
            )
            .unwrap();
        jobs.describe(id, |_, thread| {
            Some((format!("From {thread}"), format!("About {thread}")))
        });
        jobs.turn(id, &[("", "a"), ("", "b")]);
        jobs.ended(id, ("", "a"), Outcome::Through, None);
        jobs.ended(
            id,
            ("", "b"),
            Outcome::Failed,
            Some("Server timed out".into()),
        );
        let rows = |jobs: &Jobs| Rows::of(jobs, false, Vec::new(), 1);
        assert_eq!(rows(&jobs).detail, None, "the list until a row is opened");
        jobs.open = Some(id);
        let detail = rows(&jobs).detail.unwrap();
        assert_eq!(detail.press, Some(Press::Cancel(id)));
        assert_eq!(detail.count, "2 of 4");
        assert_eq!(
            detail.summary,
            [
                ("1 moved".to_string(), false),
                ("2 waiting".to_string(), false),
                ("1 couldn’t move".to_string(), true),
            ]
        );
        assert_eq!(detail.items[0].from, "From b");
        assert_eq!(
            detail.items[0].state,
            ItemState::Failed("Server timed out".into())
        );
        assert!(detail.undo, "the last Undo group, while it runs");
        assert_eq!(
            detail.footer,
            "Cancel stops what’s left. Undo reverses all 4."
        );
        // Its row opens it.
        jobs.open = None;
        assert_eq!(rows(&jobs).now[0].job, Some(id));
    }

    #[test]
    fn only_the_last_few_finished_jobs_are_kept() {
        let mut jobs = Jobs::default();
        for n in 0..5 {
            let id = jobs
                .begin(Kind::Change(mail::Change::Star), threads(&["a", "b"]), n)
                .unwrap();
            jobs.turn(id, &[]);
            jobs.ended(id, ("", "a"), Outcome::Through, None);
            jobs.ended(id, ("", "b"), Outcome::Through, None);
        }
        assert_eq!(jobs.finished().count(), FINISHED_KEPT);
    }

    #[test]
    fn offline_rows_list_each_kind_waiting_once_with_its_threads() {
        let jobs = Jobs::default();
        let read: outbox::Action = mail::Change::MarkRead.into();
        let moved = outbox::Action::Relabel {
            add: vec!["L1".into()],
            remove: vec!["INBOX".into()],
        };
        let waiting = vec![
            ("a".to_string(), read.clone()),
            ("b".to_string(), read.clone()),
            ("a".to_string(), read.clone()),
            ("c".to_string(), moved.clone()),
            ("d".to_string(), outbox::Action::Delete),
        ];
        let rows = Rows::of(
            &jobs,
            true,
            waiting_rows(
                "",
                &Waiting::of(&waiting),
                false,
                |_| "Receipts".into(),
                None,
                false,
            ),
            0,
        );
        let listed: Vec<(&str, Option<&Press>)> = rows
            .now
            .iter()
            .map(|row| (row.count.as_str(), row.press.as_ref()))
            .collect();
        assert_eq!(
            listed,
            [
                ("0 of 1", Some(&Press::CancelWaiting(String::new(), moved))),
                ("0 of 2", Some(&Press::CancelWaiting(String::new(), read))),
            ],
            "Delete forever is not listed: it can't be put back from here"
        );
        assert!(rows.offline);
        let sending = waiting_rows(
            "",
            &Waiting::of(&waiting),
            false,
            |_| "R".into(),
            None,
            true,
        );
        assert!(sending.iter().all(|row| row.press.is_none()));
    }

    #[test]
    fn messages_waiting_to_be_sent_have_a_row() {
        assert!(waiting_mail_row(0, false, None).is_none());
        let row = waiting_mail_row(2, false, None).expect("a row");
        assert_eq!((row.icon, row.line, row.press), ("send", Line::None, None));
        assert_eq!(
            row.count,
            t!("queue-count", done = 0, total = 2).to_string()
        );
    }

    #[test]
    fn another_accounts_waiting_rows_say_whose_and_cancel_in_its_queue() {
        let read: outbox::Action = mail::Change::MarkRead.into();
        let waiting = Waiting::of(&[
            ("a".to_string(), read.clone()),
            ("b".to_string(), read.clone()),
        ]);
        assert_eq!(waiting.changes, 2);
        let rows = waiting_rows(
            "work",
            &waiting,
            false,
            |l| l.to_string(),
            Some("me@work.example"),
            false,
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].line, Line::Note("me@work.example".into()));
        assert_eq!(
            rows[0].press,
            Some(Press::CancelWaiting("work".into(), read))
        );
        // Only another account's queue: Actions says they go out once it is back.
        let listed = Rows::of(&Jobs::default(), false, rows, 0);
        assert!(listed.offline);
        assert!(listed.cancellable());
        assert!(Waiting::of(&[]).is_empty());
    }
}

//! Waiting on the accounts' servers to say something changed (`mail::Provider::
//! wait_for_change`: IMAP IDLE, JMAP push), and which of the accounts not shown are waited
//! on (`Nimbra::watch_other_accounts`).

use super::*;
use futures::FutureExt as _;
use futures::future::{LocalBoxFuture, Shared};
use std::sync::Weak;

/// The most accounts listened to at once, the shown one among them: each keeps a connection
/// open. The rest are checked on the timer alone.
const MOST: usize = 5;

/// How a wait on the server ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Waited {
    /// The server said something changed, or its connection was reset: check now.
    Changed,
    /// Nothing was said in that time.
    Quiet,
    /// The server cannot say (Gmail, no IDLE, not connected yet): only the timer is left.
    Unable,
}

type Wait = Shared<LocalBoxFuture<'static, Waited>>;

/// The waits on their way, one at most for each connection: whichever of two saw a change
/// first would take it, so the shown account's loop and the others' share one, around a
/// switch too. Holds no connection open: a signed-out account's goes.
#[derive(Default)]
pub(super) struct ServerWaits(Vec<(Weak<mail::Client>, Wait)>);

impl ServerWaits {
    /// The wait on `client`'s server: the one on its way (or ended with nobody there to see
    /// it), else a new one for up to `slice`.
    pub(super) fn wait(
        &mut self,
        client: &Arc<mail::Client>,
        slice: Duration,
        executor: &gpui::BackgroundExecutor,
    ) -> Wait {
        self.0.retain(|(waited, _)| waited.strong_count() > 0);
        let new = || start(client.clone(), slice, executor).shared();
        let known = Arc::downgrade(client);
        match self.0.iter_mut().find(|(w, _)| w.ptr_eq(&known)) {
            Some((_, wait)) => {
                if wait.peek().is_some() {
                    *wait = new();
                }
                wait.clone()
            }
            None => {
                let wait = new();
                self.0.push((known, wait.clone()));
                wait
            }
        }
    }

    /// Whether `client`'s server was waited on and can say when something changes: its
    /// connection for that stays open, waited on or not.
    fn open(&self, client: &Arc<mail::Client>) -> bool {
        let client = Arc::downgrade(client);
        self.0
            .iter()
            .any(|(w, wait)| w.ptr_eq(&client) && wait.peek() != Some(&Waited::Unable))
    }
}

/// Waits on a thread of its own: GPUI's background has one for each processor core, and a
/// few accounts waiting there would leave none for the rest of the app.
fn on_a_thread(client: Arc<mail::Client>, slice: Duration) -> LocalBoxFuture<'static, Waited> {
    let (said, answer) = futures::channel::oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("nimbra-mail-wait".into())
        .spawn(move || {
            let began = std::time::Instant::now();
            let changed = client.wait_for_change(slice);
            // Let go first: the last hold on a signed-out account's connection ends it.
            drop(client);
            said.send(waited(changed, began.elapsed(), slice)).ok();
        });
    if let Err(error) = spawned {
        eprintln!("waiting for mail: {error}");
    }
    // Nothing sent: the thread did not start.
    async move { answer.await.unwrap_or(Waited::Unable) }.boxed_local()
}

#[cfg(not(test))]
fn start(
    client: Arc<mail::Client>,
    slice: Duration,
    _: &gpui::BackgroundExecutor,
) -> LocalBoxFuture<'static, Waited> {
    on_a_thread(client, slice)
}

/// How a wait of up to `slice` ended, that took `took` and said `changed`. One that cannot
/// be made says no at once.
fn waited(changed: bool, took: Duration, slice: Duration) -> Waited {
    if changed {
        Waited::Changed
    } else if took >= slice.mul_f32(0.9) {
        Waited::Quiet
    } else {
        Waited::Unable
    }
}

/// On the test's clock, where nothing may block. As on a thread, it goes on with nobody
/// there to hear it. The servers in `tests::LISTENING` can say
/// when something changes.
#[cfg(test)]
fn start(
    client: Arc<mail::Client>,
    slice: Duration,
    executor: &gpui::BackgroundExecutor,
) -> LocalBoxFuture<'static, Waited> {
    const STEP: Duration = Duration::from_millis(100);
    let (said, answer) = futures::channel::oneshot::channel();
    let clock = executor.clone();
    let wait = async move {
        let mut took = Duration::ZERO;
        loop {
            let changed = client.wait_for_change(slice);
            if changed || took >= slice || !tests::listens(&client) {
                said.send(waited(changed, took, slice)).ok();
                return;
            }
            tests::waiting(&client);
            clock.timer(STEP).await;
            took += STEP;
        }
    };
    executor.spawn(wait).detach();
    async move { answer.await.unwrap_or(Waited::Unable) }.boxed_local()
}

/// What the loop over the accounts not shown is told of.
pub(super) enum Away {
    /// A wait on this account's server ended.
    Waited(String, Waited),
    /// A check of this account ended.
    Checked(String),
}

/// The accounts not shown whose servers are waited on (`Nimbra::listen_away`).
#[derive(Default)]
pub(super) struct Listening {
    on: HashMap<String, (Arc<mail::Client>, gpui::Task<()>)>,
    /// Those that could not say anything, until their next check: by then they may have
    /// connected.
    unable: HashSet<String>,
}

impl Listening {
    /// A wait ended (`Away::Waited`).
    pub(super) fn ended(&mut self, id: &str, waited: Waited) {
        self.on.remove(id);
        if waited == Waited::Unable {
            self.unable.insert(id.to_string());
        }
    }

    /// The account was checked: it may be able to say now.
    pub(super) fn checked(&mut self, id: &str) {
        self.unable.remove(id);
    }
}

impl Nimbra {
    /// Waits on the servers of the accounts not shown, `MOST` with the shown one: first
    /// those whose connection for it is open already, then as they are in Settings. Only
    /// once an account's feed has a place to be read from (`notify_feeds`).
    pub(super) fn listen_away(
        &mut self,
        listening: &mut Listening,
        told: &futures::channel::mpsc::UnboundedSender<Away>,
        cx: &mut Context<Self>,
    ) {
        let others = &self.others;
        // Shown now, signed out, or connected afresh.
        listening
            .on
            .retain(|id, (client, _)| others.get(id).is_some_and(|now| Arc::ptr_eq(now, client)));
        listening.unable.retain(|id| others.contains_key(id));
        let shown = self
            .connection
            .as_ref()
            .is_some_and(|client| self.server_waits.open(client));
        let free = (MOST - usize::from(shown)).saturating_sub(listening.on.len());
        let mut next: Vec<(String, Arc<mail::Client>)> = self
            .settings
            .accounts
            .iter()
            .filter(|a| self.notify_feeds.contains_key(&a.id))
            .filter(|a| !listening.on.contains_key(&a.id) && !listening.unable.contains(&a.id))
            .filter_map(|a| Some((a.id.clone(), others.get(&a.id)?.clone())))
            .collect();
        next.sort_by_key(|(_, client)| !self.server_waits.open(client));
        // No longer than a check is apart: switched to, its loop takes up the same wait.
        let slice = nimbra_core::watching::check_interval(self.settings.check_every)
            .min(nimbra_core::watching::SLICE);
        for (id, client) in next.into_iter().take(free) {
            let wait = self
                .server_waits
                .wait(&client, slice, cx.background_executor());
            let (told, account) = (told.clone(), id.clone());
            let task = cx.spawn(async move |_, _| {
                let waited = wait.await;
                told.unbounded_send(Away::Waited(account, waited)).ok();
            });
            listening.on.insert(id, (client, task));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::app_tests::{OneApp, downloaded, launched_with, server_with, wait};
    use super::*;
    use nimbra_core::testing::Fake;
    use std::cell::RefCell;
    use std::sync::atomic::Ordering;

    thread_local! {
        /// The servers that can say when something changes, each with whether it was waited
        /// on since last asked (`waited_on`).
        static LISTENING: RefCell<HashMap<usize, bool>> = RefCell::default();
    }

    fn key<T: ?Sized>(server: &Arc<T>) -> usize {
        Arc::as_ptr(server).cast::<()>() as usize
    }

    pub(super) fn listens(client: &Arc<mail::Client>) -> bool {
        LISTENING.with_borrow(|servers| servers.contains_key(&key(client)))
    }

    pub(super) fn waiting(client: &Arc<mail::Client>) {
        LISTENING.with_borrow_mut(|servers| servers.insert(key(client), true));
    }

    /// Which of `servers` are waited on, a whole slice from now.
    fn waited_on(cx: &mut gpui::VisualTestContext, servers: &[Arc<Fake>]) -> Vec<usize> {
        LISTENING.with_borrow_mut(|known| known.values_mut().for_each(|waited| *waited = false));
        wait(cx, Duration::from_millis(500));
        LISTENING.with_borrow(|known| {
            (0..servers.len())
                .filter(|&at| known.get(&key(&servers[at])) == Some(&true))
                .collect()
        })
    }

    /// Accounts signed in and checked once: those at `able` can say when mail comes.
    fn launched<'a>(
        app: &'a mut gpui::TestAppContext,
        count: usize,
        able: &[usize],
    ) -> (
        OneApp,
        Vec<Arc<Fake>>,
        Vec<String>,
        Entity<Nimbra>,
        &'a mut gpui::VisualTestContext,
    ) {
        let servers: Vec<Arc<Fake>> = (0..count)
            .map(|at| server_with(&format!("me@{at}.example"), &format!("t{at}")))
            .collect();
        LISTENING.with_borrow_mut(|known| {
            known.clear();
            known.extend(able.iter().map(|&at| (key(&servers[at]), false)));
        });
        let (one, ids, nimbra, cx) = launched_with(app, &servers);
        cx.run_until_parked();
        wait(cx, Duration::from_secs(3));
        downloaded(&nimbra, cx);
        (one, servers, ids, nimbra, cx)
    }

    /// A message comes in, and the server says so.
    fn arrives(server: &Fake, thread: &str) {
        server.add(Fake::thread(thread, &["INBOX", "UNREAD"], 2000));
        let mut changes = server.changes.lock().unwrap();
        changes.latest = thread.into();
        changes.new_unread_inbox.push(thread.into());
        changes.threads.push(thread.into());
        server.changed.store(true, Ordering::SeqCst);
    }

    fn feed(nimbra: &Entity<Nimbra>, cx: &gpui::VisualTestContext, id: &str) -> Option<String> {
        nimbra.read_with(cx, |n, _| n.notify_feeds.get(id).cloned())
    }

    /// Far less than the time between two checks.
    const SOON: Duration = Duration::from_millis(300);

    #[test]
    fn mail_for_an_account_not_shown_is_told_as_it_comes() {
        let mut app = gpui::TestAppContext::single();
        let (_one, servers, ids, nimbra, cx) = launched(&mut app, 3, &[1]);
        arrives(&servers[1], "new1");
        arrives(&servers[2], "new2");
        wait(cx, SOON);
        assert_eq!(feed(&nimbra, cx, &ids[1]).as_deref(), Some("new1"));
        let unread = nimbra.read_with(cx, |n, _| n.account_unread.get(&ids[1]).copied());
        assert_eq!(unread, Some(1));
        // One whose server cannot say is read on the timer, as before.
        assert_ne!(feed(&nimbra, cx, &ids[2]).as_deref(), Some("new2"));
        let every = nimbra.read_with(cx, |n, _| {
            nimbra_core::watching::check_interval(n.settings.check_every)
        });
        wait(cx, every);
        assert_eq!(feed(&nimbra, cx, &ids[2]).as_deref(), Some("new2"));
        // And the first goes on being waited on.
        downloaded(&nimbra, cx);
        arrives(&servers[1], "new3");
        wait(cx, SOON);
        assert_eq!(feed(&nimbra, cx, &ids[1]).as_deref(), Some("new3"));
    }

    #[test]
    fn a_change_during_a_check_is_looked_at_after_it() {
        let mut app = gpui::TestAppContext::single();
        let (_one, servers, ids, nimbra, cx) = launched(&mut app, 2, &[1]);
        // A check held up by the changes it has to send first.
        let (held, release) = crate::store::Store::temp_held();
        let mut outbox = Outbox::default();
        outbox
            .changes
            .push(("t1".into(), mail::Change::Archive.into()));
        held.save("outbox", &outbox).unwrap();
        nimbra.update(cx, |n, _| {
            n.other_stores.insert(ids[1].clone(), held.clone());
            n.away_waiting.insert(ids[1].clone());
        });
        arrives(&servers[1], "new1");
        wait(cx, SOON);
        // The server says something changed again while that check is on.
        servers[1].changed.store(true, Ordering::SeqCst);
        wait(cx, SOON);
        assert_ne!(feed(&nimbra, cx, &ids[1]).as_deref(), Some("new1"));
        release.send(()).unwrap();
        assert!(crate::store::flush_store(
            &held,
            std::time::Instant::now() + Duration::from_secs(60)
        ));
        // It has read the feed, and is not over: what changed next is not in its answer.
        while !servers[1].changes.lock().unwrap().latest.is_empty() {
            assert!(cx.executor().tick(), "the check reads the feed");
        }
        assert_ne!(feed(&nimbra, cx, &ids[1]).as_deref(), Some("new1"));
        servers[1].changes.lock().unwrap().latest = "new2".into();
        wait(cx, SOON);
        assert_eq!(feed(&nimbra, cx, &ids[1]).as_deref(), Some("new2"));
    }

    #[test]
    fn five_accounts_are_listened_to_and_the_rest_checked_on_the_timer() {
        let mut app = gpui::TestAppContext::single();
        let (_one, servers, ids, nimbra, cx) = launched(&mut app, 7, &[0, 1, 2, 3, 4, 5, 6]);
        // The one shown, and the first four of the others whose check ended: in any order.
        let five = waited_on(cx, &servers);
        assert_eq!(five.len(), MOST);
        assert!(five.contains(&0));
        let left = (0..servers.len()).find(|at| !five.contains(at)).unwrap();
        arrives(&servers[left], "new");
        wait(cx, Duration::from_secs(60));
        assert_eq!(feed(&nimbra, cx, &ids[left]).as_deref(), Some("new"));
        // The same five, slice after slice.
        assert_eq!(waited_on(cx, &servers), five);
    }

    #[test]
    fn accounts_that_cannot_say_take_no_place() {
        let mut app = gpui::TestAppContext::single();
        let (_one, servers, _, _, cx) = launched(&mut app, 9, &[3, 4, 5, 6, 7, 8]);
        // The one shown cannot either. (`waited_on` names only those that can.)
        assert_eq!(waited_on(cx, &servers).len(), MOST);
    }

    #[test]
    fn a_change_around_a_switch_is_seen_by_the_loop_that_has_the_account_now() {
        let mut app = gpui::TestAppContext::single();
        let (_one, servers, ids, nimbra, cx) = launched(&mut app, 2, &[0, 1]);
        assert_eq!(waited_on(cx, &servers), [0, 1]);
        let mut round = 0;
        for shown in [1, 0, 1] {
            nimbra.update(cx, |n, cx| {
                n.go_to_row(SidebarRow::Account(ids[shown].clone()), cx)
            });
            cx.run_until_parked();
            for at in [0, 1] {
                round += 1;
                let thread = format!("new{round}");
                downloaded(&nimbra, cx);
                arrives(&servers[at], &thread);
                wait(cx, SOON);
                assert_eq!(feed(&nimbra, cx, &ids[at]), Some(thread), "{shown} {at}");
            }
        }
    }

    #[test]
    fn a_signed_out_account_is_waited_on_no_more() {
        let mut app = gpui::TestAppContext::single();
        let (_one, servers, ids, nimbra, cx) = launched(&mut app, 3, &[1, 2]);
        assert_eq!(waited_on(cx, &servers), [1, 2]);
        nimbra.update(cx, |n, _| n.others.remove(&ids[1]));
        wait(cx, Duration::from_secs(60));
        assert_eq!(waited_on(cx, &servers), [2]);
    }

    #[test]
    fn a_wait_on_a_thread_says_how_it_ended_and_lets_the_connection_go() {
        let server = Fake::new("me@example.com");
        let wait = || {
            let client: Arc<mail::Client> = server.clone();
            futures::executor::block_on(on_a_thread(client, Duration::from_secs(30)))
        };
        assert_eq!(wait(), Waited::Unable);
        server.changed.store(true, Ordering::SeqCst);
        assert_eq!(wait(), Waited::Changed);
        assert_eq!(Arc::strong_count(&server), 1);
    }

    #[test]
    fn a_wait_that_ends_at_once_was_none() {
        let slice = Duration::from_secs(30);
        assert_eq!(waited(true, Duration::ZERO, slice), Waited::Changed);
        assert_eq!(waited(false, slice, slice), Waited::Quiet);
        assert_eq!(waited(false, Duration::ZERO, slice), Waited::Unable);
        let short = Duration::from_millis(5);
        assert_eq!(waited(false, Duration::ZERO, short), Waited::Unable);
    }
}

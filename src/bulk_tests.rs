//! Acting on picked conversations at once does exactly what acting on them one after the
//! other would: the list on screen, those kept for a return, the counts, what is pending and
//! what Undo knows come out the same (in GPUI's test app, with servers in memory, as
//! `app_tests`).

use super::app_tests::{OneApp, launched_with};
use super::*;
use nimbra_core::testing::Fake;

/// Made-up choices, the same each time from the same seed.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }
}

/// What is done to the picked conversations.
#[derive(Clone, Copy, Debug)]
enum Action {
    Done,
    Trash,
    Star,
    Unread,
    /// To Work, a label both accounts have: put on, then out of the inbox.
    Move,
    /// Until 2100, out of the inbox.
    Snooze,
    Undo,
}

/// A server with 30 conversations, some of the same ids as another's (`t0` to `t14`), two by
/// two as old as each other, with labels as mail has them.
fn server(email: &str, name: &str, now: i64) -> Arc<Fake> {
    let fake = Fake::new(email);
    let labels = [("work", "Work"), ("blocked", crate::blocking::LABEL)];
    for (id, name) in labels {
        fake.labels.lock().unwrap().push(mail::Label::new(id, name));
    }
    let mut dice = Dice(name.len() as u64);
    for n in 0..30 {
        let id = if n < 15 {
            format!("t{n}")
        } else {
            format!("{name}{n}")
        };
        // Those done already, some of them in Blocked (as the app keeps those out of the
        // inbox), show in Done.
        let mut on = match dice.below(12) {
            0 => vec!["blocked"],
            1 | 2 => vec![],
            _ => vec!["INBOX"],
        };
        for (label, one_in) in [
            ("UNREAD", 2),
            ("STARRED", 3),
            ("work", 4),
            ("DRAFT", 6),
            ("CATEGORY_UPDATES", 5),
        ] {
            if dice.below(one_in) == 0 {
                on.push(label);
            }
        }
        let at = now - 60_000 * (n / 2 + 1) as i64;
        let mut thread = Fake::thread(&id, &on, at);
        (thread.sender, thread.subject) = (format!("{name} from {id}"), format!("{name} on {id}"));
        fake.add(thread);
    }
    fake
}

/// Two accounts signed in, the first shown.
fn two_accounts(
    app: &mut gpui::TestAppContext,
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let now = chrono::Utc::now().timestamp_millis();
    let servers = [
        server("me@work.example", "work", now),
        server("me@home.example", "at-home", now),
    ];
    both_connected(app, &servers)
}

/// Signed in to these two servers' accounts, both connected, the first shown.
pub(super) fn both_connected<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>; 2],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, ids, nimbra, cx) = launched_with(app, servers);
    for _ in 0..50 {
        let ready = nimbra.read_with(cx, |nimbra, _| {
            nimbra.others.contains_key(&ids[1]) && nimbra.other_stores.contains_key(&ids[1])
        });
        if ready {
            return (one, ids, nimbra, cx);
        }
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    panic!("the second account never connected in the background");
}

/// The action on all of the picked rows, as its key does it.
fn at_once(nimbra: &mut Nimbra, action: Action, cx: &mut Context<Nimbra>) {
    match action {
        Action::Done => nimbra.mark_done(cx),
        Action::Trash => nimbra.trash(cx),
        Action::Star => nimbra.toggle_star(cx),
        Action::Unread => nimbra.toggle_unread(cx),
        Action::Move => nimbra.move_selected(labels::MoveTarget::Label("work".into()), cx),
        Action::Snooze => {
            let choice = threads::SnoozeChoice {
                icon: "clock",
                label: String::new(),
                hint: String::new(),
                until_ms: 4_102_444_800_000,
                no_reply: false,
            };
            nimbra.snooze(choice, cx)
        }
        Action::Undo => nimbra.undo(cx),
    }
}

/// The same, a row at a time (snoozing is only undone so).
fn one_by_one(nimbra: &mut Nimbra, action: Action, cx: &mut Context<Nimbra>) {
    let rows = nimbra.targets();
    let take_out = |nimbra: &mut Nimbra, change: mail::Change, cx: &mut Context<Nimbra>| {
        for &row in &rows {
            nimbra.recount(row, change);
            nimbra.done[row] = true;
            nimbra.history.push(row);
            if let Some(key) = nimbra.undo_key(row) {
                nimbra.removed_by.insert(key, change);
            }
            nimbra.sync(row, change, true, cx);
        }
        nimbra.history_groups.push(rows.len());
        nimbra.picked.clear();
        nimbra.selected = nimbra.visible().first().copied().unwrap_or(0);
        nimbra.after_removed(cx);
    };
    match action {
        Action::Done => match nimbra.done_change() {
            Some(change) => take_out(nimbra, change, cx),
            None => nimbra.mark_done(cx),
        },
        Action::Trash => take_out(nimbra, mail::Change::Trash, cx),
        Action::Star => {
            let starred = !rows.iter().all(|&row| nimbra.mails[row].starred);
            let change = if starred {
                mail::Change::Star
            } else {
                mail::Change::Unstar
            };
            for &row in &rows {
                if nimbra.mails[row].starred != starred {
                    nimbra.mails[row].starred = starred;
                    nimbra.sync(row, change, false, cx);
                }
            }
        }
        Action::Unread => {
            let unread = !rows.iter().all(|&row| nimbra.mails[row].unread);
            for &row in &rows {
                nimbra.set_unread(row, unread, cx);
            }
        }
        Action::Move => {
            drop(nimbra.labelled("work".into(), false, cx));
            for &row in &rows {
                let key = nimbra.undo_key(row).expect("a listed thread");
                nimbra.moved.insert(key, "work".into());
            }
            take_out(nimbra, mail::Change::Archive, cx);
        }
        Action::Snooze => at_once(nimbra, action, cx),
        Action::Undo => {
            let group = nimbra.history_groups.pop().unwrap_or(1);
            let ones = std::iter::repeat_n(1, group);
            nimbra.history_groups.extend(ones);
            for _ in 0..group {
                nimbra.undo(cx);
            }
        }
    }
}

/// All an action changes here, a line each, to compare: the list, those kept for a return,
/// the counts, what is pending, and what Undo knows. The accounts by their place in `ids`.
fn state(nimbra: &mut Nimbra, ids: &[String]) -> Vec<String> {
    fn add<T: std::fmt::Debug>(said: &mut Vec<String>, what: &str, all: impl Iterator<Item = T>) {
        said.extend(all.map(|one| format!("{what} {one:?}")));
    }
    fn row(mail: &Mail) -> (String, Option<String>, bool, bool, Vec<String>) {
        let (id, account) = (mail.id.clone().unwrap_or_default(), mail.account.clone());
        (id, account, mail.starred, mail.unread, mail.labels.clone())
    }
    let mut said = vec![
        format!("{:?} at {:?}", nimbra.mailbox, nimbra.selected),
        format!("undo {:?} {:?}", nimbra.history, nimbra.history_groups),
    ];
    let rows = nimbra.mails.iter().map(row).zip(&nimbra.done).enumerate();
    add(&mut said, "row", rows);
    for (view, mails) in &nimbra.cache {
        let what = format!("kept {view:?}");
        add(&mut said, &what, mails.iter().map(row).enumerate());
    }
    for (thread, taken) in &nimbra.pruned {
        let what = format!("pruned {thread:?}");
        add(
            &mut said,
            &what,
            taken.iter().map(|(view, m)| (view, row(m))),
        );
    }
    add(&mut said, "removed by", nimbra.removed_by.iter());
    add(&mut said, "moved", nimbra.moved.iter());
    add(&mut said, "left", nimbra.left_label.iter());
    add(&mut said, "drafted", nimbra.drafted.iter());
    add(&mut said, "count", nimbra.counts.iter());
    add(&mut said, "inbox of", nimbra.account_unread.iter());
    add(&mut said, "elsewhere", nimbra.unread_elsewhere.iter());
    let snoozes = |list: &[Snooze]| {
        let of = |s: &Snooze| (s.mail.account.clone(), s.thread_id.clone(), s.until_ms);
        list.iter().map(of).collect::<Vec<_>>()
    };
    add(&mut said, "snoozed", snoozes(&nimbra.snoozed).iter());
    for (account, (_, list)) in &nimbra.snoozed_away {
        let what = format!("snoozed in {account}");
        add(&mut said, &what, snoozes(list).iter());
    }
    for (account, counts) in &nimbra.account_counts {
        let what = format!("count of {account}");
        add(&mut said, &what, counts.iter());
    }
    // What is pending, by what it does to a list of every row and to an empty one.
    let shown = nimbra.account_id.clone();
    for base in [
        View::Inbox,
        View::Updates,
        View::Starred,
        View::Done,
        View::Trash,
        View::AllMail,
    ] {
        let whole = nimbra.mails.clone();
        for (view, mut mails) in [
            (base, whole.clone()),
            (View::every(base), whole),
            (base, Vec::new()),
        ] {
            let what = format!("pending {view:?} of {}", mails.len());
            let account_of = |m: &Mail| m.account.clone().unwrap_or_else(|| shown.clone());
            let (keep, every) = (|_: &Mail| false, |_: &str| true);
            nimbra
                .pending
                .apply(view, &shown, &mut mails, false, keep, account_of, every);
            add(&mut said, &what, mails.iter().map(row).enumerate());
        }
    }
    let mut visible = nimbra.visible();
    visible.sort();
    let one_at_a_time = (0..nimbra.mails.len() + 1).filter(|&row| nimbra.is_visible(row));
    assert_eq!(one_at_a_time.collect::<Vec<_>>(), visible);
    for (place, id) in ids.iter().enumerate() {
        for line in &mut said {
            *line = line.replace(id, &format!("account{place}"));
        }
    }
    said.sort();
    said
}

/// A made-up afternoon of actions, and all there was after each, with `act` making them.
fn played(
    seed: u64,
    act: fn(&mut Nimbra, Action, &mut Context<Nimbra>),
) -> Vec<(String, Vec<String>)> {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    // Both shown once, for their labels.
    for id in [&ids[1], &ids[0]] {
        nimbra.update(cx, |nimbra, cx| nimbra.switch_account(id.clone(), cx));
        cx.run_until_parked();
    }
    // Listed once, and so kept in memory for a return.
    for view in [
        View::Starred,
        View::Done,
        View::AllMail,
        View::every(View::Starred),
        View::every(View::Done),
        View::Inbox,
        View::ALL_INBOXES,
    ] {
        nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(view, cx));
        cx.run_until_parked();
    }
    let mut dice = Dice(seed);
    let mut said = Vec::new();
    for turn in 0..40 {
        if dice.below(8) == 0 {
            let views = [
                View::ALL_INBOXES,
                View::Inbox,
                View::every(View::Done),
                View::every(View::Trash),
                View::Done,
                View::Starred,
            ];
            let view = views[dice.below(views.len())];
            nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(view, cx));
            cx.run_until_parked();
        }
        let mut action = [
            Action::Done,
            Action::Trash,
            Action::Star,
            Action::Unread,
            Action::Move,
            Action::Snooze,
            Action::Undo,
            Action::Undo,
            Action::Undo,
        ][dice.below(9)];
        let after = nimbra.update(cx, |nimbra, cx| {
            if matches!(action, Action::Trash) && nimbra.mailbox.base() == View::Trash {
                action = Action::Done;
            }
            // A label is one account's: only its conversations are moved.
            let one = ids[dice.below(2)].clone();
            let moving = matches!(action, Action::Move);
            let mut rows = nimbra.visible();
            rows.retain(|&row| {
                let its = nimbra.account_of(&nimbra.mails[row]) == one;
                dice.below(3) > 0 && (its || !moving)
            });
            let work = nimbra.labels_of(&one).iter().any(|l| l.id == "work");
            let leaves = moving && work || matches!(action, Action::Snooze);
            if rows.len() < 2 || moving && !work || leaves && !inbox_like(nimbra.mailbox) {
                action = Action::Undo;
            }
            nimbra.picked = rows.into_iter().collect();
            act(nimbra, action, cx);
            nimbra.picked.clear();
            state(nimbra, &ids)
        });
        said.push((format!("turn {turn}, {action:?}"), after));
        cx.run_until_parked();
        let answered = nimbra.update(cx, |nimbra, _| state(nimbra, &ids));
        said.push((format!("turn {turn}, answered"), answered));
    }
    said
}

#[test]
fn acting_on_a_selection_does_what_acting_on_each_in_turn_would() {
    let mut undone = 0;
    for seed in 1..=2 {
        let together = played(seed, at_once);
        let each = played(seed, one_by_one);
        assert_eq!(together.len(), each.len());
        for ((turn, together), (_, each)) in together.iter().zip(&each) {
            let only = |here: &[String], there: &[String]| -> Vec<String> {
                here.iter()
                    .filter(|l| !there.contains(l))
                    .cloned()
                    .collect()
            };
            let (at_once, in_turn) = (only(together, each), only(each, together));
            assert!(
                together == each,
                "seed {seed}, {turn}: at once {at_once:#?}, in turn {in_turn:#?}"
            );
        }
        undone += together.iter().filter(|(t, _)| t.ends_with("Undo")).count();
    }
    assert!(undone > 10, "enough was undone: {undone}");
}

#[test]
fn an_action_names_each_of_its_threads_from_its_own_accounts_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = two_accounts(&mut app);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        let rows = nimbra.visible();
        let row = |&row: &usize| {
            let mail = &nimbra.mails[row];
            let (id, account) = nimbra.undo_key(row).expect("a listed thread");
            ((account, id), mail.sender.clone(), mail.subject.clone())
        };
        let listed: Vec<_> = rows.iter().map(row).collect();
        nimbra.picked = rows.into_iter().collect();
        nimbra.mark_done(cx);
        nimbra.jobs.open = nimbra.jobs.first();
        let detail = nimbra.queue_rows().detail.expect("its threads");
        let items = detail.items.into_iter();
        let named: Vec<_> = items.map(|i| (i.key, i.from, i.subject)).collect();
        assert!(named.len() > 30);
        assert_eq!(named, listed);
    });
}

#[test]
fn undoing_a_snoozed_selection_changes_each_accounts_snoozed_list_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_accounts(&mut app);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    let snoozed = |nimbra: &Nimbra| {
        let away = nimbra.snoozed_away.get(&ids[1]);
        let (changes, away) = away.map_or((0, 0), |(changes, list)| (*changes, list.len()));
        (changes, away, nimbra.snoozed.len())
    };
    let before = nimbra.update(cx, |nimbra, cx| {
        nimbra.picked = nimbra.visible().into_iter().collect();
        at_once(nimbra, Action::Snooze, cx);
        snoozed(nimbra)
    });
    assert!(before.1 > 10 && before.2 > 10, "{before:?}");
    cx.run_until_parked();
    let after = nimbra.update(cx, |nimbra, cx| {
        nimbra.undo(cx);
        snoozed(nimbra)
    });
    assert_eq!(after, (before.0 + 1, 0, 0));
    cx.run_until_parked();
    // Gone from their stores too, for the next launch.
    let kept = nimbra.read_with(cx, |nimbra, _| {
        let stores = ids.iter().filter_map(|id| nimbra.store_of(id));
        let lists = stores.map(|s| s.load::<Vec<Snooze>>(nimbra_core::snooze::LIST));
        lists
            .map(|list| list.unwrap_or_default().len())
            .collect::<Vec<_>>()
    });
    assert_eq!(kept, [0, 0]);
}

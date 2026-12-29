//! Switching between accounts that are already connected: the account comes back as it
//! was left (its list, mailbox, selection and counts), at once, on the connection and store
//! already open for it, and what was on its way for the account left never lands in the
//! one shown (in GPUI's test app, with servers in memory, as `app_tests`).

use super::app_tests::{launched_with, rows, sent, undo_time, wait};
use super::*;
use nimbra_core::testing::Fake;

/// A server with `count` conversations in the inbox, a minute apart: `{name}0` the newest.
fn inbox_of(email: &str, name: &str, count: usize) -> Arc<Fake> {
    let fake = Fake::new(email);
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..count {
        let at = now - (i as i64 + 1) * 60_000;
        fake.add(Fake::thread(&format!("{name}{i}"), &["INBOX"], at));
    }
    fake
}

/// Two accounts launched, the first shown, and the second connected in the background with
/// its store open, as they are a few seconds after launch.
fn two_connected(
    app: &mut gpui::TestAppContext,
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let (work, home) = (
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    );
    connected(app, &[work, home])
}

/// The same with these servers.
fn connected<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    super::app_tests::OneApp,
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

fn shown(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    nimbra.read_with(cx, |nimbra, _| nimbra.account_id.clone())
}

/// Switches to `id`, and how long until its list was there to draw, running the app's work
/// a task at a time (wall clock: the store's and the keychain's work is real here). Whether
/// it was there as the switch returned, before any task ran.
fn timed_switch(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    id: &str,
) -> (Duration, bool) {
    let listed = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            nimbra.status == Status::Ready && !nimbra.visible().is_empty()
        })
    };
    let began = std::time::Instant::now();
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(id.to_string(), cx));
    let at_once = listed(nimbra, cx);
    for _ in 0..10_000 {
        if listed(nimbra, cx) {
            break;
        }
        if !cx.executor().tick() {
            cx.executor().advance_clock(Duration::from_millis(10));
        }
    }
    (began.elapsed(), at_once)
}

#[test]
fn switching_to_a_connected_account_shows_its_list_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    let mut times = Vec::new();
    // To the other account and back, a few times: each switch is to one shown before.
    for round in 0..6 {
        let to = &ids[(round + 1) % 2];
        let (took, at_once) = timed_switch(&nimbra, cx, to);
        assert_eq!(&shown(&nimbra, cx), to);
        cx.run_until_parked();
        times.push((took, at_once));
    }
    for (took, at_once) in &times {
        eprintln!(
            "account switch: list there in {:.2} ms{}",
            took.as_secs_f64() * 1000.0,
            if *at_once {
                " (as the switch returned)"
            } else {
                ""
            }
        );
    }
    // Every switch after the first to each account is to one already shown.
    assert!(
        times.iter().skip(2).all(|(_, at_once)| *at_once),
        "{times:?}"
    );
}

#[test]
fn back_to_an_account_its_view_and_counts_are_as_they_were_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    // Work's list, a thread a few rows down picked, scrolled down a little.
    let scrolled = gpui::point(px(0.), px(-120.));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = 4;
        nimbra.list_scroll.set_offset(scrolled);
        cx.notify();
    });
    cx.run_until_parked();
    let left = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            (
                nimbra.mailbox,
                nimbra.selected,
                nimbra.counts.get("INBOX").copied(),
                nimbra.account.clone(),
            )
        })
    };
    let work_view = left(&nimbra, cx);
    let work_rows = rows(&nimbra, cx);
    assert!(work_rows.len() > 4);
    // To home: its own list, nothing of work's.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    let home_rows = rows(&nimbra, cx);
    assert!(
        home_rows.iter().all(|id| id.starts_with('h')),
        "{home_rows:?}"
    );
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = 2;
        cx.notify();
    });
    // Back to work: as it was left, as the switch returns.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[0].clone(), cx));
    assert_eq!(rows(&nimbra, cx), work_rows);
    assert_eq!(left(&nimbra, cx), work_view);
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), work_rows);
    assert_eq!(left(&nimbra, cx).1, 4, "the thread picked stays picked");
    let offset = nimbra.read_with(cx, |nimbra, _| nimbra.list_scroll.offset());
    assert_eq!(offset, scrolled, "scrolled as far as it was");
    // And home as it was left too.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    assert_eq!(rows(&nimbra, cx), home_rows);
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), 2);
}

#[test]
fn an_account_left_under_all_inboxes_opens_on_its_inbox_from_its_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    let row = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, id: &str| {
        let row = SidebarRow::Account(id.to_string());
        nimbra.update(cx, |nimbra, cx| nimbra.go_to_row(row, cx));
    };
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    row(&nimbra, cx, &ids[1]);
    cx.run_until_parked();
    // One click, and its own Inbox is there: not every account's.
    row(&nimbra, cx, &ids[0]);
    assert_eq!(shown(&nimbra, cx), ids[0]);
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::Inbox);
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('w')), "{listed:?}");
    // Left on a mailbox of its own, it still comes back there.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    row(&nimbra, cx, &ids[1]);
    cx.run_until_parked();
    row(&nimbra, cx, &ids[0]);
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::Sent);
}

#[test]
fn a_conversation_done_before_a_switch_never_comes_back_in_the_other_accounts_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    let show = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, view: View| {
        nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(view, cx));
        cx.run_until_parked();
    };
    // Marks work's conversation `id` done, or not done any more, where it is listed.
    let done = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, id: &str| {
        nimbra.update(cx, |nimbra, cx| {
            let listed = |mail: &Mail| mail.id.as_deref() == Some(id);
            nimbra.selected = nimbra.mails.iter().position(listed).expect("listed");
            nimbra.mark_done(cx);
        });
        cx.run_until_parked();
    };
    show(&nimbra, cx, View::Inbox);
    let id = rows(&nimbra, cx)[0].clone();
    show(&nimbra, cx, View::ALL_INBOXES);
    done(&nimbra, cx, &id);
    // Back in the inbox while the other account is shown, its own Inbox kept.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    let home = rows(&nimbra, cx);
    show(&nimbra, cx, View::every(View::Done));
    done(&nimbra, cx, &id);
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    assert_eq!(rows(&nimbra, cx), home);
    // Every account's Inbox has it again at once.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    assert!(rows(&nimbra, cx).contains(&id));
}

#[test]
fn what_was_on_its_way_for_the_account_left_does_not_land_in_the_one_shown() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    // A check of work's inbox on its way as the switch happens.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.refresh(cx);
        nimbra.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    // And one of work's, started before switching away and back, does not either: home's
    // check is the one that lands.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.refresh(cx);
        nimbra.switch_account(ids[0].clone(), cx);
        nimbra.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    assert_eq!(shown(&nimbra, cx), ids[1]);
}

#[test]
fn the_account_left_goes_back_to_the_background_checks_and_the_one_shown_leaves_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    let (work_store, home_store, home_db) = nimbra.read_with(cx, |nimbra, _| {
        (
            nimbra.store.clone().expect("work's store is open"),
            nimbra
                .other_stores
                .get(&ids[1])
                .cloned()
                .expect("home's store is open"),
            nimbra.db_of(&ids[1]).expect("home's mail is kept"),
        )
    });
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    // Connected as the switch returns: nothing is read from the keychain.
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.connection.is_some());
        assert!(!nimbra.keychain.any());
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        // The same stores, handed over, not opened again.
        let shown = nimbra.store.clone().expect("home's store is shown");
        assert!(Arc::ptr_eq(&shown, &home_store), "home's store is reused");
        let db = nimbra.db_of(&ids[1]).expect("home's mail is kept");
        assert!(Arc::ptr_eq(&db, &home_db), "home's mail database is reused");
        let away = nimbra
            .other_stores
            .get(&ids[0])
            .expect("work's store stays open");
        assert!(Arc::ptr_eq(away, &work_store));
        // Work is checked in the background now, and home no longer is.
        assert!(nimbra.others.contains_key(&ids[0]));
        assert!(!nimbra.others.contains_key(&ids[1]));
        assert!(!nimbra.other_stores.contains_key(&ids[1]));
    });
}

#[test]
fn back_to_an_account_whose_picked_thread_was_cleared_the_next_one_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    // Work's third and fifth rows cleared (archived, on their way out), the fifth picked.
    let next = nimbra.update(cx, |nimbra, cx| {
        nimbra.done[2] = true;
        nimbra.done[4] = true;
        nimbra.selected = 4;
        cx.notify();
        nimbra.mails[5].id.clone().expect("a thread")
    });
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[0].clone(), cx));
    // Back on work, the thread under it is picked, as after clearing it.
    let picked = nimbra.read_with(cx, |nimbra, _| nimbra.mails[nimbra.selected].id.clone());
    assert_eq!(picked, Some(next));
}

/// The window a message being written has to itself.
fn own_window(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> gpui::AnyWindowHandle {
    nimbra
        .read_with(cx, |nimbra, _| {
            nimbra.compose_host.filter(|_| nimbra.compose_detached)
        })
        .expect("a message in a window of its own")
}

/// Sends what is written in `own`, past its undo time.
fn send_from(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    own: gpui::AnyWindowHandle,
) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.on_desk(Some(own), cx, |nimbra, cx| nimbra.send_mail(cx));
    });
    let undo = undo_time(nimbra, cx);
    wait(cx, undo + Duration::from_secs(2));
}

#[test]
fn a_reply_in_its_own_window_stays_with_its_account() {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
    );
    let (_one, ids, nimbra, cx) = connected(&mut app, &[work.clone(), home.clone()]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.settings.compose_in_window = true;
        assert!(nimbra.open_listed(&ids[0], "w0", cx));
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |nimbra, cx| nimbra.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let own = own_window(&nimbra, cx);
    cx.cx.simulate_input(own, "The figures you asked for");
    wait(cx, Duration::from_secs(4));

    // The other account is picked in the main window, and the reply finished in its own.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ids[1]);
    cx.cx
        .update_window(own, |_, window, _| window.activate_window())
        .expect("its window is open");
    cx.cx.simulate_input(own, " follow on Monday");
    wait(cx, Duration::from_secs(6));
    assert!(
        home.drafts.lock().unwrap().is_empty(),
        "a copy in home's Drafts"
    );
    send_from(&nimbra, cx, own);
    assert_eq!(sent(&home), []);
    assert_eq!(sent(&work).len(), 1);
}

#[test]
fn a_new_message_in_its_own_window_stays_with_its_account_when_the_space_changes() {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
    );
    let (_one, ids, nimbra, cx) = connected(&mut app, &[work.clone(), home.clone()]);
    let other = nimbra.update(cx, |nimbra, cx| {
        let other = nimbra.settings.add_space("Work", "Home", None, None);
        nimbra.settings.set_account_space(&ids[1], &other);
        nimbra.settings.compose_in_window = true;
        nimbra.open_compose(ComposeKind::New, cx);
        other
    });
    cx.run_until_parked();
    let own = own_window(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.on_desk(Some(own), cx, |nimbra, cx| {
            let composer = nimbra.compose.as_mut().expect("its composer");
            composer.chips[0].push("client@example.com".into());
            composer
                .subject
                .clone()
                .update(cx, |input, cx| input.set("Contract".into(), usize::MAX, cx));
        })
    });
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| nimbra.switch_space(&other, cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), ids[1]);
    send_from(&nimbra, cx, own);
    assert_eq!(sent(&home), []);
    assert_eq!(sent(&work).len(), 1);
}

/// All inboxes with home not answering, reached by `go`: whether home's kept mail is in it.
#[cfg(test)]
fn home_kept_in_all_inboxes(
    go: impl FnOnce(&Entity<Nimbra>, &mut gpui::VisualTestContext, &[String]),
) -> (bool, Vec<String>) {
    let mut app = gpui::TestAppContext::single();
    let (work, home) = (
        inbox_of("me@work.example", "w", 7),
        inbox_of("me@home.example", "h", 18),
    );
    let (_one, ids, nimbra, cx) = connected(&mut app, &[work, home.clone()]);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
    cx.run_until_parked();
    wait(cx, Duration::from_secs(5));
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    go(&nimbra, cx, &ids);
    cx.run_until_parked();
    let rows = rows(&nimbra, cx);
    (rows.iter().any(|id| id.starts_with('h')), rows)
}

#[test]
fn an_account_that_cannot_be_checked_keeps_its_mail_in_all_inboxes() {
    let kept = [
        home_kept_in_all_inboxes(|n, cx, _| {
            n.update(cx, |n, cx| n.refresh(cx));
        }),
        home_kept_in_all_inboxes(|n, cx, ids| {
            n.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
            cx.run_until_parked();
            n.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
            cx.run_until_parked();
            n.update(cx, |n, cx| n.select_mailbox(View::ALL_INBOXES, cx));
        }),
        // Its rows not on screen as the check answers (a list let go of).
        home_kept_in_all_inboxes(|n, cx, _| {
            n.update(cx, |n, cx| {
                n.mails
                    .retain(|m| m.id.as_deref().is_some_and(|id| id.starts_with('w')));
                n.done = vec![false; n.mails.len()];
                n.refresh(cx);
            });
        }),
    ];
    assert!(kept.iter().all(|(home, _)| *home), "{kept:?}");
}

//! The Screener in the app: what waits, and what Yes, No, Undo and turning it off do (in
//! GPUI's test app, with a server in memory, as `app_tests`).

use super::app_tests::{OneApp, downloaded, launched_with};
use super::*;
use nimbra_core::testing::Fake;

type Launched<'a> = (
    OneApp,
    Arc<Fake>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
);

fn settle(cx: &mut gpui::VisualTestContext) {
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
    }
}

/// The app on an inbox with one conversation from before, its Screener just turned on, and
/// two new messages from strangers.
fn screened(app: &mut gpui::TestAppContext) -> Launched<'_> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    fake.add(Fake::thread("old", &["INBOX"], now - 60_000));
    let (one, _, nimbra, cx) = launched_with(app, std::slice::from_ref(&fake));
    settle(cx);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.set_screener(&account, true, cx);
    });
    settle(cx);
    downloaded(&nimbra, cx);
    for (id, after) in [("ana", 60_000), ("ben", 120_000)] {
        fake.add(Fake::thread(id, &["INBOX", "UNREAD"], now + after));
        let mut changes = fake.changes.lock().unwrap();
        changes.threads.push(id.into());
        changes.new_unread_inbox.push(id.into());
    }
    list_inbox(&nimbra, cx);
    (one, fake, nimbra, cx)
}

fn list_inbox(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        n.select_mailbox(View::Inbox, cx);
        n.fetch_inbox(cx);
    });
    settle(cx);
}

fn shown(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.visible()
            .into_iter()
            .filter_map(|i| n.mails[i].id.clone())
            .collect()
    })
}

fn open_screener(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Screener, cx));
    settle(cx);
}

fn answer(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, id: &str, let_in: bool) {
    nimbra.update(cx, |n, cx| {
        let index = n
            .mails
            .iter()
            .position(|m| m.id.as_deref() == Some(id))
            .expect("listed");
        n.answer_sender(index, let_in, cx);
    });
    settle(cx);
}

#[test]
fn strangers_wait_in_the_screener_and_not_in_the_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    assert_eq!(shown(&nimbra, cx), ["old"]);
    nimbra.update(cx, |n, _| {
        assert_eq!(n.screened_count(), 2);
        n.counts.insert("INBOX".into(), (2, 3));
        n.next_pages.insert(View::Inbox, "more".into());
        assert_eq!(
            n.inbox_unread(),
            0,
            "the server counts them, the inbox does not"
        );
    });
    open_screener(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["ben", "ana"]);
    assert_eq!(fake.labels_of("ana"), ["INBOX", "UNREAD"], "not moved");
}

#[test]
fn yes_brings_the_mail_to_the_inbox_and_undo_takes_it_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _fake, nimbra, cx) = screened(&mut app);
    open_screener(&nimbra, cx);
    answer(&nimbra, cx, "ana", true);
    assert_eq!(shown(&nimbra, cx), ["ben"]);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    settle(cx);
    assert_eq!(shown(&nimbra, cx), ["ana", "old"]);
    nimbra.update(cx, |n, cx| {
        assert!(n.can_undo());
        n.undo(cx);
    });
    settle(cx);
    assert_eq!(shown(&nimbra, cx), ["old"]);
    nimbra.read_with(cx, |n, _| assert_eq!(n.screened_count(), 2));
    list_inbox(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["old"]);
}

#[test]
fn no_blocks_the_sender_and_the_last_answer_leaves_the_screener() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    open_screener(&nimbra, cx);
    answer(&nimbra, cx, "ana", true);
    answer(&nimbra, cx, "ben", false);
    assert!(!fake.labels_of("ben").contains(&"INBOX".to_string()));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::Inbox);
        let store = n.store.as_ref().expect("the account's store");
        assert_eq!(crate::blocking::load(store).senders, ["ben@example.com"]);
    });
    nimbra.update(cx, |n, cx| n.undo(cx));
    settle(cx);
    assert!(fake.labels_of("ben").contains(&"INBOX".to_string()));
    assert!(fake.labels_of("ben").contains(&"UNREAD".to_string()));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.screened_count(), 1);
        let store = n.store.as_ref().expect("the account's store");
        assert!(crate::blocking::load(store).senders.is_empty());
    });
}

#[test]
fn turned_off_everything_shows_in_the_inbox_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _fake, nimbra, cx) = screened(&mut app);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.set_screener(&account, false, cx);
    });
    settle(cx);
    assert_eq!(shown(&nimbra, cx), ["ben", "ana", "old"]);
    nimbra.read_with(cx, |n, _| assert_eq!(n.screened_count(), 0));
}

#[test]
fn the_inbox_count_is_the_same_with_the_screener_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    // Someone known writes too: one unread in the inbox, two waiting.
    nimbra.update(cx, |n, _| {
        let store = n.store.as_ref().expect("the account's store");
        nimbra_core::screener::allow(store, "cleo@example.com").unwrap();
    });
    let now = chrono::Utc::now().timestamp_millis();
    downloaded(&nimbra, cx);
    fake.add(Fake::thread("cleo", &["INBOX", "UNREAD"], now + 180_000));
    {
        let mut changes = fake.changes.lock().unwrap();
        changes.threads.push("cleo".into());
        changes.new_unread_inbox.push("cleo".into());
    }
    list_inbox(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["cleo", "old"]);
    nimbra.read_with(cx, |n, _| assert_eq!(n.inbox_unread(), 1));
    open_screener(&nimbra, cx);
    nimbra.read_with(cx, |n, _| assert_eq!(n.inbox_unread(), 1, "Screener open"));
    answer(&nimbra, cx, "ben", false);
    nimbra.read_with(cx, |n, _| assert_eq!(n.inbox_unread(), 1, "after No"));
    answer(&nimbra, cx, "ana", true);
    nimbra.read_with(cx, |n, _| assert_eq!(n.inbox_unread(), 2, "after Yes"));
}

#[test]
fn reading_and_done_in_the_screener_stay_and_undo_brings_the_row_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    open_screener(&nimbra, cx);
    let counted = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| (n.inbox_unread(), n.screened_count()))
    };
    nimbra.update(cx, |n, cx| {
        n.selected = 0;
        n.set_unread(0, false, cx);
    });
    settle(cx);
    assert!(!fake.labels_of("ben").contains(&"UNREAD".to_string()));
    assert_eq!(counted(&nimbra, cx), (0, 2));
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    settle(cx);
    assert!(!fake.labels_of("ben").contains(&"INBOX".to_string()));
    assert_eq!(shown(&nimbra, cx), ["ana"]);
    assert_eq!(counted(&nimbra, cx), (0, 1));
    // Read again from the store, it does not come back.
    nimbra.update(cx, |n, cx| n.read_screeners(cx));
    settle(cx);
    assert_eq!(shown(&nimbra, cx), ["ana"]);
    nimbra.update(cx, |n, cx| n.undo(cx));
    settle(cx);
    assert!(fake.labels_of("ben").contains(&"INBOX".to_string()));
    assert_eq!(shown(&nimbra, cx), ["ben", "ana"]);
    assert_eq!(counted(&nimbra, cx), (0, 2));
    list_inbox(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), ["old"]);
    assert_eq!(counted(&nimbra, cx), (0, 2));
}

#[test]
fn new_senders_have_a_line_over_the_inbox_until_they_are_answered() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _fake, nimbra, cx) = screened(&mut app);
    let lines = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let slots = n.list_slots(&n.visible());
            let shown = matches!(slots.get(1), Some(super::list::Slot::Senders(_)));
            let who: Vec<String> = n.new_senders().into_iter().map(|s| s.address).collect();
            (shown, who)
        })
    };
    let (ana, ben) = ("ana@example.com", "ben@example.com");
    assert_eq!(
        lines(&nimbra, cx),
        (true, vec![ben.to_string(), ana.to_string()])
    );
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.answer(&account, ana, "Ana", true, cx);
    });
    settle(cx);
    assert_eq!(shown(&nimbra, cx), ["ana", "old"]);
    assert_eq!(lines(&nimbra, cx), (true, vec![ben.to_string()]));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.answer(&account, ben, "Ben", false, cx);
    });
    settle(cx);
    assert_eq!(lines(&nimbra, cx), (false, vec![]));
    nimbra.read_with(cx, |n, _| assert_eq!(n.mailbox, View::Inbox));
    nimbra.update(cx, |n, cx| n.undo(cx));
    settle(cx);
    assert_eq!(lines(&nimbra, cx), (true, vec![ben.to_string()]));
}

#[test]
fn the_new_senders_ground_keeps_off_the_header_and_goes_when_folded() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _fake, nimbra, cx) = screened(&mut app);
    let list = nimbra.read_with(cx, |n, _| n.list_scroll.bounds());
    // The last piece painted: the lines', under the heading's.
    let ground = cx.debug_bounds("senders-ground").expect("open");
    let over = from_screen(ground.top() - list.top());
    assert_eq!(over, super::list::GROUND_ROOM + super::list::HEADER_H);
    nimbra.update(cx, |n, cx| {
        n.settings.collapsed.push("list:senders".into());
        cx.notify();
    });
    settle(cx);
    assert_eq!(cx.debug_bounds("senders-ground"), None);
}

#[test]
fn mail_let_in_goes_through_the_accounts_filters() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    nimbra.read_with(cx, |n, _| {
        let store = n.store.as_ref().expect("the account's store");
        let filter = nimbra_core::filters::Filter {
            query: "from:ana@example.com".into(),
            star: true,
            ..Default::default()
        };
        nimbra_core::filters::save(store, filter).unwrap();
    });
    open_screener(&nimbra, cx);
    assert!(!fake.labels_of("ana").contains(&"STARRED".to_string()));
    answer(&nimbra, cx, "ana", true);
    assert!(fake.labels_of("ana").contains(&"STARRED".to_string()));
    assert!(!fake.labels_of("ben").contains(&"STARRED".to_string()));
}

#[test]
fn clearing_the_kept_mail_keeps_the_switch_and_the_answers() {
    let store = Arc::new(crate::store::Store::temp());
    nimbra_core::screener::set_on(&store, true, 1).unwrap();
    nimbra_core::screener::allow(&store, "cleo@example.com").unwrap();
    super::accounts::clear_store(&store);
    let gate = nimbra_core::screener::load(&store);
    assert!(gate.on && gate.known.contains("cleo@example.com"));
}

#[test]
fn a_block_undone_before_it_is_carried_out_leaves_the_mail_in_the_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.answer(&account, "ben@example.com", "Ben", false, cx);
        n.undo(cx);
    });
    settle(cx);
    assert_eq!(fake.labels_of("ben").len(), 2, "in no Blocked label");
    assert!(fake.labels_of("ben").contains(&"INBOX".to_string()));
    assert!(fake.labels_of("ben").contains(&"UNREAD".to_string()));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.screened_count(), 2);
        let store = n.store.as_ref().expect("the account's store");
        assert!(crate::blocking::load(store).senders.is_empty());
    });
}

#[test]
fn a_block_that_fails_blocks_nobody_and_they_wait_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    let counted = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| (n.inbox_unread(), n.screened_count()))
    };
    let before = counted(&nimbra, cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.answer(&account, "ben@example.com", "Ben", false, cx);
    });
    settle(cx);
    assert_eq!(counted(&nimbra, cx), before);
    assert_eq!(fake.labels_of("ben"), ["INBOX", "UNREAD"]);
    nimbra.read_with(cx, |n, _| {
        assert!(!n.can_undo());
        assert!(n.waits(&n.account_id, "ben"));
        let store = n.store.as_ref().expect("the account's store");
        assert!(crate::blocking::load(store).senders.is_empty());
    });
}

#[test]
fn mail_let_in_shows_in_a_list_of_messages_and_undo_takes_it_out() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    fake.add_message("old", "old", &["INBOX"], now - 60_000);
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    settle(cx);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.set_conversations(false, cx);
        n.set_screener(&account, true, cx);
    });
    settle(cx);
    downloaded(&nimbra, cx);
    fake.add_message("ana", "ana", &["INBOX", "UNREAD"], now + 60_000);
    {
        let mut changes = fake.changes.lock().unwrap();
        changes.threads.push("ana".into());
        changes.new_unread_inbox.push("ana".into());
    }
    list_inbox(&nimbra, cx);
    let (ana, old) = (
        mail::message_row_id("ana", "ana"),
        mail::message_row_id("old", "old"),
    );
    assert_eq!(shown(&nimbra, cx), [old.as_str()]);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.answer(&account, "ana@example.com", "Ana", true, cx);
    });
    settle(cx);
    assert_eq!(shown(&nimbra, cx), [ana.as_str(), &old]);
    nimbra.update(cx, |n, cx| n.undo(cx));
    settle(cx);
    assert_eq!(shown(&nimbra, cx), [old.as_str()]);
}

#[test]
fn mail_let_in_that_a_filter_archives_does_not_stay_in_the_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    nimbra.read_with(cx, |n, _| {
        let store = n.store.as_ref().expect("the account's store");
        let filter = nimbra_core::filters::Filter {
            query: "from:ana@example.com".into(),
            archive: true,
            ..Default::default()
        };
        nimbra_core::filters::save(store, filter).unwrap();
    });
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.answer(&account, "ana@example.com", "Ana", true, cx);
    });
    settle(cx);
    assert!(!fake.labels_of("ana").contains(&"INBOX".to_string()));
    // The server's feed says so, as it does after any change.
    downloaded(&nimbra, cx);
    fake.changes.lock().unwrap().threads.push("ana".into());
    nimbra.update(cx, |n, cx| n.refresh(cx));
    settle(cx);
    assert_eq!(shown(&nimbra, cx), ["old"]);
}

#[test]
fn the_users_own_accounts_are_known_to_the_screener() {
    let mut app = gpui::TestAppContext::single();
    let servers = [Fake::new("Me@work.example"), Fake::new("me@home.example")];
    let (_one, _, _nimbra, cx) = launched_with(&mut app, &servers);
    settle(cx);
    assert!(super::screener::is_saved_contact("me@work.example"));
    assert!(super::screener::is_saved_contact("me@home.example"));
    assert!(!super::screener::is_saved_contact("ana@example.com"));
}

/// Its rows are in the inbox: a quick action that archives or moves takes them off the list.
#[test]
fn a_quick_action_takes_what_waits_off_the_list() {
    use crate::quick_actions::{QuickAction, Then, set_current};
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = screened(&mut app);
    open_screener(&nimbra, cx);
    assert!(shown(&nimbra, cx).contains(&"ana".to_string()));
    set_current(vec![QuickAction {
        id: "quick-1".into(),
        name: "Done".into(),
        then: Then::Archive,
        ..Default::default()
    }]);
    nimbra.update(cx, |n, cx| {
        let row = n.mails.iter().position(|m| m.id.as_deref() == Some("ana"));
        n.selected = row.expect("listed");
        n.reader_idle = false;
        n.run_quick_action("quick-1", cx);
    });
    settle(cx);
    assert!(!fake.labels_of("ana").contains(&"INBOX".to_string()));
    assert_eq!(shown(&nimbra, cx), ["ben"]);
    nimbra.update(cx, |n, cx| n.undo(cx));
    settle(cx);
    assert!(fake.labels_of("ana").contains(&"INBOX".to_string()));
    set_current(Vec::new());
}

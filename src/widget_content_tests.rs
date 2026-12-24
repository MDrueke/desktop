//! What the desktop widgets are told, in the whole app on test accounts.

use super::app_tests::{launched_with, server_with};
use super::*;
use crate::widgets::{Content, Kind};
use nimbra_core::testing::Fake;

/// What a widget is told when it asks.
fn told(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, kind: Kind) -> Content {
    let (answer, content) = std::sync::mpsc::sync_channel(1);
    nimbra.update(cx, |n, cx| n.widget_asked(kind, answer, cx));
    cx.run_until_parked();
    content.try_recv().expect("the app answers")
}

/// What the app last had a widget draw.
fn drawn(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, kind: Kind) -> Content {
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let told = n.widgets.told[&kind].as_ref().expect("told something");
        told.content.clone()
    })
}

/// Two accounts, each with an unread conversation `at` a second of its own.
fn two_accounts() -> [Arc<Fake>; 2] {
    let work = server_with("me@work.example", "w0");
    let home = server_with("me@home.example", "h0");
    let now = chrono::Utc::now().timestamp_millis();
    for (fake, id, at) in [(&work, "w1", now - 60_000), (&home, "h1", now - 30_000)] {
        fake.add(Fake::thread(id, &["INBOX", "UNREAD"], at));
    }
    [work, home]
}

#[test]
fn the_inbox_widget_lists_every_accounts_newest_mail_with_links_to_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &two_accounts());
    let content = told(&nimbra, cx, Kind::Inbox);
    let links: Vec<&str> = content
        .conversations
        .iter()
        .map(|c| c.link.as_str())
        .collect();
    let [work, home] = [&ids[0], &ids[1]];
    assert_eq!(
        links[..2],
        [
            format!("nimbra://inbox/{home}?thread=h1"),
            format!("nimbra://inbox/{work}?thread=w1"),
        ]
    );
    assert!(content.conversations[0].unread);
    let colors: Vec<_> = content.conversations.iter().map(|c| &c.color).collect();
    assert!(colors[0].is_some() && colors[0] != colors[1], "{colors:?}");
    assert!(content.accounts.is_empty(), "only what it shows");
}

#[test]
fn the_widgets_count_what_the_badge_counts() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &two_accounts());
    nimbra.update(cx, |n, _| n.settings.dock_badge = false);
    let badge = nimbra.read_with(cx, |n, _| n.badge_count());
    assert!(badge > 0);
    let unread = told(&nimbra, cx, Kind::Unread);
    assert_eq!(unread.count, badge.to_string());
    assert_eq!(told(&nimbra, cx, Kind::Accounts).accounts.len(), 2);
    // A muted account is in none of them.
    nimbra.update(cx, |n, cx| {
        n.settings.muted_accounts.insert(ids[1].clone());
        cx.notify();
    });
    let accounts = drawn(&nimbra, cx, Kind::Accounts).accounts;
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].name, "me@work.example");
    let left = told(&nimbra, cx, Kind::Inbox).conversations;
    assert!(left.iter().all(|c| !c.link.contains("h1")), "{left:?}");
}

#[test]
fn a_widget_follows_what_is_done_in_the_app_once_it_has_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &two_accounts());
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.widgets.told.is_empty(), "none is on the desktop");
        assert!(!n.widgets.followed, "so none is looked at");
    });
    let before = told(&nimbra, cx, Kind::Inbox);
    assert!(before.conversations.iter().any(|c| c.link.contains("w1")));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let row = n.row_of("w1", &account).expect("listed");
        n.remove_quietly(row, mail::Change::Archive, cx);
    });
    let after = drawn(&nimbra, cx, Kind::Inbox);
    assert!(
        after.conversations.iter().all(|c| !c.link.contains("w1")),
        "{after:?}"
    );
}

#[test]
fn a_widget_that_was_taken_away_is_no_longer_followed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &two_accounts());
    told(&nimbra, cx, Kind::Unread);
    told(&nimbra, cx, Kind::Inbox);
    nimbra.update(cx, |n, _| {
        n.widget_gone(Kind::Inbox);
        assert!(n.widgets_count(), "another is still there");
        n.widget_gone(Kind::Unread);
        assert!(!n.widgets_count());
    });
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.widgets.followed));
}

#[test]
fn an_answer_that_comes_late_never_takes_the_place_of_a_newer_one() {
    let mut widgets = super::widget_content::Widgets::default();
    let content = |count: &str| Content {
        count: count.into(),
        ..Content::default()
    };
    assert_eq!(widgets.keep(Kind::Unread, 2, content("5")).count, "5");
    // Begun before it and slower: the widget is told the newer one.
    assert_eq!(widgets.keep(Kind::Unread, 1, content("4")).count, "5");
    assert_eq!(widgets.keep(Kind::Unread, 3, content("6")).count, "6");
}

#[test]
fn a_widget_told_something_new_has_the_others_of_its_kind_drawn_again() {
    let mut widgets = super::widget_content::Widgets::default();
    let content = |count: &str| Content {
        count: count.into(),
        ..Content::default()
    };
    assert!(
        !widgets.outdated(Kind::Inbox, 1, &content("5")),
        "the first"
    );
    widgets.keep(Kind::Inbox, 2, content("5"));
    assert!(!widgets.outdated(Kind::Inbox, 3, &content("5")), "the same");
    assert!(widgets.outdated(Kind::Inbox, 3, &content("6")));
    assert!(
        !widgets.outdated(Kind::Inbox, 1, &content("4")),
        "a late one"
    );
    assert!(
        !widgets.outdated(Kind::Unread, 3, &content("6")),
        "another kind"
    );
}

#[test]
fn a_widget_asking_as_nimbra_opens_waits_for_every_account() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &two_accounts());
    let home = nimbra.update(cx, |n, _| {
        n.launched = std::time::Instant::now();
        n.others.remove(&ids[1]).expect("connected")
    });
    let (answer, content) = std::sync::mpsc::sync_channel(1);
    nimbra.update(cx, |n, cx| n.widget_asked(Kind::Accounts, answer, cx));
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(content.try_recv().is_err(), "an account is missing");
    nimbra.update(cx, |n, _| n.others.insert(ids[1].clone(), home));
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(content.try_recv().expect("the answer").accounts.len(), 2);
}

#[test]
fn an_account_that_never_opens_holds_no_widget_up_and_is_left_out() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &two_accounts());
    nimbra.update(cx, |n, _| {
        n.launched = std::time::Instant::now();
        n.others.remove(&ids[1]);
    });
    let (answer, content) = std::sync::mpsc::sync_channel(1);
    nimbra.update(cx, |n, cx| n.widget_asked(Kind::Accounts, answer, cx));
    for _ in 0..35 {
        cx.executor().advance_clock(accounts::OPENING_LOOK);
        cx.run_until_parked();
    }
    let accounts = content.try_recv().expect("the answer").accounts;
    let names: Vec<_> = accounts.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["me@work.example"]);
}

#[test]
fn mail_from_blocked_senders_hides_none_that_follows_it() {
    let mut app = gpui::TestAppContext::single();
    let fake = server_with("me@work.example", "w0");
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..20 {
        let mut thread = Fake::thread(&format!("ad{i}"), &["INBOX"], now - i * 1_000);
        thread.sender_address = "ads@spam.example".into();
        thread.senders = vec![thread.sender_address.clone()];
        fake.add(thread);
    }
    fake.add(Fake::thread("w1", &["INBOX"], now - 60_000));
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let first = told(&nimbra, cx, Kind::Inbox).conversations;
    assert!(
        first.iter().all(|c| c.link.contains("thread=ad")),
        "{first:?}"
    );
    nimbra.update(cx, |n, _| {
        let store = n.store.clone().expect("open");
        assert!(crate::blocking::set(&store, "ads@spam.example", true).unwrap());
    });
    let left = told(&nimbra, cx, Kind::Inbox).conversations;
    assert!(left[0].link.contains("w1"), "{left:?}");
    assert!(
        left.iter().all(|c| !c.link.contains("thread=ad")),
        "{left:?}"
    );
}

#[test]
fn a_link_to_an_inbox_opens_it_only_for_an_account_of_the_users() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &two_accounts());
    let open = |cx: &mut gpui::VisualTestContext, link: &str| {
        let taken = nimbra.update(cx, |n, cx| n.open_inbox_link(link, cx));
        cx.run_until_parked();
        assert!(nimbra.read_with(cx, |n, _| n.mailbox == View::Inbox));
        (taken, nimbra.read_with(cx, |n, _| n.account_id.clone()))
    };
    assert_eq!(open(cx, "nimbra://inbox"), (true, ids[0].clone()));
    let [work, home] = [&ids[0], &ids[1]].map(|id| format!("nimbra://inbox/{id}"));
    assert_eq!(open(cx, &home), (true, ids[1].clone()));
    // Left on another mailbox, it is still its inbox that opens.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    assert_eq!(open(cx, &work), (true, ids[0].clone()));
    assert_eq!(open(cx, &home), (true, ids[1].clone()));
    for link in [
        "nimbra://inbox/nobody",
        "nimbra://inboxes",
        "nimbra://message/%3Cw1@x.test%3E",
        "mailto:me@work.example",
    ] {
        assert_eq!(open(cx, link), (false, ids[1].clone()), "{link}");
    }
}

/// The conversation open in the reading pane.
fn open_thread(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |n, _| {
        n.opened.as_ref()?;
        n.mails.get(n.selected)?.id.clone()
    })
}

#[test]
fn a_click_on_a_conversation_opens_it_whichever_account_it_is_in() {
    let mut app = gpui::TestAppContext::single();
    let accounts = two_accounts();
    // An id as IMAP's may be: what a link has to escape.
    let odd = "INBOX/1?a&b+c d:7";
    let now = chrono::Utc::now().timestamp_millis();
    accounts[1].add(Fake::thread(odd, &["INBOX"], now));
    let (_one, _, nimbra, cx) = launched_with(&mut app, &accounts);
    let conversations = told(&nimbra, cx, Kind::Inbox).conversations;
    for (row, thread) in [(0, odd), (2, "w1"), (1, "h1")] {
        let link = &conversations[row].link;
        assert!(nimbra.update(cx, |n, cx| n.open_inbox_link(link, cx)));
        cx.run_until_parked();
        assert_eq!(open_thread(&nimbra, cx).as_deref(), Some(thread), "{link}");
    }
}

#[test]
fn a_click_that_opens_nimbra_opens_the_conversation_once_its_account_is_there() {
    for thread in ["w1", "h1"] {
        let mut app = gpui::TestAppContext::single();
        let (one, ids, nimbra, cx) = launched_with(&mut app, &two_accounts());
        let conversations = told(&nimbra, cx, Kind::Inbox).conversations;
        let clicked = conversations.iter().find(|c| c.link.ends_with(thread));
        let link = clicked.expect("listed").link.clone();
        // Closed, then opened by the click: nothing is connected or listed yet.
        let (nimbra, cx) = app.add_window_view(|_, cx| {
            let mut nimbra = Nimbra::new(cx);
            assert!(!nimbra.others.contains_key(&ids[1]));
            assert!(nimbra.open_inbox_link(&link, cx));
            nimbra
        });
        for _ in 0..10 {
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
        }
        assert_eq!(open_thread(&nimbra, cx).as_deref(), Some(thread));
        drop(one);
    }
}

#[test]
fn a_link_to_an_inbox_in_another_space_goes_there_first() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) = super::spaces_tests::launched_in_spaces(&mut app);
    nimbra.update(cx, |n, cx| {
        assert_eq!(n.settings.active_space_id(), work);
        assert!(n.open_inbox_link(&format!("nimbra://inbox/{}", ids[2]), cx));
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), home);
        assert_eq!(n.account_id, ids[2]);
        assert!(n.mailbox == View::Inbox);
    });
}

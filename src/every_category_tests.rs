//! An account whose inbox categories are turned off while one is open under All inboxes:
//! All inboxes opens in its place, whether or not the servers answer.

use super::super::app_tests::{launched_after, left_on_all_inboxes, rows, wait};
use super::*;
use nimbra_core::settings::CategoryStyle;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

/// Three accounts with a message in People each, and People open under All inboxes.
fn people_open(
    app: &mut gpui::TestAppContext,
) -> (
    super::super::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    [Arc<Fake>; 3],
    &mut gpui::VisualTestContext,
) {
    let servers = ["work", "home", "club"].map(|id| {
        let fake = Fake::new(&format!("me@{id}.example"));
        fake.add(Fake::thread(id, &["INBOX", "CATEGORY_PERSONAL"], 1_000));
        fake
    });
    let (one, ids, nimbra, cx) = launched_after(app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    nimbra.update(cx, |n, cx| {
        for id in &ids {
            let on = CategoryStyle::Categories;
            n.settings.inbox_categories.insert(id.clone(), on);
        }
        n.select_mailbox(View::every(View::Primary), cx);
    });
    wait(cx, Duration::from_secs(1));
    assert_eq!(sorted(&nimbra, cx), ["club", "home", "work"]);
    (one, ids, nimbra, servers, cx)
}

fn sorted(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let mut rows = rows(nimbra, cx);
    rows.sort();
    rows
}

#[test]
fn a_category_turned_off_opens_all_inboxes_in_its_place() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, servers, cx) = people_open(&mut app);
    for server in &servers {
        server.offline.store(true, SeqCst);
    }
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[2], CategoryStyle::Off, cx);
        n.reload(cx);
    });
    wait(cx, Duration::from_secs(60));
    let mailbox = nimbra.read_with(cx, |n, _| n.mailbox);
    assert_eq!(mailbox, View::ALL_INBOXES);
    assert_eq!(sorted(&nimbra, cx), ["club", "home", "work"]);
    // Opened again with no server to ask: nothing kept has its mail, while the remaining
    // accounts' kept mail stays listed.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Primary), cx));
    wait(cx, Duration::from_secs(60));
    let listed = sorted(&nimbra, cx);
    assert!(listed.is_empty(), "{listed:?}");
    for server in &servers {
        server.offline.store(false, SeqCst);
    }
    nimbra.update(cx, |n, cx| n.reload(cx));
    wait(cx, Duration::from_secs(5));
    assert_eq!(sorted(&nimbra, cx), ["home", "work"]);
}

#[test]
fn a_category_turned_off_for_one_without_it_open_changes_only_what_is_kept() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, _, cx) = people_open(&mut app);
    nimbra.update(cx, |n, cx| {
        let people = View::every(View::Primary);
        let lists = vec![(people, Vec::new()), (View::ALL_INBOXES, Vec::new())];
        let kept = spaces::SpaceLists {
            lists,
            all_inboxes_whole: false,
        };
        n.space_lists.insert("other".into(), kept);
        let pages = HashMap::from([(ids[0].clone(), "next".to_string())]);
        n.set_all_pages(people, pages);
        n.more_failed.insert(people);
        // One that never had it gets other categories: nothing of People goes.
        let styles = &mut n.settings.inbox_categories;
        styles.insert(ids[2].clone(), CategoryStyle::Off);
        n.set_categories(&ids[2], CategoryStyle::ImportantOther, cx);
        assert_eq!(n.mailbox, people);
        assert!(n.all_next.contains_key(&people));
        assert!(n.next_pages.contains_key(&people));
        assert_eq!(n.space_lists["other"].lists.len(), 2);
        // It gets People as well: still open, and what was kept of it goes.
        n.set_categories(&ids[2], CategoryStyle::Categories, cx);
        assert_eq!(n.mailbox, people);
        assert!(n.cache.contains_key(&View::ALL_INBOXES));
        assert!(
            !n.all_next.contains_key(&people)
                && !n.next_pages.contains_key(&people)
                && !n.more_failed.contains(&people)
                && !n.every_reached.contains_key(&people)
        );
        let left: Vec<View> = n.space_lists["other"].lists.iter().map(|l| l.0).collect();
        assert_eq!(left, [View::ALL_INBOXES]);
    });
}

#[test]
fn a_category_turned_off_is_not_brought_back_with_an_account() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, servers, cx) = people_open(&mut app);
    nimbra.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
    wait(cx, Duration::from_secs(5));
    for server in &servers {
        server.offline.store(true, SeqCst);
    }
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[2], CategoryStyle::Off, cx)
    });
    nimbra.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
    wait(cx, Duration::from_secs(60));
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Primary), cx));
    wait(cx, Duration::from_secs(60));
    let listed = sorted(&nimbra, cx);
    assert!(listed.is_empty(), "{listed:?}");
    for server in &servers {
        server.offline.store(false, SeqCst);
    }
    nimbra.update(cx, |n, cx| n.reload(cx));
    wait(cx, Duration::from_secs(5));
    assert_eq!(sorted(&nimbra, cx), ["home", "work"]);
}

#[test]
fn returning_to_an_account_without_categories_keeps_an_all_inboxes_category() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, _, cx) = people_open(&mut app);
    // Active account (ids[0]) has categories Off while ids[1] still has Categories on.
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[0], CategoryStyle::Off, cx);
        n.select_mailbox(View::every(View::Primary), cx);
    });
    wait(cx, Duration::from_secs(1));
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.mailbox),
        View::every(View::Primary)
    );
    // Switch to another account, then back to ids[0]: LeftView restores Every(Primary).
    nimbra.update(cx, |n, cx| n.switch_account(ids[2].clone(), cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| n.switch_account(ids[0].clone(), cx));
    wait(cx, Duration::from_secs(1));
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.mailbox),
        View::every(View::Primary)
    );
}

#[test]
fn importing_a_backup_that_turns_off_categories_leaves_the_open_all_inboxes_category() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, _, cx) = people_open(&mut app);
    let people = View::every(View::Primary);
    let backup = nimbra.read_with(cx, |n, _| {
        let mut settings = n.settings.clone();
        settings
            .inbox_categories
            .insert(ids[2].clone(), CategoryStyle::Off);
        let bytes = nimbra_core::backup::export(&settings, Default::default()).expect("exported");
        nimbra_core::backup::Backup::read(&bytes).expect("a backup")
    });
    nimbra.update(cx, |n, cx| n.import_backup(&backup, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::ALL_INBOXES);
        assert!(!n.cache.contains_key(&people));
    });
}

#[test]
fn group_by_sender_ignores_pending_changes_from_an_account_without_the_category() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, _, cx) = people_open(&mut app);
    nimbra.update(cx, |n, cx| {
        n.set_categories(&ids[2], CategoryStyle::Off, cx);
        n.select_mailbox(View::every(View::Primary), cx);
    });
    wait(cx, Duration::from_secs(1));
    assert_eq!(sorted(&nimbra, cx), ["home", "work"]);
    nimbra.update(cx, |n, cx| {
        n.look.group_by_sender = true;
        let mut mail = n.mails[0].clone();
        mail.id = Some("club_pending".into());
        mail.account = Some(ids[2].clone());
        n.pending.add(View::Primary, &ids[2], &mail);
        n.list_whole_groups();
        cx.notify();
    });
    cx.run_until_parked();
    let listed = sorted(&nimbra, cx);
    assert!(!listed.contains(&"club_pending".to_string()), "{listed:?}");
    assert!(listed.contains(&"home".to_string()) && listed.contains(&"work".to_string()));
}

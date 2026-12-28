//! The list keeps its place: a check for new mail, whenever it comes, neither shortens the
//! list as far as it was scrolled nor moves what is on screen (in GPUI's test app, with
//! servers in memory, as `app_tests`).

use super::app_tests::{downloaded, launched_after, launched_with, left_on_all_inboxes, rows};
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

/// `{name}0` to `{name}{count - 1}`.
fn named(name: &str, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{name}{i}")).collect()
}

/// New mail, which the change feed tells of.
fn arrives(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, fake: &Fake, id: &str) {
    downloaded(nimbra, cx);
    let now = chrono::Utc::now().timestamp_millis();
    fake.add(Fake::thread(id, &["INBOX"], now));
    fake.changes.lock().unwrap().threads = vec![id.to_string()];
}

/// Loads pages until at least `count` conversations are listed.
fn list_down_to(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, count: usize) {
    for _ in 0..200 {
        if rows(nimbra, cx).len() >= count {
            return;
        }
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        cx.run_until_parked();
    }
    panic!("only {} listed", rows(nimbra, cx).len());
}

fn check(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    cx.run_until_parked();
}

#[test]
fn a_check_keeps_a_long_list_as_far_as_it_was_scrolled() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&nimbra, cx, 600);
    let listed = rows(&nimbra, cx);
    check(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx).len(), listed.len());
    assert_eq!(rows(&nimbra, cx), listed);
    // The next pages go on from there, with no gap and nothing twice.
    list_down_to(&nimbra, cx, 900);
    assert_eq!(rows(&nimbra, cx), named("t", 900));
}

#[test]
fn a_check_takes_out_what_is_gone_however_far_down() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&nimbra, cx, 600);
    let listed = rows(&nimbra, cx);
    downloaded(&nimbra, cx);
    fake.threads.lock().unwrap().retain(|t| t.id != "t550");
    fake.changes.lock().unwrap().threads = vec!["t550".to_string()];
    check(&nimbra, cx);
    let now = rows(&nimbra, cx);
    assert!(!now.contains(&"t550".to_string()));
    assert!(now.len() >= listed.len() - 1, "{}", now.len());
}

#[test]
fn a_page_that_comes_while_a_check_is_on_its_way_stays() {
    let fake = inbox_of("me@example.com", "t", 400);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&nimbra, cx, 100);
    let before = rows(&nimbra, cx).len();
    // The check has read the list as deep as it was; the page is in before its answer.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.refresh(cx);
        assert!(nimbra.fetching());
        nimbra.load_more(cx);
        assert!(nimbra.loading_more);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(listed.len() > before, "{} of {before}", listed.len());
    assert_eq!(listed, named("t", listed.len()));
    list_down_to(&nimbra, cx, 400);
    assert_eq!(rows(&nimbra, cx), named("t", 400));
}

/// Where conversation `id`'s row is on screen, from the top of the list's view.
fn on_screen(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, id: &str) -> f32 {
    nimbra.read_with(cx, |nimbra, _| {
        let slots = nimbra.list_slots(&nimbra.visible());
        let k = slots
            .iter()
            .position(|s| {
                matches!(*s, super::list::Slot::Row(i) if nimbra.mails[i].id.as_deref() == Some(id))
            })
            .expect("listed");
        super::list::slot_top(&slots, k, nimbra.row_text().height())
            + from_screen(nimbra.list_scroll.offset().y)
    })
}

#[test]
fn new_mail_above_moves_nothing_on_screen_unless_at_the_top() {
    let fake = inbox_of("me@example.com", "t", 300);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&nimbra, cx, 200);
    let scroll = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| from_screen(nimbra.list_scroll.offset().y))
    };
    // At the top, it shows there.
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.list_laid_out()));
    arrives(&nimbra, cx, &fake, "n1");
    check(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx)[0], "n1");
    assert_eq!(scroll(&nimbra, cx), 0.);
    // Further down, the rows on screen stay where they are.
    nimbra.update(cx, |nimbra, cx| {
        let row_h = nimbra.row_text().height();
        let to = gpui::point(px(0.), to_screen(-60. * row_h));
        nimbra.list_scroll.set_offset(to);
        cx.notify();
    });
    cx.run_until_parked();
    let before = on_screen(&nimbra, cx, "t62");
    arrives(&nimbra, cx, &fake, "n2");
    check(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx)[0], "n2");
    let after = on_screen(&nimbra, cx, "t62");
    assert!((after - before).abs() < 1., "from {before} to {after}");
    // Nor without the kept mail, where the change feed is put into the list itself.
    nimbra.update(cx, |nimbra, _| {
        nimbra.dbs.clear();
        let record = nimbra.record_for(nimbra.mailbox);
        nimbra.synced_to.insert(record, "1".into());
        nimbra.paged.insert(nimbra.mailbox);
    });
    arrives(&nimbra, cx, &fake, "n3");
    check(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx)[0], "n3");
    let after = on_screen(&nimbra, cx, "t62");
    assert!((after - before).abs() < 1., "from {before} to {after}");
}

#[test]
fn a_check_keeps_all_inboxes_as_far_as_they_were_scrolled() {
    let work = inbox_of("me@work.example", "w", 800);
    let home = inbox_of("me@home.example", "h", 800);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    list_down_to(&nimbra, cx, 1200);
    let of = |listed: &[String], name: &str| {
        listed
            .iter()
            .filter(|id| id.starts_with(name))
            .cloned()
            .collect::<Vec<_>>()
    };
    let listed = rows(&nimbra, cx);
    check(&nimbra, cx);
    let now = rows(&nimbra, cx);
    assert!(
        now.len() >= listed.len(),
        "{} of {}",
        now.len(),
        listed.len()
    );
    list_down_to(&nimbra, cx, 1600);
    let all = rows(&nimbra, cx);
    assert_eq!(of(&all, "w"), named("w", 800));
    assert_eq!(of(&all, "h"), named("h", 800));
}

#[test]
fn offline_an_account_that_opens_late_brings_its_kept_mail_to_all_inboxes() {
    let servers = [
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert!(rows(&nimbra, cx).contains(&"h0".to_string()));
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    // The second's connection and store let go, as at launch before its sign-in is found.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.others.remove(&ids[1]);
        nimbra.other_stores.remove(&ids[1]);
        nimbra.forget_db(&ids[1]);
        nimbra.forget_every();
        nimbra.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(listed.contains(&"w0".to_string()));
    assert!(!listed.contains(&"h0".to_string()));
    for fake in &servers {
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // A click asked for a conversation that no kept mail has.
    let wanted = mailbox::Wanted {
        account: ids[1].clone(),
        id: "new".into(),
        listings: 1,
    };
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_when_listed = Some(wanted.clone());
        nimbra.connect_others(cx);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(listed.contains(&"w0".to_string()));
    assert!(listed.contains(&"h0".to_string()));
    // No server has listed anything: it is still asked for.
    let still = nimbra.read_with(cx, |nimbra, _| nimbra.open_when_listed.clone());
    assert_eq!(still, Some(wanted));
}

#[test]
fn a_click_that_opens_nimbra_opens_mail_that_came_while_it_was_closed() {
    let servers = [
        inbox_of("me@work.example", "w", 3),
        inbox_of("me@home.example", "h", 3),
        inbox_of("me@club.example", "c", 3),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, closed, cx) = launched_with(&mut app, &servers);
    // No kept mail has it, only the checks of its account.
    arrives(&closed, cx, &servers[2], "new");
    let (nimbra, cx) = app.add_window_view(|_, cx| {
        let mut nimbra = Nimbra::new(cx);
        nimbra.open_thread(format!("acct:{}:new", ids[2]), cx);
        nimbra
    });
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.opened.is_some());
        assert_eq!(nimbra.mails[nimbra.selected].id.as_deref(), Some("new"));
    });
}

#[test]
fn a_check_started_before_an_account_connected_leaves_its_mail() {
    let servers = [
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) =
        launched_after(&mut app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert!(rows(&nimbra, cx).contains(&"h0".to_string()));
    // The check asks the first account alone: the second connects right after it starts.
    nimbra.update(cx, |nimbra, cx| {
        let second = nimbra.others.remove(&ids[1]).expect("connected");
        nimbra.refresh(cx);
        assert!(nimbra.fetching());
        nimbra.others.insert(ids[1].clone(), second);
    });
    // At every step: gone for a moment would be a flicker.
    while cx.executor().tick() {
        assert!(rows(&nimbra, cx).contains(&"h0".to_string()));
    }
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.fetching()));
}

#[test]
fn the_row_lit_for_space_comes_into_view_once_as_it_lights() {
    let fake = inbox_of("me@example.com", "t", 300);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    list_down_to(&nimbra, cx, 200);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.list_laid_out()));
    let view_h = nimbra.read_with(cx, |nimbra, _| nimbra.list_scroll.bounds().size.height);
    let view_h = from_screen(view_h);
    let unread_only = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, id: &str| {
        nimbra.update(cx, |nimbra, cx| {
            for m in &mut nimbra.mails {
                m.unread = m.id.as_deref() == Some(id);
            }
            cx.notify();
        });
        cx.run_until_parked();
    };
    // Far below the window, nothing open, the switch off: the list stays at the top.
    unread_only(&nimbra, cx, "t150");
    assert!(on_screen(&nimbra, cx, "t150") > view_h);
    // On, the row lights, and the list goes down to it.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.settings.space_next_unread = true;
        cx.notify();
    });
    cx.run_until_parked();
    let lit = nimbra.read_with(cx, |nimbra, _| {
        let i = nimbra.space_start().expect("lit");
        nimbra.mails[i].id.clone()
    });
    assert_eq!(lit.as_deref(), Some("t150"));
    let top = on_screen(&nimbra, cx, "t150");
    assert!((0.0..=view_h).contains(&top), "{top} of {view_h}");
    // Only as it lights: scrolled back up, and the lit row moving on, the list stays put.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.list_scroll.set_offset(gpui::point(px(0.), px(0.)));
        cx.notify();
    });
    cx.run_until_parked();
    unread_only(&nimbra, cx, "t180");
    assert!(on_screen(&nimbra, cx, "t180") > view_h);
}

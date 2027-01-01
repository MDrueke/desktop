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

/// Steps down a long list until it moves: how far it moved, its height and a row's, and how
/// many more steps leave it still.
fn stepped_past_the_bottom(landing: crate::list_look::Landing) -> (f32, f32, f32, usize) {
    let fake = inbox_of("me@example.com", "t", 60);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, _| nimbra.look.landing = landing);
    let step = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| nimbra.step(1, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |nimbra, _| -from_screen(nimbra.list_scroll.offset().y))
    };
    let moved = (0..40).map(|_| step(cx)).find(|to| *to > 0.);
    let moved = moved.expect("the list moves");
    let still = (0..40).take_while(|_| step(cx) == moved).count();
    nimbra.read_with(cx, |nimbra, _| {
        let view = from_screen(nimbra.list_scroll.bounds().size.height);
        (moved, view, nimbra.row_height(), still)
    })
}

#[test]
fn stepping_past_the_bottom_lands_where_it_is_set_to() {
    use crate::list_look::Landing;
    // By a row each time.
    let (moved, _, row, still) = stepped_past_the_bottom(Landing::Bottom);
    assert!(moved < row + 20., "{moved}");
    assert_eq!(still, 0);
    // Then the rows of the half below are gone through with the list still.
    let (moved, view, row, half) = stepped_past_the_bottom(Landing::Middle);
    assert!(moved > view / 3. && moved < view * 0.6, "{moved} of {view}");
    assert!(half >= ((view / 2. - row) / (row + 10.)) as usize, "{half}");
    // And nearly all of them from the top.
    let (moved, view, _, whole) = stepped_past_the_bottom(Landing::Top);
    assert!(moved > view * 0.7, "{moved} of {view}");
    assert!(whole > half, "{whole}, not more than {half}");
}

/// The further down a mailbox kept here, the more rows a page has, so its end is a few pages
/// away; every conversation is listed once, in order, and the copy kept for a later return
/// has each page as it comes.
#[test]
fn the_pages_of_a_long_kept_list_grow_and_its_copy_has_them() {
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    downloaded(&nimbra, cx);
    let mut pages = Vec::new();
    for _ in 0..40 {
        let before = rows(&nimbra, cx).len();
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        cx.run_until_parked();
        let page = rows(&nimbra, cx).len() - before;
        if page == 0 {
            break;
        }
        pages.push(page);
        nimbra.read_with(cx, |nimbra, _| {
            let ids = |mails: &[Mail]| mails.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
            let kept = &nimbra.cache[&nimbra.mailbox];
            assert_eq!(ids(kept), ids(&nimbra.listed_light()));
        });
    }
    assert_eq!(rows(&nimbra, cx), named("t", 900));
    assert!(pages.len() < 12, "{pages:?}");
    assert!(pages.iter().any(|&page| page >= 200), "{pages:?}");
}

/// The same under All inboxes: larger pages, each account's mail in its place, none twice.
#[test]
fn the_pages_of_all_inboxes_grow_too() {
    let servers = [
        inbox_of("me@work.example", "w", 500),
        inbox_of("me@home.example", "h", 400),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_after(&mut app, &servers, |ids| {
        left_on_all_inboxes(&ids[0]);
    });
    downloaded(&nimbra, cx);
    let mut pages = 0;
    while rows(&nimbra, cx).len() < 900 {
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        cx.run_until_parked();
        pages += 1;
        assert!(pages < 14, "{} listed", rows(&nimbra, cx).len());
    }
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.mailbox.is_every());
        let newest_first = |two: &[Mail]| two[0].timestamp_ms >= two[1].timestamp_ms;
        assert!(nimbra.mails.windows(2).all(newest_first));
    });
    let mut listed = rows(&nimbra, cx);
    listed.sort();
    listed.dedup();
    assert_eq!(listed.len(), 900, "none twice");
}

/// The scroll bar's thumb held at the bottom goes all the way down a list, each page
/// followed as it lands, with the pointer still.
#[test]
fn the_scroll_bar_held_at_the_bottom_reaches_the_end() {
    struct Bars;
    impl Drop for Bars {
        fn drop(&mut self) {
            crate::scrollbars::set_shown(false);
        }
    }
    let fake = inbox_of("me@example.com", "t", 900);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    downloaded(&nimbra, cx);
    let _bars = Bars;
    crate::scrollbars::set_shown(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let list = nimbra.read_with(cx, |nimbra, _| nimbra.list_scroll.bounds());
    let at = |y: gpui::Pixels| gpui::point(list.right() - px(7.), y);
    let left = gpui::MouseButton::Left;
    cx.simulate_mouse_down(at(list.top() + px(10.)), left, gpui::Modifiers::none());
    cx.simulate_mouse_move(at(list.bottom()), left, gpui::Modifiers::none());
    super::app_tests::frames(cx, 60);
    assert_eq!(rows(&nimbra, cx).len(), 900, "all of it listed");
    nimbra.read_with(cx, |nimbra, _| {
        let scroll = &nimbra.list_scroll;
        assert_eq!(scroll.offset().y, -scroll.max_offset().y, "at its end");
    });
    cx.simulate_mouse_up(at(list.bottom()), left, gpui::Modifiers::none());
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

/// Unread picked while the count says there are some and none is listed yet.
fn seeking(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
    nimbra.read_with(cx, |nimbra, _| nimbra.seeking_unread())
}

#[test]
fn unread_mail_further_down_is_loaded_when_unread_is_picked() {
    let fake = inbox_of("me@example.com", "t", 400);
    for thread in fake.threads.lock().unwrap().iter_mut() {
        if thread.id == "t300" {
            // Unread in its message's labels too, which its listed row goes by.
            *thread = Fake::thread("t300", &["INBOX", "UNREAD"], thread.timestamp_ms);
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.mails.len() < 300, "{} listed", nimbra.mails.len());
        assert_eq!(nimbra.unread_shown(), 1);
        nimbra.set_unread_only(true, cx);
        // The list stays, with its filters and rows on their way.
        assert!(nimbra.seeking_unread());
        assert!(!nimbra.list_slots(&nimbra.visible()).is_empty());
    });
    cx.run_until_parked();
    for _ in 0..40 {
        if !seeking(&nimbra, cx) {
            break;
        }
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        cx.run_until_parked();
    }
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.unread_only));
    let listed = nimbra.read_with(cx, |nimbra, _| {
        let ids = nimbra.visible().into_iter();
        ids.map(|i| nimbra.mails[i].id.clone().unwrap_or_default())
            .collect::<Vec<_>>()
    });
    assert_eq!(listed, ["t300"]);
}

#[test]
fn looking_for_unread_mail_ends_back_in_all() {
    let fake = inbox_of("me@example.com", "t", 200);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let pick = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            // A count that is behind: nothing is unread.
            nimbra.counts.insert("INBOX".into(), (3, 200));
            nimbra.set_unread_only(true, cx);
            assert!(nimbra.seeking_unread());
        });
    };
    let in_all = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.unread_only));
    };
    // A page that does not load: not asked for again and again behind a loading screen.
    pick(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.more_failed.insert(nimbra.mailbox);
        assert!(!nimbra.seeking_unread() && !nimbra.holding_unlisted());
        cx.notify();
    });
    in_all(cx);
    // No more pages.
    nimbra.update(cx, |nimbra, _| nimbra.more_failed.clear());
    pick(cx);
    for _ in 0..40 {
        if !seeking(&nimbra, cx) {
            break;
        }
        nimbra.update(cx, |nimbra, cx| nimbra.load_more(cx));
        cx.run_until_parked();
    }
    in_all(cx);
}

/// Under Unread, the unread conversations of `opened` opened one after the other, the split
/// view closed on the last one or not: what is listed there then, and once Unread is picked
/// again.
fn read_under_unread(keep_read: bool, opened: &[&str], leave: bool) -> (Vec<String>, Vec<String>) {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for (n, id) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        let labels: &[&str] = match id {
            "d" => &["INBOX"],
            _ => &["INBOX", "UNREAD"],
        };
        fake.add(Fake::thread(id, labels, now - (n as i64 + 1) * 60_000));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let listed = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let rows = nimbra.visible().into_iter();
            rows.map(|i| nimbra.mails[i].id.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        })
    };
    nimbra.update(cx, |nimbra, cx| {
        nimbra.look.keep_read = keep_read;
        nimbra.set_unread_only(true, cx);
    });
    cx.run_until_parked();
    for id in opened {
        nimbra.update(cx, |nimbra, cx| {
            let row = nimbra
                .mails
                .iter()
                .position(|m| m.id.as_deref() == Some(*id));
            let row = row.expect("listed");
            nimbra.click_row(row, Default::default(), 1, cx);
            nimbra.set_unread(row, false, cx);
        });
        cx.run_until_parked();
    }
    if leave {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.reader_idle = true;
            cx.notify();
        });
        cx.run_until_parked();
    }
    let read = listed(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.set_unread_only(false, cx);
        nimbra.set_unread_only(true, cx);
    });
    cx.run_until_parked();
    (read, listed(cx))
}

#[test]
fn mail_read_under_unread_stays_there_until_it_is_come_back_to() {
    let (read, back) = read_under_unread(true, &["a", "b", "c"], false);
    assert_eq!(read, ["a", "b", "c", "e"], "never d, read before");
    assert_eq!(back, ["e"]);
}

#[test]
fn all_read_under_unread_and_the_last_one_closed_they_are_still_listed() {
    let (read, back) = read_under_unread(true, &["a", "b", "c", "e"], true);
    assert_eq!(read, ["a", "b", "c", "e"]);
    // Nothing is unread to come back to: Unread stays, with nothing listed.
    assert!(back.is_empty(), "{back:?}");
}

#[test]
fn mail_read_under_unread_goes_with_the_switch_off() {
    let (read, _) = read_under_unread(false, &["a", "b", "c"], false);
    assert_eq!(read, ["c", "e"], "the open one, and the one unread");
}

#[test]
fn mail_read_under_unread_is_gone_once_another_account_was_shown() {
    let now = chrono::Utc::now().timestamp_millis();
    let account = |address: &str, first: &str| {
        let fake = Fake::new(address);
        for n in 1..=4 {
            fake.add(Fake::thread(
                &format!("{first}{n}"),
                &["INBOX", "UNREAD"],
                now - n * 60_000,
            ));
        }
        fake
    };
    let mut app = gpui::TestAppContext::single();
    let accounts = [
        account("work@example.com", "w"),
        account("home@example.com", "h"),
    ];
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &accounts);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.look.keep_read = true;
        nimbra.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let show = |at: usize, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[at].clone(), cx));
        cx.run_until_parked();
    };
    show(0, cx);
    let listed = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let rows = nimbra.visible().into_iter();
            rows.map(|i| nimbra.mails[i].id.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        })
    };
    nimbra.update(cx, |nimbra, cx| nimbra.set_unread_only(true, cx));
    cx.run_until_parked();
    for row in 0..3 {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.click_row(row, Default::default(), 1, cx);
            nimbra.set_unread(row, false, cx);
        });
        cx.run_until_parked();
    }
    assert_eq!(listed(cx), ["w1", "w2", "w3", "w4"]);
    show(1, cx);
    show(0, cx);
    assert_eq!(listed(cx), ["w4"], "not even the last one opened");
    // The keys go on from what is listed.
    nimbra.update(cx, |nimbra, cx| nimbra.step(1, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.mails[nimbra.selected].id.as_deref(), Some("w4"));
        assert!(!nimbra.reader_idle, "it opens");
    });
}

/// Under Unread with the switch on, the newest conversation opened last, then `away` and back
/// to the Inbox: what is listed there.
fn back_under_unread(away: fn(&mut Nimbra, &mut Context<Nimbra>)) -> Vec<String> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for (n, id) in ["a", "b", "c"].into_iter().enumerate() {
        fake.add(Fake::thread(
            id,
            &["INBOX", "UNREAD"],
            now - (n as i64 + 1) * 60_000,
        ));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.look.keep_read = true;
        nimbra.set_unread_only(true, cx);
    });
    cx.run_until_parked();
    for row in [1, 0] {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.click_row(row, Default::default(), 1, cx);
            nimbra.set_unread(row, false, cx);
        });
        cx.run_until_parked();
    }
    let listed = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let rows = nimbra.visible().into_iter();
            rows.map(|i| nimbra.mails[i].id.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(listed(cx), ["a", "b", "c"], "read here, and still listed");
    nimbra.update(cx, away);
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    listed(cx)
}

#[test]
fn mail_read_under_unread_is_gone_once_another_mailbox_was_shown() {
    let back = back_under_unread(|nimbra, cx| nimbra.select_mailbox(View::Starred, cx));
    assert_eq!(back, ["c"]);
}

#[test]
fn mail_read_under_unread_is_gone_once_its_mailbox_is_picked_again() {
    assert_eq!(back_under_unread(|_, _| {}), ["c"]);
}

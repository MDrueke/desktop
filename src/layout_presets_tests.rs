//! The layout presets (`layout_presets.rs`), and the pieces of a layout that are settings of
//! their own: words on the toolbar, column titles, checkboxes, names, and star or flag.

use super::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use super::app_tests::{OneApp, launched_with, open_the_top};
use super::layout_presets::Layout;
use super::*;
use crate::list_look::{Density, ListLook, MailboxNames, Mark};
use crate::shortcuts::Preset;
use nimbra_core::settings::ThemeColors;

fn launched(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    for (id, at) in [("t1", 3_000), ("t2", 2_000), ("t3", 1_000)] {
        fake.add(nimbra_core::testing::Fake::thread(id, &["INBOX"], at));
    }
    let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
    screen_reader_on(cx);
    redraw(cx);
    (one, nimbra, cx)
}

fn use_layout(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, app: Preset) {
    nimbra.update(cx, |n, cx| n.use_layout(app, cx));
    redraw(cx);
}

fn nearest(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (Preset, usize) {
    nimbra.read_with(cx, |n, _| Layout::now(n).nearest())
}

fn shows(cx: &mut gpui::VisualTestContext, id: &str) -> bool {
    A11yTree::of(cx).by_element_id(id).is_some()
}

#[test]
fn nimbra_starts_as_itself_and_each_app_is_its_own_layout() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    assert_eq!(nearest(&nimbra, cx), (Preset::Nimbra, 0));
    for app in Layout::PRESETS {
        use_layout(&nimbra, cx, app);
        assert_eq!(nearest(&nimbra, cx), (app, 0));
    }
    use_layout(&nimbra, cx, Preset::Nimbra);
    assert_eq!(nearest(&nimbra, cx), (Preset::Nimbra, 0));
}

#[test]
fn a_layout_leaves_the_rest_of_the_list_alone_and_can_be_changed_after() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    nimbra.update(cx, |n, cx| {
        let look = ListLook {
            starred_first: true,
            keep_read: true,
            ..n.look
        };
        n.set_look(look, cx);
    });
    use_layout(&nimbra, cx, Preset::Outlook);
    assert!(nimbra.read_with(cx, |n, _| n.look.starred_first && n.look.keep_read));
    nimbra.update(cx, |n, cx| {
        let look = ListLook {
            checkboxes: true,
            ..n.look
        };
        n.set_look(look, cx);
    });
    assert_eq!(nearest(&nimbra, cx), (Preset::Outlook, 1));
}

#[test]
fn a_list_of_the_other_kind_has_nowhere_to_go_back_or_forward_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    nimbra.update(cx, |n, cx| {
        n.reader_idle = false;
        n.open(1);
        n.open(2);
        n.forward.push(0);
        assert!(n.can_go_back() && n.can_go_forward());
        // Outlook's lists each email on its own: the rows before are gone.
        n.use_layout(Preset::Outlook, cx);
        assert!(!n.can_go_back() && !n.can_go_forward());
    });
    redraw(cx);
}

#[test]
fn an_inbox_listed_the_other_way_is_loading_not_empty() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    nimbra.update(cx, |n, cx| {
        assert!(n.any_visible(), "the inbox has mail");
        n.use_layout(Preset::Outlook, cx);
        // Its emails one by one are not on this computer yet: that is not Inbox zero.
        assert!(n.status == Status::Loading && !n.any_visible());
        assert!(!n.zero_while_loading());
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.any_visible()));
}

#[test]
fn a_preset_leaves_the_colors_alone() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    for colors in [ThemeColors::Nimbra, ThemeColors::Nord] {
        nimbra.update(cx, |n, cx| n.set_theme_colors(colors, cx));
        for app in Layout::PRESETS {
            use_layout(&nimbra, cx, app);
            assert_eq!(nimbra.read_with(cx, |n, _| n.settings.theme_colors), colors);
        }
    }
}

#[test]
fn the_flag_and_the_mailbox_names_are_chosen_apart() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    let mut titles = |names: MailboxNames, mark: Mark| {
        nimbra.update(cx, |n, cx| {
            let look = ListLook {
                names,
                mark,
                ..n.look
            };
            n.set_look(look, cx);
            [View::Starred, View::Trash].map(|view| n.title(view).to_string())
        })
    };
    assert_eq!(
        titles(MailboxNames::Nimbra, Mark::Flag),
        ["Flagged", "Trash"]
    );
    assert_eq!(
        titles(MailboxNames::Outlook, Mark::Star),
        ["Starred", "Deleted Items"]
    );
}

#[test]
fn outlook_has_words_and_answers_on_the_toolbar_and_columns_over_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_resize(gpui::size(px(1400.), px(900.)));
    open_the_top(cx);
    redraw(cx);
    assert!(!shows(cx, "toolbar-reply"));
    assert!(cx.debug_bounds("column-titles").is_none());
    use_layout(&nimbra, cx, Preset::Outlook);
    open_the_top(cx);
    redraw(cx);
    assert!(cx.debug_bounds("column-titles").is_some());
    assert!(shows(cx, "toolbar-reply-all") && shows(cx, "toolbar-forward"));
    let reply = A11yTree::of(cx)
        .by_element_id("toolbar-reply")
        .expect("Reply on the toolbar");
    press(cx, &reply);
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.compose.is_some()));
}

#[test]
fn the_toolbar_drops_its_words_where_there_is_no_room() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    use_layout(&nimbra, cx, Preset::Outlook);
    let words = |cx: &mut gpui::VisualTestContext, pane: f32| {
        nimbra.read_with(cx, |n, cx| {
            let words = n.toolbar_words(pane, cx);
            (words.first, words.answers, words.last)
        })
    };
    assert_eq!(words(cx, 2_000.), (true, true, true));
    assert_eq!(words(cx, 200.), (false, false, false));
    // The words on the right go first, then the answers, then Done's.
    let mut seen = vec![(true, true, true)];
    for pane in (200..2_000).rev().step_by(10) {
        let now = words(cx, pane as f32);
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    assert_eq!(
        seen,
        [
            (true, true, true),
            (true, true, false),
            (true, false, false),
            (false, false, false),
        ]
    );
}

#[test]
fn only_rows_of_one_line_have_column_titles() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    use_layout(&nimbra, cx, Preset::Outlook);
    assert!(cx.debug_bounds("column-titles").is_some());
    nimbra.update(cx, |n, cx| {
        let look = ListLook {
            density: Density::Default,
            ..n.look
        };
        n.set_look(look, cx);
    });
    redraw(cx);
    assert!(cx.debug_bounds("column-titles").is_none());
}

#[test]
fn the_mailboxes_take_the_names_chosen() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    let views = [View::Sent, View::Done, View::Spam, View::Trash, View::Inbox];
    let mut named = |names: MailboxNames| {
        nimbra.update(cx, |n, cx| {
            n.set_look(ListLook { names, ..n.look }, cx);
            views.map(|view| n.title(view).to_string())
        })
    };
    let own = named(MailboxNames::Nimbra);
    assert_eq!(
        named(MailboxNames::Outlook)[..4],
        ["Sent Items", "Archive", "Junk Email", "Deleted Items"]
    );
    let apple = named(MailboxNames::AppleMail);
    assert_eq!(apple[1..3], ["Archive", "Junk"]);
    assert_eq!((&apple[0], &apple[3..]), (&own[0], &own[3..]));
}

#[test]
fn the_star_is_a_flag_in_apple_mails_and_outlooks_presets() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    // The toolbar's button, the mailbox, the row menu's item with its icon, and the shortcut.
    let mut said = |app: Preset| {
        use_layout(&nimbra, cx, app);
        open_the_top(cx);
        redraw(cx);
        let button = A11yTree::of(cx)
            .by_element_id("star")
            .and_then(|node| node.label().map(str::to_string));
        let (icon, item) = menus::RowAction::Star.label();
        let shortcut = crate::shortcuts::find("toggle-star").expect("the star's shortcut");
        [
            button.expect("the star on the toolbar"),
            nimbra.read_with(cx, |n, _| n.title(View::Starred).to_string()),
            icon.to_string(),
            item.to_string(),
            shortcut.name().to_string(),
        ]
    };
    let star = ["Star", "Starred", "star", "Star", "Star"].map(String::from);
    let flag = ["Flag", "Flagged", "flag", "Flag", "Flag"].map(String::from);
    assert_eq!(said(Preset::Nimbra), star);
    assert_eq!(said(Preset::Outlook), flag);
    assert_eq!(said(Preset::Nimbra), star);
    assert_eq!(said(Preset::AppleMail), flag);
}

#[test]
fn a_flag_is_the_servers_star_both_ways() {
    let mut app = gpui::TestAppContext::single();
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    // Flagged in another app; then one that isn't.
    fake.add(nimbra_core::testing::Fake::thread(
        "flagged",
        &["INBOX", "STARRED"],
        2_000,
    ));
    fake.add(nimbra_core::testing::Fake::thread(
        "plain",
        &["INBOX"],
        3_000,
    ));
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    screen_reader_on(cx);
    use_layout(&nimbra, cx, Preset::Outlook);
    let starred = nimbra.read_with(cx, |n, _| {
        n.mails.iter().map(|m| m.starred).collect::<Vec<_>>()
    });
    assert_eq!(starred, [false, true]);
    open_the_top(cx);
    redraw(cx);
    let flag = A11yTree::of(cx)
        .by_element_id("star")
        .expect("Flag on the toolbar");
    press(cx, &flag);
    cx.run_until_parked();
    assert!(fake.labels_of("plain").contains(&"STARRED".to_string()));
}

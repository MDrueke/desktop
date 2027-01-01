//! Menus, as a user does it: a right-click opens one (in a window of its own, or on Linux
//! drawn in the window that opened it), and the arrow keys and Return pick from it
//! (`MenuPopup::key_down`).

use super::*;
use crate::app::app_tests::{
    as_gmail_imap, asked_of, inbox, last_job, launched_after, launched_with, left_on_all_inboxes,
    open_the_top, rows, server_with, signed_in, signed_in_to,
};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

/// A right-click on the list's row `index` (`list.rs` calls this from the row's mouse down).
fn right_click(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    index: usize,
) -> gpui::AnyWindowHandle {
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_row_menu(index, gpui::point(px(40.), px(80.)), window, cx)
        })
    });
    cx.run_until_parked();
    shown(nimbra, cx)
}

/// Picks `action` from the open row menu with ↓ and Return.
fn choose_row(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    menu: gpui::AnyWindowHandle,
    action: RowAction,
) {
    let at = nimbra
        .read_with(cx, |n, _| n.row_actions.iter().position(|a| *a == action))
        .expect("the row menu offers it");
    keys(menu, cx, &format!("{}enter", "down ".repeat(at + 1)));
}

/// The window the open menu takes keys in: its own, or the one it is drawn in
/// (`menu_inline`, `NOTICES_IN_WINDOW`).
fn shown(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> gpui::AnyWindowHandle {
    nimbra
        .read_with(cx, |nimbra, _| {
            (nimbra.menu_window.map(Into::into)).or(nimbra.menu_inline.as_ref().map(|m| m.2))
        })
        .expect("the menu opens")
}

/// Keys pressed in the menu's window.
fn keys(menu: gpui::AnyWindowHandle, cx: &mut VisualTestContext, keys: &str) {
    cx.cx.simulate_keystrokes(menu, keys);
    cx.run_until_parked();
}

/// A reading toolbar's menu (⋯, Labels, Move to), as a click on its button opens it
/// (`app.rs`).
fn toolbar(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    menu: Menu,
) -> gpui::AnyWindowHandle {
    cx.update(|window, cx| nimbra.update(cx, |nimbra, cx| nimbra.toggle_menu(menu, window, cx)));
    cx.run_until_parked();
    shown(nimbra, cx)
}

fn menu_open(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> bool {
    nimbra.read_with(cx, |nimbra, _| nimbra.menu_open())
}

#[test]
fn a_rows_menu_stars_it_with_the_arrow_keys_and_return() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = right_click(&nimbra, cx, 0);
    // Mark as unread, then Star.
    keys(menu, cx, "down down enter");
    assert!(!menu_open(&nimbra, cx));
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert_eq!(rows(&nimbra, cx), ["w1+"]);
}

#[test]
fn j_and_k_move_in_a_menu_as_the_arrows_do() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = right_click(&nimbra, cx, 0);
    // Mark as unread, Star, back, then Star.
    keys(menu, cx, "j j k j enter");
    assert!(!menu_open(&nimbra, cx));
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
}

#[test]
fn j_and_k_type_in_a_menu_with_a_search() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    keys(menu, cx, "j k");
    let typed = cx.update(|_, cx| {
        let nimbra = nimbra.read(cx);
        let popup = match (&nimbra.menu_window, &nimbra.menu_inline) {
            (Some(handle), _) => handle.read(cx).expect("the menu's window"),
            (None, Some((view, ..))) => view.read(cx),
            (None, None) => panic!("the menu is open"),
        };
        let picker = popup.picker.as_ref().expect("Move to has a search");
        picker.search.read(cx).text().to_string()
    });
    assert_eq!(typed, "jk");
}

#[test]
fn j_and_k_work_in_writing_help_and_type_in_translate() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    // Writing help's main menu has no search, so J and K move the highlight.
    let menu = toolbar(&nimbra, cx, Menu::Ai(super::ai_compose::AiPage::Compose));
    keys(menu, cx, "j j k");
    let active = cx.update(|_, cx| {
        let nimbra = nimbra.read(cx);
        let popup = match (&nimbra.menu_window, &nimbra.menu_inline) {
            (Some(handle), _) => handle.read(cx).expect("the menu's window"),
            (None, Some((view, ..))) => view.read(cx),
            (None, None) => panic!("the menu is open"),
        };
        popup.active
    });
    assert_eq!(active, Some(0));
    keys(menu, cx, "escape");

    // Writing help's Translate submenu has a language search, so J and K type there.
    let translate = toolbar(
        &nimbra,
        cx,
        Menu::Ai(super::ai_compose::AiPage::Translate(
            super::ai_compose::TranslateFor::Draft,
        )),
    );
    keys(translate, cx, "j k");
    let typed = cx.update(|_, cx| {
        let nimbra = nimbra.read(cx);
        let popup = match (&nimbra.menu_window, &nimbra.menu_inline) {
            (Some(handle), _) => handle.read(cx).expect("the menu's window"),
            (None, Some((view, ..))) => view.read(cx),
            (None, None) => panic!("the menu is open"),
        };
        popup
            .picker
            .as_ref()
            .expect("Translate has a search")
            .search
            .read(cx)
            .text()
            .to_string()
    });
    assert_eq!(typed, "jk");
}

#[test]
fn escape_closes_a_menu_and_nothing_is_done() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = right_click(&nimbra, cx, 0);
    keys(menu, cx, "down escape");
    assert!(!menu_open(&nimbra, cx));
    assert!(asked_of(&work, "w1").is_empty());
}

/// What the message editor goes by to leave an open menu its keys.
#[cfg(target_os = "linux")]
#[test]
fn a_menu_has_the_keys_of_its_window_while_it_is_open() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let other = cx.cx.add_window(|_, _| gpui::Empty);
    let has_keys = |cx: &mut VisualTestContext| {
        let here = cx.update(|window, cx| nimbra.read(cx).menu_has_keys(window, cx));
        let there = other.update(cx, |_, window, cx| {
            nimbra.read(cx).menu_has_keys(window, cx)
        });
        (here, there.unwrap())
    };
    assert_eq!(has_keys(cx), (false, false));
    let menu = right_click(&nimbra, cx, 0);
    assert_eq!(has_keys(cx), (true, false));
    keys(menu, cx, "escape");
    assert_eq!(has_keys(cx), (false, false));
    // Home's, as a Space's: neither is a `MenuPopup`.
    nimbra.update(cx, |n, cx| n.open_home_menu((40., 80.), cx));
    assert_eq!(has_keys(cx), (true, false));
    nimbra.update(cx, |n, cx| n.close_home_menu(cx));
    assert_eq!(has_keys(cx), (false, false));
}

#[test]
fn a_rows_menu_finds_the_mail_with_its_subject() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let menu = right_click(&nimbra, cx, 0);
    choose_row(
        &nimbra,
        cx,
        menu,
        RowAction::Find(crate::app::finder::Related::Subject),
    );
    let (mailbox, query) = nimbra.read_with(cx, |n, _| (n.mailbox.base(), n.query.clone()));
    assert!(mailbox == View::Search);
    assert_eq!(query, "subject:Subject subject:w1");
}

/// The item of an open menu at the place `find` gives, chosen (as a click on it does).
fn choose(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    menu: Menu,
    find: impl Fn(&Nimbra) -> Option<usize>,
) {
    let index = nimbra
        .read_with(cx, |n, _| find(n))
        .expect("the menu offers it");
    nimbra.update(cx, |n, cx| n.menu_choice(menu, index, cx));
    cx.run_until_parked();
}

#[test]
fn a_messages_own_menu_marks_it_unread_and_goes_back_to_the_list() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    toolbar(&nimbra, cx, Menu::Message(0));
    choose(&nimbra, cx, Menu::Message(0), |n| {
        let wanted = MessageAction::MarkUnreadFromHere;
        n.message_actions.iter().position(|a| *a == wanted)
    });
    // A conversation of one message: the thread itself, as Mark as unread.
    assert_eq!(asked_of(&work, "w1"), ["MarkUnread"]);
    assert_eq!(rows(&nimbra, cx), ["w1*"]);
}

/// The ⋯ of the last message, low in the window: its Delete was past the window's end.
#[test]
fn a_message_menu_with_no_room_under_its_button_opens_over_it() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let menu = Menu::Message(0);
    // Its top and end with the button's bottom at `bottom`, in a window `tall` high.
    let mut placed = |tall: f32, bottom: f32| {
        cx.simulate_resize(gpui::size(px(1200.), to_screen(tall)));
        cx.run_until_parked();
        cx.update(|window, cx| {
            let key = (window.window_handle().window_id(), menu);
            nimbra.update(cx, |n, cx| {
                let button = (898., bottom, 928.);
                n.menu_anchors.borrow_mut().insert(key, button);
                n.toggle_menu(menu, window, cx);
                let (_, (_, top, _, height), _) = n.menu_inline.as_ref().expect("it opens");
                let placed = (*top, top + height);
                n.close_menu_window(cx);
                n.menu_dismissed = None;
                placed
            })
        })
    };
    // With room, under its button.
    assert_eq!(placed(800., 100.).0, 104.);
    // With none, over it, whole.
    let (top, end) = placed(800., 760.);
    assert!(top >= 8. && end <= 760. - 30., "{top} to {end}");
    // With room neither under nor over it, as low as it fits.
    assert_eq!(placed(380., 200.).1, 380. - 8.);
}

/// In a window of its own (a Mac's and Windows' way), from a main window that hangs below
/// the screen: the screen's edges count, not the window's.
#[test]
fn a_message_menu_of_its_own_window_stays_on_the_screen() {
    OWN_WINDOW.set(true);
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let (screen, top) = cx.update(|window, cx| {
        let display = window.display(cx).expect("a screen");
        let screen = display.visible_bounds().bottom();
        (screen, window.bounds().origin.y)
    });
    cx.simulate_resize(gpui::size(px(1200.), screen - top + px(400.)));
    cx.run_until_parked();
    let menu = Menu::Message(0);
    cx.update(|window, cx| {
        let key = (window.window_handle().window_id(), menu);
        nimbra.update(cx, |n, cx| {
            let button = (898., from_screen(screen - top) - 20., 928.);
            n.menu_anchors.borrow_mut().insert(key, button);
            n.toggle_menu(menu, window, cx);
        })
    });
    let popup = nimbra.read_with(cx, |n, _| n.menu_window.expect("a window of its own"));
    let bounds = cx.update_window(popup.into(), |_, window, _| window.bounds());
    OWN_WINDOW.set(false);
    // Its window keeps a margin around the menu.
    let end = bounds.expect("open").bottom() - to_screen(MENU_MARGIN);
    assert!(end <= screen, "{end} past {screen}");
    // Little of the main window on the screen: over its top.
    assert_eq!(drop_top(60., 30., 4., 320., (-850., 230.)), -294.);
    // From a button past the screen's end: up to it.
    assert_eq!(drop_top(1180., 30., 4., 320., (0., 1080.)), 752.);
}

/// On GNOME the app draws the window's frame, its content in from the surface's edges: the
/// pointer and the buttons are placed from the surface's corner, so the menus opened 12
/// points off and could end past the window.
#[test]
fn in_a_frame_of_the_apps_own_a_menu_is_drawn_where_it_was_opened() {
    crate::csd::FRAMED.set(true);
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    cx.run_until_parked();
    let area = cx.update(|window, _| crate::csd::content_area(window));
    assert!(area.left() > px(0.) && area.bottom() < px(800.), "{area:?}");

    // At the pointer.
    let mut at_pointer = |x: f32, y: f32| {
        let at = gpui::point(px(x), px(y));
        cx.update(|window, cx| nimbra.update(cx, |n, cx| n.open_row_menu(0, at, window, cx)));
        cx.run_until_parked();
        let drawn = cx.debug_bounds("menu-popup").expect("the row's menu");
        nimbra.update(cx, |n, cx| n.close_menu_window(cx));
        cx.run_until_parked();
        drawn
    };
    let drawn = at_pointer(300., 100.);
    assert_eq!(drawn.origin, gpui::point(px(300.), px(100.)));
    // In the window's corner, back inside it.
    let drawn = at_pointer(1180., 780.);
    let corner = area.bottom_right() - gpui::point(to_screen(8.), to_screen(8.));
    assert_eq!(drawn.bottom_right(), corner);

    // Under its button, ending at its right.
    open_the_top(cx);
    toolbar(&nimbra, cx, Menu::More);
    let drawn = cx.debug_bounds("menu-popup").expect("the ⋯ menu");
    let (_, bottom, right) = cx.update(|window, cx| {
        let key = (window.window_handle().window_id(), Menu::More);
        nimbra.read(cx).menu_anchors.borrow()[&key]
    });
    let under = gpui::point(to_screen(right), to_screen(bottom + 4.));
    assert_eq!(drawn.top_right(), under);
    nimbra.update(cx, |n, cx| n.close_menu_window(cx));

    // Home's, up from the pointer.
    cx.run_until_parked();
    let home = cx.debug_bounds("space-home").expect("the Space switcher");
    let (right, none) = (gpui::MouseButton::Right, gpui::Modifiers::none());
    cx.simulate_mouse_down(home.center(), right, none);
    cx.run_until_parked();
    let drawn = cx.debug_bounds("home-menu").expect("Home's menu");
    crate::csd::FRAMED.set(false);
    assert_eq!(drawn.left(), home.center().x);
    // Its height leaves out its border.
    let past = drawn.bottom() - home.center().y;
    assert!((px(0.)..=px(2.)).contains(&past), "{past}");
}

/// The Text size card opens from a message's ⋯ menu, under the same button, and goes by the
/// same room.
#[test]
fn the_text_size_card_with_no_room_under_its_button_opens_over_it() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    cx.run_until_parked();
    // Where the card is with its button ending at `bottom`, without its window's margin.
    let mut card = |bottom: f32| {
        cx.update(|window, cx| {
            let key = (window.window_handle().window_id(), 0);
            nimbra.update(cx, |n, cx| {
                let button = (898., bottom, 928.);
                n.text_size_anchors.borrow_mut().insert(key, button);
                n.toggle_text_size(0, window, cx);
            })
        });
        let popup = nimbra.read_with(cx, |n, _| n.text_size_window.expect("open"));
        let bounds = cx.update_window(popup.into(), |_, window, _| window.bounds());
        let bounds = bounds.expect("open");
        // Closes it.
        cx.update(|window, cx| nimbra.update(cx, |n, cx| n.toggle_text_size(0, window, cx)));
        cx.run_until_parked();
        let margin = to_screen(MENU_MARGIN);
        (
            from_screen(bounds.top() + margin),
            from_screen(bounds.bottom() - margin),
        )
    };
    assert_eq!(card(100.).0, 106., "under it");
    let (_, end) = card(760.);
    assert_eq!(end, 760. - 30. - 6., "over it");
}

#[test]
fn answers_with_no_room_in_the_header_are_first_in_its_menu() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    nimbra.update(cx, |n, _| {
        n.message_answers = vec![ComposeKind::Reply, ComposeKind::Forward]
    });
    toolbar(&nimbra, cx, Menu::Message(0));
    nimbra.read_with(cx, |n, _| {
        assert!(n.message_actions[0] == MessageAction::Answer(ComposeKind::Reply));
        assert!(n.message_actions[1] == MessageAction::Answer(ComposeKind::Forward));
    });
    choose(&nimbra, cx, Menu::Message(0), |_| Some(0));
    nimbra.read_with(cx, |n, _| {
        let kind = n.compose.as_ref().and_then(|c| c.answer_kind());
        assert!(kind == Some(ComposeKind::Reply), "a reply is open");
    });
}

#[test]
fn a_lone_messages_delete_trashes_its_conversation() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    toolbar(&nimbra, cx, Menu::Message(0));
    // Last in the menu, after Block.
    let last = nimbra.read_with(cx, |n, _| n.message_actions.last().copied());
    assert!(last == Some(MessageAction::Delete));
    choose(&nimbra, cx, Menu::Message(0), |n| {
        n.message_actions
            .iter()
            .position(|a| *a == MessageAction::Delete)
    });
    assert_eq!(asked_of(&work, "w1"), ["Trash"]);
}

#[test]
fn a_mailboxs_menu_hides_it_from_the_sidebar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let hidden = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.sidebar_now().is_hidden(View::Starred))
    };
    assert!(!hidden(cx));
    // Right-click on Starred in the sidebar (`sidebar.rs`), then Hide from sidebar.
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.toggle_menu(Menu::Mailbox(View::Starred), window, cx)
        })
    });
    cx.run_until_parked();
    let menu = shown(&nimbra, cx);
    keys(menu, cx, "down enter");
    assert!(hidden(cx));
}

/// Rows picked, as their checkboxes pick them (`toggle_pick`).
fn pick(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, picked: &[usize]) {
    nimbra.update(cx, |nimbra, cx| {
        for &row in picked {
            nimbra.toggle_pick(row, cx);
        }
    });
    cx.run_until_parked();
}

#[test]
fn a_picked_rows_menu_trashes_every_picked_thread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = right_click(&nimbra, cx, 2);
    // The last item.
    keys(menu, cx, "up enter");
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert_eq!(asked_of(&fake, "t3"), ["Trash"]);
    // Nothing was open, so the one left is neither opened nor read.
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn the_more_menu_reports_every_picked_thread_as_spam() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    toolbar(&nimbra, cx, Menu::More);
    choose(&nimbra, cx, Menu::More, |n| {
        n.more_actions.iter().position(|a| *a == MoreAction::Spam)
    });
    assert_eq!(asked_of(&fake, "t1"), ["Spam"]);
    assert_eq!(asked_of(&fake, "t3"), ["Spam"]);
    assert_eq!(fake.labels_of("t3"), ["SPAM"]);
    // Nothing was open, so t2 is left unread.
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn the_labels_menu_labels_every_picked_thread_and_leaves_them_where_they_are() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    // Work, the account's one label.
    keys(menu, cx, "down enter");
    let labelled = ["relabel +[\"Label_9\"] -[]"];
    assert_eq!(asked_of(&fake, "t1"), labelled);
    assert_eq!(asked_of(&fake, "t3"), labelled);
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(fake.labels_of("t3"), ["INBOX", "Label_9"]);
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
}

#[test]
fn move_to_a_label_takes_every_picked_thread_there_and_out_of_the_inbox() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    // Work, then Spam and New label.
    keys(menu, cx, "down enter");
    // In the label before it leaves the inbox, so none is archived unlabelled.
    let moved = ["relabel +[\"Label_9\"] -[]", "Archive"];
    assert_eq!(asked_of(&fake, "t1"), moved);
    assert_eq!(asked_of(&fake, "t3"), moved);
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
    // Nothing was open, so t2 is left unread.
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

/// A row's menu closed as Move to was about to open beside it: left open alone, it would
/// take the keys of a message being written with nothing on screen.
#[test]
fn a_submenu_does_not_open_once_its_menu_has_closed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    right_click(&nimbra, cx, 2);
    nimbra.update(cx, |n, cx| {
        let move_to = n.row_actions.iter().position(|a| *a == RowAction::MoveTo);
        n.row_sub(move_to.expect("the row menu offers it"), false, cx);
        n.close_menu_window(cx);
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.sub_menu().is_none()));
}

#[test]
fn undo_of_a_move_to_a_label_takes_it_out_of_the_labels_mailbox_too() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::MoveTo);
    let picker = shown(&nimbra, cx);
    // Work.
    keys(picker, cx, "down enter");
    // Back first, then out of Work: an IMAP server without Archive refuses to have it in no
    // folder on the way. So while the way back is held up, it stays in Work.
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let held: Vec<_> = nimbra.update(cx, |n, _| {
        (0..crate::turns::AT_ONCE)
            .filter_map(|_| futures::FutureExt::now_or_never(n.turns.wait(&account)))
            .collect()
    });
    assert_eq!(held.len(), crate::turns::AT_ONCE);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(fake.labels_of("t3"), ["Label_9"]);
    drop(held);
    cx.run_until_parked();
    assert_eq!(fake.labels_of("t3"), ["INBOX"]);
    assert_eq!(
        asked_of(&fake, "t3")[2..],
        ["Unarchive", "relabel +[] -[\"Label_9\"]"]
    );
    let work = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "Label_9"))
        .expect("Work in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(work), cx));
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty());
}

/// The inbox with conversation t1 at its top, its messages (m1, m2 and so on) with these
/// labels, and one that is not in Work (`Label_9`) under it.
fn partly_filed(messages: &[&[&str]]) -> std::sync::Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    for (n, labels) in messages.iter().enumerate() {
        fake.add_message("t1", &format!("m{}", n + 1), labels, 2_000 + n as i64);
    }
    fake.add_message("t2", "n1", &["INBOX"], 1_000);
    fake
}

/// The labels of each message of `thread` on the server, sorted.
fn each_of(fake: &Fake, thread: &str) -> Vec<Vec<String>> {
    let sorted = |mut labels: Vec<String>| {
        labels.sort();
        labels
    };
    let messages = fake.messages_of(thread).into_iter();
    messages.map(|m| sorted(m.labels)).collect()
}

/// Moves the open conversation to Work.
fn move_to_work(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        n.move_selected(MoveTarget::Label("Label_9".into()), cx)
    });
}

/// The labels of the row of thread `id`, sorted.
fn on_row(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let row = n.mails.iter().find(|m| m.id.as_deref() == Some(id));
        let mut labels = row.expect("listed").labels.clone();
        labels.sort();
        labels
    })
}

#[test]
fn undo_of_a_move_leaves_what_was_in_the_folder_before() {
    let fake = partly_filed(&[&["Label_9"], &["INBOX"], &["INBOX"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["Label_9"]; 3]);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    let now = each_of(&fake, "t1");
    assert!(now[0].contains(&"Label_9".to_string()), "{now:?}");
    assert_eq!(now[1..], [["INBOX"], ["INBOX"]]);
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    assert_eq!(on_row(&nimbra, cx, "t1"), ["INBOX", "Label_9"]);
    let off = |id: &str| asked_of(&fake, id).contains(&"relabel +[] -[\"Label_9\"]".to_string());
    assert!(!off("t1") && !off(&mail::message_row_id("t1", "m1")));
    assert!(off(&mail::message_row_id("t1", "m2")) && off(&mail::message_row_id("t1", "m3")));
}

#[test]
fn undo_of_a_move_of_what_was_all_in_the_folder_takes_nothing_out_of_it() {
    let fake = partly_filed(&[&["INBOX", "Label_9"], &["INBOX", "Label_9"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["Label_9"]; 2]);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["INBOX", "Label_9"]; 2]);
    assert_eq!(on_row(&nimbra, cx, "t1"), ["INBOX", "Label_9"]);
}

/// The server does not say which messages were there: off the whole conversation. One with
/// none there before is not asked about.
#[test]
fn undo_of_a_move_takes_the_whole_conversation_out_when_what_was_there_is_not_known() {
    use std::sync::atomic::Ordering::SeqCst;
    let fake = partly_filed(&[&["Label_9"], &["INBOX"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    fake.message_rows_fail.store(true, SeqCst);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["INBOX"], ["INBOX"]]);
    let last = asked_of(&fake, "t1").pop();
    assert_eq!(last.as_deref(), Some("relabel +[] -[\"Label_9\"]"));
    fake.message_rows_fail.store(false, SeqCst);
    let asked = fake.message_rows_asked.load(SeqCst);
    let second = nimbra
        .read_with(cx, |n, _| n.row_of("t2", &n.account_id))
        .expect("listed");
    nimbra.update(cx, |n, _| n.selected = second);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t2"), [["Label_9"]]);
    assert_eq!(fake.message_rows_asked.load(SeqCst), asked);
}

#[test]
fn a_move_cancelled_leaves_what_was_in_the_folder_before() {
    let fake = partly_filed(&[&["Label_9"], &["INBOX"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    let before = each_of(&fake, "t1");
    pick(&nimbra, cx, &[0, 1]);
    move_to_work(&nimbra, cx);
    let job = last_job(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        n.queue_press(crate::app::queue::Press::Cancel(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), before);
    assert_eq!(each_of(&fake, "t2"), [["INBOX"]]);
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    assert_eq!(on_row(&nimbra, cx, "t1"), ["INBOX", "Label_9"]);
}

/// Messages listed one by one: one that was in the folder already stays there.
#[test]
fn undo_of_a_move_of_one_message_leaves_it_in_the_folder_it_was_in() {
    let fake = partly_filed(&[&["INBOX", "Label_9"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.set_conversations(false, cx));
    cx.run_until_parked();
    open_the_top(cx);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["Label_9"]]);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["INBOX", "Label_9"]]);
}

/// Moved out of Work to the inbox, then to Work again: Undo of the last move alone, which
/// goes back to the inbox. Undo of what came before it is over.
#[test]
fn undo_of_a_move_goes_back_to_the_inbox_though_it_had_come_from_that_label() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let work = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "Label_9"))
        .expect("Work in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(work), cx));
    cx.run_until_parked();
    open_the_top(cx);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    keys(menu, cx, "down down enter");
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    open_the_top(cx);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    keys(menu, cx, "down enter");
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(
        fake.labels_of("t1"),
        ["INBOX"],
        "{:?}",
        asked_of(&fake, "t1")
    );
}

/// Moved to Work, then trashed from there: Undo takes it out of Trash and leaves it in Work.
#[test]
fn undo_of_a_trash_leaves_the_label_an_earlier_move_put_on() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::MoveTo);
    let picker = shown(&nimbra, cx);
    keys(picker, cx, "down enter");
    assert_eq!(fake.labels_of("t3"), ["Label_9"]);
    let work = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "Label_9"))
        .expect("Work in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(work), cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.remove_thread(0, mail::Change::Trash, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert!(
        fake.labels_of("t3").contains(&"Label_9".to_string()),
        "{:?}",
        asked_of(&fake, "t3")
    );
}

#[test]
fn move_to_a_label_says_moved_there_not_done() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    keys(menu, cx, "down enter");
    let pill = nimbra.update(cx, |n, cx| {
        n.undo_window
            .as_ref()
            .and_then(|pill| pill.update(cx, |pill, _| pill.label.clone()))
    });
    assert_eq!(pill, Some(t!("labels-moved", name = "Work")));
    // The pill says it once: no "Labelled" notice beside it.
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
}

#[test]
fn a_rows_menu_moves_that_thread_to_a_label() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::MoveTo);
    let picker = shown(&nimbra, cx);
    assert_eq!(move_labels(&nimbra, cx), ["Label_9"]);
    // Work.
    keys(picker, cx, "down enter");
    assert_eq!(
        asked_of(&fake, "t3"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*"]);
}

#[test]
fn a_rows_menu_labels_that_thread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::Label);
    let picker = shown(&nimbra, cx);
    keys(picker, cx, "down enter");
    assert_eq!(asked_of(&fake, "t3"), ["relabel +[\"Label_9\"] -[]"]);
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
}

#[test]
fn ctrl_n_and_ctrl_p_move_in_a_menu_with_a_search() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &[0]);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    // Work, the one under it, then Work again.
    keys(menu, cx, "ctrl-n ctrl-n ctrl-p enter");
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    nimbra.read_with(cx, |n, _| {
        assert!(n.compose.is_none());
        assert!(n.print_pending.is_none());
    });
}

#[test]
fn ctrl_n_and_ctrl_p_do_not_leak_in_empty_or_non_search_or_popup_window_menus() {
    // 1. Empty search results (0 navigable rows) must still absorb Ctrl+N / Ctrl+P
    //    rather than triggering Compose or Print on Linux/Windows.
    {
        let fake = inbox();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        open_the_top(cx);
        let menu = toolbar(&nimbra, cx, Menu::FileSenders);
        keys(menu, cx, "z z z z ctrl-n ctrl-p");
        nimbra.read_with(cx, |n, _| {
            assert!(n.compose.is_none());
            assert!(n.print_pending.is_none());
        });
        keys(menu, cx, "escape");
    }

    // 2. Non-search MenuPopup and separate popup window (`OWN_WINDOW = true`).
    {
        let work = server_with("me@work.example", "w1");
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
        OWN_WINDOW.set(true);
        let menu = right_click(&nimbra, cx, 0);
        keys(menu, cx, "ctrl-n ctrl-n ctrl-p ctrl-n enter");
        OWN_WINDOW.set(false);
        assert!(!menu_open(&nimbra, cx));
        assert_eq!(asked_of(&work, "w1"), ["Star"]);
        nimbra.read_with(cx, |n, _| assert!(n.compose.is_none()));
    }
}

#[test]
fn a_rows_menu_moves_another_thread_and_leaves_the_open_one_open() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::MoveTo);
    let picker = shown(&nimbra, cx);
    keys(picker, cx, "down enter");
    assert_eq!(
        asked_of(&fake, "t3"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    // As the menu's other actions: t1 stays open, and t2, which nobody opened, unread.
    let open = nimbra.read_with(cx, |n, _| n.mails[n.selected].id.clone());
    assert_eq!(open.as_deref(), Some("t1"));
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*"]);
}

#[test]
fn a_rows_menu_labels_a_thread_not_picked_and_keeps_the_picked_ones() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 1]);
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::Label);
    let picker = shown(&nimbra, cx);
    keys(picker, cx, "down enter");
    assert_eq!(asked_of(&fake, "t3"), ["relabel +[\"Label_9\"] -[]"]);
    assert!(asked_of(&fake, "t1").is_empty());
    assert!(asked_of(&fake, "t2").is_empty());
    let picked = nimbra.read_with(cx, |n, _| {
        let mut picked: Vec<usize> = n.picked.iter().copied().collect();
        picked.sort_unstable();
        picked
    });
    assert_eq!(picked, [0, 1]);
}

#[test]
fn a_picked_rows_menu_moves_every_picked_thread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::MoveTo);
    let picker = shown(&nimbra, cx);
    keys(picker, cx, "down enter");
    let moved = ["relabel +[\"Label_9\"] -[]", "Archive"];
    assert_eq!(asked_of(&fake, "t1"), moved);
    assert_eq!(asked_of(&fake, "t3"), moved);
    // Nothing was open, so t2 is left unread.
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn a_rows_menu_offers_move_to_but_no_label_on_an_account_of_folders() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    right_click(&nimbra, cx, 0);
    let actions = nimbra.read_with(cx, |n, _| n.row_actions.clone());
    assert!(actions.contains(&RowAction::MoveTo));
    assert!(!actions.contains(&RowAction::Label));
}

#[test]
fn gmail_over_imap_has_labels_and_a_row_keeps_its_place_with_one() {
    let work = server_with("me@gmail.com", "w1");
    work.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("f436c69656e74", "Client"));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    // On a server of its own, folders.
    assert!(nimbra.read_with(cx, |n, _| n.shows_folders()));
    let account = as_gmail_imap(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        assert!(!n.shows_folders());
        assert!(!n.has_folders(&account));
        assert!(!n.only_folders(&account));
        assert!(!n.rows_keep_tags(&[0]));
    });
    let menu = right_click(&nimbra, cx, 0);
    choose_row(&nimbra, cx, menu, RowAction::Label);
    let picker = shown(&nimbra, cx);
    keys(picker, cx, "down enter");
    // The label goes on, and the mail stays in the inbox.
    assert_eq!(asked_of(&work, "w1"), ["relabel +[\"f436c69656e74\"] -[]"]);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

#[test]
fn move_to_inbox_out_of_a_label_takes_the_label_off_and_undo_puts_it_back() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let work = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "Label_9"))
        .expect("Work in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(work), cx));
    cx.run_until_parked();
    open_the_top(cx);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    let menu = toolbar(&nimbra, cx, Menu::MoveTo);
    // Work, then Inbox.
    keys(menu, cx, "down down enter");
    assert!(rows(&nimbra, cx).is_empty());
    // One change: kept in Work, it would be in the inbox and in the label at once.
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"INBOX\"] -[\"Label_9\"]"]
    );
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    assert_eq!(
        asked_of(&fake, "t1")[1..],
        ["relabel +[\"Label_9\"] -[\"INBOX\"]"]
    );
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
}

/// Two folders, Work (`Label_9`) and Old (`Label_8`), and a tag. In Work: t1 and t2, alone.
fn two_folders() -> std::sync::Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["Label_9"], 2_000));
    fake.add(Fake::thread("t2", &["Label_9"], 1_000));
    let tag = mail::Label {
        proton: Some(mail::Proton::Labels),
        ..mail::Label::new("Tag", "Labels/Todo")
    };
    fake.labels.lock().unwrap().extend([
        mail::Label::new("Label_9", "Work"),
        mail::Label::new("Label_8", "Old"),
        tag,
    ]);
    fake
}

fn move_into(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, label: &str) {
    nimbra.update(cx, |n, cx| {
        n.move_selected(MoveTarget::Label(label.into()), cx)
    });
    cx.run_until_parked();
}

/// Moved from Work to Old: out of Work in the same change, off its list at once and after a
/// check, and back in Work alone with Undo.
fn moves_out_of_the_open_folder(
    fake: &std::sync::Arc<Fake>,
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) {
    open_label_named(nimbra, cx, "Label_9");
    assert_eq!(rows(nimbra, cx), ["t1", "t2"]);
    nimbra.update(cx, |n, _| n.selected = 0);
    move_into(nimbra, cx, "Label_8");
    assert_eq!(
        asked_of(fake, "t1"),
        ["relabel +[\"Label_8\"] -[\"Label_9\"]"]
    );
    assert_eq!(rows(nimbra, cx), ["t2"]);
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert_eq!(rows(nimbra, cx), ["t2"]);
    undo(nimbra, cx);
    assert_eq!(
        asked_of(fake, "t1")[1..],
        ["relabel +[\"Label_9\"] -[\"Label_8\"]"]
    );
    assert_eq!(rows(nimbra, cx), ["t1", "t2"]);
    let on = fake.labels_of("t1");
    assert!(on.contains(&"Label_9".into()) && !on.contains(&"Label_8".into()));
}

/// desktop#1708: it was put in Old and left in Work too.
#[test]
fn a_move_from_one_folder_to_another_leaves_the_first_on_imap() {
    let fake = two_folders();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    moves_out_of_the_open_folder(&fake, &nimbra, cx);
}

#[test]
fn a_move_from_one_label_to_another_leaves_the_first_on_gmail() {
    let fake = two_folders();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    moves_out_of_the_open_folder(&fake, &nimbra, cx);
}

#[test]
fn several_picked_leave_the_open_folder_together() {
    let fake = two_folders();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_label_named(&nimbra, cx, "Label_9");
    pick(&nimbra, cx, &[0, 1]);
    move_into(&nimbra, cx, "Label_8");
    assert!(rows(&nimbra, cx).is_empty());
    assert_eq!(fake.labels_of("t2"), ["Label_8"]);
    undo(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    assert_eq!(fake.labels_of("t2"), ["Label_9"]);
}

/// A tag sits beside the folder: neither into one nor out of one does mail leave.
#[test]
fn a_move_to_or_from_a_tag_takes_nothing_off() {
    let fake = two_folders();
    fake.add(Fake::thread("t3", &["Tag", "Label_9"], 500));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_label_named(&nimbra, cx, "Label_9");
    nimbra.update(cx, |n, _| n.selected = 0);
    move_into(&nimbra, cx, "Tag");
    assert!(fake.labels_of("t1").contains(&"Label_9".into()));
    open_label_named(&nimbra, cx, "Tag");
    let row = nimbra
        .read_with(cx, |n, _| n.row_of("t3", &n.account_id))
        .expect("listed");
    nimbra.update(cx, |n, _| n.selected = row);
    move_into(&nimbra, cx, "Label_8");
    assert!(fake.labels_of("t3").contains(&"Tag".into()));
}

/// Refused, it is back in the open folder, with nothing of the move left to undo.
#[test]
fn a_refused_move_is_back_in_the_open_folder() {
    let fake = two_folders();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_label_named(&nimbra, cx, "Label_9");
    nimbra.update(cx, |n, _| n.selected = 0);
    // The server does not know it any more, so it refuses the folder.
    fake.threads.lock().unwrap().retain(|t| t.id != "t1");
    move_into(&nimbra, cx, "Label_8");
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    assert_eq!(on_row(&nimbra, cx, "t1"), ["Label_9"]);
}

/// One with a message in the other folder already: Undo puts all of it back in the open one
/// and leaves that message where it was too.
#[test]
fn undo_of_a_move_between_folders_keeps_what_was_there_before() {
    let fake = partly_filed(&[&["Label_9"], &["Label_8", "Label_9"]]);
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_8", "Old"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_label_named(&nimbra, cx, "Label_9");
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    move_into(&nimbra, cx, "Label_8");
    assert_eq!(each_of(&fake, "t1"), [["Label_8"]; 2]);
    undo(&nimbra, cx);
    let back: [&[&str]; 2] = [&["Label_9"], &["Label_8", "Label_9"]];
    assert_eq!(each_of(&fake, "t1"), back);
}

#[test]
fn undo_takes_back_a_move_to_inbox_after_going_to_the_inbox() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &[], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Done, cx));
    cx.run_until_parked();
    open_the_top(cx);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty());
    assert_eq!(asked_of(&fake, "t1"), ["Unarchive", "Archive"]);
}

#[test]
fn undo_takes_back_a_move_to_inbox_on_an_imap_account_after_going_to_the_inbox() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("i1", &["INBOX"], 2_000));
    fake.add(Fake::thread("a1", &["ARCHIVE"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Done, cx));
    cx.run_until_parked();
    open_the_top(cx);
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    cx.run_until_parked();
    // The Inbox not listed this session: read from disk, slowly, so it shows loading first.
    nimbra.update(cx, |n, cx| {
        n.cache.remove(&View::Inbox);
        n.select_mailbox_now(View::Inbox, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["i1", "a1"]);
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["i1"]);
    assert_eq!(asked_of(&fake, "a1"), ["Unarchive", "Archive"]);
}

#[test]
fn the_reading_toolbar_offers_move_to_inbox_instead_of_done_for_archived_mail() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["Label_9"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX", "Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let instead = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.done_instead(&n.targets()).map(|(_, w)| w))
    };
    let to_inbox = Some(t!("actions-menu-move-to-inbox"));
    // In the inbox, Done.
    open_the_top(cx);
    assert_eq!(instead(&nimbra, cx), None);
    // In Done, Done would move it back: it says so.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Done, cx));
    cx.run_until_parked();
    open_the_top(cx);
    assert_eq!(instead(&nimbra, cx), to_inbox);
    // In a label: Done for mail still in the inbox, Move to inbox for archived mail.
    let work = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "Label_9"))
        .expect("Work in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(work), cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    let open = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str| {
        nimbra.update(cx, |n, _| {
            n.selected = n
                .mails
                .iter()
                .position(|m| m.id.as_deref() == Some(id))
                .unwrap();
        })
    };
    open(&nimbra, cx, "t2");
    assert_eq!(instead(&nimbra, cx), None);
    open(&nimbra, cx, "t1");
    assert_eq!(instead(&nimbra, cx), to_inbox);
    nimbra.update(cx, |n, cx| n.press_done(cx));
    cx.run_until_parked();
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"INBOX\"] -[\"Label_9\"]"]
    );
}

/// Mail filed in a folder of an IMAP account is out of the inbox: the button moves it back
/// there, and E, which says it is done already, leaves it where it is.
#[test]
fn mail_filed_in_a_folder_is_offered_the_inbox_and_e_leaves_it_there() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("f1", &["Projects"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Projects", "Projects"));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_label_named(&nimbra, cx, "Projects");
    open_the_top(cx);
    // A message window's E as well.
    nimbra.update(cx, |n, cx| {
        n.mark_done(cx);
        assert!(!n.done_thread(n.selected, cx));
    });
    cx.run_until_parked();
    assert!(asked_of(&fake, "f1").is_empty());
    assert_eq!(rows(&nimbra, cx), ["f1"]);
    nimbra.update(cx, |n, cx| {
        assert!(n.done_instead(&n.targets()).is_some());
        assert!(n.press_done_thread(n.selected, cx));
    });
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty());
    assert_eq!(
        asked_of(&fake, "f1"),
        ["relabel +[\"INBOX\"] -[\"Projects\"]"]
    );
}

/// What a search finds in Trash, and mail that was only sent, was never moved out of the
/// inbox by Done.
#[test]
fn trashed_and_sent_mail_is_not_offered_the_inbox() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    open_label_named(&nimbra, cx, "Label_9");
    nimbra.update(cx, |n, _| {
        assert!(n.back_to_inbox(&[0]));
        for labels in [&["TRASH", "Label_9"][..], &["SENT"], &["SENT", "DRAFT"]] {
            n.mails[0].labels = labels.iter().map(|l| l.to_string()).collect();
            assert!(!n.back_to_inbox(&[0]), "{labels:?}");
        }
    });
}

fn open_label_named(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str) {
    let at = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == id))
        .expect("in the sidebar");
    go_to(nimbra, cx, View::Label(at));
}

fn go_to(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, view: View) {
    nimbra.update(cx, |n, cx| n.select_mailbox(view, cx));
    cx.run_until_parked();
}

fn undo(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
}

/// Archived in the inbox and undone from its label's mailbox: back in the inbox, with its
/// label, and still listed here.
#[test]
fn undo_from_a_labels_mailbox_leaves_the_label_on() {
    let fake = partly_filed(&[&["INBOX", "Label_9"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    cx.run_until_parked();
    open_label_named(&nimbra, cx, "Label_9");
    assert!(nimbra.read_with(cx, |n, _| n.can_undo()));
    undo(&nimbra, cx);
    assert_eq!(asked_of(&fake, "t1"), ["Archive", "Unarchive"]);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
    assert_eq!(on_row(&nimbra, cx, "t1"), ["INBOX", "Label_9"]);
    // Once: there is nothing more to take back.
    assert!(!nimbra.read_with(cx, |n, _| n.can_undo()));
}

/// Undo from another mailbox is of the last change, a move to a label too, never of the one
/// kept before it.
#[test]
fn undo_from_another_mailbox_takes_back_the_last_move_and_not_the_change_before() {
    let fake = partly_filed(&[&["Label_9"], &["INBOX"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    let second = nimbra
        .read_with(cx, |n, _| n.row_of("t2", &n.account_id))
        .expect("listed");
    nimbra.update(cx, |n, cx| {
        n.selected = second;
        n.mark_done(cx)
    });
    cx.run_until_parked();
    go_to(&nimbra, cx, View::Done);
    go_to(&nimbra, cx, View::Inbox);
    open_the_top(cx);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    assert_eq!(each_of(&fake, "t1"), [["Label_9"]; 2]);
    go_to(&nimbra, cx, View::Done);
    undo(&nimbra, cx);
    assert_eq!(asked_of(&fake, "t2"), ["Archive"]);
    let now = each_of(&fake, "t1");
    assert!(now[0].contains(&"Label_9".to_string()), "{now:?}");
    assert_eq!(now[1], ["INBOX"]);
    go_to(&nimbra, cx, View::Inbox);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
}

#[test]
fn undo_of_a_snooze_from_another_mailbox_cancels_it() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |n, _| n.snooze_window)
        .expect("the snooze menu opens");
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.snoozed.len()), 1);
    go_to(&nimbra, cx, View::Done);
    undo(&nimbra, cx);
    assert!(nimbra.read_with(cx, |n, _| n.snoozed.is_empty()));
    go_to(&nimbra, cx, View::Inbox);
    assert!(rows(&nimbra, cx).iter().any(|row| row.starts_with("t1")));
}

/// Two accounts can know different conversations by the same id: a change made in one is
/// not undone in the other.
#[test]
fn undo_does_not_follow_to_another_account() {
    let servers = [
        server_with("me@work.example", "t1"),
        server_with("me@home.example", "t1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    open_the_top(cx);
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    cx.run_until_parked();
    go_to(&nimbra, cx, View::Done);
    let other = ids
        .iter()
        .find(|id| nimbra.read_with(cx, |n, _| n.account_id != **id))
        .expect("another account")
        .clone();
    nimbra.update(cx, |n, cx| n.switch_account(other, cx));
    cx.run_until_parked();
    let before = servers.each_ref().map(|server| asked_of(server, "t1"));
    undo(&nimbra, cx);
    assert_eq!(
        servers.each_ref().map(|server| asked_of(server, "t1")),
        before
    );
}

/// Undone at once, before the server has said which messages were in the label.
#[test]
fn undo_at_once_of_a_move_leaves_what_was_in_the_folder_before() {
    let fake = partly_filed(&[&["Label_9"], &["INBOX"]]);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    move_to_work(&nimbra, cx);
    cx.run_until_parked();
    // As it is while that is being asked, and its answer after: an Undo in the same moment as
    // its move would hold the test's one thread, which the move needs to go first.
    nimbra.update(cx, |n, cx| {
        let key = ("t1".to_string(), n.account_id.clone());
        let answer = n.moved_part.insert(key.clone(), None).expect("asked");
        n.undo(cx);
        assert_eq!(n.moved_part.get(&key), Some(&None), "still waited for");
        n.moved_part.insert(key, answer);
    });
    cx.run_until_parked();
    let now = each_of(&fake, "t1");
    assert!(now[0].contains(&"Label_9".to_string()), "{now:?}");
    assert_eq!(now[1], ["INBOX"]);
    assert_eq!(on_row(&nimbra, cx, "t1"), ["INBOX", "Label_9"]);
}

/// Two accounts, `w1` at work and `h1` at home, both in All inboxes and both picked.
fn both_inboxes_picked(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    [Arc<Fake>; 2],
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (one, _, nimbra, cx) = launched_after(app, &servers, |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    pick(&nimbra, cx, &[0, 1]);
    (one, servers, nimbra, cx)
}

#[test]
fn in_all_inboxes_each_picked_thread_is_changed_on_its_own_accounts_server() {
    let mut app = gpui::TestAppContext::single();
    let (_one, [work, home], nimbra, cx) = both_inboxes_picked(&mut app);
    let menu = right_click(&nimbra, cx, 0);
    // Mark as unread, Star, then Done.
    keys(menu, cx, "down down down enter");
    assert_eq!(work.asked(), [("w1".to_string(), "Archive".to_string())]);
    assert_eq!(home.asked(), [("h1".to_string(), "Archive".to_string())]);
    assert!(rows(&nimbra, cx).is_empty());
}

#[test]
fn threads_of_two_accounts_get_no_label_from_the_labels_menu() {
    let mut app = gpui::TestAppContext::single();
    let (_one, [work, home], nimbra, cx) = both_inboxes_picked(&mut app);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    // Its one row only says to pick threads of one account.
    keys(menu, cx, "down enter");
    assert!(work.asked().is_empty());
    assert!(home.asked().is_empty());
    let sheet = nimbra.read_with(cx, |n, _| n.new_label.is_some());
    assert!(!sheet, "no new label sheet for no account");
}

#[test]
fn h_with_several_picked_snoozes_each_of_them() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    pick(&nimbra, cx, &[0, 2]);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");
    // Its first time.
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    let mut snoozed: Vec<String> = nimbra.read_with(cx, |nimbra, _| {
        nimbra.snoozed.iter().map(|s| s.thread_id.clone()).collect()
    });
    snoozed.sort();
    assert_eq!(snoozed, ["t1", "t3"]);
    // Nothing was open, so t2 is left unread.
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
}

#[test]
fn typing_a_smart_snooze_time_selects_the_guess_first_and_snoozes_on_enter() {
    crate::i18n::set(crate::i18n::Language::English);
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");

    // Type `7d`: the guessed option appears first and is selected.
    let before = chrono::Local::now().date_naive();
    cx.cx.simulate_keystrokes(menu.into(), "7 d");
    cx.run_until_parked();
    let after = chrono::Local::now().date_naive();
    let (sel, guess_label, guess_ms) = menu
        .read_with(cx, |view, _| {
            (
                view.sel,
                view.guess.as_ref().map(|g| g.choice.label.clone()),
                view.guess.as_ref().map(|g| g.choice.until_ms),
            )
        })
        .expect("snooze menu still open");
    assert_eq!(sel, Some(0));
    assert_eq!(guess_label.as_deref(), Some("In 7 days"));
    let expected_ms = guess_ms.expect("guessed timestamp");
    // A week from today, at 9:00 (today read before and after typing, in case midnight
    // came between).
    let guessed = chrono::DateTime::from_timestamp_millis(expected_ms)
        .unwrap()
        .with_timezone(&chrono::Local);
    let week_on = |day: chrono::NaiveDate| day + chrono::Days::new(7);
    assert!(
        [week_on(before), week_on(after)].contains(&guessed.date_naive()),
        "{guessed}"
    );
    assert_eq!(guessed.format("%H:%M").to_string(), "09:00");

    // Enter confirms the guessed time.
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.snooze_window.is_none()));
    let snoozed: Vec<(String, i64)> = nimbra.read_with(cx, |n, _| {
        n.snoozed
            .iter()
            .map(|s| (s.thread_id.clone(), s.until_ms))
            .collect()
    });
    assert_eq!(snoozed, vec![("t1".to_string(), expected_ms)]);
}

#[test]
fn typing_unrecognized_snooze_text_does_not_pick_a_quick_time_on_enter() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");

    cx.cx.simulate_keystrokes(menu.into(), "z z z enter");
    cx.run_until_parked();
    // Menu stays open and nothing is snoozed.
    assert!(nimbra.read_with(cx, |n, _| n.snooze_window.is_some()));
    assert!(nimbra.read_with(cx, |n, _| n.snoozed.is_empty()));

    // Escape still closes the menu from the input field.
    cx.cx.simulate_keystrokes(menu.into(), "escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.snooze_window.is_none()));
    assert!(nimbra.read_with(cx, |n, _| n.snoozed.is_empty()));
}

#[test]
fn typing_10m_is_minutes_10mo_months_and_down_passes_the_guess() {
    crate::i18n::set(crate::i18n::Language::English);
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");

    // 10m = 10 minutes
    cx.cx.simulate_keystrokes(menu.into(), "1 0 m");
    cx.run_until_parked();
    let label_10m = menu
        .read_with(cx, |v, _| v.guess.as_ref().map(|g| g.choice.label.clone()))
        .unwrap();
    assert_eq!(label_10m.as_deref(), Some("In 10 minutes"));

    // Continuing to 10mo switches to 10 months and stays selected at index 0.
    cx.cx.simulate_keystrokes(menu.into(), "o");
    cx.run_until_parked();
    let (sel, label_10mo, first_quick_ms) = menu
        .read_with(cx, |v, _| {
            (
                v.sel,
                v.guess.as_ref().map(|g| g.choice.label.clone()),
                v.choices[0].until_ms,
            )
        })
        .unwrap();
    assert_eq!(sel, Some(0));
    assert_eq!(label_10mo.as_deref(), Some("In 10 months"));

    // Pressing Down moves past the guessed row to the first quick time, and Enter picks it.
    cx.cx.simulate_keystrokes(menu.into(), "down enter");
    cx.run_until_parked();
    let snoozed: Vec<(String, i64)> = nimbra.read_with(cx, |n, _| {
        n.snoozed
            .iter()
            .map(|s| (s.thread_id.clone(), s.until_ms))
            .collect()
    });
    assert_eq!(snoozed, vec![("t1".to_string(), first_quick_ms)]);
}

#[test]
fn a_labels_x_in_the_reader_takes_it_off_the_thread_and_on_the_server() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX", "Label_9"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    // What a click on the × of Work's chip in the open thread does (`reading.rs`).
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_label(0, "Label_9".into(), cx)
    });
    cx.run_until_parked();
    let shown = nimbra.read_with(cx, |n, _| n.mails[0].labels.clone());
    assert_eq!(shown, ["INBOX"]);
    assert_eq!(asked_of(&fake, "t1"), ["relabel +[] -[\"Label_9\"]"]);
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    assert_eq!(rows(&nimbra, cx), ["t1"]);
}

/// An account on its own servers that can open a team's shared mailbox: its Inbox (`S1`,
/// holding `s1`), Projects (`S2`, holding `s2`) and Spam (`S3`), beside the account's own
/// Work (`L9`).
fn with_a_shared_mailbox() -> Arc<Fake> {
    let fake = server_with("me@work.example", "w1");
    let team = |id: &str, name: &str, role| mail::Label {
        shared: Some(mail::Shared {
            group: "shared/team".into(),
            name: "Team".into(),
            role,
        }),
        ..mail::Label::new(id, name)
    };
    fake.labels.lock().unwrap().extend([
        mail::Label::new("L9", "Work"),
        team("S1", "Inbox", Some(mail::Role::Inbox)),
        team("S2", "Projects", None),
        team("S3", "Spam", Some(mail::Role::Spam)),
    ]);
    fake.add(Fake::thread("s1", &[mail::SHARED, "S1"], 2_000));
    fake.add(Fake::thread("s2", &[mail::SHARED, "S2"], 2_000));
    fake
}

/// Opens the shared mailbox's Inbox (`with_a_shared_mailbox`) from the sidebar.
fn open_shared_inbox(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    let at = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "S1"))
        .expect("the shared Inbox in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(at), cx));
    cx.run_until_parked();
}

/// The labels the open Move to menu offers, by id.
fn move_labels(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.move_targets
            .iter()
            .filter_map(|target| match target {
                MoveTarget::Label(id) => Some(id.clone()),
                _ => None,
            })
            .collect()
    })
}

/// A shared mailbox's spam is not labelled `SPAM`, but with that mailbox's own Spam folder.
#[test]
fn nothing_is_fetched_for_a_picture_in_a_shared_mailboxs_spam() {
    let fake = with_a_shared_mailbox();
    fake.add(Fake::thread("s3", &[mail::SHARED, "S3"], 2_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let shows = |n: &Nimbra, m: &Mail| n.shows_file_pictures(m, &m.header);
    let folder = |n: &Nimbra, id: &str| {
        let at = n.labels.iter().position(|l| l.id == id);
        View::Label(at.expect("the shared folder in the sidebar"))
    };
    nimbra.update(cx, |n, cx| n.select_mailbox(folder(n, "S3"), cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["s3"]);
    let spam = nimbra.read_with(cx, |n, _| n.mails[0].clone());
    assert!(!nimbra.read_with(cx, |n, _| shows(n, &spam)));
    // Nor in a window of its own, the main one showing that mailbox's Inbox.
    open_shared_inbox(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["s1"]);
    nimbra.read_with(cx, |n, _| {
        assert!(!shows(n, &spam));
        assert!(shows(n, &n.mails[0]));
    });
}

#[test]
fn e_in_a_shared_inbox_archives_within_that_mailbox() {
    let fake = with_a_shared_mailbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    // Never in the account's own inbox.
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    open_shared_inbox(&nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["s1"]);
    open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert!(rows(&nimbra, cx).is_empty());
    assert_eq!(asked_of(&fake, "s1"), ["Archive"]);
    // Nor in the account's own Done meanwhile: it is in that mailbox's archive.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Done, cx));
    cx.run_until_parked();
    assert!(!rows(&nimbra, cx).contains(&"s1".to_string()));
}

#[test]
fn move_to_offers_only_the_folders_of_the_mailbox_the_mail_is_in() {
    let fake = with_a_shared_mailbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    // The account's own mail: its own folders.
    open_the_top(cx);
    toolbar(&nimbra, cx, Menu::MoveTo);
    assert_eq!(move_labels(&nimbra, cx), ["L9"]);
    nimbra.update(cx, |n, cx| n.close_menu_window(cx));
    // A shared mailbox's: that mailbox's.
    open_shared_inbox(&nimbra, cx);
    open_the_top(cx);
    toolbar(&nimbra, cx, Menu::MoveTo);
    // Its Inbox and Spam are Move to's own (`move_to_in_a_shared_mailbox_...`).
    assert_eq!(move_labels(&nimbra, cx), ["S2"]);
    // Nor a new label, in Labels or Move to: it would be the account's own.
    assert!(!nimbra.read_with(cx, |n, _| offers_new_label(&n.target_labels(&n.account_id))));
}

#[test]
fn a_new_label_nests_only_under_the_accounts_own() {
    let fake = with_a_shared_mailbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| {
        n.open_label_sheet(LabelSheet::New { apply: false }, cx)
    });
    cx.run_until_parked();
    let nest: Vec<String> = nimbra.read_with(cx, |n, _| {
        n.nest_labels().into_iter().map(|l| l.id).collect()
    });
    assert_eq!(nest, ["L9"]);
}

#[test]
fn dragged_mail_drops_only_on_the_folders_of_its_own_mailbox() {
    let fake = with_a_shared_mailbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let label = |id: &str| {
        nimbra
            .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == id))
            .map(View::Label)
            .expect("in the sidebar")
    };
    let (work, inbox, projects) = (label("L9"), label("S1"), label("S2"));
    // Drags as the sidebar takes them: by the mailbox each label is a folder of.
    let drop = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, onto: View| {
        cx.update(|window, cx| {
            nimbra.update(cx, |n, cx| {
                let dragged = n.dragged_threads(0, false).expect("a row to drag");
                n.drop_threads(&dragged, onto, None, window, cx)
            })
        });
        cx.run_until_parked();
    };
    let dragged = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.dragged_threads(0, false).and_then(|d| d.shared)
        })
    };
    // The account's own mail: its own folders, none of the shared mailbox's.
    let own = dragged(&nimbra, cx);
    assert_eq!(own, None);
    assert!(crate::app::drag_threads::accepts(
        work,
        None,
        own.as_deref()
    ));
    assert!(!crate::app::drag_threads::accepts(
        projects,
        Some("shared/team"),
        own.as_deref()
    ));
    drop(&nimbra, cx, projects);
    assert!(asked_of(&fake, "w1").is_empty());
    // The shared mailbox's: its own folders alone.
    nimbra.update(cx, |n, cx| n.select_mailbox(inbox, cx));
    cx.run_until_parked();
    let team = dragged(&nimbra, cx);
    assert_eq!(team.as_deref(), Some("shared/team"));
    assert!(!crate::app::drag_threads::accepts(
        work,
        None,
        team.as_deref()
    ));
    assert!(crate::app::drag_threads::accepts(
        projects,
        Some("shared/team"),
        team.as_deref()
    ));
    drop(&nimbra, cx, work);
    assert!(asked_of(&fake, "s1").is_empty());
    drop(&nimbra, cx, projects);
    // Out of its Inbox, as out of the account's own.
    assert_eq!(asked_of(&fake, "s1"), ["relabel +[\"S2\"] -[]", "Archive"]);
    assert!(rows(&nimbra, cx).is_empty());
}

#[test]
fn move_to_in_a_shared_mailbox_offers_its_inbox_and_spam_once() {
    let fake = with_a_shared_mailbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let targets = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.move_targets.clone())
    };
    let projects = MoveTarget::Label("S2".into());
    // In its Inbox: its folders, and Spam once, as the built-in one that acts within it.
    open_shared_inbox(&nimbra, cx);
    open_the_top(cx);
    toolbar(&nimbra, cx, Menu::MoveTo);
    assert_eq!(targets(&nimbra, cx), [projects.clone(), MoveTarget::Spam]);
    nimbra.update(cx, |n, cx| n.close_menu_window(cx));
    // In another of its folders: Inbox and Spam once each.
    let at = nimbra
        .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == "S2"))
        .expect("Projects in the sidebar");
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(at), cx));
    cx.run_until_parked();
    open_the_top(cx);
    toolbar(&nimbra, cx, Menu::MoveTo);
    assert_eq!(
        targets(&nimbra, cx),
        [projects, MoveTarget::Inbox, MoveTarget::Spam]
    );
}

#[test]
fn v_in_a_shared_mailbox_lists_its_inbox_and_spam_once_under_its_name() {
    let fake = with_a_shared_mailbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_shared_inbox(&nimbra, cx);
    open_the_top(cx);
    cx.simulate_keystrokes("v");
    cx.run_until_parked();
    let (runs, tag) = nimbra.read_with(cx, |n, _| {
        let runs: Vec<super::palette::PaletteRun> =
            n.palette_rows.iter().map(|r| r.run.clone()).collect();
        (runs, n.palette_rows.first().map(|r| r.hint.clone()))
    });
    assert_eq!(
        runs,
        [
            super::palette::PaletteRun::Move(MoveTarget::Label("S2".into())),
            super::palette::PaletteRun::Move(MoveTarget::Spam),
        ]
    );
    // Tagged with the shared mailbox's name, not the account's address.
    assert_eq!(tag.as_deref(), Some("Team"));
}

#[test]
fn each_shared_folder_clicked_lists_its_own_mail() {
    let fake = with_a_shared_mailbox();
    let bob = |id: &str, name: &str, role| mail::Label {
        shared: Some(mail::Shared {
            group: "Other Users/bob".into(),
            name: "Bob".into(),
            role,
        }),
        ..mail::Label::new(id, name)
    };
    fake.labels.lock().unwrap().extend([
        bob("B1", "INBOX", Some(mail::Role::Inbox)),
        bob("B2", "Archive", Some(mail::Role::Archive)),
    ]);
    fake.add(Fake::thread("b1", &[mail::SHARED, "B1"], 3_000));
    fake.add(Fake::thread("b2", &[mail::SHARED, "B2"], 3_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let open = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str| {
        let at = nimbra
            .read_with(cx, |n, _| n.labels.iter().position(|l| l.id == id))
            .expect("in the sidebar");
        nimbra.update(cx, |n, cx| n.select_mailbox(View::Label(at), cx));
        cx.run_until_parked();
        let open = nimbra.read_with(cx, |n, _| match n.mailbox {
            View::Label(i) => n.labels.get(i).map(|l| l.id.clone()),
            _ => None,
        });
        assert_eq!(
            open.as_deref(),
            Some(id),
            "the folder clicked is the one open"
        );
        rows(nimbra, cx)
    };
    for _ in 0..2 {
        assert_eq!(open(&nimbra, cx, "B2"), ["b2"]);
        assert_eq!(open(&nimbra, cx, "S1"), ["s1"]);
        assert_eq!(open(&nimbra, cx, "B1"), ["b1"]);
        assert_eq!(open(&nimbra, cx, "S2"), ["s2"]);
        assert!(open(&nimbra, cx, "S3").is_empty());
        assert_eq!(open(&nimbra, cx, "L9"), Vec::<String>::new());
    }
}

#[test]
fn a_folder_the_server_keeps_offers_no_rename_or_delete() {
    let fake = server_with("me@163.example", "w1");
    fake.labels.lock().unwrap().extend([
        mail::Label::new("L9", "Work"),
        mail::Label {
            fixed: true,
            ..mail::Label::new("L8", "订阅邮件")
        },
    ]);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.read_with(cx, |n, _| {
        let at = |id: &str| n.labels.iter().position(|l| l.id == id).unwrap();
        assert!(n.label_row_fixed(true, at("L8")));
        assert!(!n.label_row_fixed(true, at("L9")));
    });
}

#[test]
fn a_rows_menu_copies_the_link_to_its_latest_email() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    // Its Message-ID not known: nothing to link to.
    let menu = right_click(&nimbra, cx, 0);
    assert!(nimbra.read_with(cx, |n, _| !n.row_actions.contains(&RowAction::CopyLink)));
    keys(menu, cx, "escape");
    nimbra.update(cx, |n, _| {
        n.mails[0].latest_message_id = Some("<w1+x@work.example>".into());
    });
    right_click(&nimbra, cx, 0);
    choose(&nimbra, cx, Menu::Row(0), |n| {
        n.row_actions.iter().position(|a| *a == RowAction::CopyLink)
    });
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("nimbra://message/%3Cw1%2Bx@work.example%3E")
    );
}

struct RawFake {
    inner: Arc<Fake>,
    raw: Vec<u8>,
    downloads: std::sync::Mutex<Vec<(String, String)>>,
}

impl mail::Provider for RawFake {
    fn profile(&self) -> anyhow::Result<(String, String)> {
        self.inner.profile()
    }
    fn writes(&self) -> u64 {
        self.inner.writes()
    }
    fn forget_rows(&self) {
        self.inner.forget_rows()
    }
    fn keep_rows_in(&self, store: &Arc<crate::store::Store>) {
        self.inner.keep_rows_in(store)
    }
    fn history(&self, start: &str) -> anyhow::Result<mail::Changes> {
        self.inner.history(start)
    }
    fn wait_for_change(&self, timeout: Duration) -> bool {
        self.inner.wait_for_change(timeout)
    }
    fn attachment_flags(
        &self,
        view: View,
        label_id: Option<&str>,
        ids: &[String],
        newest_ms: i64,
    ) -> anyhow::Result<Vec<mail::Attached>> {
        self.inner.attachment_flags(view, label_id, ids, newest_ms)
    }
    fn search_count(&self, query: &str) -> anyhow::Result<Option<mail::SearchCount>> {
        self.inner.search_count(query)
    }
    fn threads_page(
        &self,
        view: View,
        label_id: Option<&str>,
        limit: usize,
        page: Option<&str>,
    ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
        self.inner.threads_page(view, label_id, limit, page)
    }
    fn lists_messages(&self) -> bool {
        self.inner.lists_messages()
    }
    fn lists_messages_cheaply(&self) -> bool {
        self.inner.lists_messages_cheaply()
    }
    fn fill_page(&self) -> usize {
        self.inner.fill_page()
    }
    fn messages_page(
        &self,
        view: View,
        label_id: Option<&str>,
        limit: usize,
        page: Option<&str>,
    ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
        self.inner.messages_page(view, label_id, limit, page)
    }
    fn message_rows(
        &self,
        threads: &[String],
        recipient: bool,
    ) -> anyhow::Result<Vec<Option<Vec<mail::Summary>>>> {
        self.inner.message_rows(threads, recipient)
    }
    fn message(&self, id: &str) -> anyhow::Result<mail::Message> {
        self.inner.message(id)
    }
    fn page_after(
        &self,
        view: View,
        label_id: Option<&str>,
        count: usize,
    ) -> anyhow::Result<Option<String>> {
        self.inner.page_after(view, label_id, count)
    }
    fn summary(&self, id: &str, recipient: bool) -> anyhow::Result<mail::Summary> {
        self.inner.summary(id, recipient)
    }
    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        self.inner.thread(id)
    }
    fn download(&self, message_id: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
        self.downloads
            .lock()
            .unwrap()
            .push((message_id.to_string(), attachment_id.to_string()));
        if attachment_id == mail::ORIGINAL {
            Ok(self.raw.clone())
        } else {
            self.inner.download(message_id, attachment_id)
        }
    }
    fn change(&self, id: &str, change: mail::Change) -> anyhow::Result<()> {
        self.inner.change(id, change)
    }
    fn draft_for_thread(&self, thread_id: &str) -> anyhow::Result<mail::Draft> {
        self.inner.draft_for_thread(thread_id)
    }
    fn draft(&self, id: &str) -> anyhow::Result<mail::Draft> {
        self.inner.draft(id)
    }
    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.inner.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.inner.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.inner.keep_as_draft(id, outgoing)
    }
    fn send_saved_draft(&self, id: &str) -> anyhow::Result<()> {
        self.inner.send_saved_draft(id)
    }
    fn delete_draft(&self, id: &str) -> anyhow::Result<()> {
        self.inner.delete_draft(id)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.inner.send_message(outgoing)
    }
    fn delete_thread(&self, id: &str) -> anyhow::Result<()> {
        self.inner.delete_thread(id)
    }
    fn labels(&self) -> anyhow::Result<Vec<mail::Label>> {
        self.inner.labels()
    }
    fn create_label(&self, name: &str) -> anyhow::Result<mail::Label> {
        self.inner.create_label(name)
    }
    fn rename_label(&self, id: &str, name: &str) -> anyhow::Result<()> {
        self.inner.rename_label(id, name)
    }
    fn delete_label(&self, id: &str) -> anyhow::Result<()> {
        self.inner.delete_label(id)
    }
    fn add_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
        self.inner.add_label(id, label_id)
    }
    fn remove_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
        self.inner.remove_label(id, label_id)
    }
    fn relabel(&self, id: &str, add: &[&str], remove: &[&str]) -> anyhow::Result<()> {
        self.inner.relabel(id, add, remove)
    }
    fn counts(&self, label_ids: &[String]) -> HashMap<String, (u32, u32)> {
        self.inner.counts(label_ids)
    }
    fn count_clock(&self) -> Option<&nimbra_core::listing::CountClock> {
        self.inner.count_clock()
    }
    fn unread_elsewhere(&self) -> anyhow::Result<u32> {
        self.inner.unread_elsewhere()
    }
}

#[test]
fn view_source_sits_with_the_seldom_used_and_hides_when_unavailable() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    open_the_top(cx);
    let actions = nimbra.read_with(cx, |n, _| {
        assert!(n.menu_state().source);
        n.message_menu(0)
            .into_iter()
            .map(|(a, _, _)| a)
            .collect::<Vec<_>>()
    });
    let print = actions
        .iter()
        .position(|a| *a == MessageAction::Print)
        .expect("Print is offered");
    let src = actions
        .iter()
        .position(|a| *a == MessageAction::ViewSource)
        .expect("View source is offered");
    // After Print, in the group of what is seldom wanted, before what removes it.
    assert!(src > print);
    assert!(actions[src + 1..].iter().all(|a| matches!(
        a,
        MessageAction::Person
            | MessageAction::Filter
            | MessageAction::Block
            | MessageAction::Delete
    )));
    // History with the sender sits just above Block.
    let person = actions.iter().position(|a| *a == MessageAction::Person);
    let block = actions.iter().position(|a| *a == MessageAction::Block);
    assert_eq!(person.map(|p| p + 1), block);

    // Without a key, View source is hidden.
    nimbra.update(cx, |n, _| {
        n.mails[0].header.key.clear();
    });
    let no_key = nimbra.read_with(cx, |n, _| {
        assert!(!n.menu_state().source);
        n.message_menu(0)
            .into_iter()
            .any(|(a, _, _)| a == MessageAction::ViewSource)
    });
    assert!(!no_key);

    // In Drafts, View source is hidden even with a key.
    nimbra.update(cx, |n, _| {
        n.mails[0].header.key = "w1-1".into();
        n.mailbox = View::Drafts;
    });
    let in_drafts = nimbra.read_with(cx, |n, _| {
        assert!(!n.menu_state().source);
        n.message_menu(0)
            .into_iter()
            .any(|(a, _, _)| a == MessageAction::ViewSource)
    });
    assert!(!in_drafts);
}

#[test]
fn view_source_downloads_original_toggles_headers_and_copies() {
    let fake = server_with("me@work.example", "w1");
    let raw_eml = concat!(
        "Received: from mx.example.com by mail.work.example; Sat, 19 Dec 2026 11:00:00 +0000\r\n",
        "Authentication-Results: mail.work.example; spf=pass; dkim=pass; dmarc=pass\r\n",
        "From: Alice <alice@example.com>\r\n",
        "To: me@work.example\r\n",
        "Subject: Subject w1\r\n",
        "Message-ID: <w1@example.com>\r\n",
        "\r\n",
        "Hello raw body line\r\n"
    );
    let expected_headers = raw_eml.split_once("\r\n\r\n").unwrap().0;
    let client = Arc::new(RawFake {
        inner: fake,
        raw: raw_eml.as_bytes().to_vec(),
        downloads: std::sync::Mutex::new(Vec::new()),
    });
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in_to(&mut app, "me@work.example", client.clone());
    open_the_top(cx);

    // The command palette lists both View source and Copy source while a message with a key is open.
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Commands, cx)
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(
            n.palette_rows
                .iter()
                .any(|r| r.run == palette::PaletteRun::ViewSource)
        );
        assert!(
            n.palette_rows
                .iter()
                .any(|r| r.run == palette::PaletteRun::CopySource)
        );
    });
    nimbra.update(cx, |n, cx| n.close_palette(cx));
    cx.run_until_parked();

    toolbar(&nimbra, cx, Menu::Message(0));
    choose(&nimbra, cx, Menu::Message(0), |n| {
        n.message_actions
            .iter()
            .position(|a| *a == MessageAction::ViewSource)
    });
    cx.run_until_parked();

    assert_eq!(
        *client.downloads.lock().unwrap(),
        vec![("w1-1".to_string(), mail::ORIGINAL.to_string())]
    );
    nimbra.read_with(cx, |n, _| {
        assert!(n.modal_open());
        let source = n.raw_source.as_ref().expect("raw source modal open");
        assert_eq!(source.tab, raw_source::SourceTab::Full);
        let raw_source::SourceState::Ready(raw) = &source.state else {
            panic!("expected ready raw source state");
        };
        assert_eq!(
            raw.preview_for(raw_source::SourceTab::Full).0.as_str(),
            raw_eml
        );
        assert_eq!(
            raw.preview_for(raw_source::SourceTab::Headers).0.as_str(),
            expected_headers
        );
    });

    nimbra.update(cx, |n, cx| {
        n.set_raw_source_tab(raw_source::SourceTab::Headers, cx);
        n.copy_raw_source(raw_source::SourceTab::Headers, cx);
    });
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(expected_headers)
    );

    nimbra.update(cx, |n, cx| {
        n.copy_raw_source(raw_source::SourceTab::Full, cx);
    });
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(raw_eml)
    );

    // Escape closes the modal cleanly.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.raw_source.is_none());
        assert!(!n.modal_open());
    });
}

#[test]
fn demo_mode_hides_view_source_in_message_menu() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = crate::app::app_tests::open(&mut app);
    assert!(nimbra.read_with(cx, |n, _| n.is_demo()));
    let has_view_source = nimbra.read_with(cx, |n, _| {
        n.message_menu(0)
            .into_iter()
            .any(|(a, _, _)| a == MessageAction::ViewSource)
    });
    assert!(!has_view_source);
}

#[test]
fn on_an_imap_account_with_tags_label_lists_its_tags_and_move_to_its_folders() {
    let fake = server_with("me@imap.example", "w1");
    fake.add(Fake::thread("w2", &["INBOX"], 500));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("f576f726b", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    // Folders alone: a label would only move the mail, as Move to does.
    assert!(nimbra.read_with(cx, |n, _| n.only_folders(&ids[0])));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::tag("k74726176656c", "Travel"));
    nimbra.update(cx, |n, cx| n.refresh_labels(true, cx));
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.only_folders(&ids[0])));
    let names = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.menu_labels
                .iter()
                .map(|l| l.name.clone())
                .collect::<Vec<_>>()
        })
    };
    pick(&nimbra, cx, &[0, 1]);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    assert_eq!(names(&nimbra, cx), ["Travel"]);
    // Tags by that name, not labels.
    nimbra.read_with(cx, |n, _| {
        assert!(n.targets_keep_tags() && n.rows_keep_tags(&[0, 1]));
    });
    assert_eq!(Menu::Labels.a11y_name(true), t!("reading-tags"));
    // On a Mac the menu's window draws as it opens, while the app is still being changed.
    cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            if let Some((popup, ..)) = n.menu_inline.clone() {
                popup.update(cx, |popup, cx| {
                    drop(popup.render(window, cx));
                });
            }
        })
    });
    keys(menu, cx, "down enter");
    let tagged = ["relabel +[\"k74726176656c\"] -[]"];
    assert_eq!(asked_of(&fake, "w1"), tagged);
    assert_eq!(asked_of(&fake, "w2"), tagged);
    // Tagged, they stay in the inbox.
    assert_eq!(rows(&nimbra, cx), ["w1", "w2"]);
    // Move to lists the folder.
    toolbar(&nimbra, cx, Menu::MoveTo);
    let targets = nimbra.read_with(cx, |n, _| n.move_targets.clone());
    assert!(targets.contains(&MoveTarget::Label("f576f726b".into())));
}

#[test]
fn label_ticks_what_the_threads_have_and_a_pick_puts_on_or_takes_off_staying_open() {
    let fake = Fake::new("me@example.com");
    fake.labels.lock().unwrap().extend([
        mail::Label::new("L1", "Clients"),
        mail::Label::new("L2", "Family"),
    ]);
    fake.add(Fake::thread("t0", &["INBOX", "L1", "L2"], 2_000));
    fake.add(Fake::thread("t1", &["INBOX", "L1"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let ticks = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.label_ticks())
    };
    pick(&nimbra, cx, &[0, 1]);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    assert_eq!(ticks(&nimbra, cx), [Tick::All, Tick::Some]);
    // Family, on one of them: Return puts it on the other too, and the menu stays.
    keys(menu, cx, "down down enter");
    assert!(menu_open(&nimbra, cx));
    assert_eq!(asked_of(&fake, "t1"), ["relabel +[\"L2\"] -[]"]);
    assert_eq!(ticks(&nimbra, cx), [Tick::All, Tick::All]);
    // Clients, on both: Space (nothing searched) takes it off both.
    keys(menu, cx, "up space");
    assert!(menu_open(&nimbra, cx));
    assert_eq!(ticks(&nimbra, cx), [Tick::None, Tick::All]);
    for id in ["t0", "t1"] {
        assert_eq!(asked_of(&fake, id).last().unwrap(), "relabel +[] -[\"L1\"]");
    }
    // Esc closes it.
    keys(menu, cx, "escape");
    assert!(!menu_open(&nimbra, cx));
}

#[test]
fn a_label_ticked_and_unticked_leaves_its_count_its_mailbox_and_the_server_as_they_were() {
    let fake = Fake::new("me@example.com");
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("L1", "Clients"));
    fake.add(Fake::thread("t0", &["INBOX"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let state = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra.update(cx, |n, _| {
            let mut listed = Vec::new();
            n.pending.apply(
                View::Label(0),
                &n.account_id,
                &mut listed,
                false,
                |_| false,
                |_| n.account_id.clone(),
                |_| true,
            );
            (n.counts.get("L1").map_or(0, |c| c.0), listed.len())
        })
    };
    assert_eq!(state(&nimbra, cx), (0, 0));
    toolbar(&nimbra, cx, Menu::Labels);
    // On and off, over and over, before the server has answered any of them.
    nimbra.update(cx, |n, cx| {
        n.counts.insert("L1".into(), (0, 0));
        // Unread again: opening it at launch marked it read.
        n.mails[0].unread = true;
        for _ in 0..4 {
            assert_eq!(n.tick_label(0, cx), Some(vec![Tick::All]));
            assert_eq!(n.counts["L1"].0, 1);
            assert_eq!(n.tick_label(0, cx), Some(vec![Tick::None]));
            assert_eq!(n.counts["L1"].0, 0);
        }
    });
    assert_eq!(state(&nimbra, cx), (0, 0));
    cx.run_until_parked();
    assert_eq!(
        asked_of(&fake, "t0"),
        ["relabel +[\"L1\"] -[]", "relabel +[] -[\"L1\"]"].repeat(4)
    );
    assert_eq!(fake.labels_of("t0"), ["INBOX"]);
}

#[test]
fn label_opens_the_labels_that_hold_a_ticked_one() {
    let fake = Fake::new("me@example.com");
    fake.labels.lock().unwrap().extend([
        mail::Label::new("L1", "Plans"),
        mail::Label::new("L2", "Plans/2025"),
        mail::Label::new("L3", "Trips"),
        mail::Label::new("L4", "Trips/Rome"),
    ]);
    fake.add(Fake::thread("t0", &["INBOX", "L2"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    toolbar(&nimbra, cx, Menu::Labels);
    let open = nimbra.read_with(cx, |n, cx| {
        let (popup, _, _) = n.menu_inline.as_ref().expect("drawn in the window");
        let picker = popup.read(cx).picker.as_ref().expect("a picker");
        let named = |item: &usize| n.menu_labels[*item].name.clone();
        let mut open: Vec<String> = picker.open.iter().map(named).collect();
        open.sort();
        open
    });
    // Plans holds the ticked 2025; Trips holds nothing ticked and stays folded.
    assert_eq!(open, ["Plans"]);
}

#[test]
fn a_tick_is_all_of_them_and_a_dash_only_some() {
    assert_eq!(Tick::of(0, 3), Tick::None);
    assert_eq!(Tick::of(2, 3), Tick::Some);
    assert_eq!(Tick::of(3, 3), Tick::All);
}

/// Types `name` in the open label sheet and presses Return.
fn create_in_sheet(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, name: &str) {
    let input = nimbra
        .read_with(cx, |n, _| n.new_label.clone())
        .expect("the label sheet is open");
    cx.update(|_, cx| input.update(cx, |input, cx| input.set(name.into(), usize::MAX, cx)));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

#[test]
fn the_tags_sections_new_tag_is_made_as_a_tag_on_the_server() {
    let fake = server_with("me@imap.example", "w1");
    fake.keeps_tags
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, cx| n.open_new_tag(cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.sheet_tag()));
    create_in_sheet(&nimbra, cx, "Urgent");
    assert_eq!(*fake.tags_asked.lock().unwrap(), ["Urgent"]);
    let listed = nimbra.read_with(cx, |n, _| {
        n.labels
            .iter()
            .any(|l| l.id == "k757267656e74" && l.name == "Urgent" && l.is_tag())
    });
    assert!(listed, "the new tag is in the account's list");
}

#[test]
fn a_new_label_from_label_on_a_tag_account_is_a_tag_put_on_the_thread() {
    let fake = server_with("me@imap.example", "w1");
    fake.keeps_tags
        .store(true, std::sync::atomic::Ordering::SeqCst);
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("f576f726b", "Work"));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    pick(&nimbra, cx, &[0]);
    let menu = toolbar(&nimbra, cx, Menu::Labels);
    // No tags yet: Create new is its one row.
    assert!(nimbra.read_with(cx, |n, _| n.menu_labels.is_empty()));
    keys(menu, cx, "down enter");
    assert!(nimbra.read_with(cx, |n, _| n.sheet_tag()));
    // A folder of that name is not the tag.
    create_in_sheet(&nimbra, cx, "Work");
    assert_eq!(*fake.tags_asked.lock().unwrap(), ["Work"]);
    assert_eq!(asked_of(&fake, "w1"), ["relabel +[\"k776f726b\"] -[]"]);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
}

#[test]
fn picked_rows_share_what_they_drag_and_another_row_drags_itself() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for n in 0..4 {
        fake.add(Fake::thread(&format!("t{n}"), &["INBOX"], now - n * 60_000));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |n, _| {
        n.picked = [0, 1, 2].into_iter().collect();
        let picked = n.picked_threads();
        assert_eq!(picked.len(), 3);
        let first = n.dragged_threads_with(0, false, Some(&picked)).unwrap();
        let second = n.dragged_threads_with(2, false, Some(&picked)).unwrap();
        assert!(
            std::rc::Rc::ptr_eq(&first.threads, &second.threads),
            "one list for all"
        );
        assert_eq!(first.threads, n.dragged_threads(0, false).unwrap().threads);
        // A row not picked drags only itself.
        let other = n.dragged_threads_with(3, false, Some(&picked)).unwrap();
        assert_eq!(other.threads.len(), 1);
        assert_eq!(other.threads[0], n.thread_key(&n.mails[3]));
    });
}

#[test]
fn a_longer_undo_or_cancel_widens_the_pill_not_cuts_its_words() {
    let mut app = gpui::TestAppContext::single();
    let cx = app.add_empty_window();
    cx.update(|_, cx| {
        // Just past the narrowest pill, whatever the fonts here: a shorter text is held at
        // that width, and a longer button would not show in it whole. Grown from nothing, as
        // Ctrl+Z is wider than ⌘Z: a text already long there meets the widest with Cancel.
        let mut says = String::new();
        while undo_width(&says, "Undo", None, false, cx) <= 300. {
            says.push('а');
        }
        let button = |label: &str| crate::app::reading::button_width(label, cx);
        let longer = button("Отменить") - button("Undo");
        assert!(longer > 0.);
        for (cancel, sending) in [(None, false), (None, true), (Some("Cancel"), false)] {
            let width = |undo: &str| undo_width(&says, undo, cancel, sending, cx);
            let wider = width("Отменить") - width("Undo");
            // Each width is rounded up to a whole point.
            assert!((wider - longer).abs() <= 1., "{wider} for {longer}");
        }
        let cancel = |label: &str| undo_width(&says, "Undo", Some(label), false, cx);
        assert!(cancel("Скасувати") > cancel("Cancel"));
    });
}

fn quick(name: &str) -> crate::quick_actions::QuickAction {
    crate::quick_actions::QuickAction {
        id: format!("quick-{name}"),
        name: name.into(),
        ..Default::default()
    }
}

/// Another row's menu runs a quick action on that row alone: the open thread stays open, and
/// the next one is not opened, so not read either.
#[test]
fn a_rows_menu_runs_a_quick_action_on_that_row_alone() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let file = crate::quick_actions::QuickAction {
        star: Some(true),
        then: crate::quick_actions::Then::Move("Work".into()),
        ..quick("File")
    };
    crate::quick_actions::set_current(vec![quick("Nothing"), file]);
    open_the_top(cx);
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::Quick);
    let list = shown(&nimbra, cx);
    keys(list, cx, "down down enter");
    assert_eq!(fake.labels_of("t3"), ["STARRED", "Label_9"]);
    assert!(asked_of(&fake, "t1").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*"]);
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), 0);
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(fake.labels_of("t3"), ["INBOX"]);
    crate::quick_actions::set_current(Vec::new());
}

/// With others picked, the open thread's own row, not one of them: it leaves, and the next
/// one shown is not read, as nobody opened it.
#[test]
fn a_quick_action_from_a_row_not_picked_leaves_the_picked_ones_alone() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let done = crate::quick_actions::QuickAction {
        then: crate::quick_actions::Then::Archive,
        ..quick("Done")
    };
    crate::quick_actions::set_current(vec![done]);
    open_the_top(cx);
    nimbra.update(cx, |n, _| n.picked = [1, 2].into_iter().collect());
    let menu = right_click(&nimbra, cx, 0);
    choose_row(&nimbra, cx, menu, RowAction::Quick);
    let list = shown(&nimbra, cx);
    keys(list, cx, "down enter");
    assert_eq!(asked_of(&fake, "t1"), ["Archive"]);
    assert_eq!(rows(&nimbra, cx), ["t2*", "t3"]);
    assert_eq!(nimbra.read_with(cx, |n, _| n.picked.len()), 2);
    crate::quick_actions::set_current(Vec::new());
}

#[test]
fn a_picked_rows_menu_runs_a_quick_action_on_every_picked_thread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let star = crate::quick_actions::QuickAction {
        star: Some(true),
        ..quick("Star")
    };
    crate::quick_actions::set_current(vec![star]);
    pick(&nimbra, cx, &[0, 2]);
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::Quick);
    let list = shown(&nimbra, cx);
    keys(list, cx, "down enter");
    assert_eq!(rows(&nimbra, cx), ["t1+", "t2*", "t3+"]);
    crate::quick_actions::set_current(Vec::new());
}

/// Only once there is one, and not where they do nothing. Edit, the last of the list, opens
/// Settings and changes no thread.
#[test]
fn a_rows_menu_offers_quick_actions_only_where_they_run() {
    let fake = inbox();
    fake.add(Fake::thread("gone", &["TRASH"], 500));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let offered = |cx: &mut VisualTestContext| {
        right_click(&nimbra, cx, 0);
        nimbra.read_with(cx, |n, _| n.row_actions.contains(&RowAction::Quick))
    };
    crate::quick_actions::set_current(Vec::new());
    assert!(!offered(cx));
    crate::quick_actions::set_current(vec![quick("Star")]);
    assert!(offered(cx));
    let menu = right_click(&nimbra, cx, 2);
    choose_row(&nimbra, cx, menu, RowAction::Quick);
    let list = shown(&nimbra, cx);
    keys(list, cx, "down down enter");
    assert!(nimbra.read_with(cx, |n, _| n.settings_window.is_some()));
    assert!(asked_of(&fake, "t3").is_empty());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Trash, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["gone"]);
    assert!(!offered(cx));
    crate::quick_actions::set_current(Vec::new());
}

/// Two threads in Newsletters, listed, on an account whose inbox Nimbra sorts.
fn newsletters(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Arc<Fake>,
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX", "CATEGORY_PROMOTIONS"], 3_000));
    fake.add(Fake::thread("t2", &["INBOX", "CATEGORY_PROMOTIONS"], 2_000));
    let (one, nimbra, cx) = signed_in(app, fake.clone());
    as_gmail_imap(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let style = nimbra_core::settings::CategoryStyle::Categories;
        n.settings
            .inbox_categories
            .insert(n.account_id.clone(), style);
        n.select_mailbox(View::Promotions, cx);
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2"]);
    open_the_top(cx);
    (one, fake, nimbra, cx)
}

/// t1's sender is put in Notifications, where the server then has it.
fn to_notifications(fake: &Fake, nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    for thread in fake.threads.lock().unwrap().iter_mut() {
        if thread.id == "t1" {
            thread.labels = vec!["INBOX".into(), "CATEGORY_FORUMS".into()];
            thread.message_labels = vec![thread.labels.clone()];
        }
    }
    fake.changes.lock().unwrap().threads = vec!["t1".into()];
    nimbra.update(cx, |n, cx| {
        n.selected = n
            .mails
            .iter()
            .position(|m| m.id.as_deref() == Some("t1"))
            .unwrap();
        n.choose_category(0, Some(nimbra_core::sorting::Category::Forums), cx)
    });
    cx.run_until_parked();
    assert_eq!(fake.chosen.lock().unwrap().len(), 1);
}

/// Put back by Undo, and its sender put in Notifications before the list was read again.
#[test]
fn a_thread_just_put_back_by_undo_goes_where_its_sender_is_put() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = newsletters(&mut app);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t2"]);
    nimbra.update(cx, |n, cx| n.undo(cx));
    to_notifications(&fake, &nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["t2"]);
}

/// Just arrived, and its sender put in Notifications.
#[test]
fn a_thread_that_just_arrived_goes_where_its_sender_is_put() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = newsletters(&mut app);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let mail = n.mails[0].clone();
        n.arrived(&account, vec![mail], cx)
    });
    to_notifications(&fake, &nimbra, cx);
    assert_eq!(rows(&nimbra, cx), ["t2"]);
}

/// The inbox of `inbox` on an account whose inbox Nimbra sorts into categories.
fn sorted_inbox(
    app: &mut gpui::TestAppContext,
    gmail: bool,
) -> (
    crate::app::app_tests::OneApp,
    Arc<Fake>,
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let fake = inbox();
    let (one, nimbra, cx) = signed_in(app, fake.clone());
    if !gmail {
        as_gmail_imap(&nimbra, cx);
    }
    nimbra.update(cx, |n, _| {
        let id = n.account_id.clone();
        if gmail {
            crate::gmail_sorting::set(&id, true);
        }
        let style = nimbra_core::settings::CategoryStyle::Categories;
        n.settings.inbox_categories.insert(id, style);
    });
    (one, fake, nimbra, cx)
}

/// Always show in, from the menu of the list's row `row`, then `down` items down.
fn always_show_in(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, row: usize, down: usize) {
    let menu = right_click(nimbra, cx, row);
    choose_row(nimbra, cx, menu, RowAction::Category);
    assert!(nimbra.read_with(cx, |n, _| n.sub_menu() == Some(Menu::RowCategory)));
    nimbra.update(cx, |n, cx| n.menu_choice(Menu::RowCategory, down, cx));
    cx.run_until_parked();
    assert!(!menu_open(nimbra, cx));
}

fn chosen(fake: &Fake) -> Vec<(String, Option<nimbra_core::sorting::Category>)> {
    fake.chosen.lock().unwrap().clone()
}

#[test]
fn a_rows_menu_puts_its_sender_in_a_category_and_undo_puts_them_back() {
    use nimbra_core::sorting::Category;
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = sorted_inbox(&mut app, false);
    let to = |category| ("t3@example.com".to_string(), category);
    // Automatic, People, Notifications.
    always_show_in(&nimbra, cx, 2, 2);
    let mut asked = vec![to(Some(Category::Forums))];
    assert_eq!(chosen(&fake), asked);
    let said = nimbra.read_with(cx, |n, _| n.undo_said.clone());
    assert_eq!(
        said.as_deref(),
        Some("Sender t3 will always show in Notifications")
    );
    // The same again: nothing to do, nor to say.
    always_show_in(&nimbra, cx, 2, 2);
    assert_eq!(chosen(&fake), asked);
    // Newsletters, then Undo: where they went before, not Automatic.
    always_show_in(&nimbra, cx, 2, 3);
    asked.push(to(Some(Category::Promotions)));
    undo(&nimbra, cx);
    asked.push(to(Some(Category::Forums)));
    assert_eq!(chosen(&fake), asked);
    assert!(!nimbra.read_with(cx, |n, _| n.can_undo()), "once");
    always_show_in(&nimbra, cx, 2, 0);
    asked.push(to(None));
    assert_eq!(chosen(&fake), asked);
    // Something else done since is what Undo takes back.
    nimbra.update(cx, |n, cx| {
        n.row_action(0, RowAction::Done, cx);
    });
    cx.run_until_parked();
    undo(&nimbra, cx);
    assert_eq!(chosen(&fake), asked);
    assert_eq!(asked_of(&fake, "t1"), ["Archive", "Unarchive"]);
}

#[test]
fn the_more_menu_puts_the_open_conversations_sender_in_a_category() {
    use nimbra_core::sorting::Category;
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = sorted_inbox(&mut app, false);
    open_the_top(cx);
    toolbar(&nimbra, cx, Menu::More);
    choose(&nimbra, cx, Menu::More, |n| {
        n.more_actions
            .iter()
            .position(|a| *a == MoreAction::Category)
    });
    assert!(menu_open(&nimbra, cx), "the categories, under the same ⋯");
    // Automatic, People, Notifications.
    nimbra.update(cx, |n, cx| n.menu_choice(Menu::RowCategory, 2, cx));
    cx.run_until_parked();
    let mut asked = vec![("t1@example.com".to_string(), Some(Category::Forums))];
    assert_eq!(chosen(&fake), asked);
    undo(&nimbra, cx);
    asked.push(("t1@example.com".to_string(), None));
    assert_eq!(chosen(&fake), asked);
    // Categories off: not offered.
    nimbra.update(cx, |n, _| {
        n.settings.inbox_categories.clear();
        assert!(
            !n.more_menu()
                .iter()
                .any(|(a, ..)| *a == MoreAction::Category)
        );
    });
}

#[test]
fn a_category_picked_on_gmail_offers_no_undo() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = sorted_inbox(&mut app, true);
    always_show_in(&nimbra, cx, 2, 3);
    assert_eq!(chosen(&fake).len(), 1);
    assert!(!nimbra.read_with(cx, |n, _| n.can_undo()));
}

#[test]
fn a_rows_menu_offers_categories_only_for_one_sender_on_a_sorted_inbox() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = sorted_inbox(&mut app, false);
    let offered = |cx: &mut VisualTestContext| {
        let menu = right_click(&nimbra, cx, 2);
        let offered = nimbra.read_with(cx, |n, _| n.row_actions.contains(&RowAction::Category));
        keys(menu, cx, "escape");
        offered
    };
    assert!(offered(cx));
    pick(&nimbra, cx, &[0, 2]);
    assert!(!offered(cx), "several picked");
    pick(&nimbra, cx, &[]);
    // From the user's own address.
    let me = nimbra.read_with(cx, |n, _| n.settings.accounts[0].email.clone());
    let was = nimbra.update(cx, |n, _| {
        let row = &mut n.mails[2].row;
        std::mem::replace(&mut row.header.from.address, me)
    });
    assert!(!offered(cx), "the user's own");
    nimbra.update(cx, |n, _| {
        n.mails[2].row.header.from.address = was;
        n.settings.inbox_categories.clear();
    });
    assert!(!offered(cx), "categories off");
}

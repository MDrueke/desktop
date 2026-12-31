//! The notices wait (`notices`, WCAG 2.2.1): held under the pointer, failures and notices
//! with a button kept until put away, Esc puts one away, and a screen reader is told each.

use super::*;
use crate::app::a11y_tests::{A11yNode, A11yTree, launched_accessible, redraw};
use crate::app::app_tests::wait;
use gpui::{Modifiers, VisualTestContext, point, px};

/// Says `text` in the main window, as a failure or not, and lets it show.
fn say(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, text: &str, failed: bool) {
    nimbra.update(cx, |n, cx| {
        if failed {
            n.say_failure(text.to_string());
        } else {
            n.notice = Some(text.to_string().into());
        }
        cx.notify();
    });
    redraw(cx);
    assert!(showing(nimbra, cx), "the notice shows");
}

fn showing(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> bool {
    nimbra.read_with(cx, |n, _| n.notice.is_some() && n.notice_window.is_some())
}

/// The notice's node, whatever it is to a screen reader.
fn notice_node(cx: &mut VisualTestContext, text: &str) -> A11yNode {
    let tree = A11yTree::of(cx);
    tree.find("Status", text)
        .or_else(|| tree.find("Alert", text))
        .unwrap_or_else(|| panic!("no notice {text:?}: {}", tree.dump()))
}

/// The pointer over the notice `text` (`over`), or well away from it.
fn hover(cx: &mut VisualTestContext, text: &str, over: bool) {
    let scale = cx.update(|window, _| window.scale_factor());
    let [x0, y0, x1, y1] = notice_node(cx, text).bounds().expect("its bounds");
    let at = if over {
        point(
            px(((x0 + x1) / 2.) as f32 / scale),
            px(((y0 + y1) / 2.) as f32 / scale),
        )
    } else {
        point(px(5.), px(5.))
    };
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

#[test]
fn a_notice_goes_after_its_time_but_not_while_the_pointer_is_over_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    // Unheld, it goes after its time (4 s for a short one).
    say(&nimbra, cx, "Labelled", false);
    wait(cx, Duration::from_secs(5));
    assert!(!showing(&nimbra, cx), "gone after its time");

    say(&nimbra, cx, "Moved to Archive", false);
    wait(cx, Duration::from_secs(1));
    hover(cx, "Moved to Archive", true);
    // A minute under the pointer: still there.
    wait(cx, Duration::from_secs(60));
    assert!(showing(&nimbra, cx), "held under the pointer");
    // The pointer leaves: what was left of its time, and a few seconds at least.
    hover(cx, "Moved to Archive", false);
    wait(cx, Duration::from_secs(3));
    assert!(
        showing(&nimbra, cx),
        "a few seconds after the pointer leaves"
    );
    wait(cx, Duration::from_secs(2));
    assert!(!showing(&nimbra, cx), "then gone");
}

#[test]
fn a_notice_the_pointer_left_the_window_from_goes_after_its_time() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    say(&nimbra, cx, "Moved to Archive", false);
    hover(cx, "Moved to Archive", true);
    wait(cx, Duration::from_secs(60));
    assert!(showing(&nimbra, cx), "held under the pointer");
    // Out of the window at once, as from a pop-up: no move is told outside the notice, and
    // the window is drawn again since.
    cx.simulate_event(gpui::MouseExitEvent::default());
    cx.run_until_parked();
    redraw(cx);
    wait(cx, Duration::from_secs(6));
    assert!(!showing(&nimbra, cx), "gone after its time");
}

#[test]
fn a_failure_stays_until_it_is_put_away_and_esc_puts_it_away() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let text = "Couldn't empty Trash.";
    say(&nimbra, cx, text, true);
    wait(cx, Duration::from_secs(120));
    assert!(showing(&nimbra, cx), "a failure stays");
    // Said at once to a screen reader, as an alert, with a Dismiss button to press.
    redraw(cx);
    let tree = A11yTree::of(cx);
    let alert = tree.expect("Alert", text);
    assert_eq!(alert.live(), Some("Assertive"));
    tree.expect("Button", &t!("actions-menu-dismiss"));
    // Esc puts it away.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
}

/// The failures shown under the notice, the oldest first.
fn standing(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        n.standing
            .iter()
            .map(|(text, _)| text.to_string())
            .collect()
    })
}

#[test]
fn a_failure_stays_whatever_is_said_after_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let (first, second) = ("“Lunch” may already be sent.", "Couldn't empty Trash.");
    say(&nimbra, cx, first, true);
    say(&nimbra, cx, "Back online.", false);
    redraw(cx);
    assert_eq!(standing(&nimbra, cx), [first]);
    let tree = A11yTree::of(cx);
    tree.expect("Status", "Back online.");
    // Shown still, but not said a second time.
    assert_ne!(tree.expect("Alert", first).live(), Some("Assertive"));
    // The newer one goes after its time, not the failure.
    wait(cx, Duration::from_secs(120));
    redraw(cx);
    assert!(!showing(&nimbra, cx));
    assert_eq!(standing(&nimbra, cx), [first]);
    // Nor does another failure take its place; Esc puts the newest away first.
    say(&nimbra, cx, second, true);
    redraw(cx);
    assert_eq!(standing(&nimbra, cx), [first]);
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
    assert_eq!(standing(&nimbra, cx), [first]);
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert!(standing(&nimbra, cx).is_empty());
    assert!(nimbra.read_with(cx, |n, _| n.failures.is_empty()));
}

#[test]
fn why_a_mailbox_did_not_load_goes_once_one_does_and_other_failures_stay() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    say(&nimbra, cx, "Not sent.", true);
    nimbra.update(cx, |n, cx| {
        n.say_load_failure("The server said no.");
        cx.notify();
    });
    redraw(cx);
    assert!(showing(&nimbra, cx));
    nimbra.update(cx, |n, cx| {
        n.mailbox_loaded();
        cx.notify();
    });
    redraw(cx);
    assert!(!showing(&nimbra, cx));
    assert_eq!(standing(&nimbra, cx), ["Not sent."]);
}

#[test]
fn a_notice_waits_while_the_account_sheet_is_open_over_its_buttons() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    say(&nimbra, cx, "Couldn't empty Trash.", true);
    nimbra.update(cx, |n, cx| n.open_account_sheet(None, cx));
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| n.account_sheet_over_main()));
    assert!(!showing(&nimbra, cx), "not over the sheet");
    nimbra.update(cx, |n, cx| {
        n.account_sheet = None;
        cx.notify();
    });
    redraw(cx);
    assert!(showing(&nimbra, cx), "it was not lost");
}

#[test]
fn a_later_notice_with_a_failures_words_is_no_failure() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let text = "Couldn't empty Trash.";
    say(&nimbra, cx, text, true);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
    // The same words later, as an ordinary notice: said politely, and gone by itself.
    say(&nimbra, cx, text, false);
    redraw(cx);
    let tree = A11yTree::of(cx);
    assert!(
        tree.find("Alert", text).is_none(),
        "no alert: {}",
        tree.dump()
    );
    assert_eq!(tree.expect("Status", text).live(), Some("Polite"));
    wait(cx, Duration::from_secs(10));
    assert!(!showing(&nimbra, cx), "gone after its time");
}

#[test]
fn a_notice_with_a_button_stays_until_it_is_acted_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let text = "Scheduled for tomorrow.";
    nimbra.update(cx, |n, cx| {
        n.notice_action = Some((text.into(), NoticeAction::ViewScheduled));
        n.notice = Some(text.into());
        cx.notify();
    });
    redraw(cx);
    wait(cx, Duration::from_secs(120));
    assert!(showing(&nimbra, cx), "kept while it offers something to do");
    redraw(cx);
    let tree = A11yTree::of(cx);
    let status = tree
        .descendants(&tree.root())
        .into_iter()
        .find(|n| n.role() == "Status" && n.label().is_some_and(|l| l.starts_with(text)))
        .unwrap_or_else(|| panic!("no notice: {}", tree.dump()));
    assert_eq!(status.live(), Some("Polite"));
    tree.expect("Button", &NoticeAction::ViewScheduled.label());
    // A screen reader hears where the button is on the keyboard too.
    let label = status.label().unwrap_or_default().to_string();
    assert!(label.starts_with(text), "{label}");
    assert!(
        label.contains(t!("palette-a11y").to_lowercase().as_str()),
        "{label}"
    );
    // The palette has it first; picking it does what the button does.
    nimbra.update(cx, |n, cx| {
        n.open_palette(crate::app::palette::PaletteMode::Commands, cx)
    });
    cx.run_until_parked();
    let first = nimbra.read_with(cx, |n, _| n.palette_rows[0].clone());
    assert_eq!(
        first.run,
        crate::app::palette::PaletteRun::Notice(NoticeAction::ViewScheduled)
    );
    assert_eq!(first.label, NoticeAction::ViewScheduled.label().to_string());
    nimbra.update(cx, |n, cx| n.run_palette(cx));
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);
    // Gone with the notice.
    nimbra.update(cx, |n, cx| {
        n.open_palette(crate::app::palette::PaletteMode::Commands, cx)
    });
    cx.run_until_parked();
    let notice_rows = nimbra.read_with(cx, |n, _| {
        n.palette_rows
            .iter()
            .filter(|r| matches!(r.run, crate::app::palette::PaletteRun::Notice(_)))
            .count()
    });
    assert_eq!(notice_rows, 0);
}

#[test]
fn an_info_notice_is_a_polite_status_said_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    say(&nimbra, cx, "Labelled Work", false);
    redraw(cx);
    let tree = A11yTree::of(cx);
    let said: Vec<_> = tree
        .descendants(&tree.root())
        .into_iter()
        .filter(|n| n.label() == Some("Labelled Work"))
        .collect();
    // Drawn in the main window, it is its own live region; in a pop-up (macOS, Windows),
    // the main window says it. Either way, once.
    assert_eq!(said.len(), 1, "{}", tree.dump());
    assert_eq!(said[0].role(), "Status");
    assert_eq!(said[0].live(), Some("Polite"));
}

#[test]
fn the_undo_pill_waits_under_the_pointer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |n, cx| n.offer_undo("Archived", cx));
    redraw(cx);
    let open = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.undo_window.is_some());
    assert!(open(cx));
    nimbra.update(cx, |n, cx| n.notice_hovered(Slot::Undo, true, cx));
    wait(cx, Duration::from_secs(60));
    assert!(open(cx), "held under the pointer");
    nimbra.update(cx, |n, cx| n.notice_hovered(Slot::Undo, false, cx));
    // Under the pointer from the start: its whole 6 seconds again, then gone.
    wait(cx, UNDO_SHOWN - Duration::from_millis(100));
    assert!(open(cx), "what was left of its time");
    wait(cx, Duration::from_millis(200));
    assert!(!open(cx), "then gone");
}

#[test]
fn the_undo_pill_never_covers_a_notice_whichever_came_first() {
    let message = Some((1, Duration::from_secs(5)));
    let cases = [true, false].map(|first| [(first, None), (first, message)]);
    for (notice_first, sending) in cases.into_iter().flatten() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        let notice = |cx: &mut VisualTestContext| {
            nimbra.update(cx, |n, cx| {
                n.say_failure("You're offline.");
                cx.notify();
            });
            redraw(cx);
        };
        if notice_first {
            notice(cx);
        }
        nimbra.update(cx, |n, cx| n.offer_undo_for("Sending…", sending, cx));
        redraw(cx);
        if !notice_first {
            notice(cx);
        }
        nimbra.read_with(cx, |n, _| {
            let (notice, pill) = (n.notice_window.as_ref(), n.undo_window.as_ref());
            let (notice, pill) = (notice.expect("the notice"), pill.expect("the pill"));
            // In pop-ups of their own (macOS, Windows), they are placed by the same sum.
            let at = |bounds: Option<menus::Bounds4>| bounds.map(|(_, y, _, h)| (y, y + h));
            let (window, left) = ((1000., 800.), 0.);
            if let (Some((_, bottom)), Some((top, _))) = (
                at(notice.inline_bounds(window, left)),
                at(pill.inline_bounds(window, left)),
            ) {
                assert!(bottom <= top, "{notice_first} {sending:?}: {bottom} {top}");
            }
        });
    }
}

#[test]
fn a_failure_over_a_message_window_stays_is_said_there_and_esc_there_puts_it_away() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    crate::app::app_tests::open_the_top(cx);
    cx.simulate_keystrokes("o");
    cx.run_until_parked();
    let opened = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("the thread opens in a window of its own");
    let here = gpui::AnyWindowHandle::from(opened);
    let text = "Couldn't save the attachment.";
    nimbra.update(cx, |n, cx| {
        n.say_failure_in(Some(here), text.to_string());
        cx.notify();
    });
    let mut over = VisualTestContext::from_window(here, &cx.cx);
    crate::app::a11y_tests::screen_reader_on(&mut over);
    let shown = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.window_notice_popup.is_some() && n.window_notice.is_some()
        })
    };
    assert!(shown(cx), "it shows over the window");
    wait(cx, Duration::from_secs(120));
    assert!(shown(cx), "a failure stays");
    // Its pop-up never has the focus: the window it is over says it, at once.
    redraw(&mut over);
    let tree = A11yTree::of(&mut over);
    let alert = tree.expect("Alert", text);
    assert_eq!(alert.live(), Some("Assertive"));
    // Esc in that window puts it away.
    over.cx
        .update_window(here, |_, window, _| window.activate_window())
        .expect("the window is open");
    over.cx.simulate_keystrokes(here, "escape");
    cx.run_until_parked();
    assert!(!shown(cx), "Esc put it away");
}

/// The main window's notice, as a pop-up of its own (`OWN_WINDOW`).
fn notice_popup(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> gpui::AnyWindowHandle {
    nimbra
        .read_with(cx, |n, _| match &n.notice_window {
            Some(Floating::Window(handle)) => Some(gpui::AnyWindowHandle::from(*handle)),
            _ => None,
        })
        .expect("the notice is a pop-up of its own")
}

/// The waits of the notices above in pop-ups of their own, as on the Mac and Windows: a
/// failure stays, its Dismiss button in its pop-up, and Esc in the main window puts it
/// away; a notice stands still while the pointer is over its pop-up.
#[test]
fn in_pop_ups_a_failure_stays_and_a_notice_waits_under_the_pointer() {
    OWN_WINDOW.set(true);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let text = "Couldn't empty Trash.";
    say(&nimbra, cx, text, true);
    wait(cx, Duration::from_secs(120));
    assert!(showing(&nimbra, cx), "a failure stays");
    let shown = popup_tree(notice_popup(&nimbra, cx), cx);
    shown.expect("Button", &t!("actions-menu-dismiss"));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.notice.clone()), None);

    let text = "Moved to Archive";
    say(&nimbra, cx, text, false);
    wait(cx, Duration::from_secs(1));
    let handle = notice_popup(&nimbra, cx);
    let mut popup = VisualTestContext::from_window(handle, &cx.cx);
    crate::app::a11y_tests::screen_reader_on(&mut popup);
    let scale = popup.update(|window, _| window.scale_factor());
    let tree = A11yTree::of(&mut popup);
    let card = tree
        .find("Status", text)
        .unwrap_or_else(|| panic!("no notice {text:?}: {}", tree.dump()));
    let [x0, y0, x1, y1] = card.bounds().expect("its bounds");
    popup.simulate_mouse_move(
        point(
            px(((x0 + x1) / 2.) as f32 / scale),
            px(((y0 + y1) / 2.) as f32 / scale),
        ),
        None,
        Modifiers::none(),
    );
    cx.run_until_parked();
    wait(cx, Duration::from_secs(60));
    assert!(showing(&nimbra, cx), "held under the pointer");
    OWN_WINDOW.set(false);
}

/// The pop-up window `handle`'s tree, its screen reader on.
fn popup_tree(handle: gpui::AnyWindowHandle, cx: &mut VisualTestContext) -> A11yTree {
    let mut popup = VisualTestContext::from_window(handle, &cx.cx);
    crate::app::a11y_tests::screen_reader_on(&mut popup);
    A11yTree::of(&mut popup)
}

/// Every node of `tree` labelled `text`.
fn labelled(tree: &A11yTree, text: &str) -> Vec<A11yNode> {
    tree.descendants(&tree.root())
        .into_iter()
        .filter(|n| n.label() == Some(text))
        .collect()
}

/// On the Mac and Windows the notice and the Undo pill are pop-ups of their own, which never
/// have the focus: the main window says their words, once, and the pop-ups only show them.
#[test]
fn in_pop_ups_the_notice_and_the_undo_pill_are_said_from_the_main_window() {
    OWN_WINDOW.set(true);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    say(&nimbra, cx, "Labelled Work", false);
    assert!(nimbra.read_with(cx, |n, _| matches!(
        n.notice_window,
        Some(Floating::Window(_))
    )));
    redraw(cx);
    let main = A11yTree::of(cx);
    let said = labelled(&main, "Labelled Work");
    assert_eq!(said.len(), 1, "{}", main.dump());
    assert_eq!(said[0].role(), "Status");
    assert_eq!(said[0].live(), Some("Polite"));
    let handle = nimbra
        .read_with(cx, |n, _| match &n.notice_window {
            Some(Floating::Window(handle)) => Some(gpui::AnyWindowHandle::from(*handle)),
            _ => None,
        })
        .expect("the notice is a pop-up of its own");
    let shown = popup_tree(handle, cx);
    let card = labelled(&shown, "Labelled Work");
    assert_eq!(card.len(), 1, "{}", shown.dump());
    assert_eq!(
        card[0].live(),
        None,
        "not said a second time from the pop-up"
    );

    nimbra.update(cx, |n, cx| n.offer_undo("Archived", cx));
    redraw(cx);
    assert!(nimbra.read_with(cx, |n, _| matches!(
        n.undo_window,
        Some(Floating::Window(_))
    )));
    let main = A11yTree::of(cx);
    let said = labelled(&main, "Archived");
    assert_eq!(said.len(), 1, "{}", main.dump());
    assert_eq!(said[0].role(), "Status");
    assert_eq!(said[0].live(), Some("Polite"));
    OWN_WINDOW.set(false);
}

//! A message's attachments picked in the reader (`attachment_picks`): by their checkbox,
//! with Shift, all at once; what a drag and Save take then; and when they are let go.

use super::attachment_picks::MessageFiles;
use super::*;
use crate::app::a11y_tests::redraw;
use crate::app::app_tests::{launched_with, open_the_top};
use gpui::{Modifiers, MouseButton};
use nimbra_core::testing::Fake;

fn photo(n: usize) -> mail::Attachment {
    mail::Attachment {
        message_id: "m1".into(),
        attachment_id: format!("a{n}"),
        name: format!("IMG_{n}.jpeg"),
        mime: "image/jpeg".into(),
        size: 2_000,
        rfc_message_id: None,
    }
}

/// The open conversation's message with these many photos, as its cards have them.
fn with_photos(
    nimbra: &Entity<Nimbra>,
    many: usize,
    cx: &mut gpui::VisualTestContext,
) -> MessageFiles {
    let of = nimbra.update(cx, |n, cx| {
        let row = n.selected;
        n.mails[row].header.attachments = (0..many).map(photo).collect();
        cx.notify();
        MessageFiles {
            thread: n.thread_key(&n.mails[row]),
            base: 0,
            account: n.mails[row].account.clone(),
            files: n.mails[row].header.attachments.clone().into(),
        }
    });
    redraw(cx);
    of
}

fn picked(nimbra: &Entity<Nimbra>, of: &MessageFiles, cx: &gpui::VisualTestContext) -> Vec<usize> {
    nimbra.read_with(cx, |n, _| n.picked_attachments(of).into_iter().collect())
}

fn dragged(
    nimbra: &Entity<Nimbra>,
    of: &MessageFiles,
    i: usize,
    cx: &gpui::VisualTestContext,
) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let files = n.attachments_to_drag(of, i);
        files.into_iter().map(|(att, _)| att.name).collect()
    })
}

fn press(at: &'static str, keys: Modifiers, cx: &mut gpui::VisualTestContext) {
    let spot = cx
        .debug_bounds(at)
        .unwrap_or_else(|| panic!("{at} is drawn"));
    cx.simulate_mouse_move(spot.center(), None::<MouseButton>, keys);
    cx.simulate_click(spot.center(), keys);
    cx.run_until_parked();
    redraw(cx);
}

#[test]
fn files_are_picked_by_their_checkbox_and_a_drag_of_one_takes_them_all() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    open_the_top(cx);

    // A lone file has no checkbox.
    with_photos(&nimbra, 1, cx);
    assert!(cx.debug_bounds("attachment-pick-0").is_none());

    let of = with_photos(&nimbra, 5, cx);
    press("attachment-pick-1", Modifiers::default(), cx);
    assert_eq!(picked(&nimbra, &of, cx), [1]);
    // Shift: every one up to it.
    press("attachment-pick-3", Modifiers::shift(), cx);
    assert_eq!(picked(&nimbra, &of, cx), [1, 2, 3]);
    press("attachment-pick-2", Modifiers::default(), cx);
    assert_eq!(picked(&nimbra, &of, cx), [1, 3]);
    // The card itself, with ⌘ (Ctrl).
    let command = cx.update(|_, cx| Modifiers::secondary_key(cx));
    press("attachment-open-0", command, cx);
    assert_eq!(picked(&nimbra, &of, cx), [0, 1, 3]);

    let together = ["IMG_0.jpeg", "IMG_1.jpeg", "IMG_3.jpeg"];
    assert_eq!(dragged(&nimbra, &of, 3, cx), together);
    // One that is not picked goes alone.
    assert_eq!(dragged(&nimbra, &of, 4, cx), ["IMG_4.jpeg"]);
    // Their downloads began as they were picked, for the drag to have them at once.
    nimbra.read_with(cx, |n, _| {
        let ready = |i: usize| {
            let key = reading::attachment_key(&of.files[i]);
            n.drag_downloads.contains_key(&key)
        };
        assert!(ready(0) && ready(1) && ready(3) && !ready(4));
    });

    // Esc lets them go, and the conversation stays open.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(picked(&nimbra, &of, cx).is_empty());
    assert!(nimbra.read_with(cx, |n, _| !n.reader_idle));
}

#[test]
fn all_are_picked_at_once_and_let_go_with_the_conversation() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m0", &["INBOX"], 1_500);
    fake.add_message("t1", "m1", &["INBOX"], 2_000);
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    open_the_top(cx);
    let of = with_photos(&nimbra, 12, cx);
    nimbra.update(cx, |n, cx| n.pick_all_attachments(&of, cx));
    redraw(cx);
    assert_eq!(picked(&nimbra, &of, cx).len(), 12);
    assert_eq!(dragged(&nimbra, &of, 7, cx).len(), 12);
    // One saved is picked no longer.
    nimbra.update(cx, |n, _| n.unpick_attachment(&of, 7));
    assert_eq!(picked(&nimbra, &of, cx).len(), 11);

    // Read again, a file may have another id: they are picked by place.
    let mut again = of.clone();
    again.files = of
        .files
        .iter()
        .cloned()
        .map(|mut att| {
            att.attachment_id.push('x');
            att
        })
        .collect();
    assert_eq!(picked(&nimbra, &again, cx).len(), 11);

    // Another message's go with them.
    let mut other = of.clone();
    other.files = (0..3)
        .map(photo)
        .map(|att| mail::Attachment {
            message_id: "m2".into(),
            ..att
        })
        .collect();
    other.base = 100;
    nimbra.update(cx, |n, cx| {
        let row = n.selected;
        n.mails[row].earlier[0].header.attachments = other.files.to_vec();
        n.pick_attachment(&other, 2, false, cx)
    });
    assert_eq!(picked(&nimbra, &other, cx), [2]);
    assert_eq!(picked(&nimbra, &of, cx).len(), 11);
    assert_eq!(dragged(&nimbra, &other, 2, cx).len(), 12);
    // Folded, a message's are let go: nothing out of sight is dragged.
    nimbra.update(cx, |n, _| n.set_open(&of.thread, 0, false));
    assert!(picked(&nimbra, &other, cx).is_empty());
    assert_eq!(dragged(&nimbra, &of, 1, cx).len(), 11);
    // One without files takes no other message's with it.
    nimbra.update(cx, |n, _| {
        let row = n.selected;
        n.mails[row].earlier[0].header.attachments.clear();
        n.set_open(&of.thread, 0, false)
    });
    assert_eq!(picked(&nimbra, &of, cx).len(), 11);

    // A window of its own closing leaves them while the main window shows them.
    nimbra.update(cx, |n, _| n.leave_picks_in(&other.thread));
    assert_eq!(picked(&nimbra, &of, cx).len(), 11);

    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert!(picked(&nimbra, &of, cx).is_empty());
}

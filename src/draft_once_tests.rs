//! A draft is in one composer at most, and in none once it is sent (`Nimbra::edit_draft`),
//! whichever row or window it is opened from again. In GPUI's test app with a server in
//! memory, as `app_tests`.

use super::app_tests::{launched_with, sent, signed_in, undo_time, wait, window, write_new};
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

/// A server with a draft to Mira, "d1" in conversation t1, and Nimbra open on Drafts.
fn a_draft() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let at = super::composer::now_ms() - 60_000;
    fake.add_message("t1", "m-d1", &["DRAFT"], at);
    put_draft(&fake, "d1", "See you at noon");
    fake
}

fn put_draft(fake: &Fake, id: &str, body: &str) {
    let draft = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: body.into(),
        // A reply: a save leaves it in its conversation.
        reply: Some(mail::ReplyTo {
            thread_id: "t1".into(),
            message_id: "<m1@example.com>".into(),
            references: Vec::new(),
        }),
        ..Default::default()
    };
    fake.drafts.lock().unwrap().insert(id.into(), draft);
    let mut threads = fake.draft_threads.lock().unwrap();
    threads.insert(id.into(), "t1".into());
}

/// Edit draft on t1's row in Drafts, once the server answered.
fn edit_in_drafts(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.row_of("t1", &n.account_id.clone()).expect("in Drafts");
        // The main window's, whichever has the keyboard.
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
}

/// The serial of the composer on screen.
fn open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<u64> {
    nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial))
}

fn composers(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.read_with(cx, |n, _| n.composers().count())
}

#[test]
fn a_draft_sent_and_still_in_drafts_is_not_opened_to_be_sent_again() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    assert!(open(&nimbra, cx).is_some());
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert_eq!(open(&nimbra, cx), None, "waiting out Undo");
    edit_in_drafts(&nimbra, cx);
    assert_eq!(open(&nimbra, cx), None);
    let said = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(said, Some(t!("scheduling-being-sent")));
    // Taken back, it opens again.
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert!(open(&nimbra, cx).is_some());
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
}

#[test]
fn a_message_that_waits_for_the_connection_is_not_opened_from_drafts() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    fake.offline.store(true, SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let parked = nimbra.read_with(cx, |n, _| n.parked.len());
    assert_eq!((sent(&fake).len(), parked), (0, 0), "only its queue has it");
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let holder = |id: &str, account: &str, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.draft_holder(account, id))
    };
    let sending = Some(super::composer::DraftHolder::Sending);
    assert_eq!(holder("d1", &account, cx), sending);
    assert_eq!(holder("d1", "another", cx), None, "another account's");
    fake.offline.store(false, SeqCst);
    edit_in_drafts(&nimbra, cx);
    assert_eq!(open(&nimbra, cx), None);
}

#[test]
fn a_draft_open_in_its_own_window_is_not_opened_beside_it_under_its_next_id() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    let serial = open(&nimbra, cx).expect("open");
    nimbra.update(cx, |n, cx| n.detach_compose(cx));
    cx.run_until_parked();
    assert_eq!(composers(&nimbra, cx), 1);
    // Its row in Drafts is another since: a conversation of its own, as IMAP lists it.
    nimbra.update(cx, |n, _| {
        let composer = n.composer_mut(serial).expect("detached");
        composer.listed_as = Some("before".into());
    });
    edit_in_drafts(&nimbra, cx);
    assert_eq!(composers(&nimbra, cx), 1, "the same draft");
    // Fetched before its last save, which gave it another id.
    nimbra.update(cx, |n, _| {
        let composer = n.composer_mut(serial).expect("detached");
        composer.past_drafts = composer.draft_id.replace("d2".into()).into_iter().collect();
    });
    edit_in_drafts(&nimbra, cx);
    assert_eq!(composers(&nimbra, cx), 1, "as it was before");
}

#[test]
fn undo_brings_back_no_second_composer_for_a_draft_opened_again_since() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    edit_in_drafts(&nimbra, cx);
    cx.simulate_input("A change ");
    wait(cx, Duration::from_secs(3));
    // A new message takes its place, which Undo can take back, and is closed.
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.replaced.is_some()));
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    cx.run_until_parked();
    edit_in_drafts(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.detach_compose(cx));
    cx.run_until_parked();
    assert_eq!(composers(&nimbra, cx), 1);
    nimbra.update(cx, |n, cx| n.on_desk(None, cx, |n, cx| n.undo(cx)));
    cx.run_until_parked();
    assert_eq!(composers(&nimbra, cx), 1);
}

#[test]
fn undo_on_the_pill_takes_back_its_message_while_another_is_written() {
    for send in [true, false] {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        nimbra.update(cx, |n, cx| {
            if send {
                n.send_mail(cx)
            } else {
                n.discard_compose(cx)
            }
        });
        cx.run_until_parked();
        write_new(cx, "ana@example.com", "Dinner", "At eight");
        nimbra.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, cx| {
            let open = n.compose.as_ref().expect("back on screen");
            assert_eq!(open.subject.read(cx).text(), "Lunch", "sent: {send}");
        });
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo + std::time::Duration::from_secs(10));
        // Before: it went all the same.
        assert!(sent(&fake).is_empty(), "sent: {send}");
        let drafts = fake.drafts.lock().unwrap();
        assert!(
            drafts.values().any(|d| d.subject == "Dinner"),
            "the other one is in Drafts"
        );
    }
}

#[test]
fn another_draft_opens_while_one_is_sent() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    fake.draft_threads.lock().unwrap().remove("d1");
    put_draft(&fake, "d9", "And the other one");
    edit_in_drafts(&nimbra, cx);
    let id = nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().and_then(|c| c.draft_id.clone())
    });
    assert_eq!(id.as_deref(), Some("d9"));
}

/// t1 open: Mira's message, then the reply to it still in Drafts. `mailbox`: listed there.
fn a_reply_in_drafts_open(
    mailbox: View,
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) {
    nimbra.update(cx, |n, cx| {
        n.original = false;
        n.select_mailbox(mailbox, cx)
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.selected;
        assert!(n.mails[row].header.draft, "the draft is the latest");
        assert_eq!(n.mails[row].earlier.len(), 1);
        // Mira's message open too.
        n.mails[row].earlier[0].expanded = true;
        cx.notify();
    });
    cx.run_until_parked();
}

fn click(cx: &mut gpui::VisualTestContext, what: &'static str) {
    let at = cx.debug_bounds(what).expect(what);
    cx.simulate_click(at.center(), gpui::Modifiers::none());
    wait(cx, Duration::from_secs(1));
}

/// `a_draft`'s server, with Mira's message (m1) before the draft.
fn a_reply_in_drafts() -> Arc<Fake> {
    let fake = a_draft();
    let at = super::composer::now_ms() - 120_000;
    fake.add_message("t1", "m1", &["INBOX"], at);
    fake
}

#[test]
fn only_a_click_on_the_draft_s_own_text_opens_the_editor() {
    for mailbox in [View::Drafts, View::Inbox] {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, a_reply_in_drafts());
        a_reply_in_drafts_open(mailbox, &nimbra, cx);
        click(cx, "message-body-1");
        assert_eq!(open(&nimbra, cx), None, "another message's");
        click(cx, "message-body-0");
        assert!(open(&nimbra, cx).is_some(), "the draft's");
    }
}

#[test]
fn a_draft_s_own_menu_edits_it_and_no_other_message_s_does() {
    use super::menus::MessageAction;
    for mailbox in [View::Drafts, View::Inbox] {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, a_reply_in_drafts());
        a_reply_in_drafts_open(mailbox, &nimbra, cx);
        let first = |n: &Nimbra, at| n.message_menu(at).first().map(|(action, ..)| *action);
        nimbra.read_with(cx, |n, _| {
            assert!(first(n, 0) == Some(MessageAction::EditDraft));
            assert!(first(n, 1) != Some(MessageAction::EditDraft));
        });
        cx.update(|window, cx| {
            nimbra.update(cx, |n, cx| n.toggle_menu(Menu::Message(0), window, cx))
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| n.menu_choice(Menu::Message(0), 0, cx));
        wait(cx, Duration::from_secs(1));
        assert!(open(&nimbra, cx).is_some());
    }
}

/// A reply's draft in its conversation outside Drafts is discarded from its own ⋯, as in
/// Drafts: deleted for good once Undo is over, never to Trash, Mira's message staying open.
/// `undo`: taken back before then, it is kept and shown again.
fn discarded_from_its_conversation(undo: bool) {
    use super::menus::MessageAction;
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        let actions: Vec<_> = n.message_menu(0).into_iter().map(|(a, ..)| a).collect();
        assert!(actions.last() == Some(&MessageAction::DiscardDraft));
        assert!(!actions.contains(&MessageAction::Delete));
        assert!(!actions.contains(&MessageAction::MarkUnreadFromHere));
        assert!(!actions.contains(&MessageAction::ForwardAsAttachment));
        let mira: Vec<_> = n.message_menu(1).into_iter().map(|(a, ..)| a).collect();
        assert!(mira.contains(&MessageAction::Delete));
        assert!(!mira.contains(&MessageAction::DiscardDraft));
    });
    let drafts = |n: &Nimbra| n.counts.get("DRAFT").map(|c| c.1);
    let before = nimbra.read_with(cx, |n, _| drafts(n).unwrap_or(0));
    nimbra.update(cx, |n, cx| n.discard_message(0, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(drafts(n), Some(before - 1), "off Drafts' count at once");
        let row = n.row_of("t1", &n.account_id).expect("still listed");
        assert_eq!(n.selected, row, "still open");
        assert!(!n.mails[row].header.draft, "Mira's message is the latest");
        assert!(n.mails[row].earlier.is_empty() && n.mails[row].aside.is_empty());
    });
    if undo {
        nimbra.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("still listed");
            assert!(n.mails[row].header.draft, "the draft is back");
            assert_eq!(drafts(n), Some(before));
            assert_eq!(n.mails[row].earlier.len(), 1);
        });
    }
    wait(cx, UNDO_DELAY + Duration::from_secs(1));
    assert_eq!(fake.drafts.lock().unwrap().is_empty(), !undo);
    let trashed = fake
        .asked()
        .iter()
        .any(|(_, change)| change.contains("rash"));
    assert!(!trashed, "never to Trash");
}

#[test]
fn a_draft_saved_and_closed_is_counted_though_the_server_counts_it_late() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let drafts = |n: &Nimbra| n.counts.get("DRAFT").map(|c| c.1).unwrap_or(0);
    let before = nimbra.read_with(cx, |n, _| drafts(n));
    super::app_tests::write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    nimbra.update(cx, |n, cx| {
        n.compose.as_mut().expect("writing").keep_draft = true;
        n.close_compose(cx);
    });
    cx.run_until_parked();
    // The server's own count, asked for before it had the draft.
    nimbra.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, before));
    });
    fake.add(Fake::thread("t9", &["DRAFT"], 9_000));
    wait(cx, Duration::from_secs(7));
    assert_eq!(nimbra.read_with(cx, |n, _| drafts(n)), before + 1);
}

#[test]
fn a_draft_deleted_in_drafts_leaves_its_count_at_once_and_says_discard() {
    use super::menus::RowAction;
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    let drafts = |n: &Nimbra| n.counts.get("DRAFT").map(|c| c.1).unwrap_or(0);
    nimbra.update(cx, |n, cx| {
        let before = drafts(n);
        assert!(before >= 1, "counted: {before}");
        n.selected = n.row_of("t1", &n.account_id).expect("in Drafts");
        assert_eq!(super::reading::trash_word(true), t!("compose-discard"));
        assert_eq!(
            RowAction::DiscardDraft.label().1,
            t!("reading-discard-draft")
        );
        n.remove_selected(mail::Change::Trash, cx);
        assert_eq!(drafts(n), before - 1);
    });
}

#[test]
fn drafts_offers_nothing_meant_for_mail_received() {
    use super::menus::{MoreAction, RowAction};
    use nimbra_core::settings::RowButton;
    // Mira's message is in the inbox: elsewhere its conversation can be marked done.
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    a_reply_in_drafts_open(View::Drafts, &nimbra, cx);
    let row = nimbra.update(cx, |n, _| {
        n.settings.row_buttons = vec![
            RowButton::Done,
            RowButton::Snooze,
            RowButton::Remind,
            RowButton::Read,
            RowButton::Star,
            RowButton::Spam,
        ];
        n.row_of("t1", &n.account_id).expect("in Drafts")
    });
    nimbra.read_with(cx, |n, _| {
        let buttons: Vec<_> = n.row_buttons(row, &n.mails[row]);
        let kinds: Vec<_> = buttons.iter().map(|(button, ..)| *button).collect();
        assert!(kinds == [RowButton::Star, RowButton::Trash]);
        assert!(!n.more_menu().iter().any(|(a, ..)| *a == MoreAction::Spam));
        let menu = n.menu_state();
        assert!(menu.targets && !menu.received && !menu.done && !menu.spam);
    });
    // Its keys do nothing there either.
    let asked = fake.asked().len();
    let unread = nimbra.read_with(cx, |n, _| n.mails[row].unread);
    cx.simulate_keystrokes("e u h ! shift-u");
    wait(cx, Duration::from_secs(1));
    nimbra.read_with(cx, |n, _| {
        assert!(!n.done[row] && !n.unread_only);
        assert_eq!(n.mails[row].unread, unread);
        assert!(n.snooze_window.is_none());
    });
    assert_eq!(fake.asked().len(), asked);
    // Nor its row's menu.
    cx.update(|window, cx| nimbra.update(cx, |n, cx| n.toggle_menu(Menu::Row(row), window, cx)));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        for action in [
            RowAction::Done,
            RowAction::MarkRead,
            RowAction::MarkUnread,
            RowAction::ReportSpam,
        ] {
            assert!(!n.row_actions.contains(&action));
        }
        assert!(n.row_actions.contains(&RowAction::DiscardDraft));
    });
}

#[test]
fn a_draft_discarded_from_its_conversation_is_deleted_for_good() {
    discarded_from_its_conversation(false);
}

#[test]
fn a_draft_discarded_from_its_conversation_and_undone_is_kept() {
    discarded_from_its_conversation(true);
}

/// t1 open in the Inbox, its draft just discarded from its own ⋯.
fn just_discarded(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    a_reply_in_drafts_open(View::Inbox, nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_message(0, cx));
    cx.run_until_parked();
}

fn shows_draft(n: &Nimbra) -> bool {
    let row = n.row_of("t1", &n.account_id).expect("t1 listed");
    let mail = &n.mails[row];
    mail.header.draft || mail.earlier.iter().any(|e| e.header.draft)
}

#[test]
fn undo_of_a_discarded_draft_ends_with_its_pill_and_brings_back_nothing_else() {
    let fake = a_reply_in_drafts();
    let at = super::composer::now_ms() - 180_000;
    fake.add_message("t2", "m2", &["INBOX"], at);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    just_discarded(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        assert!(n.history.is_empty() && n.can_undo(), "its own Undo is on");
        assert!(n.undo_window.is_some(), "its pill");
    });
    wait(cx, UNDO_DELAY + Duration::from_secs(1));
    // Before: the pill stayed under the pointer, and its Undo was for something else.
    nimbra.read_with(cx, |n, _| {
        assert!(n.undo_window.is_none(), "gone with the draft");
        assert!(!n.can_undo());
    });
}

#[test]
fn a_draft_beside_another_in_its_conversation_goes_to_trash_and_the_other_stays() {
    use super::menus::MessageAction;
    let fake = a_reply_in_drafts();
    let at = super::composer::now_ms() - 30_000;
    fake.add_message("t1", "m-d2", &["DRAFT"], at);
    put_draft(&fake, "d2", "Make it one");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        assert!(n.mails[n.selected].header.draft);
        let actions: Vec<_> = n.message_menu(0).into_iter().map(|(a, ..)| a).collect();
        assert!(actions.contains(&MessageAction::Delete));
        assert!(!actions.contains(&MessageAction::DiscardDraft));
        n.discard_message(0, cx);
    });
    wait(cx, UNDO_DELAY + Duration::from_secs(1));
    // The server finds a draft by its conversation alone: neither is deleted for good.
    assert_eq!(fake.drafts.lock().unwrap().len(), 2);
    let trashed: Vec<_> = fake
        .asked()
        .into_iter()
        .filter(|(_, c)| c == "Trash")
        .collect();
    assert_eq!(trashed.len(), 1, "{trashed:?}");
    assert!(trashed[0].0.contains("m-d2"), "{trashed:?}");
}

#[test]
fn a_discarded_draft_the_server_could_not_delete_is_back_in_its_conversation() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    just_discarded(&nimbra, cx);
    assert!(!nimbra.read_with(cx, |n, _| shows_draft(n)));
    fake.offline.store(true, SeqCst);
    wait(cx, UNDO_DELAY + Duration::from_secs(1));
    assert!(nimbra.read_with(cx, |n, _| shows_draft(n)), "back");
    assert_eq!(fake.drafts.lock().unwrap().len(), 1);
}

#[test]
fn a_discarded_draft_stays_out_of_its_conversation_opened_again_before_it_is_deleted() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    just_discarded(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.load_body("t1".into(), account, cx);
    });
    wait(cx, Duration::from_secs(1));
    assert!(!nimbra.read_with(cx, |n, _| shows_draft(n)));
    // Undo still brings it back.
    nimbra.update(cx, |n, cx| n.undo(cx));
    wait(cx, UNDO_DELAY + Duration::from_secs(1));
    assert!(nimbra.read_with(cx, |n, _| shows_draft(n)));
    assert_eq!(fake.drafts.lock().unwrap().len(), 1);
}

#[test]
fn removing_its_account_ends_the_undo_of_a_discarded_draft() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, a_reply_in_drafts());
    just_discarded(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.forget_mail_of(&account, cx);
        assert!(n.undo_discard.is_none() && n.undo_window.is_none());
    });
}

/// Discards t1's draft and quits, offline or not, then opens the app again offline, on the
/// mail kept here alone: whether Drafts lists it.
fn in_drafts_after_discarding_and_quitting(offline: bool) -> bool {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    edit_in_drafts(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    if offline {
        fake.offline.store(true, SeqCst);
    } else {
        // Deleting the draft takes its message out of the server's mail.
        fake.messages.lock().unwrap().clear();
        fake.threads.lock().unwrap().clear();
    }
    nimbra.update(cx, |n, cx| n.finish_before_quit(cx));
    assert_eq!(fake.drafts.lock().unwrap().is_empty(), !offline);
    drop(nimbra);

    fake.offline.store(true, SeqCst);
    let mut again = gpui::TestAppContext::single();
    let (nimbra, cx) = window(&mut again);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.read_with(cx, |n, _| n.row_of("t1", &n.account_id).is_some())
}

#[test]
fn a_draft_discarded_just_before_quitting_is_not_in_drafts_at_the_next_launch() {
    assert!(!in_drafts_after_discarding_and_quitting(false));
}

#[test]
fn a_discarded_draft_the_server_still_has_stays_in_drafts_at_the_next_launch() {
    assert!(in_drafts_after_discarding_and_quitting(true));
}

#[test]
fn a_draft_deleted_in_drafts_just_before_quitting_is_deleted() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        n.selected = n.row_of("t1", &n.account_id).expect("in Drafts");
        n.remove_selected(mail::Change::Trash, cx);
        assert!(!fake.drafts.lock().unwrap().is_empty());
        n.finish_before_quit(cx);
    });
    assert!(fake.drafts.lock().unwrap().is_empty());
}

#[test]
fn a_draft_whose_delete_was_undone_is_kept_when_quitting() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        n.selected = n.row_of("t1", &n.account_id).expect("in Drafts");
        n.remove_selected(mail::Change::Trash, cx);
        n.undo(cx);
        n.finish_before_quit(cx);
    });
    assert_eq!(fake.drafts.lock().unwrap().len(), 1);
}

/// The draft in Mira's conversation, opened in the Inbox by `newest_first`'s reader with
/// Edit beside its chip.
fn edited_in_its_conversation<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
    newest_first: bool,
) -> (
    super::app_tests::OneApp,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, nimbra, cx) = signed_in(app, fake.clone());
    nimbra.update(cx, |n, _| n.settings.newest_first = newest_first);
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    click(cx, "edit-message-draft-0");
    (one, nimbra, cx)
}

/// Where the open conversation's composer is written, and the message it is there for.
fn written_at(n: &Nimbra) -> (Option<super::reading::ReplyPlace>, Option<usize>) {
    let mail = &n.mails[n.selected];
    (n.reply_place(mail), n.draft_written(mail))
}

#[test]
fn a_draft_edited_in_its_conversation_is_written_there_in_its_place() {
    use super::reading::ReplyPlace;
    for (newest_first, place) in [(false, None), (true, Some(ReplyPlace::Top))] {
        let fake = a_reply_in_drafts();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = edited_in_its_conversation(&mut app, &fake, newest_first);
        nimbra.read_with(cx, |n, _| {
            assert!(n.compose_docked(), "not floating over the mail");
            assert_eq!(written_at(n), (place, Some(0)));
        });
        // Its text is not shown twice, Mira's message still is.
        assert!(cx.debug_bounds("message-body-0").is_none());
        assert!(cx.debug_bounds("message-body-1").is_some());
        // Closed as it was, the draft is a message again.
        nimbra.update(cx, |n, cx| n.close_compose(cx));
        cx.run_until_parked();
        assert_eq!(open(&nimbra, cx), None);
        assert!(cx.debug_bounds("message-body-0").is_some());
    }
}

#[test]
fn a_draft_written_in_its_conversation_stays_there_as_it_is_saved() {
    use super::reading::ReplyPlace;
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = edited_in_its_conversation(&mut app, &fake, true);
    cx.simulate_input("Hello ");
    nimbra.update(cx, |n, cx| n.save_draft(cx));
    wait(cx, Duration::from_secs(5));
    // Read again, as the server's change says, without the draft being written.
    nimbra.update(cx, |n, cx| {
        let (id, account) = n.thread_key(&n.mails[n.selected]);
        n.load_body(id, account, cx);
    });
    wait(cx, Duration::from_secs(1));
    nimbra.read_with(cx, |n, _| {
        assert!(n.compose_docked());
        assert_eq!(n.reply_place(&n.mails[n.selected]), Some(ReplyPlace::Top));
    });
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    wait(cx, Duration::from_secs(5));
    nimbra.read_with(cx, |n, _| {
        let mail = &n.mails[n.selected];
        assert!(n.draft_message(mail).is_some(), "shown again once closed");
    });
}

#[test]
fn a_draft_in_the_inbox_opens_without_asking_the_server_again() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    fake.offline.store(true, SeqCst);
    click(cx, "edit-message-draft-0");
    assert!(
        open(&nimbra, cx).is_some(),
        "fetched as its conversation opened"
    );
}

#[test]
fn a_draft_discarded_where_it_is_written_leaves_its_conversation() {
    for undo in [false, true] {
        let fake = a_reply_in_drafts();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = edited_in_its_conversation(&mut app, &fake, false);
        nimbra.update(cx, |n, cx| n.discard_compose(cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("edit-message-draft-0").is_none());
        if undo {
            nimbra.update(cx, |n, cx| n.undo(cx));
            cx.run_until_parked();
            assert!(open(&nimbra, cx).is_some());
            nimbra.read_with(cx, |n, _| assert!(n.compose_docked()));
            continue;
        }
        // With the draft goes its message, which this server keeps apart.
        let message = |id: &str| id.ends_with("m-d1");
        fake.messages.lock().unwrap().retain(|m| !message(&m.id));
        wait(cx, UNDO_DELAY + Duration::from_secs(1));
        assert!(fake.drafts.lock().unwrap().is_empty());
        assert!(cx.debug_bounds("edit-message-draft-0").is_none());
        nimbra.read_with(cx, |n, _| assert!(n.row_of("t1", &n.account_id).is_some()));
    }
}

/// Saved by hand in the original view, the conversation around it stays, and is read again
/// once the composer closes.
#[test]
fn a_draft_saved_in_its_conversation_leaves_the_rest_on_screen() {
    use super::reading::ReplyPlace;
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = edited_in_its_conversation(&mut app, &fake, true);
    nimbra.update(cx, |n, _| n.original = true);
    cx.simulate_input("Hello ");
    nimbra.update(cx, |n, cx| n.save_draft(cx));
    let in_place = |n: &Nimbra| {
        assert!(n.mails[n.selected].loaded, "not the loading view");
        assert_eq!(n.reply_place(&n.mails[n.selected]), Some(ReplyPlace::Top));
    };
    nimbra.read_with(cx, |n, _| in_place(n));
    wait(cx, Duration::from_secs(5));
    nimbra.read_with(cx, |n, _| in_place(n));
    let read = fake.threads_read().len();
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    wait(cx, Duration::from_secs(5));
    assert!(fake.threads_read().len() > read, "read again");
    nimbra.read_with(cx, |n, _| {
        let mail = &n.mails[n.selected];
        assert!(mail.loaded && n.draft_message(mail).is_some());
    });
    assert_eq!(fake.drafts.lock().unwrap().len(), 1);
}

/// Changed on a phone while its conversation stayed open here: what was fetched back then is
/// not opened, to be saved over it.
#[test]
fn a_draft_fetched_ahead_long_ago_is_asked_for_again() {
    for old in [false, true] {
        let fake = a_reply_in_drafts();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
        nimbra.update(cx, |n, cx| {
            assert_eq!(n.drafts_ready.len(), 1);
            // Ready still, a click in the conversation does not ask for it again.
            n.load_selected(cx);
            assert!(n.drafts_fetching.is_empty());
            if old {
                n.drafts_ready
                    .values_mut()
                    .for_each(|(_, at)| *at -= 120_000);
            }
        });
        put_draft(&fake, "d1", "Make it one");
        click(cx, "edit-message-draft-0");
        nimbra.read_with(cx, |n, cx| {
            let body = n.compose.as_ref().expect("open").outgoing(cx).body;
            assert_eq!(body.contains("Make it one"), old, "{body}");
        });
    }
}

#[test]
fn a_draft_floats_where_replies_do() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, _| n.composer_place.reply_floats = true);
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    click(cx, "edit-message-draft-0");
    assert!(open(&nimbra, cx).is_some());
    nimbra.read_with(cx, |n, _| {
        assert!(!n.compose_docked());
        assert_eq!(written_at(n), (None, None), "its message shows behind it");
    });
}

/// The summary goes over the newest message still shown, in either order.
#[test]
fn what_is_said_over_the_latest_stays_while_it_is_written() {
    for newest_first in [false, true] {
        let fake = a_reply_in_drafts();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = edited_in_its_conversation(&mut app, &fake, newest_first);
        assert!(cx.debug_bounds("over-shown").is_none(), "nothing to say");
        assert!(cx.debug_bounds("message-body-1").is_some());
        nimbra.update(cx, |n, cx| {
            let row = n.selected;
            n.brief_shown = true;
            n.mails[row].brief = "Lunch on Friday, at noon.".into();
            cx.notify();
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| assert_eq!(written_at(n).1, Some(0)));
        let over = cx.debug_bounds("over-shown").expect("the summary");
        let message = cx.debug_bounds("message-body-1").expect("the message");
        assert!(over.size.height > gpui::px(12.) && over.bottom() <= message.top());
    }
}

#[test]
fn writing_help_answers_the_conversation_not_the_draft() {
    use crate::ai::context::Thread;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, a_reply_in_drafts());
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        let mail = &n.mails[n.selected];
        assert_eq!(Thread::from_shown(mail).messages.len(), 2);
        assert_eq!(Thread::to_answer(mail).messages.len(), 1);
    });
}

/// Asked for before a save and answered after it: what comes is from before, and is not kept.
#[test]
fn a_draft_on_its_way_as_another_save_ends_is_asked_for_again() {
    for wanted in [false, true] {
        let fake = a_reply_in_drafts();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
        nimbra.update(cx, |n, cx| {
            n.drafts_ready.clear();
            let row = n.selected;
            match wanted {
                true => n.open_draft(row, false, cx),
                false => n.prefetch_draft(row, cx),
            }
            assert_eq!(n.drafts_fetching.len(), 1);
            n.drafts_saved_over();
            assert_eq!(n.drafts_outdated.len(), 1);
        });
        wait(cx, Duration::from_secs(5));
        nimbra.read_with(cx, |n, _| {
            assert!(n.drafts_outdated.is_empty() && n.drafts_fetching.is_empty());
            assert_eq!(n.drafts_ready.len(), usize::from(!wanted));
            assert_eq!(n.compose.is_some(), wanted);
        });
    }
}

/// A click in the conversation while its draft is written there asks for nothing.
#[test]
fn a_draft_being_written_is_not_fetched_again() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = edited_in_its_conversation(&mut app, &fake, false);
    nimbra.update(cx, |n, cx| {
        assert!(n.compose.is_some() && n.drafts_ready.is_empty());
        n.load_selected(cx);
        assert!(n.drafts_fetching.is_empty());
    });
}

/// Drafts' rows on screen: each one's account and subject.
fn drafts_listed(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<(String, String)> {
    nimbra.read_with(cx, |n, _| {
        n.visible()
            .into_iter()
            .map(|i| &n.mails[i])
            .map(|m| (n.account_of(m).to_string(), m.subject.to_string()))
            .collect()
    })
}

/// t1's draft open in every account's Drafts, with the accounts' ids, its server's first.
fn a_draft_and_another_account<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>; 2],
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, ids, nimbra, cx) = launched_with(app, servers);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Drafts), cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.row_of("t1", &ids[0]).expect("in Drafts");
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
    assert!(open(&nimbra, cx).is_some());
    (one, ids, nimbra, cx)
}

#[test]
fn a_draft_whose_from_changes_leaves_the_drafts_it_was_in() {
    let servers = [a_draft(), Fake::new("me@home.example")];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = a_draft_and_another_account(&mut app, &servers);
    assert_eq!(drafts_listed(&nimbra, cx).len(), 1);
    nimbra.update(cx, |n, cx| n.set_compose_account(ids[1].clone(), None, cx));
    // The server still lists the old one: its row stays out all the same.
    wait(cx, Duration::from_secs(3));
    let listed = drafts_listed(&nimbra, cx);
    assert!(listed.iter().all(|(a, _)| *a == ids[1]), "{listed:?}");
    let saved = |n: usize| servers[n].drafts.lock().unwrap().len();
    assert_eq!(
        (saved(0), saved(1)),
        (0, 1),
        "one draft, in the new account"
    );
}

#[test]
fn a_draft_whose_from_changes_back_is_listed_where_it_was() {
    let servers = [a_draft(), Fake::new("me@home.example")];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = a_draft_and_another_account(&mut app, &servers);
    for id in [&ids[1], &ids[0]] {
        nimbra.update(cx, |n, cx| n.set_compose_account(id.clone(), None, cx));
        wait(cx, Duration::from_secs(3));
    }
    let listed = drafts_listed(&nimbra, cx);
    assert!(listed.iter().any(|(a, _)| *a == ids[0]), "{listed:?}");
    let saved = |n: usize| servers[n].drafts.lock().unwrap().len();
    assert_eq!((saved(0), saved(1)), (1, 0));
}

#[test]
fn a_draft_deleted_from_its_row_closes_its_composer() {
    for undo in [false, true] {
        let fake = a_draft();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        edit_in_drafts(&nimbra, cx);
        assert!(open(&nimbra, cx).is_some());
        nimbra.update(cx, |n, cx| {
            n.selected = n.row_of("t1", &n.account_id).expect("in Drafts");
            n.trash(cx);
        });
        cx.run_until_parked();
        assert_eq!(open(&nimbra, cx), None);
        assert!(drafts_listed(&nimbra, cx).is_empty());
        if undo {
            nimbra.update(cx, |n, cx| n.undo(cx));
            cx.run_until_parked();
            assert!(open(&nimbra, cx).is_some());
        }
        wait(cx, UNDO_DELAY + Duration::from_secs(1));
        assert_eq!(fake.drafts.lock().unwrap().is_empty(), !undo);
    }
}

#[test]
fn a_draft_opened_again_takes_the_signature_of_the_account_from_changes_to() {
    let servers = [Fake::new("me@example.com"), Fake::new("me@home.example")];
    // Written in Settings with its attributes in another order than cleaning gives them.
    let work = r##"<table border="0" cellpadding="0" bgcolor="#fffffe"><tbody><tr><td valign="middle" style="padding:14px">At work</td></tr></tbody></table>"##;
    assert_ne!(crate::signature::clean(work), work);
    for edited in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
        nimbra.update(cx, |n, cx| {
            for (id, html) in ids.iter().zip([work, "<div>At home</div>"]) {
                let added = n.settings.add_signature(id).expect("a signature");
                let of = n.settings.signatures.iter_mut().find(|s| s.id == added);
                of.expect("just added").html = html.into();
                n.settings.set_default_signature(id, Some(&added));
            }
            let signature = if edited {
                work.replace("At work", "At work, till six")
            } else {
                work.to_string()
            };
            let written = mail::Outgoing {
                to: "mira@example.com".into(),
                html: Some(crate::editor::message_html("Hi", Some(&signature), None)),
                ..Default::default()
            };
            let saved = mail::Provider::save_draft(&*servers[0], None, &written);
            let id = saved.expect("saved").id;
            let draft = mail::Provider::draft(&*servers[0], &id).expect("the draft");
            assert!(n.edit_draft(draft, Some(ids[0].clone()), cx));
            n.set_compose_account(ids[1].clone(), None, cx);
        });
        let signature = nimbra.read_with(cx, |n, _| {
            let composer = n.compose.as_ref().expect("a composer");
            composer.signature.clone().expect("a signature").1
        });
        assert_eq!(signature.contains("At home"), !edited, "{signature}");
    }
}

/// Add a signature, under a draft that has none: one click puts in the address's default, or
/// the only one there is; with several and no default, it asks which.
#[test]
fn add_a_signature_puts_in_the_one_of_the_address() {
    let servers = [Fake::new("me@example.com")];
    for (signatures, default, added) in [(2, true, true), (1, false, true), (2, false, false)] {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
        nimbra.update(cx, |n, cx| {
            let made: Vec<String> = (0..signatures)
                .map(|i| {
                    let id = n.settings.add_signature(&ids[0]).expect("a signature");
                    let of = n.settings.signatures.iter_mut().find(|s| s.id == id);
                    of.expect("just added").html = format!("<div>Signature {i}</div>");
                    id
                })
                .collect();
            let default = default.then(|| made[made.len() - 1].as_str());
            n.settings.set_default_signature(&ids[0], default);
            let written = mail::Outgoing {
                to: "mira@example.com".into(),
                html: Some(crate::editor::message_html("Hi", None, None)),
                ..Default::default()
            };
            let saved = mail::Provider::save_draft(&*servers[0], None, &written);
            let draft = mail::Provider::draft(&*servers[0], &saved.expect("saved").id);
            assert!(n.edit_draft(draft.expect("the draft"), Some(ids[0].clone()), cx));
            let composer = n.compose.as_ref().expect("a composer");
            assert!(composer.signature.is_none(), "it opens as it was saved");
            let session = composer.serial;
            let at = (0., 0.);
            n.editor_event(
                crate::editor::EditorEvent::SignatureMenu { session, at },
                cx,
            );
            let signature = n.compose.as_ref().and_then(|c| c.signature.clone());
            let wanted = added.then(|| made[made.len() - 1].clone());
            assert_eq!(signature.map(|(id, _)| id), wanted);
        });
    }
}

/// A reply to Mira's message open in the conversation that has a draft already, with "Sure"
/// written in it; `saved`: on the server too, as typing paused.
fn answering_beside_the_draft(
    nimbra: &Entity<Nimbra>,
    saved: bool,
    cx: &mut gpui::VisualTestContext,
) -> u64 {
    a_reply_in_drafts_open(View::Inbox, nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let source = Source::earlier(&n.mails[n.selected], 0);
        n.open_compose_from(ComposeKind::Reply, source, cx);
    });
    cx.run_until_parked();
    cx.simulate_input("Sure");
    if saved {
        wait(cx, Duration::from_secs(5));
    }
    open(nimbra, cx).expect("the reply")
}

/// What the drafts on the server say.
fn bodies(fake: &Fake) -> Vec<String> {
    let drafts = fake.drafts.lock().unwrap();
    drafts.values().map(|d| d.body.clone()).collect()
}

#[test]
fn edit_beside_a_draft_puts_the_reply_being_written_away_and_opens_it() {
    for saved in [false, true] {
        let fake = a_reply_in_drafts();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let reply = answering_beside_the_draft(&nimbra, saved, cx);
        assert_eq!(fake.drafts.lock().unwrap().len(), 1 + usize::from(saved));
        click(cx, "edit-message-draft-0");
        wait(cx, Duration::from_secs(5));
        nimbra.read_with(cx, |n, cx| {
            let composer = n.compose.as_ref().expect("a composer");
            assert_ne!(composer.serial, reply, "saved: {saved}");
            assert_eq!(composer.draft_id.as_deref(), Some("d1"), "saved: {saved}");
            assert!(composer.outgoing(cx).body.contains("See you at noon"));
        });
        let bodies = bodies(&fake);
        assert_eq!(bodies.len(), 2, "{bodies:?}");
        assert!(bodies.iter().any(|b| b.contains("Sure")), "{bodies:?}");
        assert!(bodies.iter().any(|b| b.contains("See you at noon")));
    }
}

#[test]
fn undo_brings_back_the_reply_a_draft_took_the_place_of() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let reply = answering_beside_the_draft(&nimbra, true, cx);
    click(cx, "edit-message-draft-0");
    wait(cx, Duration::from_secs(1));
    assert_ne!(open(&nimbra, cx), Some(reply));
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| {
        let body = n.compose.as_ref().expect("the reply").outgoing(cx).body;
        assert!(body.contains("Sure"), "{body}");
    });
}

#[test]
fn edit_on_a_draft_floating_over_its_conversation_keeps_it_open() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, _| n.composer_place.reply_floats = true);
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    click(cx, "edit-message-draft-0");
    let serial = open(&nimbra, cx).expect("open");
    nimbra.update(cx, |n, cx| n.edit_message(0, false, cx));
    wait(cx, Duration::from_secs(1));
    assert_eq!(open(&nimbra, cx), Some(serial));
    assert_eq!(composers(&nimbra, cx), 1);
}

/// Begun while the draft asked for was on its way: it is not put away for it.
#[test]
fn a_message_begun_since_edit_was_pressed_stays_open() {
    let fake = a_reply_in_drafts();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    a_reply_in_drafts_open(View::Inbox, &nimbra, cx);
    let begun = nimbra.update(cx, |n, cx| {
        n.drafts_ready.clear();
        n.edit_message(0, false, cx);
        assert!(n.draft_wanted.is_some());
        n.open_compose(ComposeKind::New, cx);
        n.compose.as_ref().map(|c| c.serial)
    });
    wait(cx, Duration::from_secs(1));
    assert!(begun.is_some());
    assert_eq!(open(&nimbra, cx), begun);
}

/// A draft in t1 beside "d1", as an assistant or another mail app saves one.
fn another_draft(fake: &Fake) {
    let at = super::composer::now_ms() - 30_000;
    fake.add_message("t1", "m-d2", &["DRAFT"], at);
    put_draft(fake, "d2", "Or at one?");
}

/// Whether t1 is on screen in Drafts, and Drafts' count.
fn t1_in_drafts(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (bool, i64) {
    nimbra.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id);
        let on_screen = row.is_some_and(|row| n.visible().contains(&row));
        let count = n.counts.get("DRAFT").map_or(0, |c| c.1);
        (on_screen, i64::from(count))
    })
}

#[test]
fn discarding_one_of_two_drafts_leaves_the_other_in_drafts() {
    let fake = a_draft();
    another_draft(&fake);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    let opened = nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("one of them open");
        composer.draft_id.clone().expect("a draft")
    });
    let (_, before) = t1_in_drafts(&nimbra, cx);

    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    assert_eq!(t1_in_drafts(&nimbra, cx), (true, before), "at once");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let left: Vec<String> = fake.drafts.lock().unwrap().keys().cloned().collect();
    assert_eq!(left.len(), 1);
    assert_ne!(left[0], opened, "only the one discarded is deleted");
    assert!(t1_in_drafts(&nimbra, cx).0, "and once it is deleted");
}

#[test]
fn a_draft_saved_elsewhere_since_comes_back_once_the_other_is_deleted() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    assert!(!t1_in_drafts(&nimbra, cx).0, "the only one known of");
    another_draft(&fake);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(t1_in_drafts(&nimbra, cx).0, "the other one's now");
}

#[test]
fn a_draft_saved_elsewhere_since_comes_back_after_a_listing_that_left_it_out() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    another_draft(&fake);
    mail::Provider::delete_draft(&*fake, "d1").expect("deleted");
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.draft_row_gone(&account, "t1", "d1".into(), cx);
        // Drafts is listed before the server says which draft is left: without the row,
        // which is then no longer waited for.
        n.hidden_drafts.clear();
    });
    cx.run_until_parked();
    assert!(t1_in_drafts(&nimbra, cx).0);
}

#[test]
fn the_only_draft_discarded_stays_out_of_drafts() {
    let fake = a_draft();
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.discard_compose(cx));
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(fake.drafts.lock().unwrap().is_empty());
    assert!(!t1_in_drafts(&nimbra, cx).0);
}

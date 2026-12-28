//! The user flows (`flow_tests`) where something goes wrong: a server that refuses, has no
//! room, or whose answer is lost; an address that is not one; a sign-in that ended; a key
//! pressed twice. Each says what the user is left with: the message is never lost, never
//! sent twice, and the app says why.

use super::*;

/// Writes a message to `to`, ready to be sent. Enter leaves the subject for the text, past any
/// formatting toolbar.
pub(super) fn written(f: &mut Flow, to: &str) {
    f.keys("c");
    f.types(to);
    f.keys("tab");
    f.types("The keys");
    f.keys("enter");
    f.types("They are under the mat.");
}

/// The message is still there to be sent again, as it was written.
pub(super) fn still_written(f: &mut Flow) {
    f.see("They are under the mat.");
}

/// Just after Undo has passed: what is said then is still there.
const UNDO_OVER: Duration = Duration::from_secs(UNDO_DELAY.as_secs() + 1);

/// Sends what is written, and waits until Undo has passed.
fn sent(f: &mut Flow) {
    f.keys("secondary-enter");
    f.waits(UNDO_OVER);
}

pub(super) fn sent_count(f: &mut Flow, count: usize) {
    f.server(&format!("{count} sent"), |server| {
        server.sent.lock().unwrap().len() == count
    });
}

/// The server refuses the message.
pub(super) fn send_refused(f: &mut Flow) {
    f.now("refuses to send", |server| &server.refuses_sending, true);
    written(f, "mira@example.com");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("sending-not-sent-error", error = "550 no such mailbox"));
    still_written(f);
    f.now("sends again", |server| &server.refuses_sending, false);
    sent(f);
    sent_count(f, 1);
}

/// The server that sends does not answer, while the one with the mail does.
pub(super) fn send_unreachable(f: &mut Flow) {
    f.now("cannot send", |server| &server.sending_unreachable, true);
    written(f, "mira@example.com");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("sending-offline-queued"));
    f.now("sends again", |server| &server.sending_unreachable, false);
    f.waits(crate::outbox::RETRY_EVERY + Duration::from_secs(1));
    sent_count(f, 1);
}

/// The server has no room for the message now.
pub(super) fn send_busy(f: &mut Flow) {
    f.now("is busy", |server| &server.busy, true);
    written(f, "mira@example.com");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("sending-busy-queued"));
    f.now("has room", |server| &server.busy, false);
    f.waits(crate::outbox::RETRY_EVERY + Duration::from_secs(1));
    sent_count(f, 1);
}

/// The server took the message, and its answer never came: it is not sent again by itself.
pub(super) fn send_unsure(f: &mut Flow) {
    f.now("loses its answer", |server| &server.send_answer_lost, true);
    written(f, "mira@example.com");
    sent(f);
    f.see(&t!("sending-maybe-sent", subject = "The keys"));
    f.now("answers", |server| &server.send_answer_lost, false);
    f.waits(crate::outbox::RETRY_EVERY + Duration::from_secs(1));
    sent_count(f, 1);
    // Back online says so over it: it may not be missed, or the message is sent twice.
    f.see(&t!("sending-back-online"));
    f.see(&t!("sending-maybe-sent", subject = "The keys"));
    f.waits(Duration::from_secs(60));
    f.see(&t!("sending-maybe-sent", subject = "The keys"));
}

/// The message left, and the server could not keep a copy in Sent.
pub(super) fn send_uncopied(f: &mut Flow) {
    f.now("keeps no copy", |server| &server.sent_copy_missing, true);
    written(f, "mira@example.com");
    sent(f);
    sent_count(f, 1);
    f.see(&t!("sending-copy-later"));
}

/// Taken back in time, then sent.
pub(super) fn send_undone(f: &mut Flow) {
    written(f, "mira@example.com");
    f.presses(&["secondary-enter", "secondary-z"]);
    f.waits(Duration::from_secs(30));
    sent_count(f, 0);
    still_written(f);
    sent(f);
    sent_count(f, 1);
}

/// Send pressed twice sends once.
pub(super) fn send_twice(f: &mut Flow) {
    written(f, "mira@example.com");
    f.presses(&["secondary-enter", "secondary-enter"]);
    f.waits(Duration::from_secs(30));
    sent_count(f, 1);
}

/// An address that is not one.
pub(super) fn address_wrong(f: &mut Flow) {
    written(f, "mira.example.com");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("sending-wrong-address", address = "mira.example.com"));
    still_written(f);
}

/// No address at all.
pub(super) fn address_missing(f: &mut Flow) {
    f.presses(&["c", "tab"]);
    f.types("The keys");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("sending-no-recipient"));
}

/// Neither a subject nor a word.
pub(super) fn message_empty(f: &mut Flow) {
    f.keys("c");
    f.types("mira@example.com");
    f.keys("tab");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("sending-empty"));
}

/// The server does not take the draft: the message stays open, until it does.
pub(super) fn draft_refused(f: &mut Flow) {
    f.now("refuses drafts", |server| &server.refuses_saving, true);
    written(f, "mira@example.com");
    f.keys("secondary-s");
    f.waits(Duration::from_secs(10));
    let why = t!("compose-not-saved", error = "the mailbox is full");
    f.see(&why);
    f.keys("escape");
    f.see(&why);
    still_written(f);
    f.now("takes drafts", |server| &server.refuses_saving, false);
    // Not looked for in the list: this server does not list the drafts it takes.
    f.presses(&["secondary-s", "escape", "g d"]);
    f.server("the draft, as it was written", |server| {
        let drafts = server.drafts.lock().unwrap();
        drafts.len() == 1
            && drafts
                .values()
                .all(|draft| draft.body.trim() == "They are under the mat.")
    });
}

/// A message begun and thrown away.
pub(super) fn draft_discarded(f: &mut Flow) {
    written(f, "mira@example.com");
    f.keys("secondary-shift-backspace");
    f.waits(Duration::from_secs(30));
    f.presses(&["g d"]);
    f.server("no draft, and nothing sent", |server| {
        server.drafts.lock().unwrap().is_empty() && server.sent.lock().unwrap().is_empty()
    });
}

/// The server refuses to archive a message: it comes back.
pub(super) fn change_refused(f: &mut Flow) {
    f.servers[0]
        .refused_threads
        .lock()
        .unwrap()
        .push("lunch".into());
    f.click("ListBoxOption", "Mira Chen");
    f.keys("e");
    f.waits(Duration::from_secs(10));
    f.listed("Lunch on Friday?", true);
    let error = "the server refused the change";
    f.see(&t!(
        "actions-change-refused",
        subject = "Lunch on Friday?",
        back = "yes",
        error = error
    ));
}

/// The server drops the connection on one message: the change waits.
pub(super) fn change_unreachable(f: &mut Flow) {
    f.servers[0]
        .unreachable_threads
        .lock()
        .unwrap()
        .push("lunch".into());
    f.click("ListBoxOption", "Mira Chen");
    f.keys("e");
    f.waits(Duration::from_secs(10));
    f.listed("Lunch on Friday?", false);
    f.servers[0].unreachable_threads.lock().unwrap().clear();
    f.waits(crate::outbox::RETRY_EVERY + Duration::from_secs(1));
    f.server("out of the inbox", |server| {
        !server.labels_of("lunch").contains(&"INBOX".to_string())
    });
}

/// The server asks to slow down as a message is opened and the list read again.
pub(super) fn slowed_down(f: &mut Flow) {
    f.now("asks to slow down", |server| &server.rate_limited, true);
    f.presses(&["secondary-r"]);
    f.click("ListBoxOption", "Studio Nord");
    f.waits(Duration::from_secs(10));
    let card = t!("app-cooldown-card", account = "me@example.com");
    f.see_drawn(&card);
    f.now("answers", |server| &server.rate_limited, false);
    f.cooled_down();
    f.presses(&["secondary-r"]);
    f.see_gone(&card);
    f.listed("Lunch on Friday?", true);
}

/// The message opened is no longer on the server.
pub(super) fn message_gone(f: &mut Flow) {
    f.servers[0]
        .empty_threads
        .lock()
        .unwrap()
        .push("old".into());
    f.presses(&["g a"]);
    f.click("ListBoxOption", "A walk by the canal");
    f.waits(Duration::from_secs(10));
    f.see_drawn(&t!("reading-message-gone"));
    f.see(&t!("reading-message-gone"));
}

/// The search fails on the server.
pub(super) fn search_failed(f: &mut Flow) {
    f.now("cannot search", |server| &server.searches_fail, true);
    f.keys("/");
    f.types("canal");
    f.keys("enter");
    f.waits(Duration::from_secs(60));
    f.see(&t!("errors-busy"));
    f.see(&t!("app-status-try-again"));
    f.keys("escape");
    f.listed("Lunch on Friday?", true);
}

/// Nothing is found.
pub(super) fn search_nothing(f: &mut Flow) {
    f.keys("/");
    f.types("zeppelin");
    f.waits(Duration::from_secs(2));
    f.see(&t!("search-no-results", query = "zeppelin"));
    f.keys("enter");
    f.waits(Duration::from_secs(2));
    f.listed("Lunch on Friday?", false);
    f.see(&t!("list-empty-search-title"));
    f.keys("escape");
    f.listed("Lunch on Friday?", true);
}

/// The account's sign-in ended elsewhere: what is written then stays open.
pub(super) fn signed_out(f: &mut Flow) {
    f.click("ListBoxOption", "Mira Chen");
    f.sign_in_ends();
    f.see(&t!("app-status-sign-in-again"));
    f.see(&t!("app-password-refused"));
    f.presses(&["g d", "g i"]);
    written(f, "mira@example.com");
    sent(f);
    sent_count(f, 0);
    f.see(&t!("compose-status-signed-out"));
    f.see(&t!("settings-account-sign-in-again"));
    f.keys("escape");
    still_written(f);
}

/// No mail at all, in any place.
pub(super) fn nothing(f: &mut Flow) {
    for (keys, mailbox) in [
        ("g s", t!("app-view-starred")),
        ("g b", t!("app-view-snoozed")),
        ("g t", t!("app-view-sent")),
        ("g d", t!("app-view-drafts")),
        ("g a", t!("app-view-all-mail")),
    ] {
        f.keys(keys);
        f.see(&t!("list-empty-title", mailbox = mailbox));
    }
    f.presses(&["g l", "g i", "shift-u"]);
    // Nothing to act on.
    f.presses(&["j", "e", "s", "r", "secondary-a", "x"]);
    f.server("nothing sent, no draft", |server| {
        server.drafts.lock().unwrap().is_empty() && server.sent.lock().unwrap().is_empty()
    });
}

/// The server cannot be reached as the app opens for the first time.
pub(super) fn first_load(f: &mut Flow) {
    f.waits(Duration::from_secs(60));
    f.see(&t!("errors-offline"));
    f.presses(&["g s", "g i"]);
    f.back_online();
    f.waits(Duration::from_secs(60));
    f.listed("Lunch on Friday?", true);
}

//! The user flows (`flow_tests`) of every day where mail could be lost or go to the wrong
//! people: the bin, answers to several, files, what is sent later, a sign-in made again, a
//! draft taken up again.

use super::*;

const LUNCH: &str = "Lunch on Friday?";

/// Opens a place of the sidebar, by its name.
pub(super) fn goes_to(f: &mut Flow, place: SharedString) {
    f.click("TreeItem", &place);
}

fn labelled(f: &mut Flow, id: &'static str, label: &'static str, has: bool) {
    let what = if has { "has" } else { "is out of" };
    f.server(&format!("{id} {what} {label}"), |server| {
        server.labels_of(id).iter().any(|l| l == label) == has
    });
}

/// Throws a message away, takes it back, throws it away again and finds it in the bin.
pub(super) fn trash(f: &mut Flow) {
    f.click("ListBoxOption", "Mira Chen");
    f.goes_offline();
    f.keys("backspace");
    f.listed(LUNCH, false);
    f.keys("z");
    f.listed(LUNCH, true);
    f.keys("backspace");
    if f.on == On::Offline {
        f.back_online();
    }
    f.waits(Duration::from_secs(30));
    labelled(f, "lunch", "TRASH", true);
    labelled(f, "lunch", "INBOX", false);
    goes_to(f, t!("app-view-trash"));
    f.listed(LUNCH, true);
}

/// Reports a message as spam, and finds it there.
pub(super) fn spam(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.keys("!");
    f.listed("Invoice 2024-031", false);
    f.keys("z");
    f.listed("Invoice 2024-031", true);
    f.keys("!");
    f.waits(Duration::from_secs(30));
    labelled(f, "invoice", "SPAM", true);
    goes_to(f, t!("app-view-spam"));
    f.listed("Invoice 2024-031", true);
}

/// Answers everyone a message went to.
pub(super) fn reply_all(f: &mut Flow) {
    f.click("ListBoxOption", "Tom Weaver");
    f.keys("a");
    f.types("What a trip!");
    f.keys("secondary-enter");
    f.waits(Duration::from_secs(30));
    f.server("sent to all but me", |server| {
        let sent = server.sent.lock().unwrap();
        let [sent] = &sent[..] else { return false };
        let all = format!("{} {}", sent.to, sent.cc);
        ["trip@example.com", "ana@example.com", "ben@example.com"]
            .iter()
            .all(|who| all.contains(who))
            && !all.contains("me@example.com")
            && sent.bcc.is_empty()
    });
}

/// Forwards a message with its file.
pub(super) fn forward(f: &mut Flow) {
    f.click("ListBoxOption", "Tom Weaver");
    f.see("Map of the trip.pdf");
    f.keys("f");
    f.types("mira@example.com");
    f.keys("tab");
    f.keys("secondary-enter");
    f.waits(Duration::from_secs(30));
    f.server("sent to Mira alone, with the file", |server| {
        let sent = server.sent.lock().unwrap();
        let [sent] = &sent[..] else { return false };
        sent.to.contains("mira@example.com")
            && !format!("{}{}{}", sent.to, sent.cc, sent.bcc).contains("ana@")
            && sent.kept.len() + sent.files.len() == 1
    });
}

/// Writes to three people: one in To, one in Cc and one in Bcc.
pub(super) fn copies(f: &mut Flow) {
    f.keys("c");
    f.types("mira@example.com");
    f.keys("alt-t");
    f.types("tom@example.com");
    f.keys("tab");
    f.types("ana@example.com");
    f.keys("tab");
    f.types("The keys");
    f.keys("enter");
    f.types("They are under the mat.");
    f.keys("secondary-enter");
    f.waits(Duration::from_secs(30));
    f.server("each where they were put", |server| {
        let sent = server.sent.lock().unwrap();
        let [sent] = &sent[..] else { return false };
        sent.to.contains("mira@") && sent.cc.contains("tom@") && sent.bcc.contains("ana@")
    });
}

/// Drops two files on a message, takes one off, and sends it.
pub(super) fn files(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.drops(&[("Plan.pdf", 12_000), ("House keys.txt", 300)]);
    f.see("Plan.pdf");
    f.see("House keys.txt");
    f.click("Button", &t!("compose-remove-file"));
    f.keys("secondary-enter");
    f.waits(Duration::from_secs(30));
    f.server("sent with the other file", |server| {
        let sent = server.sent.lock().unwrap();
        let [sent] = &sent[..] else { return false };
        sent.files.len() == 1 && sent.files[0].name == "House keys.txt"
    });
}

/// A file no server would take.
pub(super) fn files_too_large(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.drops(&[("Film.mov", 40_000_000)]);
    f.see(&t!("compose-too-large"));
    flow_troubles::still_written(f);
}

/// Schedules a message at the first time offered.
fn scheduled(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.keys("secondary-shift-enter");
    f.in_menu();
    f.closes_with("enter");
    f.waits(Duration::from_secs(10));
    flow_troubles::sent_count(f, 0);
    f.drafts_listed();
    f.keys("g l");
    f.click("ListBoxOption", "The keys");
}

/// Sent by itself, once, when its time comes.
pub(super) fn schedule_due(f: &mut Flow) {
    scheduled(f);
    f.later(Duration::from_secs(30 * 60));
    flow_troubles::sent_count(f, 0);
    f.later(Duration::from_secs(24 * 3600));
    flow_troubles::sent_count(f, 1);
    f.later(Duration::from_secs(3600));
    flow_troubles::sent_count(f, 1);
}

/// Put off to another time: sent then, and not before.
pub(super) fn schedule_changed(f: &mut Flow) {
    scheduled(f);
    f.click("Button", &t!("scheduling-change-time-tip"));
    f.in_menu();
    f.keys("down");
    f.closes_with("enter");
    // Past the first time.
    f.later(Duration::from_secs(2 * 3600));
    flow_troubles::sent_count(f, 0);
    f.later(Duration::from_secs(24 * 3600));
    flow_troubles::sent_count(f, 1);
}

/// Sent before its time.
pub(super) fn schedule_now(f: &mut Flow) {
    scheduled(f);
    f.keys("secondary-shift-s");
    f.waits(Duration::from_secs(30));
    flow_troubles::sent_count(f, 1);
}

/// Taken off the schedule: it stays a draft, and never goes.
pub(super) fn schedule_cancelled(f: &mut Flow) {
    scheduled(f);
    f.click("Button", &t!("scheduling-cancel"));
    f.later(Duration::from_secs(24 * 3600));
    flow_troubles::sent_count(f, 0);
    f.server("the draft is kept", |server| {
        server.drafts.lock().unwrap().len() == 1
    });
}

/// The sign-in ends as a message is written, which closes it: signed in again, after a wrong
/// password, the message is in Drafts and is sent from there.
pub(super) fn signed_back(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.sign_in_ends();
    f.takes_password("me@example.com", "right");
    f.click("Button", &t!("app-status-sign-in"));
    f.types("wrong");
    f.keys("enter");
    f.types("right");
    f.keys("enter");
    f.waits(Duration::from_secs(60));
    f.listed(LUNCH, true);
    sent_from_drafts(f);
}

/// Finds the message left in Drafts, and sends it: once, and no draft of it stays.
fn sent_from_drafts(f: &mut Flow) {
    f.server("one draft, whole", |server| {
        let drafts = server.drafts.lock().unwrap();
        drafts.len() == 1
            && drafts
                .iter()
                .all(|(_, draft)| draft.body.contains("They are under the mat."))
    });
    f.drafts_listed();
    f.keys("g d");
    f.click("ListBoxOption", "The keys");
    f.click("Button", &t!("reading-edit-draft"));
    flow_troubles::still_written(f);
    f.keys("secondary-enter");
    f.waits(Duration::from_secs(30));
    flow_troubles::sent_count(f, 1);
    f.server("no draft left", |server| {
        server.drafts.lock().unwrap().is_empty()
    });
}

/// A draft left, found again, finished and sent.
pub(super) fn draft_resumed(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.presses(&["secondary-s", "escape"]);
    sent_from_drafts(f);
}

/// A reply an assistant left in its conversation, edited there: under the message it answers,
/// then over it with the newest first, and sent.
pub(super) fn draft_in_place(f: &mut Flow) {
    f.reply_drafted("lunch", "Noon is perfect, see you there.");
    f.click("ListBoxOption", "Subject lunch");
    for newest_first in [false, true] {
        f.newest_first(newest_first);
        f.click("Button", &t!("reading-edit-draft"));
        f.see(&t!("compose-send"));
        f.keys("escape");
        f.see(&t!("reading-message-draft"));
    }
    f.click("Button", &t!("reading-edit-draft"));
    f.keys("secondary-enter");
    f.waits(Duration::from_secs(30));
    flow_troubles::sent_count(f, 1);
    f.server("no draft left", |server| {
        server.drafts.lock().unwrap().is_empty()
    });
}

/// Opens a signed message: its seal says that the signature is not verified, and whose it is.
pub(super) fn signed(f: &mut Flow) {
    f.click("ListBoxOption", "Ana Silva");
    f.see("Body of lease");
    f.see(&t!("reading-smime-unverified"));
    f.see("Example Certificate Authority");
}

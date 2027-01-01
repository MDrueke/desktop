//! The user flows (`flow_tests`) of what else a user does in a day: mail that comes, is put
//! away or sorted, several messages at once, accounts, Spaces, and Settings.

use super::*;

const LUNCH: &str = "Lunch on Friday?";

/// A message comes while another is read, which stays open.
pub(super) fn new_mail(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.arrives("fresh", "Priya Nair", "The spring plan");
    f.listed("The spring plan", true);
    f.see("Body of invoice");
    f.click("ListBoxOption", "Priya Nair");
    f.see("Body of fresh");
}

/// A message comes while one is written, which keeps the keyboard.
pub(super) fn new_mail_writing(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.arrives("fresh", "Priya Nair", "The spring plan");
    f.types(" Always.");
    f.see("They are under the mat. Always.");
}

/// Puts a message away at the first time offered, finds it, and has it back at that time.
pub(super) fn snooze(f: &mut Flow) {
    f.click("ListBoxOption", "Mira Chen");
    f.keys("h");
    f.in_menu();
    f.closes_with("enter");
    f.listed(LUNCH, false);
    f.keys("g b");
    f.listed(LUNCH, true);
    f.keys("g i");
    f.listed(LUNCH, false);
    f.later(Duration::from_secs(24 * 3600));
    f.listed(LUNCH, true);
}

/// Put away, and taken back at once.
pub(super) fn snooze_undone(f: &mut Flow) {
    f.click("ListBoxOption", "Mira Chen");
    f.keys("h");
    f.in_menu();
    f.closes_with("enter");
    f.keys("z");
    f.listed(LUNCH, true);
    f.keys("g b");
    f.listed(LUNCH, false);
}

/// Makes a label for a message, and finds it by it.
pub(super) fn label_new(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.keys("l");
    f.click("MenuItem", &t!("actions-menu-create-new"));
    f.types("Bills");
    f.keys("enter");
    f.waits(Duration::from_secs(5));
    f.server("a label Bills, on the invoice", |server| {
        let labels = server.labels.lock().unwrap();
        labels
            .iter()
            .find(|label| label.name == "Bills")
            .is_some_and(|label| server.labels_of("invoice").contains(&label.id))
    });
}

/// Moves a message to a folder made for it.
pub(super) fn move_to(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.keys("v");
    // Found nowhere: "New folder…" is what is left, and starts with it.
    f.types("Bills");
    f.keys("enter");
    f.keys("enter");
    f.waits(Duration::from_secs(5));
    f.listed("Invoice 2024-031", false);
    f.server("in Bills, out of the inbox", |server| {
        let labels = server.labels.lock().unwrap();
        let held = server.labels_of("invoice");
        !held.contains(&"INBOX".to_string())
            && labels
                .iter()
                .any(|label| label.name == "Bills" && held.contains(&label.id))
    });
}

/// Writes a note on a conversation, and finds it again.
pub(super) fn note(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.keys("n");
    f.types("Paid on Monday");
    f.keys("secondary-enter");
    f.click("ListBoxOption", "Mira Chen");
    f.click("ListBoxOption", "Studio Nord");
    f.see("Paid on Monday");
}

/// Archives two messages at once, takes them back, and throws them away.
pub(super) fn several(f: &mut Flow) {
    f.click("ListBoxOption", "Mira Chen");
    f.goes_offline();
    let both = |f: &mut Flow, shown: bool| {
        f.listed(LUNCH, shown);
        f.listed("Invoice 2024-031", shown);
        f.listed("Photos of the trip", true);
    };
    f.presses(&["x", "shift-down"]);
    f.see(&t!("list-bulk-selected", n = 2));
    f.keys("e");
    both(f, false);
    f.keys("z");
    both(f, true);
    f.click("ListBoxOption", "Mira Chen");
    f.presses(&["x", "shift-down", "backspace"]);
    both(f, false);
    if f.on == On::Offline {
        f.back_online();
    }
    f.waits(Duration::from_secs(30));
    f.server("both in the bin", |server| {
        ["lunch", "invoice"]
            .iter()
            .all(|id| server.labels_of(id).contains(&"TRASH".to_string()))
    });
}

/// Finds mail kept on this computer, while the server does not answer.
pub(super) fn search_kept(f: &mut Flow) {
    f.offline();
    f.keys("/");
    f.types("canal");
    f.keys("enter");
    f.waits(Duration::from_secs(5));
    f.listed("A walk by the canal", true);
    f.click("ListBoxOption", "A walk by the canal");
    f.keys("escape");
}

/// Finds a file among those sent and received by its name, and opens the
/// message it came with.
pub(super) fn files_place(f: &mut Flow) {
    let (invoice, photo) = ("Invoice 2024-031.pdf", "The canal.jpg");
    goes_to(f, t!("app-view-files"));
    f.listed(invoice, true);
    f.listed(photo, true);
    f.click("TextInput", &t!("files-find"));
    f.types("invoice");
    f.listed(invoice, true);
    f.listed(photo, false);
    f.click("ListBoxOption", invoice);
    f.see("Body of invoice");
    f.keys("g i");
    f.listed(LUNCH, true);
}

/// Opens the sender's card from their name, and an older conversation from it; from that
/// one's, all of their files; and from the message one came in, puts it away.
pub(super) fn person(f: &mut Flow) {
    let (walk, map) = ("A walk by the canal", "Map of the walk.pdf");
    let name = t!("reading-person-menu", name = "Mira Chen");
    f.click("ListBoxOption", LUNCH);
    f.click("Button", &name);
    f.see(walk);
    f.see(map);
    // Show all, then the conversation.
    f.keys("down down");
    f.keys("enter");
    f.see("Body of old");
    f.click("Button", &name);
    // The one it is opened from is left out: the other is there.
    f.see(LUNCH);
    f.click("Button", &t!("files-show-all"));
    f.listed(map, true);
    f.listed("Invoice 2024-031.pdf", false);
    f.click("ListBoxOption", map);
    f.see("Body of old");
    f.click("Button", &name);
    f.see(LUNCH);
    f.keys("escape");
    f.see_gone(LUNCH);
    f.see("Body of old");
}

/// Signs in with a wrong password, then the right one.
fn signs_in(f: &mut Flow, email: &str) {
    f.types(email);
    f.keys("tab");
    f.types("wrong");
    f.keys("enter");
    f.waits(Duration::from_secs(2));
    // Why is in view, however short the window.
    f.whole("Alert");
    f.types("right");
    f.signs_in_with("enter");
}

/// The first launch, and the first account.
pub(super) fn account_first(f: &mut Flow) {
    f.joins("new@example.com", "right");
    f.click("Button", &t!("accounts-another-address"));
    signs_in(f, "new@example.com");
    f.listed(LUNCH, true);
}

/// Another account, beside the first.
pub(super) fn account_second(f: &mut Flow) {
    f.joins("new@example.com", "right");
    f.keys("secondary-,");
    f.in_new_window();
    f.click("Tab", &t!("settings-tab-accounts"));
    f.click("Button", &t!("settings-account-add"));
    f.click("Button", &t!("accounts-another-address"));
    signs_in(f, "new@example.com");
    // Back on the list of the accounts, with both.
    f.see(&t!("settings-account-add"));
    f.see("me@example.com");
    f.see("new@example.com");
}

/// Opens each category under All inboxes, with the mail of both accounts, and an account's own.
pub(super) fn every_category(f: &mut Flow) {
    f.servers[1].add({
        let mut thread = Fake::thread("ferry", &["INBOX", "UNREAD"], 1_710_100_000_000);
        thread.sender = "Jonas Weber".into();
        thread.subject = "The ferry on Sunday".into();
        thread
    });
    f.all_sorted();
    goes_to(f, t!("app-view-all-inboxes"));
    f.listed(LUNCH, true);
    f.listed("The ferry on Sunday", true);
    f.listed("Plan for the spring", true);
    goes_to(f, t!("app-view-primary"));
    f.listed(LUNCH, true);
    f.listed("The ferry on Sunday", true);
    f.listed("Plan for the spring", false);
    goes_to(f, t!("app-view-updates"));
    f.listed(LUNCH, false);
    f.listed("Plan for the spring", true);
    // The account's own category has its mail alone.
    f.click("TreeItem", "me@work.example");
    goes_to(f, t!("app-view-primary"));
    f.listed("The ferry on Sunday", true);
    f.listed(LUNCH, false);
}

/// Strangers wait until they are let in, or blocked.
pub(super) fn gatekeeper(f: &mut Flow) {
    f.gatekept();
    f.arrives("priya", "Priya Nair", "The spring plan");
    f.arrives("spam", "Best Deals", "Only today");
    f.listed("The spring plan", false);
    f.listed("Only today", false);
    goes_to(f, t!("app-view-screener"));
    f.listed("The spring plan", true);
    f.click("ListBoxOption", "Priya Nair");
    f.click("Button", &t!("screener-yes"));
    f.click("Button", &t!("screener-no"));
    f.keys("g i");
    f.listed("The spring plan", true);
    f.listed("Only today", false);
}

/// Puts a sender in Notifications from their row's menu, takes it back, then does it from the
/// toolbar's ⋯.
pub(super) fn sender_category(f: &mut Flow) {
    f.sorted();
    f.right_clicks("ListBoxOption", "Studio Nord");
    f.click("MenuItem", &t!("reading-person-show-in"));
    f.click("MenuItem", &t!("app-view-updates"));
    f.server("asked for Notifications", |server| {
        server.chosen.lock().unwrap().len() == 1
    });
    f.keys("z");
    f.server("asked for what it was", |server| {
        server
            .chosen
            .lock()
            .unwrap()
            .last()
            .is_some_and(|(_, to)| to.is_none())
    });
    // The same from the open conversation, in the toolbar's ⋯.
    f.click("ListBoxOption", "Studio Nord");
    f.click("Button", &t!("reading-more-actions"));
    f.click("MenuItem", &t!("actions-menu-always-show-in"));
    f.click("MenuItem", &t!("app-view-updates"));
    f.server("asked for Notifications again", |server| {
        server.chosen.lock().unwrap().len() == 3
    });
}

/// Makes a filter, and finds it in the list. (What it then does to mail is the engine's own
/// tests': it dates a filter by the real clock, not the flows'.)
pub(super) fn filter(f: &mut Flow) {
    f.keys("secondary-,");
    f.in_new_window();
    f.click("Tab", &t!("settings-tab-filters"));
    f.click("Button", &t!("settings-filter-new"));
    f.click("TextInput", &t!("settings-filter-from"));
    f.types("invoice@example.com");
    f.scrolls_down();
    f.click("Switch", &t!("settings-filter-star"));
    f.click("Button", &t!("settings-filter-create"));
    f.see_drawn("from:invoice@example.com");
    f.see_drawn(&t!("settings-filter-star"));
}

/// Mutes a new label's notifications: it says so in the sidebar and under Notify about.
pub(super) fn mute_label(f: &mut Flow) {
    label_new(f);
    f.right_clicks("TreeItem", "Bills");
    f.click("MenuItem", &t!("actions-menu-mute-notifications"));
    f.keys("secondary-,");
    f.in_new_window();
    f.click("Tab", &t!("settings-tab-notifications"));
    f.see(&t!("settings-notify-unmute", name = "Bills"));
    f.see_drawn(&t!("settings-notify-except-detail-inbox"));
}

/// Goes from a Space to the other and back: each has its own account's mail.
pub(super) fn spaces(f: &mut Flow) {
    f.listed(LUNCH, true);
    f.listed("Plan for the spring", false);
    f.keys("ctrl-tab");
    f.listed(LUNCH, false);
    f.listed("Plan for the spring", true);
    f.keys("ctrl-shift-tab");
    f.listed(LUNCH, true);
}

/// Saves a message as a template, and writes another with it.
pub(super) fn template(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.click("Button", &t!("compose-templates"));
    f.click("MenuItem", &t!("compose-templates-save"));
    f.keys("enter");
    f.see(&t!("compose-templates-saved", name = "The keys"));
    f.keys("secondary-shift-backspace");
    f.waits(Duration::from_secs(30));
    f.keys("c");
    f.types("tom@example.com");
    f.click("Button", &t!("compose-templates"));
    f.click("MenuItem", "The keys");
    flow_troubles::still_written(f);
}

/// Takes the message being written out to a window of its own, and sends it from there.
pub(super) fn message_out(f: &mut Flow) {
    flow_troubles::written(f, "mira@example.com");
    f.keys("secondary-shift-f");
    f.in_new_window();
    flow_troubles::still_written(f);
    f.closes_with("secondary-enter");
    f.waits(Duration::from_secs(30));
    flow_troubles::sent_count(f, 1);
}

/// Opens a message in a window of its own.
pub(super) fn message_window(f: &mut Flow) {
    f.click("ListBoxOption", "Studio Nord");
    f.keys("o");
    f.in_new_window();
    f.see("Body of invoice");
}

/// Gives a label a key in the palette, goes there by it, finds it in Settings and removes it.
pub(super) fn palette_key(f: &mut Flow) {
    // A name that no command has, in any language.
    f.click("ListBoxOption", "Studio Nord");
    f.keys("l");
    f.click("MenuItem", &t!("actions-menu-create-new"));
    f.types("Tax 2024");
    f.keys("enter");
    f.waits(Duration::from_secs(5));
    f.keys("secondary-k");
    f.types("Tax 2024");
    f.keys("secondary-enter");
    // Go to Sent has it: asked about, and taken.
    f.keys("g t");
    f.keys("enter");
    f.keys("escape");
    f.keys("g t");
    f.listed(LUNCH, false);
    f.listed("Invoice 2024-031", true);
    f.keys("g i");
    f.listed(LUNCH, true);
    f.keys("secondary-,");
    f.in_new_window();
    f.click("Tab", &t!("settings-tab-shortcuts"));
    f.click("Button", &t!("palette-hint-remove"));
}

/// Each page of Settings, down to its end.
pub(super) fn settings_scrolled(f: &mut Flow) {
    f.keys("secondary-,");
    f.in_new_window();
    for page in f.tree().with_role("Tab") {
        let name = page.label().expect("a page's name").to_string();
        f.click("Tab", &name);
        f.scrolls_down();
    }
}

/// Changes the theme, the density and the time to undo a send: the mail window follows.
pub(super) fn settings_changed(f: &mut Flow) {
    f.keys("secondary-,");
    f.in_new_window();
    f.click("Tab", &t!("settings-tab-appearance"));
    let other = if f.dark() {
        t!("settings-theme-light")
    } else {
        t!("settings-theme-dark")
    };
    f.click("RadioButton", &other);
    f.click("RadioButton", &t!("settings-density-compact"));
    f.click("Tab", &t!("settings-tab-composing"));
    f.chooses(&t!("settings-undo-send"), &t!("settings-undo-send-off"));
    f.in_first_window();
    f.click("ListBoxOption", "Studio Nord");
    flow_troubles::written(f, "mira@example.com");
    f.keys("secondary-enter");
    // Nothing to wait for any more: it is gone at once.
    flow_troubles::sent_count(f, 1);
}

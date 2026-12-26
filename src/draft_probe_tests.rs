//! Drafts opened from Drafts, then saved, closed, erased or deleted. In GPUI's test app
//! with a server in memory, as `app_tests`.

use super::app_tests::{fake_provider, signed_in, wait};
use super::*;
use nimbra_core::mail::Provider as _;
use nimbra_core::testing::Fake;

/// (to, subject, text) of each draft on the server.
fn drafts(fake: &Fake) -> Vec<(String, String, String)> {
    fake.drafts
        .lock()
        .unwrap()
        .values()
        .map(|d| (d.to.clone(), d.subject.clone(), d.body.clone()))
        .collect()
}

/// A server with a draft "d1" to Mira (not a reply) whose text is `body`, listed in Drafts as
/// its thread "dt1".
fn a_draft(body: &str) -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let at = super::composer::now_ms() - 60_000;
    fake.add_message("dt1", "m-d1", &["DRAFT"], at);
    let draft = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: body.into(),
        ..Default::default()
    };
    fake.drafts.lock().unwrap().insert("d1".into(), draft);
    fake.draft_threads
        .lock()
        .unwrap()
        .insert("d1".into(), "dt1".into());
    fake
}

/// Edit draft on its row in Drafts.
fn edit_in_drafts(nimbra: &Entity<Nimbra>, thread: &str, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    let thread = thread.to_string();
    nimbra.update(cx, |n, cx| {
        let row = n.row_of(&thread, &n.account_id.clone()).expect("in Drafts");
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
}

/// The open composer's message as it would be saved.
fn written(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<mail::Outgoing> {
    nimbra.read_with(cx, |n, cx| n.compose.as_ref().map(|c| c.outgoing(cx)))
}

/// Puts `text` as the last line of the open composer, as typing does, without running
/// anything it starts.
fn type_at_end(n: &mut Nimbra, text: &str, cx: &mut Context<Nimbra>) {
    let Some(composer) = &mut n.compose else {
        panic!("a composer");
    };
    let line = composer.lines.last().cloned().expect("a line");
    let now = format!("{}{text}", line.read(cx).text());
    line.update(cx, |input, cx| input.set(now, usize::MAX, cx));
    n.composer_changed(cx);
}

/// `Fake` as an IMAP server keeps drafts: every save is a new message with an id of its
/// own, in a conversation of its own (not a reply), and the one before is deleted.
struct ImapLike(Arc<Fake>);

impl ImapLike {
    fn save(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        if let Some(id) = id
            && !self.0.drafts.lock().unwrap().contains_key(id)
        {
            return Err(mail::DraftGone.into());
        }
        let old = id.and_then(|id| self.0.draft_threads.lock().unwrap().get(id).cloned());
        let saved = self.0.save_draft(None, outgoing)?;
        if let Some(id) = id {
            self.0.delete_draft(id)?;
        }
        // Its row in Drafts is the new message's.
        if let Some(old) = old.filter(|old| *old != saved.thread_id) {
            self.0
                .messages
                .lock()
                .unwrap()
                .retain(|m| mail::message_row(&m.id).is_none_or(|(t, _)| t != old));
            self.0.threads.lock().unwrap().retain(|t| t.id != old);
        }
        let at = super::composer::now_ms();
        self.0
            .add_message(&saved.thread_id, &saved.message_id, &["DRAFT"], at);
        Ok(saved)
    }
}

impl mail::Provider for ImapLike {
    fake_provider!();

    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.save(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.save(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
}

fn imap_signed_in(
    app: &mut gpui::TestAppContext,
    fake: Arc<Fake>,
) -> (
    super::app_tests::OneApp,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let email = fake.email.clone();
    super::app_tests::signed_in_to(app, &email, Arc::new(ImapLike(fake)))
}

/// The open row's text, as the reader shows it now (`held_open`, while it is read again).
fn shown_text(n: &Nimbra) -> String {
    let mail = n.open_mail().expect("a row open");
    let text: Vec<String> = mail.body.iter().map(|b| b.text.to_string()).collect();
    text.join("\n")
}

/// The key the reader's email for the open row shows under (`mail_views::message_key`).
fn shown_key(n: &Nimbra) -> String {
    let mail = n.open_mail().expect("a row open");
    crate::mail_views::message_key(&n.original_thread(&mail), &mail, 0)
}

/// Closes the open composer on dt1, opened from its row in Drafts on an IMAP server, with
/// ", or one" added: its save is on its way.
fn close_from_drafts_on_imap(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "dt1", cx), "dt1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.selected;
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        type_at_end(n, ", or one", cx);
        n.close_compose(cx);
        assert!(n.compose.is_none(), "closed");
        assert!(n.draft_saving(&n.mails[n.selected]), "still saving");
        n.selected
    })
}

#[test]
fn a_long_draft_opened_from_drafts_keeps_every_line_when_saved_again() {
    let body: Vec<String> = (1..=500).map(|n| format!("Line {n}")).collect();
    let body = body.join("\n");
    let fake = a_draft(&body);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, "dt1", cx);
    let out = written(&nimbra, cx).expect("open");
    assert_eq!(out.body.lines().count(), 500, "as it was saved");
    nimbra.update(cx, |n, cx| type_at_end(n, " and more", cx));
    wait(cx, Duration::from_secs(5));
    let saved = drafts(&fake);
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].2.lines().count(), 500);
    assert!(saved[0].2.ends_with("Line 500 and more"));
}

#[test]
fn a_draft_emptied_and_closed_does_not_keep_what_it_had() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, "dt1", cx);
    nimbra.update(cx, |n, cx| {
        let composer = n.compose.as_mut().expect("open");
        composer.chips = Default::default();
        for input in [composer.to.clone(), composer.subject.clone()]
            .into_iter()
            .chain(composer.lines.iter().cloned())
        {
            input.update(cx, |input, cx| input.set(String::new(), 0, cx));
        }
        n.composer_changed(cx);
    });
    wait(cx, Duration::from_secs(5));
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    wait(cx, Duration::from_secs(30));
    // Discarded once the time to undo is over: not kept with what was erased, nor empty.
    assert!(drafts(&fake).is_empty(), "{:?}", drafts(&fake));
}

#[test]
fn a_draft_emptied_in_the_editor_and_closed_is_discarded() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, "dt1", cx);
    nimbra.update(cx, |n, cx| {
        let composer = n.compose.as_mut().expect("open");
        // Erased in the editor (which tests do not have, so said here, and closed before it
        // is drawn), where the signature stays apart; the plain lines beside it keep the text
        // the draft opened with.
        composer.rich = true;
        composer.text = String::new();
        composer.html = String::new();
        composer.chips = Default::default();
        for input in [composer.to.clone(), composer.subject.clone()] {
            input.update(cx, |input, cx| input.set(String::new(), 0, cx));
        }
        composer.edits += 1;
        assert!(!composer.has_content(cx));
        n.close_compose(cx);
    });
    wait(cx, Duration::from_secs(30));
    // Discarded once the time to undo is over: not kept with what was erased.
    assert!(drafts(&fake).is_empty(), "{:?}", drafts(&fake));
}

#[test]
fn a_draft_erased_while_it_is_first_being_saved_is_not_kept() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| {
        n.open_compose(ComposeKind::New, cx);
        type_at_end(n, "See you at noon", cx);
        // Its first save starts, and it is erased and closed before the answer.
        n.save_draft(cx);
        let composer = n.compose.as_ref().expect("open");
        assert!(composer.saving && composer.draft_id.is_none());
        let line = composer.lines[0].clone();
        line.update(cx, |input, cx| input.set(String::new(), 0, cx));
        n.composer_changed(cx);
        n.close_compose(cx);
    });
    wait(cx, Duration::from_secs(30));
    assert!(drafts(&fake).is_empty(), "{:?}", drafts(&fake));
}

#[test]
fn a_draft_deleted_in_drafts_just_after_a_save_moved_it_is_deleted() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, "dt1", cx);
    nimbra.update(cx, |n, cx| type_at_end(n, ", or one", cx));
    wait(cx, Duration::from_secs(5));
    let thread = fake.draft_threads.lock().unwrap().get("d1").cloned();
    let thread = thread.expect("saved");
    assert_ne!(
        thread, "dt1",
        "a draft that is no reply is in a new thread at each save"
    );
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    cx.run_until_parked();
    // As Gmail does for a moment after a save: not found by its new thread yet, only by
    // its id.
    fake.draft_threads.lock().unwrap().clear();
    nimbra.update(cx, |n, cx| {
        let row = n
            .row_of(&thread, &n.account_id.clone())
            .expect("listed by its thread");
        n.trash_thread(row, cx);
    });
    wait(cx, Duration::from_secs(10));
    assert!(drafts(&fake).is_empty(), "deleted");
}

#[test]
fn an_imap_draft_closed_from_drafts_shows_its_edits_in_the_reader_before_its_save_is_answered() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = imap_signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    // Open in the reader, then Edit draft on it.
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "dt1", cx), "dt1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.selected;
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
    assert!(written(&nimbra, cx).is_some(), "open");
    nimbra.update(cx, |n, cx| {
        type_at_end(n, ", or one", cx);
        n.close_compose(cx);
        // Its save is on its way (on a slow server, for seconds): the reader has the
        // edits already, not the old text or a wait.
        let mail = &n.mails[n.selected];
        assert!(n.draft_saving(mail), "still saving");
        assert!(mail.loaded, "nothing to wait for");
        assert!(!n.reader_loading());
        assert_eq!(shown_text(n), "See you at noon, or one");
    });
    wait(cx, Duration::from_secs(5));
    // Saved: the server's copy took its place.
    nimbra.read_with(cx, |n, _| {
        let mail = &n.mails[n.selected];
        assert!(mail.loaded && !super::composer::stands_in(&mail.header));
        assert!(shown_text(n).starts_with("Body of"), "{}", shown_text(n));
    });
    assert_eq!(drafts(&fake).len(), 1);
}

#[test]
fn an_imap_draft_s_server_copy_takes_over_the_view_its_edits_showed_in() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = imap_signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "dt1", cx), "dt1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.selected;
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
    let stood = nimbra.update(cx, |n, cx| {
        type_at_end(n, ", or one", cx);
        n.close_compose(cx);
        let stood = n.standing_in_key().expect("its edits stand in");
        assert_eq!(stood, shown_key(n));
        assert!(n.stood_in.is_empty(), "nothing has taken its place yet");
        stood
    });
    wait(cx, Duration::from_secs(5));
    nimbra.read_with(cx, |n, _| {
        let mail = &n.mails[n.selected];
        assert!(mail.loaded && !super::composer::stands_in(&mail.header));
        // Its view went, in order, from the key its edits showed under (the old thread) to
        // the server copy's (a new thread, and a new Message-ID).
        let pairs = &n.stood_in;
        assert!(!pairs.is_empty(), "handed over");
        assert_eq!(pairs[0].0, stood);
        for step in pairs.windows(2) {
            assert_eq!(step[0].1, step[1].0, "{pairs:?}");
        }
        let copy = shown_key(n);
        assert_eq!(pairs.last().map(|p| &p.1), Some(&copy), "{pairs:?}");
        assert_ne!(copy, stood);
        assert!(!copy.contains(":dt1<"), "a new thread: {copy}");
        assert_eq!(n.standing_in_key(), None);
    });
    assert_eq!(drafts(&fake).len(), 1);
}

#[test]
fn an_imap_draft_opened_again_while_its_save_is_on_its_way_comes_back_with_its_edits() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = imap_signed_in(&mut app, fake.clone());
    let row = close_from_drafts_on_imap(&nimbra, cx);
    // Edit draft in the reader, before the save is answered: the composer is back at once.
    nimbra.update(cx, |n, cx| {
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx))
    });
    let out = written(&nimbra, cx).expect("back on screen");
    assert_eq!(out.body, "See you at noon, or one");
    wait(cx, Duration::from_secs(5));
    // Its save answered to it: the draft it saves over from now on, and one draft in all.
    nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("still open");
        assert!(!composer.saving);
        let saved = composer.draft_id.clone().expect("saved");
        assert!(fake.drafts.lock().unwrap().contains_key(&saved), "{saved}");
    });
    let saved = drafts(&fake);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved[0].2, "See you at noon, or one");
    // Written on and closed again: saved over it, once.
    nimbra.update(cx, |n, cx| {
        type_at_end(n, " at the latest", cx);
        n.close_compose(cx);
    });
    wait(cx, Duration::from_secs(10));
    let saved = drafts(&fake);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved[0].2, "See you at noon, or one at the latest");
}

#[test]
fn an_imap_draft_double_clicked_while_its_save_is_on_its_way_comes_back_in_a_window() {
    let fake = a_draft("See you at noon");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = imap_signed_in(&mut app, fake.clone());
    let row = close_from_drafts_on_imap(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        n.on_desk(None, cx, |n, cx| {
            n.click_row(row, gpui::Modifiers::default(), 2, cx)
        })
    });
    cx.run_until_parked();
    let back = nimbra.read_with(cx, |n, cx| {
        n.composers()
            .map(|c| c.outgoing(cx).body)
            .collect::<Vec<_>>()
    });
    assert_eq!(back, vec!["See you at noon, or one".to_string()]);
    wait(cx, Duration::from_secs(5));
    let saved = drafts(&fake);
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert_eq!(saved[0].2, "See you at noon, or one");
}

//! Finding words in the open conversation (`find_bar`): typed in the bar, gone through with
//! Return, closed with Esc, in the reader's text.

use super::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use super::app_tests::{OneApp, launched_with, open_the_top};
use super::*;

/// A thread of two messages, the earlier folded, open with the bar over it. The latest has
/// "invoice" at its start and at its end, far apart; the earlier has it once.
fn conversation(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    fake.add_message("t1", "m2", &["INBOX"], 2_000);
    fake.add(nimbra_core::testing::Fake::thread("t2", &["INBOX"], 500));
    let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
    screen_reader_on(cx);
    open_the_top(cx);
    nimbra.update(cx, |n, cx| {
        let between = "<p>Nothing to see here.</p>".repeat(120);
        let m = &mut n.mails[n.selected];
        m.body = rich::from_html(&format!(
            "<p>The Invoice is late.</p>{between}<p>Pay the invoice.</p>"
        ))
        .into();
        m.earlier[0].blocks = rich::from_html("<p>An invoice, long ago.</p>");
        cx.notify();
    });
    stroke(cx, "alt-secondary-f");
    (one, nimbra, cx)
}

fn stroke(cx: &mut gpui::VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
}

fn types(cx: &mut gpui::VisualTestContext, text: &str) {
    cx.simulate_input(text);
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
}

/// What the bar says of what it found.
fn said(cx: &mut gpui::VisualTestContext) -> String {
    A11yTree::of(cx)
        .by_element_id("find-count")
        .and_then(|n| n.label().map(str::to_string))
        .unwrap_or_default()
}

fn count(at: usize, total: usize) -> String {
    t!("reading-find-count", at = at, total = total).to_string()
}

fn down(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> f32 {
    nimbra.read_with(cx, |n, _| -f32::from(n.reader_scroll.offset().y))
}

#[test]
fn return_goes_from_one_match_to_the_next_and_brings_it_into_view() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    types(cx, "INVOICE");
    assert_eq!(said(cx), count(1, 2), "those that show, in any case");
    let top = down(&nimbra, cx);
    stroke(cx, "enter");
    assert_eq!(said(cx), count(2, 2));
    let end = down(&nimbra, cx);
    assert!(end > top + 500., "from {top} to {end}");
    // Past the last comes the first; Shift-Return goes back.
    stroke(cx, "enter");
    assert_eq!(said(cx), count(1, 2));
    assert!(down(&nimbra, cx) < end - 500.);
    stroke(cx, "shift-enter");
    assert_eq!(said(cx), count(2, 2));
    // One in view already moves nothing.
    let end = down(&nimbra, cx);
    types(cx, "x");
    assert_eq!(said(cx), t!("reading-find-none").to_string());
    assert_eq!(down(&nimbra, cx), end);
}

#[test]
fn folded_messages_with_the_words_are_said_and_open_on_asking() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    let unfold = t!("reading-find-unfold");
    types(cx, "late");
    assert!(A11yTree::of(cx).find("Button", &unfold).is_none());
    stroke(cx, "secondary-a");
    types(cx, "invoice");
    let button = A11yTree::of(cx).expect("Button", &unfold);
    press(cx, &button);
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
    assert_eq!(said(cx), count(1, 3));
    assert!(nimbra.read_with(cx, |n, _| n.mails[n.selected].earlier[0].expanded));
    assert!(A11yTree::of(cx).find("Button", &unfold).is_none());
}

#[test]
fn escape_closes_the_bar_and_the_keys_go_back_to_the_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    types(cx, "invoice");
    let open = nimbra.read_with(cx, |n, _| n.selected);
    stroke(cx, "escape");
    assert!(A11yTree::of(cx).by_element_id("find-bar").is_none());
    assert!(
        nimbra.read_with(cx, |n, _| !n.reader_idle),
        "only the bar closes"
    );
    // The keys are the mail's again, and the next conversation starts with no bar.
    stroke(cx, "alt-secondary-f");
    assert!(A11yTree::of(cx).by_element_id("find-bar").is_some());
    nimbra.update(cx, |n, cx| n.step(1, cx));
    cx.run_until_parked();
    redraw(cx);
    assert_ne!(nimbra.read_with(cx, |n, _| n.selected), open);
    assert!(A11yTree::of(cx).by_element_id("find-bar").is_none());
    stroke(cx, "k");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), open);
}

/// One letter looked for in a very long message: the first ones are marked, and the count
/// says there are more, as for an email in its own formatting.
#[test]
fn only_so_many_are_marked_in_a_long_message() {
    use crate::webview::MOST_FINDS;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    let long = "zebra ".repeat(MOST_FINDS - 1);
    nimbra.update(cx, |n, cx| {
        let m = &mut n.mails[n.selected];
        m.body = rich::from_html(&format!("<p>{long}</p><p>zebra zebra</p><p>zebra</p>")).into();
        cx.notify();
    });
    types(cx, "zebra");
    let more = |at: usize| t!("reading-find-count-more", at = at, total = MOST_FINDS).to_string();
    assert_eq!(said(cx), more(1));
    stroke(cx, "shift-enter");
    assert_eq!(said(cx), more(MOST_FINDS), "the last one marked");
}

#[test]
fn words_are_found_in_any_case_and_across_a_line_break() {
    use super::find_bar::finds;
    assert_eq!(finds("Été, ÉTÉ", "été"), vec![0..5, 7..12]);
    assert_eq!(finds("two\nlines", "two lines"), vec![0..9]);
    assert!(finds("anything", "").is_empty());
}

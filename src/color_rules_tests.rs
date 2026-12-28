//! The list's rows tinted by colour rules: which rows, in what colours, what a screen
//! reader is told, and that a remembered tint is never an old one.
//!
//! The rules are the whole app's, so every test here holds the `OneApp` while it has some
//! (`Rules` takes them away before it goes), and they only match `tinted.example.com`,
//! which no other test's mail is from.

use super::a11y_tests::{A11yNode, A11yTree, redraw, screen_reader_on};
use super::app_tests::{launched_after, launched_with, left_on_all_inboxes, wait};
use super::row_tints::{DAY, tint_name};
use super::*;
use crate::color_rules::{ColorRules, Condition, Tint, When};
use crate::color_rules_kept;
use crate::list_look::Separation;
use crate::theme::over;
use nimbra_core::testing::Fake;

const DANA: &str = "dana@tinted.example.com";

/// The app's colour rules, until it goes.
struct Rules;

impl Rules {
    /// These rules, the first on top.
    fn new(rules: &[(Tint, When)]) -> Self {
        let mut kept = ColorRules::default();
        for (tint, when) in rules.iter().rev() {
            kept.add(*tint, when.clone());
        }
        color_rules_kept::set_for_tests(kept);
        Rules
    }
}

impl Drop for Rules {
    fn drop(&mut self) {
        color_rules_kept::set_for_tests(ColorRules::default());
        DAY.set(None);
    }
}

fn from(address: &str) -> When {
    When::All(vec![Condition::Sender {
        is: true,
        address: address.into(),
    }])
}

fn labelled(name: &str) -> When {
    When::All(vec![
        Condition::Label {
            is: true,
            name: name.into(),
        },
        Condition::Domain {
            is: true,
            domain: "tinted.example.com".into(),
        },
    ])
}

/// A thread from `address`.
fn thread_from(id: &str, address: &str, labels: &[&str], ago: i64) -> mail::Summary {
    let now = chrono::Utc::now().timestamp_millis();
    let mut thread = Fake::thread(id, labels, now - ago);
    thread.sender_address = address.into();
    thread.senders = vec![address.into()];
    thread
}

/// An inbox of two: Dana's t1, above t2 that no rule here matches.
fn danas() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.add(thread_from("t1", DANA, &["INBOX"], 1_000));
    fake.add(thread_from("t2", "raj@example.com", &["INBOX"], 2_000));
    fake
}

/// The list's rows as a screen reader has them, in order.
fn options(cx: &mut gpui::VisualTestContext) -> Vec<A11yNode> {
    let tree = A11yTree::of(cx);
    let list = tree.by_element_id("rows").expect("the list");
    tree.descendants(&list)
        .into_iter()
        .filter(|n| n.role() == "ListBoxOption")
        .collect()
}

/// The colour each row says it has.
fn said(cx: &mut gpui::VisualTestContext) -> Vec<Option<Tint>> {
    options(cx)
        .iter()
        .map(|row| {
            let words = row.label().unwrap_or_default();
            Tint::ALL
                .into_iter()
                .find(|tint| words.ends_with(&*in_words(*tint)))
        })
        .collect()
}

fn in_words(tint: Tint) -> SharedString {
    t!("color-rules-row-a11y", color = tint_name(tint).to_string())
}

/// Whether something painted at `bounds` is exactly where a node is (`A11yNode::bounds`).
fn is_at(bounds: gpui::Bounds<gpui::ScaledPixels>, node: [f64; 4]) -> bool {
    [bounds.left(), bounds.top(), bounds.right(), bounds.bottom()]
        .iter()
        .zip(node)
        .all(|(a, b)| (f64::from(a.as_f32()) - b).abs() < 1.)
}

/// The solid backgrounds painted exactly where `row` is, each once (one background is
/// painted as several quads).
fn grounds(cx: &mut gpui::VisualTestContext, row: &A11yNode) -> Vec<Hsla> {
    let at = row.bounds().expect("the row's place");
    let mut grounds: Vec<Hsla> = cx
        .update(|window, _| window.painted_quads())
        .iter()
        .filter(|quad| is_at(quad.bounds, at))
        .filter_map(|quad| quad.background.as_solid())
        .filter(|color| color.a > 0.)
        .collect();
    grounds.dedup();
    grounds
}

fn theme(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Theme {
    Theme::of(nimbra.read_with(cx, |n, _| n.dark))
}

fn worked_out(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.read_with(cx, |n, _| n.row_tints.borrow().worked_out)
}

#[test]
fn a_matching_row_is_tinted_and_says_its_color() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    // Striped, which a tint takes the place of.
    nimbra.update(cx, |n, _| n.look.separation = Separation::Stripes);
    screen_reader_on(cx);
    assert_eq!(said(cx), [Some(Tint::Red), None]);

    let t = theme(&nimbra, cx);
    let red = t.tinted(Tint::Red).unwrap();
    let rows = options(cx);
    assert_eq!(grounds(cx, &rows[0]), [red.surface]);

    // Under the pointer: the wash over the tint, not in its place.
    let [x0, y0, x1, y1] = rows[0].bounds().unwrap();
    let scale = cx.update(|window, _| window.scale_factor());
    let middle = |a: f64, b: f64| px(((a + b) / 2.) as f32 / scale);
    cx.simulate_mouse_move(
        gpui::point(middle(x0, x1), middle(y0, y1)),
        None,
        gpui::Modifiers::default(),
    );
    redraw(cx);
    let hovered = options(cx);
    assert_eq!(
        grounds(cx, &hovered[0]),
        [over(red.hover, red.surface)],
        "hovered"
    );

    // Open, or picked: the same.
    nimbra.update(cx, |n, _| {
        n.picked.insert(0);
    });
    redraw(cx);
    let picked = options(cx);
    assert!(
        grounds(cx, &picked[0]).contains(&over(red.selected, red.surface)),
        "picked"
    );

    // Dragged, it takes its colour along.
    let look = nimbra.read_with(cx, |n, _| n.dragged_threads(0, n.dark).unwrap().look.tint);
    assert_eq!(look, Some(Tint::Red));
}

#[test]
fn with_no_rules_a_row_says_and_draws_nothing_new() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let rules = Rules::new(&[]);
    screen_reader_on(cx);
    let words = |cx: &mut gpui::VisualTestContext| -> Vec<String> {
        let rows = options(cx);
        rows.iter()
            .map(|r| r.label().unwrap_or_default().to_string())
            .collect()
    };
    let plain = words(cx);
    assert_eq!(said(cx), [None, None]);
    for row in options(cx) {
        assert_eq!(grounds(cx, &row), [], "a row at rest has no background");
    }
    assert_eq!(worked_out(&nimbra, cx), 0, "no rule work");

    // With one, only what it matches changes, and its colour is said after the rest.
    drop(rules);
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    redraw(cx);
    let tinted = words(cx);
    assert!(tinted[0].starts_with(&plain[0]) && tinted[0] != plain[0]);
    assert_eq!(tinted[1], plain[1]);

    // Turned off, all is as it was.
    color_rules_kept::change(|rules| {
        let id = rules.rules[0].id.clone();
        rules.set_on(&id, false)
    });
    redraw(cx);
    assert_eq!(words(cx), plain);
}

#[test]
fn a_reply_from_someone_else_changes_the_color_and_mine_does_not() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let sam = "sam@tinted.example.com";
    let _rules = Rules::new(&[(Tint::Red, from(DANA)), (Tint::Green, from(sam))]);
    screen_reader_on(cx);
    assert_eq!(said(cx), [Some(Tint::Red), None]);
    let wrote = |address: &str, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, _| {
            let person = mail::Person {
                name: String::new(),
                address: address.into(),
            };
            let row = &mut n.mails[0].row;
            if row.cast.senders.is_empty() {
                row.cast.senders.push(mail::Person {
                    name: String::new(),
                    address: DANA.into(),
                });
            }
            row.cast.senders.insert(0, person);
        });
        redraw(cx);
    };
    wrote("me@example.com", cx);
    assert_eq!(said(cx), [Some(Tint::Red), None], "answering keeps it");
    wrote(sam, cx);
    assert_eq!(said(cx), [Some(Tint::Green), None]);
}

#[test]
fn a_rule_changed_in_settings_shows_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    screen_reader_on(cx);
    assert_eq!(said(cx), [Some(Tint::Red), None]);
    // Another colour, another person, none: each on the next frame.
    let change = |tint: Tint, when: When, cx: &mut gpui::VisualTestContext| {
        assert!(color_rules_kept::change(|rules| {
            let id = rules.rules[0].id.clone();
            rules.change(&id, tint, when)
        }));
        redraw(cx);
        said(cx)
    };
    assert_eq!(change(Tint::Blue, from(DANA), cx), [Some(Tint::Blue), None]);
    let other = from("sam@tinted.example.com");
    assert_eq!(change(Tint::Blue, other, cx), [None, None]);
    assert_eq!(change(Tint::Pink, from(DANA), cx), [Some(Tint::Pink), None]);
    color_rules_kept::change(|rules| {
        rules.rules.clear();
        true
    });
    redraw(cx);
    assert_eq!(said(cx), [None, None]);
}

#[test]
fn a_renamed_label_and_a_new_day_are_noticed() {
    let fake = Fake::new("me@example.com");
    fake.add(thread_from("t1", DANA, &["INBOX", "L1"], 1_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _rules = Rules::new(&[
        (Tint::Teal, labelled("Bills")),
        (
            Tint::Yellow,
            When::Search(format!("from:{DANA} newer_than:3d")),
        ),
    ]);
    let name = |name: &str, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, _| n.labels = vec![mail::Label::new("L1", name)]);
        redraw(cx);
        said(cx)
    };
    screen_reader_on(cx);
    assert_eq!(name("Bills", cx), [Some(Tint::Teal)]);
    assert_eq!(name("Invoices", cx), [Some(Tint::Yellow)]);
    assert_eq!(name("bills", cx), [Some(Tint::Teal)], "in any case");
    assert_eq!(name("Invoices", cx), [Some(Tint::Yellow)]);
    // Ten days on, the mail is no longer from the last three.
    DAY.set(Some(
        nimbra_core::query::today() + chrono::Duration::days(10),
    ));
    redraw(cx);
    assert_eq!(said(cx), [None]);
}

#[test]
fn all_inboxes_uses_each_rows_own_account() {
    let (work_me, home_me) = ("me@tinted.example.com", "home@tinted.example.com");
    let (work, home) = (Fake::new(work_me), Fake::new(home_me));
    // The same label id in both, named "Bills" only at work.
    work.add(thread_from("w1", DANA, &["INBOX", "L1"], 1_000));
    home.add(thread_from("h1", DANA, &["INBOX", "L1"], 2_000));
    // Written by the work address: its own there, someone else's at home.
    work.add(thread_from("w2", work_me, &["INBOX"], 3_000));
    home.add(thread_from("h2", work_me, &["INBOX"], 4_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    let _rules = Rules::new(&[
        (Tint::Teal, labelled("Bills")),
        (Tint::Purple, from(work_me)),
    ]);
    nimbra.update(cx, |n, _| {
        n.labels = vec![mail::Label::new("L1", "Bills")];
        n.account_labels
            .insert(ids[1].clone(), vec![mail::Label::new("L1", "Trips")]);
    });
    screen_reader_on(cx);
    let listed = nimbra.read_with(cx, |n, _| {
        n.mails
            .iter()
            .filter_map(|m| m.id.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(listed, ["w1", "h1", "w2", "h2"]);
    assert_eq!(said(cx), [Some(Tint::Teal), None, None, Some(Tint::Purple)]);
    // Its label renamed in the account not shown.
    nimbra.update(cx, |n, _| {
        n.account_labels
            .insert(ids[1].clone(), vec![mail::Label::new("L1", "Bills")]);
    });
    redraw(cx);
    assert_eq!(said(cx)[1], Some(Tint::Teal));
}

#[test]
fn drawing_again_works_nothing_out_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    screen_reader_on(cx);
    let before = worked_out(&nimbra, cx);
    assert!(before >= 2, "each row once: {before}");
    redraw(cx);
    redraw(cx);
    assert_eq!(worked_out(&nimbra, cx), before);
    // One row changed: that one alone.
    nimbra.update(cx, |n, _| n.mails[1].starred = true);
    redraw(cx);
    redraw(cx);
    assert_eq!(worked_out(&nimbra, cx), before + 1);
}

#[test]
fn an_unread_rule_follows_read_and_unread() {
    let from_dana = Condition::Sender {
        is: true,
        address: DANA.into(),
    };
    // From the form and as a search.
    for when in [
        When::All(vec![from_dana, Condition::Unread { is: true }]),
        When::Search(format!("from:{DANA} is:unread")),
    ] {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
        let _rules = Rules::new(&[(Tint::Red, when)]);
        screen_reader_on(cx);
        let mark = |unread: bool, cx: &mut gpui::VisualTestContext| {
            nimbra.update(cx, |n, cx| n.put_unread(0, unread, cx));
            redraw(cx);
            said(cx)
        };
        assert_eq!(mark(true, cx), [Some(Tint::Red), None]);
        assert_eq!(mark(false, cx), [None, None], "read");
        assert_eq!(mark(true, cx), [Some(Tint::Red), None], "unread again");
    }
}

#[test]
fn mail_warned_about_as_a_scam_has_no_color() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Green, about_domain("tinted.example.com"))]);
    screen_reader_on(cx);
    assert_eq!(said(cx), [Some(Tint::Green), None]);
    // Its messages read, one has a program that passes for a document.
    nimbra.update(cx, |n, _| {
        let row = &mut n.mails[0].row;
        row.loaded = true;
        row.header.from.address = DANA.into();
        row.header.attachments = vec![mail::Attachment {
            message_id: "m1".into(),
            attachment_id: "a1".into(),
            name: "invoice.pdf.exe".into(),
            mime: "application/octet-stream".into(),
            size: 1,
            rfc_message_id: None,
        }];
    });
    redraw(cx);
    nimbra.read_with(cx, |n, _| {
        assert!(n.scam_warned(&n.mails[0]));
        assert!(!n.scam_warned(&n.mails[1]));
    });
    assert_eq!(said(cx), [None, None]);
    // Nor does the form's preview show it as one it would color.
    nimbra.update(cx, |n, cx| {
        let id = color_rules_kept::read(|kept| kept.rules[0].id.clone()).unwrap();
        n.open_rule_sheet(color_rule_sheet::Start::Edit(id), false, cx);
    });
    let shown = nimbra.read_with(cx, |n, _| n.rule_sheet.as_ref().unwrap().preview_texts());
    assert!(shown.is_empty(), "{shown:?}");
}

#[test]
fn rules_are_still_there_after_the_app_is_started_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, _nimbra, _cx) = launched_with(&mut app, &[danas()]);
    let mut rules = ColorRules::default();
    rules.add(Tint::Red, from(DANA));
    rules.add(Tint::Teal, When::Search("is:unread".into()));
    assert!(color_rules_kept::last_for_tests(&rules));
}

#[test]
fn an_imported_backup_brings_its_color_rules() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    screen_reader_on(cx);
    let bytes = nimbra.read_with(cx, |n, _| n.backup_file(&HashMap::new()).expect("exported"));
    let file = nimbra_core::backup::Backup::read(&bytes).expect("a backup");
    let read = || color_rules_kept::read(Clone::clone).expect("read");
    let before = read();
    let _rules = Rules::new(&[(Tint::Blue, from("raj@example.com"))]);
    redraw(cx);
    assert_eq!(said(cx), [None, Some(Tint::Blue)]);
    nimbra.update(cx, |n, cx| n.import_backup(&file, cx));
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(read(), before);
    assert_eq!(said(cx), [Some(Tint::Red), None]);
}

#[test]
fn search_results_sent_and_done_are_tinted_too() {
    let fake = danas();
    let met = |from: &str, to: &str, sent: bool| mail::Met {
        from: mail::Person {
            name: String::new(),
            address: from.into(),
        },
        to: vec![mail::Person {
            name: String::new(),
            address: to.into(),
        }],
        cc: Vec::new(),
        timestamp_ms: 0,
        sent,
    };
    // Dana's, answered: listed in Sent as to her.
    let mut answered = thread_from("s1", DANA, &["SENT"], 3_000);
    answered.people = vec![
        met(DANA, "me@example.com", false),
        met("me@example.com", DANA, true),
    ];
    fake.add(answered);
    fake.add(thread_from("d1", DANA, &[], 4_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _rules = Rules::new(&[(Tint::Orange, from(DANA))]);
    screen_reader_on(cx);
    let tints = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        redraw(cx);
        let ids = nimbra.read_with(cx, |n, _| {
            n.mails
                .iter()
                .filter_map(|m| m.id.clone())
                .collect::<Vec<_>>()
        });
        ids.into_iter().zip(said(cx)).collect::<Vec<_>>()
    };
    nimbra.update(cx, |n, cx| n.go_to(View::Sent, cx));
    assert_eq!(tints(cx), [("s1".to_string(), Some(Tint::Orange))]);
    nimbra.update(cx, |n, cx| n.go_to(View::Done, cx));
    let done = tints(cx);
    assert!(
        done.contains(&("d1".to_string(), Some(Tint::Orange))),
        "{done:?}"
    );
    nimbra.update(cx, |n, cx| n.search_for("Subject t", None, cx));
    wait(cx, Duration::from_secs(1));
    let found = tints(cx);
    assert!(
        found.contains(&("t1".to_string(), Some(Tint::Orange))),
        "{found:?}"
    );
    assert!(found.contains(&("t2".to_string(), None)), "{found:?}");
}

#[test]
fn a_note_on_a_tinted_row_sits_on_the_plain_surface() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    crate::notes::load();
    nimbra.read_with(cx, |n, _| {
        for mail in &n.mails {
            let key = n.thread_key(mail);
            assert!(crate::notes::set(&key.1, &key.0, "Call back Friday", ""));
        }
    });
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    screen_reader_on(cx);
    let t = theme(&nimbra, cx);
    let (fill, _) = crate::notes::colors(&t, None);
    let notes = |cx: &mut gpui::VisualTestContext| -> Vec<Vec<Hsla>> {
        let tree = A11yTree::of(cx);
        let rows = options(cx);
        rows.iter()
            .map(|row| {
                let note = tree
                    .descendants(row)
                    .into_iter()
                    .find(|n| n.label() == Some(&*t!("notes-edit")))
                    .expect("its note");
                grounds(cx, &note)
            })
            .collect()
    };
    // Solid on the tinted row, whatever is behind it; as ever on the plain one.
    let wanted = [vec![over(fill, t.surface)], vec![fill]];
    assert_eq!(notes(cx), wanted);
    nimbra.update(cx, |n, _| n.picked.extend([0, 1]));
    redraw(cx);
    assert_eq!(notes(cx), wanted, "picked");
}

/// The widths and colours of the borders painted exactly where `row` is, each once.
fn edges(cx: &mut gpui::VisualTestContext, row: &A11yNode) -> Vec<(f32, Hsla)> {
    let at = row.bounds().expect("the row's place");
    let scale = cx.update(|window, _| window.scale_factor());
    let mut edges: Vec<(f32, Hsla)> = cx
        .update(|window, _| window.painted_quads())
        .iter()
        .filter(|quad| is_at(quad.bounds, at))
        .map(|quad| (quad.border_widths.top.as_f32() / scale, quad.border_color))
        .filter(|(width, _)| *width > 0.)
        .collect();
    edges.dedup();
    edges
}

#[test]
fn the_open_row_has_an_edge_while_a_color_rule_is_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    let open = |i: usize, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, _| {
            n.selected = i;
            n.reader_idle = false;
        });
        redraw(cx);
        let rows = options(cx);
        assert_eq!(rows[i].selected(), Some(true));
        let edges: Vec<_> = rows.iter().map(|row| edges(cx, row)).collect();
        let places: Vec<_> = rows.iter().map(|row| row.bounds()).collect();
        (edges, places)
    };
    let plain = theme(&nimbra, cx);
    let red = plain.tinted(Tint::Red).unwrap();
    let none = vec![vec![], vec![]];
    let edge = |t: &Theme| vec![(1., t.row_edge())];

    let (without, places) = open(1, cx);
    assert_eq!(without, none, "no rules");

    color_rules_kept::change(|rules| {
        rules.add(Tint::Red, from(DANA));
        true
    });
    // On the tinted row and on the plain one, and nothing moves.
    assert_eq!(open(0, cx), (vec![edge(&red), vec![]], places.clone()));
    assert_eq!(open(1, cx), (vec![vec![], edge(&plain)], places.clone()));

    // Where the keys are, their own thicker edge too, over it.
    nimbra.update_in(cx, |n, window, cx| {
        n.pane = Pane::List;
        n.list_cursor = true;
        window.focus(&n.focus, cx);
    });
    crate::ui::set_keyboard_focus(true);
    let (keyed, _) = open(1, cx);
    crate::ui::set_keyboard_focus(false);
    assert_eq!(keyed[1], [edge(&plain)[0], (2., plain.focus)]);

    // A Windows contrast theme draws no tints, so nothing passes for one.
    crate::integration::set_display_options_for_tests(crate::integration::DisplayOptions {
        increase_contrast: true,
        forced_colors: Some(crate::integration::ForcedColors {
            window: 0xfffaef,
            text: 0x3d3d3d,
            button: 0xfffaef,
            highlight: 0x903909,
            highlight_text: 0xfff5e3,
            link: 0x1c5e75,
            disabled: 0x676767,
        }),
        ..Default::default()
    });
    let forced = [open(0, cx).0, open(1, cx).0];
    crate::integration::set_display_options_for_tests(Default::default());
    assert_eq!(forced, [none.clone(), none.clone()], "contrast theme");

    color_rules_kept::change(|rules| {
        let id = rules.rules[0].id.clone();
        rules.set_on(&id, false)
    });
    assert_eq!(open(1, cx), (none, places), "switched off");
}

#[test]
fn with_increased_contrast_open_and_picked_rows_have_the_same_full_edge() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from(DANA))]);
    screen_reader_on(cx);
    crate::integration::set_display_options_for_tests(crate::integration::DisplayOptions {
        increase_contrast: true,
        ..Default::default()
    });
    nimbra.update(cx, |n, cx| n.display_options_changed(cx));
    // Dana's tinted row, then the plain one: open, then picked.
    let mut drawn = Vec::new();
    for i in [0, 1] {
        nimbra.update(cx, |n, _| {
            n.selected = i;
            n.reader_idle = false;
        });
        redraw(cx);
        let row = &options(cx)[i];
        drawn.push(edges(cx, row));
    }
    nimbra.update(cx, |n, _| {
        n.reader_idle = true;
        n.picked.extend([0, 1]);
    });
    redraw(cx);
    let picked: Vec<_> = options(cx).iter().map(|row| edges(cx, row)).collect();
    // No rules: a picked row's edge as it always was.
    color_rules_kept::set_for_tests(ColorRules::default());
    redraw(cx);
    let row = options(cx).remove(1);
    let without = edges(cx, &row);
    let plain = theme(&nimbra, cx);
    let red = plain.tinted(Tint::Red).unwrap();
    crate::integration::set_display_options_for_tests(Default::default());

    assert!(plain.heightened);
    let full = vec![vec![(1., red.row_edge())], vec![(1., plain.row_edge())]];
    assert_eq!(full[0][0].1.a, 1.);
    assert_eq!(drawn, full, "open");
    assert_eq!(picked, full, "picked");
    assert_eq!(without, [(1., plain.violet.opacity(0.5))], "no rules");
}

// "Color mail like this…" (`color_rule_sheet.rs`).

fn about_domain(domain: &str) -> When {
    When::All(vec![Condition::Domain {
        is: true,
        domain: domain.into(),
    }])
}

fn about_subject(text: &str) -> When {
    When::All(vec![Condition::Subject {
        has: true,
        text: text.into(),
    }])
}

/// The rules as they are now, the first on top: colour, whether it is on, what it matches.
fn kept() -> Vec<(Tint, bool, When)> {
    color_rules_kept::read(|kept| {
        let rules = kept.rules.iter();
        rules.map(|r| (r.tint, r.on, r.when.clone())).collect()
    })
    .expect("the rules are read")
}

/// Right-clicks row `i` at `at` (design points). Whether its menu offers a colour, right
/// after Labels.
fn row_menu(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    i: usize,
    at: (f32, f32),
) -> bool {
    let at = gpui::point(crate::ui::to_screen(at.0), crate::ui::to_screen(at.1));
    nimbra.update_in(cx, |n, window, cx| n.open_row_menu(i, at, window, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let place = |action| n.row_actions.iter().position(|a| *a == action);
        let color = place(menus::RowAction::Color);
        if let (Some(color), Some(label)) = (color, place(menus::RowAction::Label)) {
            assert_eq!(color, label + 1);
        }
        color.is_some()
    })
}

fn color_row_at(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    i: usize,
    at: (f32, f32),
) {
    assert!(row_menu(nimbra, cx, i, at), "the menu offers it");
    nimbra.update(cx, |n, cx| {
        let color = |a: &menus::RowAction| *a == menus::RowAction::Color;
        let index = n.row_actions.iter().position(color).unwrap();
        n.menu_choice(Menu::Row(i), index, cx);
    });
    redraw(cx);
}

/// Color mail like this… from row `i`'s menu.
fn color_row(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, i: usize) {
    color_row_at(nimbra, cx, i, (300., 200.));
    assert!(sheet_open(nimbra, cx));
}

fn sheet_open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
    nimbra.read_with(cx, |n, _| n.rule_sheet_here())
}

/// The names of the radio buttons in the group called `group`, and the one that is on.
fn radios(cx: &mut gpui::VisualTestContext, group: &str) -> (Vec<String>, String) {
    let tree = A11yTree::of(cx);
    let group = tree.expect("RadioGroup", group);
    let radios: Vec<_> = tree
        .descendants(&group)
        .into_iter()
        .filter(|n| n.role() == "RadioButton")
        .collect();
    let name = |n: &A11yNode| n.label().expect("a name").to_string();
    let on: Vec<_> = radios
        .iter()
        .filter(|n| n.toggled() == Some("True"))
        .map(name)
        .collect();
    assert_eq!(on.len(), 1, "one is on: {}", tree.dump());
    (radios.iter().map(name).collect(), on[0].clone())
}

fn choices(cx: &mut gpui::VisualTestContext) -> (Vec<String>, String) {
    radios(cx, &t!("color-rules-which-a11y"))
}

fn color_on(cx: &mut gpui::VisualTestContext) -> String {
    radios(cx, &t!("color-rules-color")).1
}

/// Presses the control of the sheet with this role and name, as a screen reader does.
fn press_on(cx: &mut gpui::VisualTestContext, role: &str, name: &str) {
    let node = A11yTree::of(cx).expect(role, name);
    super::a11y_tests::press(cx, &node);
    cx.run_until_parked();
    redraw(cx);
}

fn focused(cx: &mut gpui::VisualTestContext) -> (String, String) {
    redraw(cx);
    let node = A11yTree::of(cx).focused().expect("a node with the focus");
    (
        node.role().to_string(),
        node.label().unwrap_or_default().to_string(),
    )
}

/// Whether the command palette has the command for the conversation aimed at.
fn palette_offers(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Commands, cx);
        let offers = n
            .palette_rows
            .iter()
            .any(|row| row.run == palette::PaletteRun::Command("color-mail"));
        n.close_palette(cx);
        offers
    })
}

const FROM_DANA: &str = "From dana@tinted.example.com";
const FROM_DOMAIN: &str = "From anyone at tinted.example.com";
const WITH_SUBJECT: &str = "With this subject…";

#[test]
fn the_row_menu_offers_it_for_one_conversation_only() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    nimbra.update(cx, |n, cx| {
        n.open(0);
        n.open_selected(cx);
    });
    assert!(row_menu(&nimbra, cx, 0, (300., 200.)));
    assert!(palette_offers(&nimbra, cx));
    // One picked: that one.
    nimbra.update(cx, |n, _| {
        n.picked.insert(1);
    });
    assert_eq!(nimbra.read_with(cx, |n, _| n.one_target()), Some(1));
    assert!(palette_offers(&nimbra, cx));
    nimbra.update(cx, |n, _| {
        n.picked.insert(0);
    });
    assert!(!row_menu(&nimbra, cx, 0, (300., 200.)), "two picked");
    assert!(!palette_offers(&nimbra, cx), "two picked");
}

#[test]
fn it_starts_on_the_domain_and_on_the_address_at_a_public_host() {
    let fake = danas();
    fake.add(thread_from("t3", "sam@gmail.com", &["INBOX"], 3_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    // The first colour no rule has, on or off.
    let _rules = Rules::new(&[
        (Tint::Red, from("a@tinted.example.com")),
        (Tint::Yellow, from("b@tinted.example.com")),
    ]);
    screen_reader_on(cx);
    color_row(&nimbra, cx, 0);
    assert_eq!(
        choices(cx),
        (
            [FROM_DANA, FROM_DOMAIN, WITH_SUBJECT]
                .map(str::to_string)
                .to_vec(),
            FROM_DOMAIN.to_string()
        )
    );
    assert_eq!(color_on(cx), "orange");
    let (colors, _) = radios(cx, &t!("color-rules-color"));
    assert_eq!(colors, Tint::ALL.map(|tint| tint_name(tint).to_string()));
    nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
    // Every colour taken: red again.
    color_rules_kept::change(|rules| {
        for tint in Tint::ALL {
            rules.add(tint, from(&format!("{}@tinted.example.com", tint.name())));
        }
        true
    });
    color_row(&nimbra, cx, 2);
    assert_eq!(choices(cx).1, "From sam@gmail.com");
    assert_eq!(color_on(cx), "red");
}

#[test]
fn with_only_my_own_mail_it_offers_just_the_subject() {
    let fake = danas();
    fake.add(thread_from("t3", "me@example.com", &["INBOX"], 3_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    let subject = (vec![WITH_SUBJECT.to_string()], WITH_SUBJECT.to_string());
    color_row(&nimbra, cx, 2);
    assert_eq!(choices(cx), subject);
    // Straight in its words, all there is to change.
    let field = ("TextInput".to_string(), "Words in the subject".to_string());
    assert_eq!(focused(cx), field);
    nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
    // A forged sender is no one to go by either.
    nimbra.update(cx, |n, _| {
        let row = &mut n.mails[0].row;
        row.authenticity = mail::Authenticity::Fail;
        row.header.authenticity = mail::Authenticity::Fail;
    });
    color_row(&nimbra, cx, 0);
    assert_eq!(choices(cx), subject);
    nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
    // Nor a subject: nothing to go by at all.
    nimbra.update(cx, |n, cx| {
        n.open(0);
        n.open_selected(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, _| {
        let row = &mut n.mails[0].row;
        row.authenticity = mail::Authenticity::Fail;
        row.header.authenticity = mail::Authenticity::Fail;
        row.subject = "Re: ".into();
    });
    assert!(!row_menu(&nimbra, cx, 0, (300., 200.)));
    assert!(!palette_offers(&nimbra, cx));
}

#[test]
fn the_subject_choice_drops_reply_marks() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, _| {
        n.mails[0].row.subject = "Re: Fwd: Invoice".into()
    });
    color_row(&nimbra, cx, 0);
    let field = |cx: &mut gpui::VisualTestContext| {
        A11yTree::of(cx).find("TextInput", &t!("color-rules-subject"))
    };
    assert!(field(cx).is_none(), "only with the subject chosen");
    press_on(cx, "RadioButton", WITH_SUBJECT);
    assert_eq!(field(cx).expect("the field").value(), Some("Invoice"));
    assert_eq!(focused(cx).0, "TextInput");
    // Without a word there is no rule to add.
    cx.simulate_keystrokes("backspace ".repeat(7).trim_end());
    redraw(cx);
    let add = A11yTree::of(cx).expect("Button", "Add rule");
    assert!(add.disabled());
    cx.simulate_keystrokes("enter");
    assert!(sheet_open(&nimbra, cx) && kept().is_empty());
    cx.simulate_input("invoice");
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(kept(), [(Tint::Red, true, about_subject("invoice"))]);
}

#[test]
fn add_rule_tints_the_row_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from("a@tinted.example.com"))]);
    screen_reader_on(cx);
    assert_eq!(said(cx), [None, None]);
    color_row(&nimbra, cx, 0);
    press_on(cx, "RadioButton", "teal");
    assert_eq!(color_on(cx), "teal");
    assert_eq!(kept().len(), 1, "nothing is kept until it is added");
    press_on(cx, "Button", "Add rule");
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(said(cx), [Some(Tint::Teal), None]);
    // On top of the others.
    assert_eq!(
        kept(),
        [
            (Tint::Teal, true, about_domain("tinted.example.com")),
            (Tint::Red, true, from("a@tinted.example.com")),
        ]
    );
}

#[test]
fn the_same_match_updates_that_rule_turns_it_on_and_moves_it_up() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let other = from("a@tinted.example.com");
    let domain = about_domain("tinted.example.com");
    let _rules = Rules::new(&[(Tint::Red, other.clone()), (Tint::Green, domain.clone())]);
    color_rules_kept::change(|rules| {
        let id = rules.rules[1].id.clone();
        rules.set_on(&id, false)
    });
    screen_reader_on(cx);
    color_row(&nimbra, cx, 0);
    let note = |cx: &mut gpui::VisualTestContext| {
        A11yTree::of(cx)
            .find("Status", &t!("color-rules-update-note"))
            .is_some()
    };
    assert!(note(cx));
    assert_eq!(color_on(cx), "green", "the rule's own color");
    // Another match has no rule: a new one, in a color of its own.
    press_on(cx, "RadioButton", FROM_DANA);
    A11yTree::of(cx).expect("Button", "Add rule");
    assert!(!note(cx));
    assert_eq!(color_on(cx), "orange");
    press_on(cx, "RadioButton", FROM_DOMAIN);
    press_on(cx, "RadioButton", "blue");
    press_on(cx, "Button", "Update rule");
    assert_eq!(
        kept(),
        [(Tint::Blue, true, domain), (Tint::Red, true, other)]
    );
    assert_eq!(said(cx), [Some(Tint::Blue), None]);
}

#[test]
fn mail_arriving_while_it_is_open_does_not_change_who_it_is_about() {
    let fake = danas();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    color_row(&nimbra, cx, 0);
    let before = choices(cx);
    // One above it, and an answer in it from someone else.
    fake.add(thread_from("t0", "eve@example.com", &["INBOX"], 0));
    nimbra.update(cx, |n, cx| n.reload(cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, _| {
        let at = |n: &Nimbra, id: &str| n.mails.iter().position(|m| m.id.as_deref() == Some(id));
        assert!(at(n, "t0") < at(n, "t1"), "it moved down");
        let row = at(n, "t1").unwrap();
        n.mails[row].row.sender_address = "eve@example.com".into();
        n.mails[row].row.cast.senders.clear();
    });
    redraw(cx);
    assert_eq!(choices(cx), before);
    // The conversation gone altogether: still about it.
    nimbra.update(cx, |n, cx| n.go_to(View::Sent, cx));
    redraw(cx);
    assert_eq!(choices(cx), before);
    press_on(cx, "Button", "Add rule");
    let domain = about_domain("tinted.example.com");
    assert_eq!(kept(), [(Tint::Red, true, domain)]);
}

#[test]
fn before_the_rules_are_read_it_is_not_offered() {
    use super::color_rule_sheet::Start;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    nimbra.update(cx, |n, cx| {
        n.open(0);
        n.open_selected(cx);
    });
    color_rules_kept::unread_for_tests();
    assert!(!row_menu(&nimbra, cx, 0, (300., 200.)));
    assert!(!palette_offers(&nimbra, cx));
    for start in [Start::Row(0), Start::New, Start::Edit("any".into())] {
        let opened = nimbra.update(cx, |n, cx| n.open_rule_sheet(start, false, cx));
        assert!(opened.is_none() && !sheet_open(&nimbra, cx));
    }
    color_rules_kept::set_for_tests(ColorRules::default());
    assert!(row_menu(&nimbra, cx, 0, (300., 200.)));
    assert!(palette_offers(&nimbra, cx));
}

#[test]
fn it_works_by_keyboard_and_screen_reader_and_escape_closes_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    cx.simulate_keystrokes("down");
    let row = focused(cx);
    assert_eq!(row.0, "ListBoxOption");
    let open = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            n.open_palette(palette::PaletteMode::Commands, cx)
        });
        redraw(cx);
        cx.simulate_input("color mail like");
        cx.simulate_keystrokes("enter");
        redraw(cx);
        assert!(sheet_open(&nimbra, cx));
        A11yTree::of(cx).expect("Dialog", "Color mail");
    };
    let radio = |name: &str| ("RadioButton".to_string(), name.to_string());
    let button = |name: &str| ("Button".to_string(), name.to_string());
    open(cx);
    // The keys are on what is chosen, and the arrows choose. Past an end nothing moves.
    assert_eq!(focused(cx), radio(FROM_DOMAIN));
    cx.simulate_keystrokes("left left");
    assert_eq!(focused(cx), radio(FROM_DANA));
    cx.simulate_keystrokes("right right");
    assert_eq!(focused(cx), radio(WITH_SUBJECT));
    // Tab goes through all of it and round, and back.
    let mut stops = Vec::new();
    for _ in 0..6 {
        cx.simulate_keystrokes("tab");
        stops.push(focused(cx));
    }
    let field = ("TextInput".to_string(), "Words in the subject".to_string());
    let round = [
        field,
        radio("red"),
        button("More options…"),
        button("Add rule"),
        button("Close"),
        radio(WITH_SUBJECT),
    ];
    assert_eq!(stops, round);
    cx.simulate_keystrokes("shift-tab shift-tab");
    assert_eq!(focused(cx), button("Add rule"));

    // The X: nothing kept, the keys back on the row.
    press_on(cx, "Button", "Close");
    redraw(cx);
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(focused(cx), row);
    assert_eq!(kept(), []);
    open(cx);

    // Escape, and a click outside: nothing kept, the keys back on the row.
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(focused(cx), row);
    open(cx);
    cx.simulate_click(gpui::point(px(4.), px(4.)), gpui::Modifiers::none());
    redraw(cx);
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(focused(cx), row);
    assert_eq!(kept(), []);

    // More options… goes on with what was chosen, and the keys stay in the sheet.
    open(cx);
    cx.simulate_keystrokes("left tab right");
    press_on(cx, "Button", "More options…");
    let field = ("TextInput".to_string(), "Sender".to_string());
    assert_eq!(focused(cx), field);
    assert_eq!(color_on(cx), "orange");
    assert!(A11yTree::of(cx).find("Button", "More options…").is_none());
    cx.simulate_keystrokes("escape");

    // Return on a color adds the rule in it.
    open(cx);
    cx.simulate_keystrokes("left tab right right right left");
    assert_eq!(focused(cx), radio("yellow"));
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(kept(), [(Tint::Yellow, true, from(DANA))]);
    assert_eq!(focused(cx).0, "ListBoxOption");
}

#[test]
fn it_stays_in_the_window_at_its_edge_and_at_200_percent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    // The subject has a rule, so the note takes its room too.
    let _rules = Rules::new(&[(Tint::Green, about_subject("Invoice"))]);
    nimbra.update(cx, |n, _| n.mails[0].row.subject = "Re: Invoice".into());
    screen_reader_on(cx);
    // Its size in screen points: at 200%, much less than the sheet needs.
    for (zoom, w, h) in [(1., 1200., 720.), (2., 900., 480.), (2., 500., 300.)] {
        crate::ui::set_zoom(zoom);
        cx.simulate_resize(gpui::size(px(w), px(h)));
        redraw(cx);
        let corner = (w / zoom - 2., h / zoom - 2.);
        for from_menu in [true, false] {
            if from_menu {
                color_row_at(&nimbra, cx, 0, corner);
            } else {
                nimbra.update(cx, |n, cx| n.color_mail(0, None, cx));
                redraw(cx);
            }
            press_on(cx, "RadioButton", WITH_SUBJECT);
            let case = format!("{zoom} {w} {h} {from_menu}");
            let sheet = cx.debug_bounds("rule-sheet").expect("the sheet");
            assert!(
                sheet.left() >= px(0.)
                    && sheet.top() >= px(0.)
                    && sheet.right() <= px(w)
                    && sheet.bottom() <= px(h),
                "{case}: {sheet:?}"
            );
            let scale = cx.update(|window, _| window.scale_factor());
            // Wherever Tab goes is in view, whole.
            for _ in 0..6 {
                cx.simulate_keystrokes("tab");
                redraw(cx);
                // It scrolls there for the next frame.
                redraw(cx);
                let node = A11yTree::of(cx).focused().expect("a focus");
                let [x0, y0, x1, y1] = node.bounds().expect("its place");
                let edge = |p: gpui::Pixels, by: f32| f64::from((f32::from(p) + by) * scale);
                assert!(
                    x0 >= edge(sheet.left(), -1.)
                        && y0 >= edge(sheet.top(), -1.)
                        && x1 <= edge(sheet.right(), 1.)
                        && y1 <= edge(sheet.bottom(), 1.),
                    "{case}: {:?} at {:?} in {sheet:?}",
                    node.label(),
                    node.bounds()
                );
            }
            nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
            redraw(cx);
        }
    }
    crate::ui::set_zoom(1.);
}

// The full form: "More options…", and a rule new or edited in Settings.

/// Opens the full form as Settings does, in this window.
fn open_editor(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    start: super::color_rule_sheet::Start,
) {
    nimbra.update(cx, |n, cx| {
        n.pending_focus = n.open_rule_sheet(start, false, cx);
        assert!(n.pending_focus.is_some(), "it opens");
    });
    redraw(cx);
}

/// Opens the kept rule at `place` (0 on top).
fn edit(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, place: usize) {
    let id = color_rules_kept::read(|kept| kept.rules[place].id.clone()).unwrap();
    open_editor(nimbra, cx, super::color_rule_sheet::Start::Edit(id));
}

const FIELD: &str = "What to check";
const MATCH: &str = "How it has to match";
const FORM: &str = "Form";
const SEARCH: &str = "Search syntax";
const SAVE: &str = "Save rule";

/// The controls of the form's condition `n` (from 1).
fn condition(cx: &mut gpui::VisualTestContext, n: usize) -> Vec<A11yNode> {
    let tree = A11yTree::of(cx);
    let group = tree.expect("Group", &format!("Condition {n}"));
    tree.descendants(&group)
}

fn part(cx: &mut gpui::VisualTestContext, n: usize, role: &str, name: &str) -> A11yNode {
    condition(cx, n)
        .into_iter()
        .find(|node| node.role() == role && node.label() == Some(name))
        .unwrap_or_else(|| panic!("no {role} {name} in condition {n}"))
}

/// Each condition as it reads: its field, how it matches and its value.
fn conditions(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let tree = A11yTree::of(cx);
    let groups = tree.with_role("Group").into_iter();
    groups
        .filter(|g| g.label().is_some_and(|l| l.starts_with("Condition ")))
        .map(|group| {
            tree.descendants(&group)
                .iter()
                .filter(|n| matches!(n.role(), "ComboBox" | "TextInput"))
                .map(|n| n.value().unwrap_or_default().to_string())
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .collect()
}

/// Picks `option` in the list that condition `n`'s control `name` opens.
fn pick(cx: &mut gpui::VisualTestContext, n: usize, name: &str, option: &str) {
    let combo = part(cx, n, "ComboBox", name);
    super::a11y_tests::press(cx, &combo);
    redraw(cx);
    let tree = A11yTree::of(cx);
    let list = tree.expect("ListBox", name);
    let option = tree
        .descendants(&list)
        .into_iter()
        .find(|n| n.label() == Some(option))
        .expect("the option");
    super::a11y_tests::press(cx, &option);
    redraw(cx);
}

/// Types `text` in place of what the field has.
fn type_in(cx: &mut gpui::VisualTestContext, field: &A11yNode, text: &str) {
    super::a11y_tests::a11y_action(cx, field, gpui::AccessibleAction::Focus);
    cx.simulate_keystrokes("ctrl-a backspace");
    cx.simulate_input(text);
    redraw(cx);
}

fn type_value(cx: &mut gpui::VisualTestContext, n: usize, name: &str, text: &str) {
    let field = part(cx, n, "TextInput", name);
    type_in(cx, &field, text);
}

/// Return, down and up: GPUI clicks what has the focus as it comes up.
fn press_return(cx: &mut gpui::VisualTestContext) {
    cx.simulate_keystrokes("enter");
    redraw(cx);
    let keystroke = gpui::Keystroke::parse("enter").unwrap();
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    redraw(cx);
}

fn search_field(cx: &mut gpui::VisualTestContext) -> A11yNode {
    let tree = A11yTree::of(cx);
    // While it offers what to type.
    let offering = tree.find("EditableComboBox", SEARCH);
    offering.unwrap_or_else(|| tree.expect("TextInput", SEARCH))
}

/// What is offered under the search text, and the one the arrows are on.
fn offered(cx: &mut gpui::VisualTestContext) -> (Vec<String>, Option<String>) {
    // Where the field is, is known once it was drawn.
    redraw(cx);
    redraw(cx);
    let tree = A11yTree::of(cx);
    let Some(list) = tree.find("ListBox", "Same syntax as search") else {
        return (Vec::new(), None);
    };
    let tips = tree.descendants(&list);
    let tips = tips.iter().filter(|n| n.role() == "ListBoxOption");
    let name = |n: &A11yNode| n.label().unwrap_or_default().to_string();
    let on = tips.clone().find(|n| n.selected() == Some(true)).map(name);
    (tips.map(name).collect(), on)
}

/// "Add condition" lines up with the condition above it, on both sides and on one line, however
/// long a language's words are and with the fields on one line or two.
#[test]
fn the_button_for_one_more_condition_is_as_wide_as_the_conditions() {
    use crate::i18n::Language;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, from("dana@example.com"))]);
    screen_reader_on(cx);
    for (language, w) in [
        (Language::English, 1200.),
        (Language::German, 1200.),
        (Language::Hungarian, 1200.),
        (Language::Greek, 1200.),
        (Language::French, 440.),
        (Language::Japanese, 1200.),
    ] {
        crate::i18n::set(language);
        cx.simulate_resize(gpui::size(px(w), px(720.)));
        redraw(cx);
        edit(&nimbra, cx, 0);
        let tree = A11yTree::of(cx);
        let [left, top, right, bottom] = tree
            .expect("Button", &t!("color-rules-add-condition"))
            .bounds()
            .expect("its place");
        let group = tree.expect("Group", &t!("color-rules-condition-a11y", n = 1));
        let fields: Vec<[f64; 4]> = tree
            .descendants(&group)
            .iter()
            .filter(|n| n.role() == "ComboBox")
            .map(|n| n.bounds().expect("its place"))
            .collect();
        let remove = tree
            .expect("Button", &t!("color-rules-remove", n = 1))
            .bounds()
            .expect("its place");
        let scale = cx.update(|window, _| f64::from(window.scale_factor()));
        let case = format!("{language:?} {left} {right} {fields:?} {remove:?}");
        assert!((left - fields[0][0]).abs() <= 1., "{case}");
        assert!((right - remove[2]).abs() <= 1., "{case}");
        assert!(bottom - top < 40. * scale, "{case}");
        nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
        redraw(cx);
    }
    crate::i18n::set(Language::English);
}

#[test]
fn the_search_text_offers_what_to_type() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    open_editor(&nimbra, cx, super::color_rule_sheet::Start::New);
    // Blank, it offers them all, the keys in the field.
    press_on(cx, "RadioButton", SEARCH);
    assert_eq!(focused(cx), ("EditableComboBox".into(), SEARCH.into()));
    let (all, on) = offered(cx);
    assert!(all.contains(&"is:unread".into()) && all.contains(&"from:".into()));
    assert!(
        !all.contains(&"has:note".into()),
        "a rule can't match notes"
    );
    assert_eq!(on, None);
    // Fewer as it is typed; the arrows go to one and Return puts it in the text.
    cx.simulate_input("is:u");
    assert_eq!(offered(cx), (vec!["is:unread".into()], None));
    cx.simulate_keystrokes("down");
    assert_eq!(offered(cx).1.as_deref(), Some("is:unread"));
    cx.simulate_keystrokes("enter");
    redraw(cx);
    assert_eq!(search_field(cx).value(), Some("is:unread "));
    assert_eq!(offered(cx), (all.clone(), None), "and one more");
    assert!(can_save(cx), "the sheet is still open");
    // A click does the same, and the keys stay in the field.
    cx.simulate_input("sub");
    offered(cx);
    press_on(cx, "ListBoxOption", "subject:");
    assert_eq!(search_field(cx).value(), Some("is:unread subject:"));
    assert_eq!(focused(cx).1, SEARCH);
    // Past a finished word ↓ asks for the next. Escape closes the list, then the sheet.
    cx.simulate_input("tax");
    assert!(offered(cx).0.is_empty());
    cx.simulate_keystrokes("down");
    assert_eq!(offered(cx), (all, None));
    cx.simulate_keystrokes("escape");
    assert!(offered(cx).0.is_empty());
    assert!(can_save(cx));
    // So does a click beside it, in the sheet or out of it, and one in the field opens it.
    let sheet = cx.debug_bounds("rule-sheet").expect("the sheet");
    let field = search_field(cx).bounds().unwrap();
    let scale = cx.update(|window, _| f64::from(window.scale_factor()));
    let middle = |a: f64, b: f64| px(((a + b) / 2. / scale) as f32);
    let field = gpui::point(middle(field[0], field[2]), middle(field[1], field[3]));
    let in_sheet = sheet.origin + gpui::point(px(6.), px(6.));
    for beside in [in_sheet, gpui::point(px(3.), px(3.))] {
        cx.simulate_click(field, gpui::Modifiers::none());
        assert!(!offered(cx).0.is_empty());
        cx.simulate_click(beside, gpui::Modifiers::none());
        assert!(offered(cx).0.is_empty(), "{beside:?}");
        assert!(can_save(cx), "the sheet stays");
    }
    cx.simulate_click(field, gpui::Modifiers::none());
    cx.simulate_keystrokes("end");
    // On none of them, Return saves.
    cx.simulate_input(" a");
    assert!(!offered(cx).0.is_empty());
    cx.simulate_keystrokes("enter");
    redraw(cx);
    let saved = When::Search("is:unread subject:tax a".into());
    assert_eq!(kept()[0].2, saved);
}

fn can_save(cx: &mut gpui::VisualTestContext) -> bool {
    !A11yTree::of(cx).expect("Button", SAVE).disabled()
}

/// What the sheet says besides its controls.
fn notes(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let tree = A11yTree::of(cx);
    // Whatever its title: it is the only one.
    let sheet = tree.with_role("Dialog").swap_remove(0);
    tree.descendants(&sheet)
        .iter()
        .filter(|n| n.role() == "Status")
        .map(|n| n.label().unwrap_or_default().to_string())
        .collect()
}

const LOOSER: &str =
    "Search text matches parts of names and addresses, so it can color more mail than the form.";
const NEVER: &str =
    "Part of this can't be checked from the list, so this rule won't color anything.";
const LATER: &str = "Some rows get their color only once their messages are loaded.";
const PARTIAL: &str =
    "Plain words are looked for in people, subjects and previews, not in the whole message.";
const NONE: &str = "Nothing in this list matches yet.";
const NOT_AN_ADDRESS: &str =
    "Enter a whole address, like name@example.com. For everyone at a domain, choose Sender domain.";

#[test]
fn more_options_keeps_what_was_chosen() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, _| n.mails[0].row.subject = "Re: Invoice".into());
    for (choice, reads) in [
        (FROM_DANA, format!("Sender | is | {DANA}")),
        (
            FROM_DOMAIN,
            "Sender domain | is | tinted.example.com".to_string(),
        ),
        (WITH_SUBJECT, "Subject | contains | Invoice".to_string()),
    ] {
        color_row(&nimbra, cx, 0);
        press_on(cx, "RadioButton", choice);
        press_on(cx, "RadioButton", "teal");
        press_on(cx, "Button", "More options…");
        assert_eq!(conditions(cx), [reads]);
        assert_eq!(color_on(cx), "teal");
        assert_eq!(focused(cx).0, "TextInput", "the keys are on its value");
        nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
        redraw(cx);
    }
    // The color a rule for the same mail has is kept too, once there is more to match.
    color_rules_kept::change(|rules| {
        rules.add(Tint::Pink, about_domain("tinted.example.com"));
        true
    });
    color_row(&nimbra, cx, 0);
    press_on(cx, "Button", "More options…");
    press_on(cx, "Button", "Add condition");
    type_value(cx, 2, "Subject", "invoice");
    assert_eq!(color_on(cx), "pink");
    assert!(notes(cx).is_empty(), "another match: a rule of its own");
    press_on(cx, "Button", SAVE);
    assert!(!sheet_open(&nimbra, cx));
    let both = When::All(vec![
        Condition::Domain {
            is: true,
            domain: "tinted.example.com".into(),
        },
        Condition::Subject {
            has: true,
            text: "invoice".into(),
        },
    ]);
    let domain = about_domain("tinted.example.com");
    assert_eq!(
        kept(),
        [(Tint::Pink, true, both), (Tint::Pink, true, domain)]
    );
}

#[test]
fn conditions_are_added_and_removed_and_a_blank_one_cannot_be_saved() {
    use super::color_rule_sheet::Start;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, _| {
        n.labels = vec![
            mail::Label::new("Label_1", "Bills"),
            mail::Label::new("Label_2", "Trips"),
        ];
    });
    open_editor(&nimbra, cx, Start::New);
    assert_eq!(conditions(cx), ["Sender domain | is | "]);
    assert!(!can_save(cx), "blank");
    cx.simulate_keystrokes("enter");
    assert!(sheet_open(&nimbra, cx) && kept().is_empty());

    // The fields in order, and what each can be asked.
    let combo = part(cx, 1, "ComboBox", FIELD);
    super::a11y_tests::press(cx, &combo);
    redraw(cx);
    let tree = A11yTree::of(cx);
    let fields: Vec<_> = tree
        .descendants(&tree.expect("ListBox", FIELD))
        .iter()
        .filter(|n| n.role() == "ListBoxOption")
        .map(|n| n.label().unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        fields,
        [
            "Sender domain",
            "Sender",
            "Subject",
            "Label",
            "Attachment",
            "Status"
        ]
    );
    // Escape closes the list alone.
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert!(sheet_open(&nimbra, cx));
    assert!(A11yTree::of(cx).find("ListBox", FIELD).is_none());
    assert_eq!(focused(cx), ("ComboBox".into(), FIELD.into()));

    type_value(cx, 1, "Sender domain", "@Tinted.Example.com");
    assert!(can_save(cx));
    // What was typed stays as the field changes, and a domain is no address: said, not saved.
    pick(cx, 1, FIELD, "Sender");
    assert_eq!(conditions(cx), ["Sender | is | @Tinted.Example.com"]);
    type_value(cx, 1, "Sender", "tinted.example.com");
    assert!(notes(cx).contains(&NOT_AN_ADDRESS.to_string()));
    assert!(!can_save(cx));
    cx.simulate_keystrokes("enter");
    assert!(sheet_open(&nimbra, cx) && kept().is_empty());
    pick(cx, 1, FIELD, "Sender domain");
    assert_eq!(conditions(cx), ["Sender domain | is | tinted.example.com"]);
    assert!(!notes(cx).contains(&NOT_AN_ADDRESS.to_string()));
    type_value(cx, 1, "Sender domain", "tinted.example.com, example.com");
    assert!(notes(cx).contains(&"Enter one domain, like example.com.".to_string()));
    assert!(!can_save(cx));
    type_value(cx, 1, "Sender domain", "Tinted.Example.com");

    press_on(cx, "Button", "Add condition");
    assert!(!can_save(cx), "the second is blank");
    pick(cx, 2, FIELD, "Label");
    assert!(!can_save(cx), "no label chosen");
    pick(cx, 2, "Label", "Trips");
    pick(cx, 2, MATCH, "is not");
    press_on(cx, "Button", "Add condition");
    pick(cx, 3, FIELD, "Attachment");
    pick(cx, 3, MATCH, "has none");
    press_on(cx, "Button", "Add condition");
    type_value(cx, 4, "Subject", " Digest ");
    pick(cx, 4, MATCH, "does not contain");
    press_on(cx, "Button", "Add condition");
    assert!(!can_save(cx));
    press_on(cx, "Button", "Remove condition 5");
    assert_eq!(
        conditions(cx),
        [
            "Sender domain | is | Tinted.Example.com",
            "Label | is not | Trips",
            "Attachment | has none",
            "Subject | does not contain |  Digest ",
        ]
    );
    press_on(cx, "Button", "Remove condition 3");
    assert_eq!(focused(cx), ("ComboBox".into(), FIELD.into()));
    press_on(cx, "Button", SAVE);
    let when = When::All(vec![
        Condition::Domain {
            is: true,
            domain: "tinted.example.com".into(),
        },
        Condition::Label {
            is: false,
            name: "Trips".into(),
        },
        Condition::Subject {
            has: false,
            text: "Digest".into(),
        },
    ]);
    assert_eq!(kept(), [(Tint::Red, true, when)]);

    // With none left there is nothing to save. A label that is gone still shows.
    nimbra.update(cx, |n, _| n.labels.truncate(1));
    edit(&nimbra, cx, 0);
    assert_eq!(conditions(cx)[1], "Label | is not | Trips");
    assert!(can_save(cx));
    for _ in 0..3 {
        press_on(cx, "Button", "Remove condition 1");
    }
    assert!(conditions(cx).is_empty() && !can_save(cx));
    assert_eq!(focused(cx), ("Button".into(), "Add condition".into()));
}

#[test]
fn search_text_that_does_not_read_cannot_be_saved() {
    use super::color_rule_sheet::Start;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    open_editor(&nimbra, cx, Start::New);
    press_on(cx, "RadioButton", SEARCH);
    let unread = "This can't be read as a search, so it can't be saved.".to_string();
    assert!(!can_save(cx) && !notes(cx).contains(&unread), "blank");
    let long = "a".repeat(5_000);
    for text in ["OR", long.as_str()] {
        let field = search_field(cx);
        type_in(cx, &field, text);
        assert!(!can_save(cx));
        assert!(notes(cx).contains(&unread));
        cx.simulate_keystrokes("enter");
        assert!(sheet_open(&nimbra, cx) && kept().is_empty());
    }
    let field = search_field(cx);
    type_in(cx, &field, " from:dana is:unread ");
    assert!(can_save(cx) && !notes(cx).contains(&unread));
    cx.simulate_keystrokes("enter");
    assert!(!sheet_open(&nimbra, cx));
    let search = When::Search("from:dana is:unread".into());
    assert_eq!(kept(), [(Tint::Red, true, search)]);
}

#[test]
fn switching_to_search_and_back_restores_the_form() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(
        Tint::Teal,
        When::All(vec![
            Condition::Domain {
                is: true,
                domain: "tinted.example.com".into(),
            },
            Condition::Subject {
                has: false,
                text: "weekly digest".into(),
            },
        ]),
    )]);
    screen_reader_on(cx);
    edit(&nimbra, cx, 0);
    press_on(cx, "Button", "Add condition");
    let form = conditions(cx);
    assert_eq!(form.len(), 3, "one of them blank");

    press_on(cx, "RadioButton", SEARCH);
    let written = "from:tinted.example.com -subject:\"weekly digest\"";
    assert_eq!(search_field(cx).value(), Some(written));
    assert!(notes(cx).contains(&LOOSER.to_string()));
    assert!(conditions(cx).is_empty());
    press_on(cx, "RadioButton", FORM);
    assert_eq!(conditions(cx), form);
    assert!(!notes(cx).contains(&LOOSER.to_string()));

    // Search text of one's own does not change the form, and is there again after.
    press_on(cx, "RadioButton", SEARCH);
    let field = search_field(cx);
    type_in(cx, &field, "from:tinted is:unread");
    press_on(cx, "RadioButton", FORM);
    assert_eq!(conditions(cx), form);
    press_on(cx, "RadioButton", SEARCH);
    assert_eq!(search_field(cx).value(), Some("from:tinted is:unread"));
    assert!(!notes(cx).contains(&LOOSER.to_string()), "their own");
    // Blanked, it is the form's again, as the form is now.
    let field = search_field(cx);
    type_in(cx, &field, "");
    press_on(cx, "RadioButton", FORM);
    type_value(cx, 3, "Subject", "plans");
    press_on(cx, "RadioButton", SEARCH);
    let written = format!("{written} subject:plans");
    assert!(notes(cx).contains(&LOOSER.to_string()));
    assert_eq!(search_field(cx).value(), Some(written.as_str()));
    press_on(cx, "Button", SAVE);
    assert_eq!(kept(), [(Tint::Teal, true, When::Search(written))]);

    // A search rule opens as one, with no form to be looser than.
    edit(&nimbra, cx, 0);
    assert_eq!(radios(cx, "How to choose the mail").1, SEARCH);
    assert!(!notes(cx).contains(&LOOSER.to_string()));
}

/// The search text, and whether it is said to be looser than the form.
fn searched(cx: &mut gpui::VisualTestContext) -> (String, bool) {
    let text = search_field(cx).value().unwrap_or_default().to_string();
    (text, notes(cx).contains(&LOOSER.to_string()))
}

#[test]
fn search_text_written_from_the_form_follows_it_until_it_is_blank() {
    use super::color_rule_sheet::Start;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    // Emptied by clearing its value, and by removing the condition.
    for remove in [false, true] {
        open_editor(&nimbra, cx, Start::New);
        type_value(cx, 1, "Sender domain", "example.com");
        press_on(cx, "RadioButton", SEARCH);
        assert_eq!(searched(cx), ("from:example.com".into(), true));
        press_on(cx, "RadioButton", FORM);
        if remove {
            press_on(cx, "Button", "Remove condition 1");
        } else {
            type_value(cx, 1, "Sender domain", "");
        }
        press_on(cx, "RadioButton", SEARCH);
        assert_eq!(searched(cx), (String::new(), false), "removed: {remove}");
        assert!(!can_save(cx));
        nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
        redraw(cx);
    }
}

#[test]
fn search_text_of_ones_own_is_never_written_over() {
    use super::color_rule_sheet::Start;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let own = "from:dana is:unread";
    let _rules = Rules::new(&[(Tint::Red, When::Search(own.into()))]);
    screen_reader_on(cx);
    // A saved search, whatever the form is given meanwhile.
    edit(&nimbra, cx, 0);
    assert_eq!(searched(cx), (own.into(), false));
    press_on(cx, "RadioButton", FORM);
    type_value(cx, 1, "Sender domain", "example.com");
    press_on(cx, "RadioButton", SEARCH);
    assert_eq!(searched(cx), (own.into(), false));
    nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
    redraw(cx);

    // Text the form wrote, changed by hand, with the form changed after.
    open_editor(&nimbra, cx, Start::New);
    type_value(cx, 1, "Sender domain", "example.com");
    press_on(cx, "RadioButton", SEARCH);
    let changed = "from:example.com is:unread";
    let field = search_field(cx);
    type_in(cx, &field, changed);
    assert_eq!(searched(cx), (changed.into(), false));
    press_on(cx, "RadioButton", FORM);
    type_value(cx, 1, "Sender domain", "example.org");
    press_on(cx, "RadioButton", SEARCH);
    assert_eq!(searched(cx), (changed.into(), false));
    // Blanked, it is written from the form again.
    let field = search_field(cx);
    type_in(cx, &field, " ");
    press_on(cx, "RadioButton", FORM);
    press_on(cx, "RadioButton", SEARCH);
    assert_eq!(searched(cx), ("from:example.org".into(), true));
}

#[test]
fn words_that_give_no_condition_say_why() {
    use super::color_rule_sheet::Start;
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    screen_reader_on(cx);
    open_editor(&nimbra, cx, Start::New);
    for (field, typed, why) in [
        ("Sender domain", "@", "Enter one domain, like example.com."),
        ("Sender domain", ".", "Enter one domain, like example.com."),
        ("Sender", "Dana <>", NOT_AN_ADDRESS),
        ("Sender", "dana@@example.com", NOT_AN_ADDRESS),
    ] {
        pick(cx, 1, FIELD, field);
        type_value(cx, 1, field, typed);
        assert!(!can_save(cx), "{typed}");
        assert!(notes(cx).contains(&why.to_string()), "{typed}");
        // Blank says nothing: there is only something to fill in.
        type_value(cx, 1, field, "  ");
        assert!(!can_save(cx) && !notes(cx).contains(&why.to_string()));
    }
}

#[test]
fn each_caveat_is_said_under_the_field() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(Tint::Red, When::Search("from:dana".into()))]);
    screen_reader_on(cx);
    edit(&nimbra, cx, 0);
    let all = [LOOSER, NEVER, LATER, PARTIAL];
    for (text, said) in [
        ("from:dana", &[][..]),
        ("in:done", &[NEVER][..]),
        ("to:dana", &[LATER][..]),
        ("invoice", &[PARTIAL][..]),
        ("to:dana invoice", &[LATER, PARTIAL][..]),
        // What never colors anything has no more to say.
        ("in:done to:dana invoice", &[NEVER][..]),
    ] {
        let field = search_field(cx);
        type_in(cx, &field, text);
        let mut notes = notes(cx);
        notes.retain(|note| all.contains(&note.as_str()));
        assert_eq!(notes, said, "{text}");
        assert!(can_save(cx), "{text}");
    }
    // Under the field, over the colors.
    let tree = A11yTree::of(cx);
    let top = |n: &A11yNode| n.bounds().unwrap()[1];
    let note = tree.expect("Status", NEVER);
    assert!(top(&note) > top(&tree.expect("TextInput", SEARCH)));
    assert!(top(&note) < top(&tree.expect("RadioGroup", "Color")));
}

#[test]
fn the_preview_shows_up_to_three_listed_rows_or_says_none() {
    let fake = danas();
    for (n, id) in ["t3", "t4", "t5"].into_iter().enumerate() {
        let address = format!("{id}@tinted.example.com");
        fake.add(thread_from(id, &address, &["INBOX"], 3_000 + n as i64));
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[fake]);
    let _rules = Rules::new(&[(Tint::Green, about_domain("tinted.example.com"))]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, _| {
        for mail in &mut n.mails {
            mail.row.subject = format!("About {}", mail.id.clone().unwrap());
        }
        n.mails[0].row.decrypted_preview = Some("What it says, decrypted".into());
    });
    edit(&nimbra, cx, 0);
    let shown = |cx: &mut gpui::VisualTestContext| -> Vec<A11yNode> {
        let tree = A11yTree::of(cx);
        let list = tree.find("List", "Preview, from mail already in your list");
        list.map(|list| tree.descendants(&list))
            .unwrap_or_default()
            .into_iter()
            .filter(|n| n.role() == "ListItem")
            .collect()
    };
    let about = |rows: &[A11yNode], id: &str| {
        let words = format!("About {id}");
        rows.iter().any(|n| n.label().unwrap().contains(&words))
    };
    let rows = shown(cx);
    assert_eq!(rows.len(), 3);
    assert!(about(&rows, "t1") && about(&rows, "t3") && about(&rows, "t4"));
    assert!(!notes(cx).contains(&NONE.to_string()));
    let texts = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.rule_sheet.as_ref().unwrap().preview_texts())
    };
    assert_eq!(
        texts(cx)[0],
        "What it says, decrypted",
        "as the list has it"
    );
    let plain = theme(&nimbra, cx);
    assert_eq!(
        grounds(cx, &rows[0]),
        [plain.tinted(Tint::Green).unwrap().surface]
    );
    press_on(cx, "RadioButton", "purple");
    let rows = shown(cx);
    assert_eq!(
        grounds(cx, &rows[0]),
        [plain.tinted(Tint::Purple).unwrap().surface]
    );

    // Worked out as the match changes, not as it is drawn, nor when only the color does.
    let times = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.rule_sheet.as_ref().unwrap().previews())
    };
    let before = times(cx);
    redraw(cx);
    press_on(cx, "RadioButton", "blue");
    assert_eq!(times(cx), before);
    pick(cx, 1, MATCH, "is not");
    assert_eq!(times(cx), before + 1);
    let rows = shown(cx);
    assert_eq!(rows.len(), 1);
    assert!(about(&rows, "t2"));

    type_value(cx, 1, "Sender domain", "");
    assert!(shown(cx).is_empty() && notes(cx).contains(&NONE.to_string()));
    pick(cx, 1, MATCH, "is");
    type_value(cx, 1, "Sender domain", "other.example.com");
    assert!(shown(cx).is_empty() && notes(cx).contains(&NONE.to_string()));
    // A search has one too.
    press_on(cx, "RadioButton", SEARCH);
    let field = search_field(cx);
    type_in(cx, &field, "subject:t5");
    let rows = shown(cx);
    assert!(rows.len() == 1 && about(&rows, "t5"));
}

#[test]
fn editing_keeps_the_rules_place_and_whether_it_is_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let (a, b) = (from("a@tinted.example.com"), from("b@tinted.example.com"));
    let _rules = Rules::new(&[
        (Tint::Red, a.clone()),
        (Tint::Green, about_subject("invoice")),
        (Tint::Blue, b.clone()),
    ]);
    let id = color_rules_kept::read(|kept| kept.rules[1].id.clone()).unwrap();
    color_rules_kept::change(|rules| rules.set_on(&id, false));
    screen_reader_on(cx);
    edit(&nimbra, cx, 1);
    assert_eq!(color_on(cx), "green");
    assert_eq!(conditions(cx), ["Subject | contains | invoice"]);
    type_value(cx, 1, "Subject", "Receipt");
    press_on(cx, "RadioButton", "teal");
    press_on(cx, "Button", SAVE);
    assert_eq!(
        kept(),
        [
            (Tint::Red, true, a),
            (Tint::Teal, false, about_subject("Receipt")),
            (Tint::Blue, true, b),
        ]
    );
    assert_eq!(
        color_rules_kept::read(|kept| kept.rules[1].id.clone()),
        Some(id.clone())
    );
    // Cancel, Escape: as it was. A click outside does not take away what was typed.
    let before = kept();
    edit(&nimbra, cx, 1);
    type_value(cx, 1, "Subject", "Other");
    cx.simulate_click(gpui::point(px(4.), px(4.)), gpui::Modifiers::none());
    redraw(cx);
    assert_eq!(conditions(cx), ["Subject | contains | Other"]);
    press_on(cx, "Button", "Cancel");
    assert!(!sheet_open(&nimbra, cx));
    edit(&nimbra, cx, 1);
    cx.simulate_keystrokes("escape");
    redraw(cx);
    assert!(!sheet_open(&nimbra, cx));
    assert_eq!(kept(), before);
    // Gone meanwhile (a backup read in): what was made of it is a new rule.
    edit(&nimbra, cx, 1);
    color_rules_kept::change(|rules| rules.remove(&id));
    press_on(cx, "Button", SAVE);
    assert_eq!(kept()[0], (Tint::Teal, true, about_subject("Receipt")));
    assert_eq!(kept().len(), 3);
}

#[test]
fn editing_into_another_rules_match_leaves_one_rule() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[
        (Tint::Red, about_subject("Invoice")),
        (Tint::Green, from("a@tinted.example.com")),
        (Tint::Blue, about_subject("receipt")),
    ]);
    let id = color_rules_kept::read(|kept| kept.rules[2].id.clone()).unwrap();
    screen_reader_on(cx);
    edit(&nimbra, cx, 2);
    let replaces = "This replaces another rule that matches the same mail.".to_string();
    assert!(!notes(cx).contains(&replaces), "not of itself");
    type_value(cx, 1, "Subject", "invoice");
    assert!(notes(cx).contains(&replaces), "said first");
    press_on(cx, "Button", SAVE);
    assert_eq!(
        kept(),
        [
            (Tint::Green, true, from("a@tinted.example.com")),
            (Tint::Blue, true, about_subject("invoice")),
        ]
    );
    assert_eq!(
        color_rules_kept::read(|kept| kept.rules[1].id.clone()),
        Some(id)
    );
}

#[test]
fn every_field_is_named_and_reached_by_tab() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[(
        Tint::Red,
        When::All(vec![
            Condition::Domain {
                is: true,
                domain: "tinted.example.com".into(),
            },
            Condition::Label {
                is: true,
                name: "Bills".into(),
            },
            Condition::Attachment { has: true },
        ]),
    )]);
    screen_reader_on(cx);
    let stop = |role: &str, name: &str| (role.to_string(), name.to_string());
    let round = [
        stop("RadioButton", FORM),
        stop("Button", "Close"),
        stop("ComboBox", FIELD),
        stop("ComboBox", MATCH),
        stop("TextInput", "Sender domain"),
        stop("Button", "Remove condition 1"),
        stop("ComboBox", FIELD),
        stop("ComboBox", MATCH),
        stop("ComboBox", "Label"),
        stop("Button", "Remove condition 2"),
        stop("ComboBox", FIELD),
        stop("ComboBox", MATCH),
        stop("Button", "Remove condition 3"),
        stop("Button", "Add condition"),
        stop("RadioButton", "red"),
        stop("Button", "Cancel"),
        stop("Button", SAVE),
    ];
    // At 100%, and at 200% in a small window: each in view, whole, as the keys reach it.
    for (zoom, w, h) in [(1., 1200., 720.), (2., 700., 400.)] {
        crate::ui::set_zoom(zoom);
        cx.simulate_resize(gpui::size(px(w), px(h)));
        redraw(cx);
        edit(&nimbra, cx, 0);
        assert_eq!(focused(cx), round[4], "{zoom}: on the first value");
        cx.simulate_keystrokes("shift-tab shift-tab shift-tab shift-tab");
        for (n, stop) in round.iter().chain(&round[..1]).enumerate() {
            assert_eq!(focused(cx), *stop, "{zoom} {n}");
            // It scrolls there for the next frame.
            redraw(cx);
            let sheet = cx.debug_bounds("rule-sheet").expect("the sheet");
            assert!(sheet.top() >= px(0.) && sheet.bottom() <= px(h));
            let scale = cx.update(|window, _| window.scale_factor());
            let node = A11yTree::of(cx).focused().expect("a focus");
            let [x0, y0, x1, y1] = node.bounds().expect("its place");
            let edge = |p: gpui::Pixels, by: f32| f64::from((f32::from(p) + by) * scale);
            assert!(
                x0 >= edge(sheet.left(), -1.)
                    && y0 >= edge(sheet.top(), -1.)
                    && x1 <= edge(sheet.right(), 1.)
                    && y1 <= edge(sheet.bottom(), 1.),
                "{zoom} {stop:?} at {:?} in {sheet:?}",
                node.bounds()
            );
            cx.simulate_keystrokes("tab");
        }
        // What has no stop of its own, as the preview, is reached by the page keys.
        let top = |cx: &mut gpui::VisualTestContext| {
            redraw(cx);
            nimbra.read_with(cx, |n, _| n.rule_sheet.as_ref().unwrap().scrolled())
        };
        cx.simulate_keystrokes("pageup pageup pageup pageup");
        assert_eq!(top(cx), px(0.));
        cx.simulate_keystrokes("pagedown");
        assert_eq!(top(cx) < px(0.), zoom > 1.);
        nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
        redraw(cx);
    }
    crate::ui::set_zoom(1.);
    cx.simulate_resize(gpui::size(px(1200.), px(720.)));

    // A list by keys alone: Return opens it on what is picked, the arrows go through it and
    // Return picks. The arrows switch the form for the search.
    edit(&nimbra, cx, 0);
    cx.simulate_keystrokes("shift-tab");
    press_return(cx);
    let listed =
        |cx: &mut gpui::VisualTestContext| A11yTree::of(cx).find("ListBox", MATCH).is_some();
    assert!(listed(cx));
    cx.simulate_keystrokes("down");
    // The key going up after it picked does not open the list again.
    press_return(cx);
    assert!(!listed(cx));
    assert_eq!(
        conditions(cx)[0],
        "Sender domain | is not | tinted.example.com"
    );
    assert_eq!(focused(cx), stop("ComboBox", MATCH));
    // Tab in an open list closes it and goes on.
    press_return(cx);
    assert!(listed(cx));
    cx.simulate_keystrokes("tab");
    redraw(cx);
    assert!(!listed(cx));
    assert_eq!(focused(cx), round[4]);
    cx.simulate_keystrokes("shift-tab shift-tab shift-tab shift-tab right");
    assert_eq!(focused(cx), stop("RadioButton", SEARCH));
    cx.simulate_keystrokes("tab tab");
    assert_eq!(focused(cx), stop("TextInput", SEARCH));
}

#[test]
fn the_conditions_columns_line_up() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    // The longest words of both columns, and the shortest.
    let _rules = Rules::new(&[(
        Tint::Red,
        When::All(vec![
            Condition::Domain {
                is: true,
                domain: "tinted.example.com".into(),
            },
            Condition::Subject {
                has: false,
                text: "digest".into(),
            },
            Condition::Label {
                is: true,
                name: "Bills".into(),
            },
            Condition::Attachment { has: true },
        ]),
    )]);
    screen_reader_on(cx);
    // On one line, and where the sheet has room for less.
    for (zoom, w, h) in [(1., 900., 720.), (1., 400., 720.), (2., 700., 400.)] {
        crate::ui::set_zoom(zoom);
        cx.simulate_resize(gpui::size(px(w), px(h)));
        redraw(cx);
        edit(&nimbra, cx, 0);
        for name in [FIELD, MATCH] {
            let across: Vec<_> = (1..=4)
                .map(|n| {
                    let [left, _, right, _] = part(cx, n, "ComboBox", name).bounds().unwrap();
                    (left, right)
                })
                .collect();
            assert!(
                across.iter().all(|place| *place == across[0]),
                "{zoom} {w} {name}: {across:?}"
            );
        }
        nimbra.update(cx, |n, cx| n.close_rule_sheet(cx));
        redraw(cx);
    }
    crate::ui::set_zoom(1.);
}

// Settings › Appearance › Color rules, and the full form opened from it in that window.

const RULES: &str = "Color rules";
const NEW_RULE: &str = "New rule";
const EDIT: &str = "Edit";
const MORE: &str = "More actions";
const HINT: &str = "When several rules match, the highest one wins.";
const NO_RULES: &str = "Give mail a background color by who sent it or what it is about.";

/// Appearance's row that opens the page of the rules, pressed.
fn open_rules_page(scx: &mut gpui::VisualTestContext) {
    redraw(scx);
    press_on(scx, "Button", RULES);
    redraw(scx);
}

/// Settings › Appearance › Color rules in a window of its own, tall enough for all of it, a
/// screen reader connected.
fn settings_page(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> gpui::VisualTestContext {
    nimbra.update(cx, |n, cx| {
        n.open_settings_on(Some(settings_window::Tab::Appearance), None, cx)
    });
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |n, _| n.settings_window)
        .expect("Settings opens");
    let mut scx = gpui::VisualTestContext::from_window(settings.into(), &cx.cx);
    screen_reader_on(&mut scx);
    scx.simulate_resize(gpui::size(px(900.), px(4000.)));
    open_rules_page(&mut scx);
    scx
}

/// The rules listed, each with its words.
fn listed(cx: &mut gpui::VisualTestContext) -> Vec<(A11yNode, String)> {
    let tree = A11yTree::of(cx);
    let Some(list) = tree.find("List", RULES) else {
        return Vec::new();
    };
    tree.descendants(&list)
        .into_iter()
        .filter(|n| n.role() == "ListItem")
        .map(|n| (n.clone(), n.label().unwrap_or_default().to_string()))
        .collect()
}

fn listed_words(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    redraw(cx);
    listed(cx).into_iter().map(|(_, words)| words).collect()
}

/// The control `role` `name` of the rule at `place`.
fn on_rule(cx: &mut gpui::VisualTestContext, place: usize, role: &str, name: &str) -> A11yNode {
    let (row, _) = listed(cx).swap_remove(place);
    A11yTree::of(cx)
        .descendants(&row)
        .into_iter()
        .find(|n| n.role() == role && n.label() == Some(name))
        .unwrap_or_else(|| panic!("no {role} {name} on rule {place}"))
}

/// The keys on that control, then Return.
fn return_on(cx: &mut gpui::VisualTestContext, place: usize, role: &str, name: &str) {
    let node = on_rule(cx, place, role, name);
    super::a11y_tests::a11y_action(cx, &node, gpui::AccessibleAction::Focus);
    redraw(cx);
    press_return(cx);
}

/// What has the focus: its role and name, and the words of the rule it is on.
fn on(cx: &mut gpui::VisualTestContext) -> (String, String, String) {
    let (role, name) = focused(cx);
    let node = A11yTree::of(cx).focused().unwrap();
    let about = node.description().unwrap_or_default().to_string();
    (role, name, about)
}

fn stop_on(role: &str, name: &str, about: &str) -> (String, String, String) {
    (role.into(), name.into(), about.into())
}

/// The items of the open menu.
fn menu_items(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    redraw(cx);
    let tree = A11yTree::of(cx);
    let items = tree.with_role("MenuItem").into_iter();
    items
        .map(|n| n.label().unwrap_or_default().to_string())
        .collect()
}

fn editor_shown(cx: &mut gpui::VisualTestContext) -> bool {
    redraw(cx);
    let tree = A11yTree::of(cx);
    ["New color rule", "Edit color rule"]
        .iter()
        .any(|title| tree.find("Dialog", title).is_some())
}

/// Three rules, for what moves and goes: subjects a, b and c.
fn abc() -> Rules {
    Rules::new(&[
        (Tint::Red, about_subject("a")),
        (Tint::Green, about_subject("b")),
        (Tint::Blue, about_subject("c")),
    ])
}

const A: &str = "Subject contains “a”";
const B: &str = "Subject contains “b”";
const C: &str = "Subject contains “c”";

#[test]
fn the_arrows_on_a_grip_move_a_rule() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[
        (Tint::Red, When::Search("one".into())),
        (Tint::Blue, When::Search("two".into())),
        (Tint::Green, When::Search("three".into())),
    ]);
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    let grip = t!("settings-drag-to-reorder");
    let node = on_rule(scx, 0, "Button", &grip);
    super::a11y_tests::a11y_action(scx, &node, gpui::AccessibleAction::Focus);
    redraw(scx);
    for (key, order) in [
        ("up", ["one", "two", "three"]),
        ("down", ["two", "one", "three"]),
        ("down", ["two", "three", "one"]),
        ("down", ["two", "three", "one"]),
        ("up", ["two", "one", "three"]),
    ] {
        scx.simulate_keystrokes(key);
        assert_eq!(listed_words(scx), order, "{key}");
        // It keeps the keys, wherever it went.
        let focused = A11yTree::of(scx).focused().expect("a focus");
        assert_eq!(focused.label(), Some(&*grip));
        assert_eq!(focused.description(), Some("one"));
    }
}

#[test]
fn rules_are_listed_in_order_in_words() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let domain = |is, domain: &str| Condition::Domain {
        is,
        domain: domain.into(),
    };
    let sender = |is, address: &str| Condition::Sender {
        is,
        address: address.into(),
    };
    let subject = |has, text: &str| Condition::Subject {
        has,
        text: text.into(),
    };
    // No account has a label of this name.
    let label = |is| Condition::Label {
        is,
        name: "Long gone".into(),
    };
    let rules = [
        (
            Tint::Red,
            When::All(vec![domain(true, "acme.com"), subject(true, "invoice")]),
        ),
        (
            Tint::Purple,
            When::All(vec![
                sender(true, "mom@example.com"),
                label(false),
                Condition::Attachment { has: false },
            ]),
        ),
        (
            Tint::Green,
            When::All(vec![
                Condition::Attachment { has: true },
                sender(false, "a@example.com"),
                domain(false, "b.example.com"),
                subject(false, "Re"),
                label(true),
            ]),
        ),
        (Tint::Blue, When::Search("from:linear.app is:unread".into())),
        (
            Tint::Pink,
            When::All(vec![
                Condition::Unread { is: true },
                Condition::Unread { is: false },
            ]),
        ),
    ];
    let _rules = Rules::new(&rules);
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    let words = [
        "Sender domain is acme.com and subject contains “invoice”",
        "Sender is mom@example.com, label is not Long gone and has no attachment",
        "Has an attachment, sender is not a@example.com, sender domain is not b.example.com, \
         subject does not contain “Re” and label is Long gone",
        "from:linear.app is:unread",
        "Is unread and is read",
    ];
    assert_eq!(listed_words(scx), words);
    for (n, (row, _)) in listed(scx).iter().enumerate() {
        // Its place is how a move is heard, as a Space's card.
        assert_eq!(row.position_in_set(), Some(n as u64 + 1));
        assert_eq!(row.size_of_set(), Some(5));
        assert_eq!(row.description(), Some(&*in_words(rules[n].0)));
        assert_eq!(
            on_rule(scx, n, "Switch", words[n]).toggled(),
            Some("True"),
            "the switch is named by the rule"
        );
    }
    let tree = A11yTree::of(scx);
    tree.expect("Heading", RULES);
    tree.expect("Label", HINT);
    assert!(tree.find("Label", NO_RULES).is_none());

    // Changed elsewhere, the page follows.
    color_rules_kept::change(|kept| {
        kept.add(Tint::Teal, about_subject("a"));
        true
    });
    assert_eq!(listed_words(scx)[0], A);

    // None: what they are for. Not read yet: nothing, not even that.
    color_rules_kept::set_for_tests(ColorRules::default());
    assert!(listed_words(scx).is_empty());
    let tree = A11yTree::of(scx);
    tree.expect("Label", NO_RULES);
    tree.expect("Button", NEW_RULE);
    assert!(tree.find("Label", HINT).is_none());
    color_rules_kept::unread_for_tests();
    redraw(scx);
    let tree = A11yTree::of(scx);
    for (role, name) in [
        ("Heading", RULES),
        ("Label", NO_RULES),
        ("Label", HINT),
        ("Button", NEW_RULE),
    ] {
        assert!(tree.find(role, name).is_none(), "{name}");
    }
}

#[test]
fn a_rule_is_switched_edited_moved_and_deleted_by_keyboard() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    // Tab goes through each rule's controls in order, its grip first, then New rule.
    let grip = &*t!("settings-drag-to-reorder");
    let first = on_rule(scx, 0, "Button", grip);
    super::a11y_tests::a11y_action(scx, &first, gpui::AccessibleAction::Focus);
    for words in [A, B, C] {
        for stop in [
            stop_on("Button", grip, words),
            stop_on("Button", EDIT, words),
            stop_on("Switch", words, ""),
            stop_on("Button", MORE, words),
        ] {
            assert_eq!(on(scx), stop);
            scx.simulate_keystrokes("tab");
        }
    }
    assert_eq!(focused(scx), ("Button".into(), NEW_RULE.into()));

    // Off and on.
    return_on(scx, 1, "Switch", B);
    assert_eq!(kept()[1], (Tint::Green, false, about_subject("b")));
    assert_eq!(on_rule(scx, 1, "Switch", B).toggled(), Some("False"));
    assert_eq!(on(scx), stop_on("Switch", B, ""));
    press_return(scx);
    assert!(kept()[1].1);

    // Edited, the keys back on its Edit.
    return_on(scx, 1, "Button", EDIT);
    assert!(editor_shown(scx));
    assert_eq!(conditions(scx), ["Subject | contains | b"]);
    scx.simulate_keystrokes("ctrl-a backspace");
    scx.simulate_input("bee");
    scx.simulate_keystrokes("enter");
    redraw(scx);
    assert!(!editor_shown(scx));
    let bee = "Subject contains “bee”";
    assert_eq!(listed_words(scx), [A, bee, C]);
    assert_eq!(on(scx), stop_on("Button", EDIT, bee));

    // Moved, from its menu: the keys go with it.
    return_on(scx, 1, "Button", MORE);
    assert_eq!(menu_items(scx), ["Move up", "Move down", "Delete…"]);
    A11yTree::of(scx).expect("Menu", MORE);
    assert_eq!(focused(scx), ("MenuItem".into(), "Move up".into()));
    press_return(scx);
    assert_eq!(listed_words(scx), [bee, A, C]);
    assert_eq!(on(scx), stop_on("Button", MORE, bee));
    assert!(menu_items(scx).is_empty());
    press_return(scx);
    // Now the first, it has no Move up.
    assert_eq!(focused(scx), ("MenuItem".into(), "Move down".into()));
    press_return(scx);
    assert_eq!(listed_words(scx), [A, bee, C]);

    // Escape and Tab close the menu, not the window, and nothing behind it moves.
    press_return(scx);
    scx.simulate_keystrokes("escape");
    assert!(menu_items(scx).is_empty());
    assert_eq!(on(scx), stop_on("Button", MORE, bee));
    press_return(scx);
    scx.simulate_keystrokes("secondary-1 secondary-f");
    assert_eq!(menu_items(scx).len(), 3);
    scx.simulate_keystrokes("tab");
    assert!(menu_items(scx).is_empty());
    assert_eq!(on(scx), stop_on("Button", grip, C));

    // Deleted, once it was asked: the keys go to the next, to the last, then to New rule.
    let ask = |scx: &mut gpui::VisualTestContext, place: usize| {
        return_on(scx, place, "Button", MORE);
        scx.simulate_keystrokes("up");
        assert_eq!(focused(scx), ("MenuItem".into(), "Delete…".into()));
        press_return(scx);
        A11yTree::of(scx).expect("AlertDialog", "Delete this color rule?")
    };
    let dialog = ask(scx, 1);
    assert_eq!(dialog.description(), Some(bee));
    scx.simulate_keystrokes("escape");
    assert_eq!(on(scx), stop_on("Button", MORE, bee));
    assert_eq!(kept().len(), 3);
    ask(scx, 1);
    scx.simulate_keystrokes("enter");
    assert_eq!(listed_words(scx), [A, C]);
    assert_eq!(on(scx), stop_on("Button", MORE, C));
    ask(scx, 1);
    scx.simulate_keystrokes("tab enter");
    assert_eq!(listed_words(scx), [A]);
    assert_eq!(on(scx), stop_on("Button", MORE, A));
    ask(scx, 0);
    scx.simulate_keystrokes("enter");
    assert!(listed_words(scx).is_empty());
    assert_eq!(focused(scx), ("Button".into(), NEW_RULE.into()));
}

#[test]
fn return_held_on_delete_does_not_answer_the_question() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    return_on(scx, 0, "Button", MORE);
    scx.simulate_keystrokes("up enter");
    redraw(scx);
    scx.simulate_event(gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
        is_held: true,
        prefer_character_input: false,
    });
    assert_eq!(listed_words(scx), [A, B, C]);
}

/// Return, still down after what it did, repeats and then comes up.
fn return_held_then_up(cx: &mut gpui::VisualTestContext) {
    redraw(cx);
    let keystroke = gpui::Keystroke::parse("enter").unwrap();
    for _ in 0..2 {
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: true,
            prefer_character_input: false,
        });
        redraw(cx);
    }
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    redraw(cx);
}

#[test]
fn return_held_does_not_open_again_what_it_closed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    let mut opened = Vec::new();
    // A move, from the menu.
    return_on(scx, 0, "Button", MORE);
    scx.simulate_keystrokes("enter");
    return_held_then_up(scx);
    assert_eq!(listed_words(scx), [B, A, C]);
    if !menu_items(scx).is_empty() {
        opened.push("the menu, after a move");
        scx.simulate_keystrokes("escape");
    }
    // The form, saved.
    for (name, on_new) in [("the form, after an edit", false), ("a new form", true)] {
        if on_new {
            press_on(scx, "Button", NEW_RULE);
            scx.simulate_input("tinted.example.com");
        } else {
            return_on(scx, 0, "Button", EDIT);
        }
        assert!(editor_shown(scx));
        scx.simulate_keystrokes("enter");
        return_held_then_up(scx);
        if editor_shown(scx) {
            opened.push(name);
            scx.simulate_keystrokes("escape");
        }
    }
    // The question, answered either way.
    for (name, answer) in [
        ("the menu, after Cancel", "shift-tab enter"),
        ("the menu, after a delete", "enter"),
    ] {
        return_on(scx, 0, "Button", MORE);
        scx.simulate_keystrokes("up");
        press_return(scx);
        scx.simulate_keystrokes(answer);
        return_held_then_up(scx);
        if !menu_items(scx).is_empty() {
            opened.push(name);
            scx.simulate_keystrokes("escape");
        }
    }
    assert_eq!(kept().len(), 3);
    assert!(opened.is_empty(), "opened again: {opened:?}");
    // Pressed anew, it does.
    press_return(scx);
    assert!(!menu_items(scx).is_empty());
}

#[test]
fn another_section_closes_the_question_and_the_menu() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    // Beside the sections, and in a window too narrow for both.
    for (w, on) in [(900., "Tab"), (500., "Button")] {
        for question in [true, false] {
            nimbra.update(scx, |n, cx| {
                n.open_settings_on(Some(settings_window::Tab::Appearance), None, cx)
            });
            scx.simulate_resize(gpui::size(px(w), px(4000.)));
            open_rules_page(scx);
            return_on(scx, 0, "Button", MORE);
            if question {
                scx.simulate_keystrokes("up");
                press_return(scx);
                A11yTree::of(scx).expect("AlertDialog", "Delete this color rule?");
            }
            // As the main window does, for a setting it sends to.
            nimbra.update(scx, |n, cx| {
                n.open_settings_on(Some(settings_window::Tab::Reading), None, cx)
            });
            scx.run_until_parked();
            assert!(menu_items(scx).is_empty());
            let tree = A11yTree::of(scx);
            let asked = tree.find("AlertDialog", "Delete this color rule?");
            assert!(asked.is_none(), "{w}: still asks");
            assert_eq!(focused(scx).0, on, "{w} {question}");
            // Nor does it come back with the section.
            nimbra.update(scx, |n, cx| {
                n.open_settings_on(Some(settings_window::Tab::Appearance), None, cx)
            });
            open_rules_page(scx);
            let tree = A11yTree::of(scx);
            let asked = tree.find("AlertDialog", "Delete this color rule?");
            assert!(asked.is_none(), "{w}: asks again");
            assert!(menu_items(scx).is_empty());
        }
    }
    assert_eq!(kept().len(), 3);
}

#[test]
fn the_form_is_titled_by_what_it_is_for() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut settings = settings_page(&nimbra, cx);
    let scx = &mut settings;
    let title = |cx: &mut gpui::VisualTestContext| {
        redraw(cx);
        let dialogs = A11yTree::of(cx).with_role("Dialog").into_iter();
        let titles: Vec<_> = dialogs
            .filter_map(|n| n.label().map(str::to_string))
            .collect();
        titles.join(", ")
    };
    press_on(scx, "Button", NEW_RULE);
    assert_eq!(title(scx), "New color rule");
    A11yTree::of(scx).expect("Button", "Close");
    scx.simulate_keystrokes("escape");
    return_on(scx, 0, "Button", EDIT);
    assert_eq!(title(scx), "Edit color rule");
    scx.simulate_keystrokes("escape");
    screen_reader_on(cx);
    color_row(&nimbra, cx, 0);
    assert_eq!(title(cx), "Color mail");
    press_on(cx, "Button", "More options…");
    assert_eq!(title(cx), "Color mail");
}

#[test]
fn the_first_cannot_move_up_nor_the_last_down() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    let offered = |scx: &mut gpui::VisualTestContext, place: usize| {
        let more = on_rule(scx, place, "Button", MORE);
        super::a11y_tests::press(scx, &more);
        menu_items(scx)
    };
    assert_eq!(offered(scx, 0), ["Move down", "Delete…"]);
    scx.simulate_keystrokes("escape");
    assert_eq!(offered(scx, 2), ["Move up", "Delete…"]);
    // The one above goes meanwhile, and what the menu does is still about its own rule.
    let ids = color_rules_kept::read(|k| k.rules.iter().map(|r| r.id.clone()).collect::<Vec<_>>());
    let ids = ids.unwrap();
    color_rules_kept::change(|rules| rules.remove(&ids[0]));
    redraw(scx);
    press_on(scx, "MenuItem", "Move up");
    assert_eq!(listed_words(scx), [C, B]);
    // Its own rule goes: the menu does too.
    assert_eq!(offered(scx, 0), ["Move down", "Delete…"]);
    color_rules_kept::change(|rules| rules.remove(&ids[2]));
    assert!(menu_items(scx).is_empty());
    // One alone has nowhere to go.
    assert_eq!(offered(scx, 0), ["Delete…"]);
}

#[test]
fn dragging_reorders_as_move_up_does() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut scx = settings_page(&nimbra, cx);
    let scx = &mut scx;
    let rows: Vec<_> = ["color-rule-0", "color-rule-1", "color-rule-2"]
        .into_iter()
        .map(|row| scx.debug_bounds(row).expect("the row"))
        .collect();
    let none = Modifiers::none();
    let lift = |scx: &mut gpui::VisualTestContext, from: usize, to: usize| {
        let grab = point(rows[from].left() + px(20.), rows[from].center().y);
        scx.simulate_mouse_down(grab, MouseButton::Left, none);
        scx.simulate_mouse_move(grab + point(px(0.), px(6.)), MouseButton::Left, none);
        assert!(scx.update(|_, cx| cx.has_active_drag()), "the row drags");
        let over = point(grab.x, rows[to].center().y);
        scx.simulate_mouse_move(over, MouseButton::Left, none);
        over
    };
    let over = lift(scx, 1, 0);
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    assert_eq!(listed_words(scx), [B, A, C]);
    let over = lift(scx, 0, 2);
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    assert_eq!(listed_words(scx), [A, C, B]);

    // By what they are, not where they were: the first goes while another is dragged onto
    // the second, and it lands in the second's place.
    let ids = color_rules_kept::read(|k| k.rules.iter().map(|r| r.id.clone()).collect::<Vec<_>>());
    let ids = ids.unwrap();
    let over = lift(scx, 2, 1);
    color_rules_kept::change(|rules| rules.remove(&ids[0]));
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    assert_eq!(listed_words(scx), [B, C]);
}

#[test]
fn new_rule_opens_the_full_editor_in_this_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    let mut settings = settings_page(&nimbra, cx);
    let scx = &mut settings;
    press_on(scx, "Button", NEW_RULE);
    assert!(editor_shown(scx));
    assert!(!sheet_open(&nimbra, cx), "not in the main window");
    let value = ("TextInput".to_string(), "Sender domain".to_string());
    assert_eq!(focused(scx), value);
    // Tab goes through the sheet and round, never to the page behind.
    let stop = |role: &str, name: &str| (role.to_string(), name.to_string());
    for next in [
        stop("Button", "Remove condition 1"),
        stop("Button", "Add condition"),
        stop("RadioButton", "red"),
        stop("Button", "Cancel"),
        stop("RadioButton", FORM),
        stop("Button", "Close"),
        stop("ComboBox", FIELD),
        stop("ComboBox", MATCH),
        value.clone(),
    ] {
        scx.simulate_keystrokes("tab");
        assert_eq!(focused(scx), next);
    }
    // Settings' own keys do nothing behind it.
    let page = |scx: &mut gpui::VisualTestContext| {
        redraw(scx);
        A11yTree::of(scx).find("TabPanel", "Appearance").is_some()
    };
    let others = if cfg!(target_os = "macos") {
        "cmd-] cmd-["
    } else {
        "ctrl-tab ctrl-shift-tab"
    };
    for keys in ["secondary-1", others, "secondary-f"] {
        scx.simulate_keystrokes(keys);
        assert!(page(scx) && editor_shown(scx), "{keys}");
        assert_eq!(focused(scx), value, "{keys}");
    }
    // A list opens in this window, and Escape closes it first.
    scx.simulate_keystrokes("shift-tab");
    press_return(scx);
    assert!(A11yTree::of(scx).find("ListBox", MATCH).is_some());
    scx.simulate_keystrokes("escape");
    assert!(editor_shown(scx));
    assert!(A11yTree::of(scx).find("ListBox", MATCH).is_none());
    assert_eq!(focused(scx), stop("ComboBox", MATCH));
    scx.simulate_keystrokes("escape");
    assert!(!editor_shown(scx));
    assert_eq!(focused(scx), stop("Button", NEW_RULE));
    assert_eq!(kept(), []);
    // The X and Cancel, and Save.
    for out in ["Close", "Cancel"] {
        press_return(scx);
        press_on(scx, "Button", out);
        assert!(!editor_shown(scx), "{out}");
        assert_eq!(focused(scx), stop("Button", NEW_RULE), "{out}");
        assert_eq!(kept(), [], "{out}");
    }
    press_return(scx);
    scx.simulate_input("tinted.example.com");
    press_on(scx, "Button", SAVE);
    assert!(!editor_shown(scx));
    assert_eq!(focused(scx), stop("Button", NEW_RULE));
    assert_eq!(
        listed_words(scx),
        ["Sender domain is tinted.example.com"],
        "listed at once"
    );
    assert_eq!(
        kept(),
        [(Tint::Red, true, about_domain("tinted.example.com"))]
    );

    // Closing the window closes the editor in it.
    press_return(scx);
    assert!(editor_shown(scx));
    scx.update(|window, _| window.remove_window());
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.rule_sheet.is_none()));
    color_row(&nimbra, cx, 0);
}

/// The app's main window as `main` knows it, until this goes.
struct MainWindow;

impl MainWindow {
    fn new(cx: &mut gpui::VisualTestContext) -> Self {
        let handle = cx.update(|window, _| window.window_handle());
        crate::MAIN_WINDOW.with(|main| main.set(Some(handle)));
        MainWindow
    }
}

impl Drop for MainWindow {
    fn drop(&mut self) {
        crate::MAIN_WINDOW.with(|main| main.set(None));
    }
}

#[test]
fn an_open_editor_is_brought_forward_not_replaced() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let _main = MainWindow::new(cx);
    let mut settings = settings_page(&nimbra, cx);
    let scx = &mut settings;
    screen_reader_on(cx);
    let front = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, cx| cx.active_window() == Some(window.window_handle()))
    };
    // A quick sheet is replaced, and the main window has its keys back.
    let before = focused(cx);
    color_row(&nimbra, cx, 0);
    assert_ne!(focused(cx), before);
    press_on(scx, "Button", NEW_RULE);
    assert!(editor_shown(scx) && !sheet_open(&nimbra, cx));
    assert_eq!(focused(cx), before);

    // Open in Settings: asked for in the main window.
    scx.simulate_input("typed.example.com");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(front(cx));
    color_row_at(&nimbra, cx, 0, (300., 200.));
    assert!(front(scx) && !sheet_open(&nimbra, cx));
    assert_eq!(
        conditions(scx),
        ["Sender domain | is | typed.example.com"],
        "what was typed is there"
    );
    let value = ("TextInput".to_string(), "Sender domain".to_string());
    assert_eq!(focused(scx), value);
    scx.simulate_keystrokes("escape");
    assert!(!editor_shown(scx));

    // Open in the main window: asked for in Settings, twice over.
    cx.update(|window, _| window.activate_window());
    color_row(&nimbra, cx, 0);
    press_on(cx, "Button", "More options…");
    type_value(cx, 1, "Sender domain", "typed.example.com");
    for (place, name) in [(None, NEW_RULE), (Some(1), EDIT)] {
        scx.update(|window, _| window.activate_window());
        match place {
            None => press_on(scx, "Button", name),
            Some(place) => {
                let edit = on_rule(scx, place, "Button", name);
                super::a11y_tests::press(scx, &edit);
                scx.run_until_parked();
            }
        }
        assert!(!editor_shown(scx));
        assert!(front(cx) && sheet_open(&nimbra, cx), "{name}");
        assert_eq!(conditions(cx), ["Sender domain | is | typed.example.com"]);
        assert_eq!(focused(cx), value, "{name}");
    }
    // And in the main window itself, by its command.
    nimbra.update(cx, |n, cx| {
        n.open_palette(palette::PaletteMode::Commands, cx);
        n.close_palette(cx);
        n.color_mail(0, None, cx);
    });
    redraw(cx);
    assert_eq!(conditions(cx), ["Sender domain | is | typed.example.com"]);
    assert_eq!(focused(cx), value);
}

#[test]
fn long_rules_leave_their_controls_in_view() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let long = "overdue ".repeat(60);
    let _rules = Rules::new(&[
        (Tint::Red, about_subject(long.trim())),
        (Tint::Green, about_domain(&"long".repeat(60))),
        (
            Tint::Blue,
            When::Search(format!("subject:{}", "x".repeat(300))),
        ),
    ]);
    let mut settings = settings_page(&nimbra, cx);
    let scx = &mut settings;
    for (zoom, w) in [(1., 900.), (1., 720.), (2., 1440.), (2., 1000.), (2., 800.)] {
        crate::ui::set_zoom(zoom);
        scx.simulate_resize(gpui::size(px(w), px(9000.)));
        redraw(scx);
        let scale = scx.update(|window, _| window.scale_factor());
        assert_eq!(listed(scx).len(), 3);
        for (n, (row, words)) in listed(scx).into_iter().enumerate() {
            let [left, top, right, bottom] = row.bounds().unwrap();
            assert!(right <= f64::from(w * scale) + 1., "{zoom} {w}");
            let tall = (bottom - top) / f64::from(zoom * scale);
            assert!(tall < 150., "{zoom} {w}: {n} is {tall} tall");
            for (role, name) in [("Button", EDIT), ("Switch", &*words), ("Button", MORE)] {
                let [x0, y0, x1, y1] = on_rule(scx, n, role, name).bounds().unwrap();
                assert!(
                    x0 >= left && x1 <= right && y0 >= top && y1 <= bottom,
                    "{zoom} {w}: {role} of {n}"
                );
            }
        }
    }
    crate::ui::set_zoom(1.);
}

#[test]
fn the_rules_are_a_page_under_appearance() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = abc();
    let mut settings = settings_page(&nimbra, cx);
    let scx = &mut settings;
    let row = ("Button".to_string(), RULES.to_string());
    let on_page = |scx: &mut gpui::VisualTestContext| {
        redraw(scx);
        A11yTree::of(scx).find("Button", NEW_RULE).is_some()
    };
    // Escape goes back to Appearance and not out of Settings, the keys on the row.
    assert!(on_page(scx));
    A11yTree::of(scx).expect("Heading", RULES);
    scx.simulate_keystrokes("escape");
    assert!(!on_page(scx));
    assert!(listed_words(scx).is_empty());
    assert_eq!(focused(scx), row);
    let tree = A11yTree::of(scx);
    tree.expect("Heading", "Appearance");
    assert_eq!(tree.expect("Button", RULES).value(), Some("3"));
    // Return opens it, the keys on its way back, which Return takes.
    press_return(scx);
    assert!(on_page(scx));
    assert_eq!(focused(scx), ("Button".into(), "Appearance".into()));
    press_return(scx);
    assert!(!on_page(scx));
    assert_eq!(focused(scx), row);
    // Appearance asked for again is Appearance, not the page left open.
    press_return(scx);
    nimbra.update(scx, |n, cx| {
        n.open_settings_on(Some(settings_window::Tab::Appearance), None, cx)
    });
    assert!(!on_page(scx));
}

#[test]
fn settings_search_finds_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[danas()]);
    let _rules = Rules::new(&[]);
    let mut settings = settings_page(&nimbra, cx);
    let scx = &mut settings;
    for query in ["highlight", "tint", "rules", "color rules", "sender domain"] {
        scx.simulate_keystrokes("secondary-f");
        scx.simulate_input(query);
        redraw(scx);
        let tree = A11yTree::of(scx);
        let found = tree.with_role("ListBoxOption").into_iter();
        let found: Vec<_> = found
            .filter_map(|n| n.label().map(str::to_string))
            .collect();
        assert!(
            found.iter().any(|name| name.ends_with(RULES)),
            "{query}: {found:?}\n{}",
            tree.dump()
        );
        scx.simulate_keystrokes("escape");
    }
    // Its result goes to the row that opens them. Before the rules are read there is none.
    scx.simulate_keystrokes("secondary-f");
    scx.simulate_input("highlight");
    scx.simulate_keystrokes("enter");
    assert_eq!(focused(scx), ("Button".into(), RULES.into()));
    color_rules_kept::unread_for_tests();
    scx.simulate_keystrokes("secondary-f");
    scx.simulate_input("highlight");
    redraw(scx);
    let options = A11yTree::of(scx).with_role("ListBoxOption");
    assert!(!options.iter().any(|n| n.label().unwrap().ends_with(RULES)));
}

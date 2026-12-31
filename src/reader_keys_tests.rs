//! The open conversation from the keyboard (`reader_keys`): Tab from the list walks its
//! stops in reading order and back to the list, Return presses the one the keys are on (a
//! link is followed, a folded message opens), Esc gives the keys back, and the window's own
//! keys (J, K, Return, Space) are as they were everywhere else.

use super::*;
use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
use crate::app::app_tests::{frames, launched_with, open_the_top};

/// A thread of two messages, the earlier folded, opened in the reader with a screen reader
/// on; the latest has two links in its text and a file.
fn conversation(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    fake.add_message("t1", "m2", &["INBOX"], 2_000);
    fake.add(nimbra_core::testing::Fake::thread("t2", &["INBOX"], 500));
    let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
    screen_reader_on(cx);
    open_the_top(cx);
    nimbra.update(cx, |n, cx| {
        let m = &mut n.mails[n.selected];
        m.body = rich::from_html(
            "<p>See <a href=\"https://example.com/agenda\">the agenda</a> and \
             <a href=\"https://example.com/map\">the map</a>.</p>",
        )
        .into();
        m.header.attachments = vec![nimbra_core::mail::Attachment {
            message_id: "m2".into(),
            attachment_id: "a1".into(),
            name: "plan.pdf".into(),
            mime: "application/pdf".into(),
            size: 2_000,
            rfc_message_id: None,
        }];
        cx.notify();
    });
    redraw(cx);
    (one, nimbra, cx)
}

/// `key` pressed and let go: GPUI presses a focused control as Return or Space comes back
/// up, and test keystrokes only go down.
fn stroke(cx: &mut gpui::VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let up = gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
    };
    cx.update(|window, cx| {
        window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
    });
    cx.run_until_parked();
    redraw(cx);
}

/// The element id of what has the keys, as the screen reader is told it.
fn focused(cx: &mut gpui::VisualTestContext) -> String {
    redraw(cx);
    A11yTree::of(cx)
        .focused()
        .and_then(|n| n.element_id())
        .unwrap_or_default()
}

/// Whether the window's own node has the keys (the list's place).
fn on_window(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> bool {
    let focus = nimbra.read_with(cx, |n, _| n.focus.clone());
    cx.update(|window, _| focus.is_focused(window))
}

/// Tab from the list, then Tab until the keys are back on the window: what they stopped
/// on, in order.
fn walk(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    key: &'static str,
) -> Vec<String> {
    let mut stops = Vec::new();
    for _ in 0..60 {
        stroke(cx, key);
        if on_window(nimbra, cx) {
            return stops;
        }
        stops.push(focused(cx));
    }
    panic!("the keys never came back to the list: {stops:?}");
}

/// Tab from the list until the keys are on the stop whose id has `part`.
fn to(cx: &mut gpui::VisualTestContext, part: &str) {
    for _ in 0..40 {
        stroke(cx, "tab");
        if focused(cx).contains(part) {
            return;
        }
    }
    panic!("Tab never got to {part}");
}

fn place(stops: &[String], part: &str) -> usize {
    stops
        .iter()
        .position(|s| s.contains(part))
        .unwrap_or_else(|| panic!("no {part} among the stops: {stops:?}"))
}

#[test]
fn tab_walks_the_conversation_in_reading_order_and_back_to_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    // The reader scrolled to its top, so the walk starts at the first stop.
    nimbra.update(cx, |n, _| {
        n.reader_scroll.set_offset(gpui::Point::default())
    });
    redraw(cx);
    assert!(on_window(&nimbra, cx));

    let forward = walk(&nimbra, cx, "tab");
    // The folded message, then the open one's header and buttons, its links in the order
    // they are read, then its file.
    // Expand all, beside the subject, comes first.
    assert_eq!(forward[0], "open-all", "{forward:?}");
    let earlier = place(&forward, "\"earlier\"");
    let reply = place(&forward, "\"message-action\"");
    let agenda = place(&forward, "\"link\"");
    // Every stop is named.
    assert!(!forward.iter().any(String::is_empty), "{forward:?}");
    // The file's: its name opens it where there is no Quick Look; on a Mac it is not a stop,
    // and Quick Look is the first.
    let files: Vec<_> = forward
        .iter()
        .filter(|s| s.contains("\"attachment-"))
        .map(|s| s.split('"').nth(1).unwrap_or_default())
        .collect();
    if cfg!(target_os = "macos") {
        assert_eq!(files, ["attachment-preview", "attachment-save"]);
    } else {
        assert_eq!(
            files,
            ["attachment-open", "attachment-preview", "attachment-save"]
        );
    }
    let file = place(&forward, "\"attachment-");
    assert!(
        earlier < reply && reply < agenda && agenda < file,
        "{forward:?}"
    );
    let links: Vec<_> = forward.iter().filter(|s| s.contains("\"link\"")).collect();
    assert_eq!(links.len(), 2, "{forward:?}");
    assert!(
        links[0].contains("\"0\"") && links[1].contains("\"1\""),
        "{links:?}"
    );
    // The toolbar is not in it: every button there has a key of its own.
    assert!(!forward.iter().any(|s| s == "mark-done"), "{forward:?}");

    // Shift-Tab: the same stops the other way.
    let back = walk(&nimbra, cx, "shift-tab");
    let mut reversed = forward.clone();
    reversed.reverse();
    assert_eq!(back, reversed);
}

#[test]
fn a_link_is_followed_with_return_and_the_window_s_return_stays_off() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    to(cx, "\"link\"");
    let tree = A11yTree::of(cx);
    let link = tree.focused().expect("the link has the keys");
    assert_eq!(link.role(), "Link");
    assert_eq!(
        link.label().map(|l| l.to_string()),
        Some("the agenda".into())
    );

    let full = nimbra.read_with(cx, |n, _| n.focus_restore.is_some());
    stroke(cx, "enter");
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://example.com/agenda")
    );
    // Not the full view Return opens from the list.
    assert_eq!(nimbra.read_with(cx, |n, _| n.focus_restore.is_some()), full);
    assert!(focused(cx).contains("\"link\""));
}

#[test]
fn return_on_a_folded_message_opens_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    nimbra.update(cx, |n, _| {
        n.reader_scroll.set_offset(gpui::Point::default())
    });
    redraw(cx);
    to(cx, "\"earlier\"");
    assert!(!nimbra.read_with(cx, |n, _| n.mails[n.selected].earlier[0].expanded));
    stroke(cx, "enter");
    assert!(nimbra.read_with(cx, |n, _| n.mails[n.selected].earlier[0].expanded));
}

#[test]
fn esc_gives_the_keys_back_and_j_still_moves_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    stroke(cx, "tab");
    assert!(!on_window(&nimbra, cx));
    // Esc: back to the list, the thread still open.
    let open = nimbra.read_with(cx, |n, _| n.selected);
    stroke(cx, "escape");
    assert!(on_window(&nimbra, cx));
    assert_eq!(
        nimbra.read_with(cx, |n, _| (n.selected, n.reader_waits())),
        (open, false)
    );

    // J with a stop holding the keys: the next thread, and the keys back on the window.
    stroke(cx, "tab");
    assert!(!on_window(&nimbra, cx));
    stroke(cx, "j");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), open + 1);
    redraw(cx);
    assert!(on_window(&nimbra, cx));
    // And the list's keys work there: K goes back.
    stroke(cx, "k");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), open);
}

#[test]
fn space_on_a_button_presses_it_and_not_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    nimbra.update(cx, |n, _| {
        n.reader_scroll.set_offset(gpui::Point::default())
    });
    redraw(cx);
    to(cx, "\"earlier\"");
    stroke(cx, "space");
    assert!(nimbra.read_with(cx, |n, _| n.mails[n.selected].earlier[0].expanded));
}

#[test]
fn a_message_window_walks_its_conversation_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    cx.simulate_keystrokes("o");
    cx.run_until_parked();
    let handle = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("the thread opens in a window of its own");
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &cx.cx);
    screen_reader_on(&mut window);
    redraw(&mut window);
    stroke(&mut window, "tab");
    let first = focused(&mut window);
    assert!(!first.is_empty() && first != "message-window", "{first}");
    stroke(&mut window, "escape");
    assert_eq!(focused(&mut window), "message-window");
}

#[test]
fn stops_are_read_by_line_then_left_to_right() {
    let b = |x: f32, y: f32, w: f32, h: f32| {
        gpui::Bounds::new(
            gpui::point(gpui::px(x), gpui::px(y)),
            gpui::size(gpui::px(w), gpui::px(h)),
        )
    };
    // A header's buttons (one a little taller), a link on the next line, a file below.
    let boxes = [
        b(300., 10., 20., 20.),
        b(0., 200., 50., 30.),
        b(10., 8., 120., 24.),
        b(260., 10., 20., 20.),
        b(40., 60., 80., 18.),
    ];
    assert_eq!(super::reader_keys::reading_order(&boxes), [2, 3, 0, 4, 1]);
}

/// The actions `key` may run with the keyboard in `path` (the key contexts from the root
/// down), as the app binds them: the first that is handled runs.
fn bound(path: &[&str], key: &str) -> Vec<String> {
    let mut keymap = gpui::Keymap::new(super::reader_keys::bindings());
    keymap.add_bindings(crate::shortcuts::bindings(&Default::default()));
    let path: Vec<gpui::KeyContext> = path
        .iter()
        .map(|c| gpui::KeyContext::parse(c).unwrap())
        .collect();
    let typed = [crate::shortcuts::keystroke(key).unwrap()];
    let (bindings, _) = keymap.bindings_for_input(&typed, &path);
    bindings
        .iter()
        .map(|b| b.action().name().to_string())
        .collect()
}

#[test]
fn the_reader_s_keys_leave_the_others_alone() {
    // Tab from the list goes in; not from the sidebar, a text field or an email that has
    // the keys (Linux draws it in the app), where Tab is theirs or nothing.
    assert_eq!(bound(&["Mail"], "tab"), ["reader_keys::IntoReader"]);
    assert_eq!(
        bound(&["Mail"], "shift-tab"),
        ["reader_keys::IntoReaderLast"]
    );
    for path in [
        &["Mail Sidebar"][..],
        &["Mail", "TextInput"],
        &["Mail", "NimbraEmail"],
        &["Composer"],
    ] {
        assert!(
            !bound(path, "tab")
                .iter()
                .any(|a| a.starts_with("reader_keys::")),
            "{path:?}"
        );
    }
    // On a stop: Tab walks; Return and Space press the control (GPUI's own), so the
    // window's full view and page down stay off.
    let button = &["Mail", "ReaderStop"][..];
    assert_eq!(bound(button, "tab")[0], "reader_keys::StopNext");
    assert_eq!(bound(button, "shift-tab")[0], "reader_keys::StopPrev");
    assert!(bound(button, "enter").is_empty());
    assert!(bound(button, "space").is_empty());
    // On a link: Return follows it, Space pages the message as a browser does.
    let link = &["Mail", "ReaderStop ReaderLink"][..];
    assert_eq!(bound(link, "enter")[0], "reader_keys::PressLink");
    assert_eq!(bound(link, "space"), ["nimbra::PageDown"]);
    // And the list's keys are as they were, there too.
    for path in [&["Mail"][..], button, link] {
        assert_eq!(bound(path, "j"), ["nimbra::Next"], "{path:?}");
        assert_eq!(bound(path, "e"), ["nimbra::MarkDone"], "{path:?}");
    }
    assert_eq!(bound(&["Mail"], "enter"), ["nimbra::Confirm"]);
    assert_eq!(bound(&["Mail"], "space"), ["nimbra::PageDown"]);
}

#[test]
fn an_email_s_links_are_taken_from_its_page_only_as_web_and_mail_links_within_limits() {
    use crate::webview::{PageLink, page_links};
    let long = "x".repeat(5_000);
    let answer = serde_json::json!([
        [
            "https://example.com/a",
            "  The   agenda \n",
            10.5,
            20,
            80,
            16,
            0
        ],
        ["mailto:ana@example.com", "Ana", 0, 40, 30, 16, 1],
        ["javascript:alert(1)", "Run", 0, 60, 30, 16, 2],
        ["data:text/html,hi", "Data", 0, 80, 30, 16, 3],
        ["https://nimbrapage.localhost/page", "Own", 0, 90, 30, 16, 4],
        ["https://example.com/b", long, 0, 100, 30, 16, 5],
        ["https://example.com/c", "Hidden", 0, 120, 0, 16, 6],
        ["https://example.com/d", "Far", 0, 1e300, 30, 16, 7],
        ["https://example.com/e", "No place", "x", 0, 30, 16, 8],
        "not a link",
    ])
    .to_string();
    // Handed back as it is, or as a JSON string holding it, as WebKit and WebView2 do.
    for said in [
        answer.clone(),
        serde_json::Value::String(answer).to_string(),
    ] {
        let links = page_links(&said);
        assert_eq!(
            links.iter().map(|l| l.index).collect::<Vec<_>>(),
            [0, 1, 5],
            "{links:?}"
        );
        assert_eq!(
            links[0],
            PageLink {
                index: 0,
                href: "https://example.com/a".into(),
                text: "The agenda".into(),
                x: 10.5,
                y: 20.,
                width: 80.,
                height: 16.,
            }
        );
        assert_eq!(links[2].text.chars().count(), 300);
    }
    // However many the page has, no more than 500.
    let many: Vec<_> = (0..2_000)
        .map(|i| serde_json::json!(["https://example.com/", "a", 0, i, 10, 10, i]))
        .collect();
    assert_eq!(
        page_links(&serde_json::Value::Array(many).to_string()).len(),
        500
    );
    assert!(page_links("{\"no\": 1}").is_empty());
    assert!(page_links("garbage").is_empty());
}

#[test]
fn the_page_rings_a_link_from_numbers_alone() {
    let ring = crate::webview::mark_link(Some(3), (124, 92, 255));
    assert!(ring.contains("document.links[3]"), "{ring}");
    assert!(ring.contains("rgb(124,92,255)"), "{ring}");
    // None: the last ring goes, and no link is found at -1.
    assert!(crate::webview::mark_link(None, (0, 0, 0)).contains("document.links[-1]"));
}

/// Puts `text` as the open conversation's note; gives back its key.
fn noted(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, text: &str) -> ThreadKey {
    crate::notes::load();
    let key = nimbra.read_with(cx, |n, _| n.thread_key(&n.mails[n.selected]));
    crate::notes::set(&key.1, &key.0, text, "");
    redraw(cx);
    key
}

#[test]
fn tab_walks_the_note_being_written_and_return_presses_its_buttons() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    let key = noted(&nimbra, cx, "Call back");
    let kept = || crate::notes::get(&key.1, &key.0).map(|n| n.text);

    stroke(cx, "n");
    let tree = A11yTree::of(cx);
    let field = tree.expect("MultilineTextInput", &t!("notes-placeholder"));
    assert_eq!(field.value(), Some("Call back"));
    assert_eq!(tree.focused().map(|n| n.id()), Some(field.id()));
    for name in ["notes-save", "app-cancel", "notes-delete"] {
        tree.expect("Button", &crate::i18n::lookup(name, None));
    }

    for id in ["note-save", "note-cancel", "note-delete"] {
        stroke(cx, "tab");
        assert!(focused(cx).contains(id), "{id}: {}", focused(cx));
    }
    for id in ["note-cancel", "note-save"] {
        stroke(cx, "shift-tab");
        assert!(focused(cx).contains(id), "{id}: {}", focused(cx));
    }
    // Back in the field: typed there, then saved with Return on Save.
    stroke(cx, "shift-tab");
    cx.simulate_input(" today");
    stroke(cx, "tab");
    stroke(cx, "enter");
    assert_eq!(kept().as_deref(), Some("Call back today"));
    assert!(on_window(&nimbra, cx));

    // Esc on a button lets the note go, as in the field.
    stroke(cx, "n");
    stroke(cx, "tab");
    stroke(cx, "escape");
    assert!(nimbra.read_with(cx, |n, _| n.note_edits.is_empty()));
    assert!(on_window(&nimbra, cx));

    // Space on the trash deletes it.
    stroke(cx, "n");
    for _ in 0..3 {
        stroke(cx, "tab");
    }
    stroke(cx, "space");
    assert_eq!(kept(), None);
    assert!(on_window(&nimbra, cx));
}

#[test]
fn a_note_is_read_out_and_its_links_and_edit_button_are_stops() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    let text = "Ask Ana\nsee https://example.com/note then https://example.com/two";
    noted(&nimbra, cx, text);
    let tree = A11yTree::of(cx);
    tree.expect("Note", text);
    assert!(
        tree.all()
            .iter()
            .any(|n| n.label().is_some_and(|l| l.contains("Note: Ask Ana"))),
        "the row says its note: {}",
        tree.dump()
    );
    let stops = walk(&nimbra, cx, "tab");
    let edit = place(&stops, "note-edit");
    assert!(stops[edit + 1].contains("note-link"), "{stops:?}");
    assert!(stops[edit + 2].contains("note-link"), "{stops:?}");
    to(cx, "note-edit");
    stroke(cx, "enter");
    assert_eq!(nimbra.read_with(cx, |n, _| n.note_edits.len()), 1);
}

#[test]
fn a_note_not_saved_stays_with_its_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    crate::notes::load();
    let (row, other) = nimbra.read_with(cx, |n, _| {
        let other = (0..n.mails.len()).find(|&i| i != n.selected);
        (n.selected, other.expect("another conversation"))
    });
    let go = |cx: &mut gpui::VisualTestContext, to: usize| {
        nimbra.update(cx, |n, cx| {
            n.open(to);
            n.open_selected(cx);
        });
        cx.run_until_parked();
        redraw(cx);
    };
    let typed = |cx: &mut gpui::VisualTestContext| {
        A11yTree::of(cx)
            .find("MultilineTextInput", &t!("notes-placeholder"))
            .and_then(|n| n.value().map(str::to_string))
    };

    // Untouched, it goes.
    stroke(cx, "n");
    go(cx, other);
    assert!(nimbra.read_with(cx, |n, _| n.note_edits.is_empty()));
    go(cx, row);

    stroke(cx, "n");
    cx.simulate_input("half a thought");
    go(cx, other);
    assert_eq!(typed(cx), None, "not on another conversation");
    assert!(on_window(&nimbra, cx), "the keys are the list's again");
    go(cx, row);
    assert_eq!(typed(cx).as_deref(), Some("half a thought"));
    // N goes on with it, and Esc in it lets it go.
    stroke(cx, "n");
    assert_eq!(typed(cx).as_deref(), Some("half a thought"));
    stroke(cx, "escape");
    assert_eq!(typed(cx), None);

    // Typed in a window of its own that closes: here again.
    stroke(cx, "o");
    let window = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("a window of its own");
    let mut own = gpui::VisualTestContext::from_window(window.into(), &cx.cx);
    own.update(|window, _| window.activate_window());
    own.run_until_parked();
    screen_reader_on(&mut own);
    redraw(&mut own);
    stroke(&mut own, "n");
    own.simulate_input("from the window");
    stroke(&mut own, "tab");
    assert!(focused(&mut own).contains("note-save"));
    own.update(|window, _| window.remove_window());
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(typed(cx).as_deref(), Some("from the window"));
}

#[cfg(target_os = "linux")]
#[test]
fn text_picked_in_the_reader_is_the_desktops_selection() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    nimbra.update(cx, |n, cx| {
        n.mails[n.selected].body = rich::from_html("<p>Tuesday works for everyone.</p>").into();
        cx.notify();
    });
    redraw(cx);
    let at = nimbra.read_with(cx, |n, _| {
        let layouts = n.reader_layouts.borrow();
        let text = layouts.iter().find(|(_, l)| l.text().contains("Tuesday"));
        let bounds = text.expect("the text").1.bounds();
        point(bounds.left() + px(4.), bounds.top() + px(6.))
    });
    let offered = |cx: &mut gpui::VisualTestContext| {
        cx.update(|_, cx| cx.read_from_primary().and_then(|item| item.text()))
    };
    let let_go = |cx: &mut gpui::VisualTestContext, at, click_count| {
        cx.simulate_event(gpui::MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::none(),
            click_count,
        });
    };
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    let_go(cx, at, 1);
    assert_eq!(offered(cx), None, "a click picks nothing");
    cx.simulate_event(gpui::MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    let_go(cx, at, 2);
    assert_eq!(offered(cx).as_deref(), Some("Tuesday"));
}

#[test]
fn a_selection_held_at_the_conversations_edge_scrolls_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = conversation(&mut app);
    let text: String = (0..80)
        .map(|n| format!("<p>Paragraph {n} of a long email.</p>"))
        .collect();
    nimbra.update(cx, |n, cx| {
        n.mails[n.selected].body = rich::from_html(&text).into();
        cx.notify();
    });
    redraw(cx);
    let scroll = nimbra.read_with(cx, |n, _| n.reader_scroll.clone());
    scroll.set_offset(gpui::Point::default());
    redraw(cx);
    let (view, none) = (scroll.bounds(), Modifiers::none());
    assert!(scroll.max_offset().y > px(600.), "more text than fits");
    // The text's block nearest `y`, as last drawn: a place to press.
    let line = |cx: &mut gpui::VisualTestContext, y: gpui::Pixels| {
        nimbra.read_with(cx, |n, _| {
            let layouts = n.reader_layouts.borrow();
            let near = |l: &gpui::TextLayout| f32::from((l.bounds().center().y - y).abs());
            let (_, layout) = layouts
                .iter()
                .min_by(|(_, a), (_, b)| near(a).total_cmp(&near(b)))
                .expect("text");
            point(layout.bounds().left() + px(20.), layout.bounds().center().y)
        })
    };
    let head = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.reader_selection.as_ref().expect("a selection").head
        })
    };
    // Along a line near the bottom it stays where it is.
    let low = line(cx, view.bottom() - px(20.));
    cx.simulate_mouse_down(low, MouseButton::Left, none);
    cx.simulate_mouse_move(low + point(px(60.), px(2.)), MouseButton::Left, none);
    frames(cx, 4);
    assert_eq!(scroll.offset().y, px(0.));
    cx.simulate_mouse_up(low, MouseButton::Left, none);
    // From the middle to below the pane, and held still there: on to the end, the text that
    // comes into view selected.
    let middle = line(cx, view.center().y);
    cx.simulate_mouse_down(middle, MouseButton::Left, none);
    let below = point(middle.x, view.bottom() + px(30.));
    cx.simulate_mouse_move(below, MouseButton::Left, none);
    let first = head(cx);
    frames(cx, 6);
    let some = scroll.offset().y;
    assert!(some < px(0.), "it scrolls down");
    frames(cx, 30);
    assert!(scroll.offset().y < some, "and on, with the pointer still");
    let on = head(cx);
    assert!(on.block > first.block, "{first:?} to {on:?}");
    for _ in 0..600 {
        if scroll.offset().y == -scroll.max_offset().y {
            break;
        }
        frames(cx, 1);
    }
    frames(cx, 2);
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    assert!(!nimbra.read_with(cx, |n, _| n.reader_drag.1), "over");
    // And back up, until it is let go.
    let above = point(middle.x, view.top() - px(10.));
    cx.simulate_mouse_move(above, MouseButton::Left, none);
    frames(cx, 6);
    let up = scroll.offset().y;
    assert!(up > -scroll.max_offset().y, "it scrolls up");
    cx.simulate_mouse_up(above, MouseButton::Left, none);
    frames(cx, 1);
    let let_go = scroll.offset().y;
    frames(cx, 4);
    assert_eq!(scroll.offset().y, let_go, "let go, it stops");
}

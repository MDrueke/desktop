//! Whether each text of a user flow (`flow_tests`) has the room it needs, for
//! `scripts/flows.sh fit`: a picture that is the approved one says that nothing moved, not
//! that nothing was cut the day it was approved.

use super::*;
use gpui::{Bounds, Painted, Pixels, px};

/// How large the windows are whose texts are looked at.
pub(super) enum Window {
    /// As in the pictures.
    Usual,
    /// As small as they go.
    Smallest,
}

/// Whether the flows are played to look at their texts, in place of drawing them.
pub(super) fn asked() -> Option<Window> {
    match std::env::var("NIMBRA_FLOWS_FIT").ok()?.as_str() {
        "small" => Some(Window::Smallest),
        _ => Some(Window::Usual),
    }
}

/// What is less than this is a letter's own edge.
const SLACK: Pixels = px(1.5);

/// All that the window has painted, as it is now.
fn painted(cx: &mut gpui::VisualTestContext) -> Vec<Painted> {
    // What is still to be drawn is not noted twice.
    cx.cx.update(|cx| cx.draw_test_windows());
    gpui::note_painted();
    // All of it, not only what changed.
    cx.update(|window, _| window.refresh());
    cx.cx.update(|cx| cx.draw_test_windows());
    let this = cx.update(|window, _| window.window_handle().window_id());
    let mut painted = gpui::note_painted();
    painted.retain(|painted| match painted {
        Painted::Text { window, .. } | Painted::Quad { window, .. } => *window == this,
    });
    painted
}

/// Where each text of the window is: what a page scrolled down changes, drawn or not.
pub(super) fn places(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    let texts = painted(cx).into_iter().filter_map(|painted| match painted {
        Painted::Text { text, bounds, .. } => Some(format!("{text} {bounds:?}")),
        Painted::Quad { .. } => None,
    });
    texts.collect()
}

/// Every text of the window as it is now, and what is wrong with where it is.
pub(super) fn texts(cx: &mut gpui::VisualTestContext) -> serde_json::Value {
    let painted = painted(cx);
    let mut texts = Vec::new();
    for (at, one) in painted.iter().enumerate() {
        let Painted::Text {
            text,
            shown,
            rows,
            bounds,
            mask,
            ..
        } = one
        else {
            continue;
        };
        // Further down a page that scrolls, it has to fit too.
        let scrolled = Bounds::from_corners(
            gpui::point(mask.left(), Pixels::MIN),
            gpui::point(mask.right(), Pixels::MAX),
        );
        let there = |row: &Bounds<Pixels>| row.size.width > px(0.) && row.size.height > px(0.);
        if text.trim().is_empty() || !rows.iter().any(|row| there(&row.intersect(&scrolled))) {
            continue;
        }
        let seen: Vec<_> = rows
            .iter()
            .map(|row| row.intersect(mask))
            .filter(there)
            .collect();
        if !seen.is_empty() && seen.iter().all(|row| hidden(row, &painted[at..])) {
            continue;
        }
        let mut wrong = Vec::new();
        let mut is = |what: &str, by: Pixels| {
            if by > SLACK {
                wrong.push(serde_json::json!([what, f32::from(by).round()]));
            }
        };
        let most = |of: &dyn Fn(&Bounds<Pixels>) -> Pixels| {
            rows.iter().map(of).fold(px(0.), |a, b| a.max(b))
        };
        is(
            "cut",
            most(&|row| (mask.left() - row.left()).max(row.right() - mask.right())),
        );
        is("wide", most(&|row| row.size.width - bounds.size.width));
        is(
            "out",
            most(&|row| {
                let Some(under) = under(row, &painted[..at]) else {
                    return px(0.);
                };
                (under.left() - row.left()).max(row.right() - under.right())
            }),
        );
        is("tall", most(&|row| row.bottom() - bounds.bottom()));
        for (later, other) in painted.iter().enumerate().skip(at + 1) {
            let Painted::Text {
                text: over,
                rows,
                mask,
                ..
            } = other
            else {
                continue;
            };
            let both = rows
                .iter()
                .flat_map(|row| {
                    seen.iter()
                        .map(|seen| letters(&row.intersect(mask)).intersect(&letters(seen)))
                })
                .filter(|both| both.size.height > SLACK)
                .find(|both| both.size.width > SLACK && !hidden(both, &painted[at..later]));
            if let Some(both) = both {
                wrong.push(serde_json::json!([
                    "over",
                    f32::from(both.size.width).round(),
                    over
                ]));
            }
        }
        let place = [rows[0].left(), rows[0].top()].map(|at| f32::from(at).round());
        texts.push(serde_json::json!({
            "text": text,
            "shown": (shown != text).then_some(shown),
            "at": place,
            "wrong": wrong,
        }));
    }
    texts.into()
}

/// The tooltips of what was drawn since the last time, whose words go out of their
/// background: each with how far.
pub(super) fn tooltips_out(cx: &mut gpui::VisualTestContext) -> Vec<(String, Pixels)> {
    let mut out: Vec<(String, Pixels)> = Vec::new();
    for tooltip in crate::tooltip::fit::noted() {
        let Some(by) = cx.update(|window, cx| tooltip.out(window, cx)) else {
            continue;
        };
        let words = tooltip.words();
        if !out.iter().any(|(said, _)| *said == words) {
            out.push((words, by));
        }
    }
    out
}

/// What is wrong with the tooltips of `texts`' window, as `texts` says it.
pub(super) fn tooltips(cx: &mut gpui::VisualTestContext) -> Vec<serde_json::Value> {
    let out = tooltips_out(cx).into_iter().map(|(words, by)| {
        serde_json::json!({
            "text": words,
            "shown": null,
            "at": null,
            "wrong": [["tooltip", f32::from(by).round()]],
        })
    });
    out.collect()
}

/// Whether something is wrong with one of these `texts`.
pub(super) fn any_wrong(texts: &serde_json::Value) -> bool {
    let is_wrong =
        |text: &serde_json::Value| text["wrong"].as_array().is_some_and(|w| !w.is_empty());
    texts
        .as_array()
        .is_some_and(|texts| texts.iter().any(is_wrong))
}

/// A line without the space above and below its letters.
fn letters(row: &Bounds<Pixels>) -> Bounds<Pixels> {
    let space = row.size.height * 0.2;
    Bounds::from_corners(
        gpui::point(row.left(), row.top() + space),
        gpui::point(row.right(), row.bottom() - space),
    )
}

/// The button, pill or card a line was drawn in: the last thing drawn under its middle or its
/// start, whichever is smaller, as a line that is out of its button has one of them there.
fn under(row: &Bounds<Pixels>, before: &[Painted]) -> Option<Bounds<Pixels>> {
    let start = gpui::point(row.left() + SLACK, row.center().y);
    [start, row.center()]
        .into_iter()
        .filter_map(|point| {
            before.iter().rev().find_map(|painted| match painted {
                Painted::Quad { bounds, mask, .. } if bounds.intersect(mask).contains(&point) => {
                    Some(*bounds)
                }
                _ => None,
            })
        })
        .min_by(|a, b| f32::from(a.size.width).total_cmp(&f32::from(b.size.width)))
}

/// Whether something painted later is over all of it.
fn hidden(row: &Bounds<Pixels>, later: &[Painted]) -> bool {
    later.iter().any(|painted| match painted {
        Painted::Quad {
            bounds,
            mask,
            opaque: true,
            ..
        } => bounds.intersect(mask).intersect(row) == *row,
        _ => false,
    })
}

/// What is wrong with the texts of `drawn`, each with its text.
fn wrong_in(cx: &mut gpui::TestAppContext, drawn: fn() -> gpui::Div) -> Vec<(String, String)> {
    struct Drawn(fn() -> gpui::Div);
    impl gpui::Render for Drawn {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div()
                .size_full()
                .text_size(px(14.))
                .line_height(px(20.))
                .child((self.0)())
        }
    }
    cx.update(|cx| cx.hold_test_draws(true));
    let (_, cx) = cx.add_window_view(|_, _| Drawn(drawn));
    let texts = texts(cx);
    let mut wrong = Vec::new();
    for text in texts.as_array().expect("texts") {
        for what in text["wrong"].as_array().expect("what is wrong") {
            let said = |said: &serde_json::Value| said.as_str().unwrap_or_default().to_string();
            wrong.push((said(&text["text"]), said(&what[0])));
        }
    }
    assert!(!texts.as_array().expect("texts").is_empty(), "nothing seen");
    wrong
}

#[gpui::test]
fn sees_a_text_without_the_room_it_needs(cx: &mut gpui::TestAppContext) {
    let kinds = |wrong: Vec<(String, String)>| -> Vec<String> {
        wrong.into_iter().map(|(_, what)| what).collect()
    };
    // Cut by what it is in.
    let cut = kinds(wrong_in(cx, || {
        gpui::div().w(px(80.)).overflow_hidden().child(
            gpui::div()
                .flex_none()
                .whitespace_nowrap()
                .child("Déposez des fichiers ici pour les joindre"),
        )
    }));
    assert!(cut.contains(&"cut".to_string()), "{cut:?}");
    // Out of its button.
    let out = kinds(wrong_in(cx, || {
        gpui::div().w(px(80.)).bg(gpui::red()).child(
            gpui::div()
                .whitespace_nowrap()
                .child("Déposez des fichiers ici pour les joindre"),
        )
    }));
    assert!(out.contains(&"out".to_string()), "{out:?}");
    // Two lines where there is room for one.
    let tall = kinds(wrong_in(cx, || {
        gpui::div()
            .w(px(120.))
            .child(
                gpui::div()
                    .h(px(20.))
                    .child("Déposez des fichiers ici pour les joindre"),
            )
            .child("Annuler")
    }));
    assert!(tall.contains(&"over".to_string()), "{tall:?}");
}

#[gpui::test]
fn has_nothing_to_say_of_a_text_that_fits(cx: &mut gpui::TestAppContext) {
    let wrong = wrong_in(cx, || {
        gpui::div()
            .w(px(300.))
            .bg(gpui::red())
            .child("Annuler")
            .child(
                gpui::div()
                    .w(px(100.))
                    .truncate()
                    .child("Un texte raccourci exprès"),
            )
            // Under a menu, not beside it.
            .child(
                gpui::div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(px(100.))
                    .bg(gpui::blue())
                    .child("Menu"),
            )
    });
    assert!(wrong.is_empty(), "{wrong:?}");
}

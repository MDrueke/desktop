//! Increased contrast (`Theme::heightened`) and a Windows contrast theme (`Theme::forced`):
//! every theme's text reaches `HIGH_TEXT_CONTRAST` and its lines `NON_TEXT_CONTRAST`
//! wherever they are drawn, and a contrast theme's colours are the interface's.

use super::*;
use crate::color_rules::Tint;
use crate::display_prefs::{Contrast, DisplayPrefs};
use crate::integration::{DisplayOptions, ForcedColors, set_display_options_for_tests};

/// Every preset and Custom (as a person starts it, and copied from presets), light and
/// dark, built without the app's globals.
fn every_theme() -> Vec<(String, Theme)> {
    let mut themes = Vec::new();
    for colors in Colors::ALL.into_iter().filter(|c| *c != Colors::Custom) {
        for dark in [false, true] {
            themes.push((format!("{colors:?} {dark}"), Theme::of_colors(colors, dark)));
        }
    }
    for from in [
        None,
        Some(Colors::Nimbra),
        Some(Colors::One),
        Some(Colors::Nord),
        Some(Colors::Catppuccin),
        Some(Colors::TokyoNight),
        Some(Colors::Gruvbox),
        Some(Colors::RosePine),
    ] {
        let custom = from.map(custom_from).unwrap_or_default();
        for dark in [false, true] {
            let side = if dark { &custom.dark } else { &custom.light };
            themes.push((
                format!("Custom from {from:?} {dark}"),
                Theme::of_custom(side, dark),
            ));
        }
    }
    themes
}

#[test]
fn increased_contrast_brings_every_theme_to_seven_to_one() {
    let mut failures = Vec::new();
    let mut check = |what: String, ratio: f32, least: f32| {
        if ratio < least - 0.005 {
            failures.push(format!("{what}: {ratio:.2} < {least}"));
        }
    };
    for (name, base) in every_theme() {
        let t = base.heightened();
        assert!(t.heightened);
        let opaque = |c: Hsla| Hsla { a: 1., ..c };
        let sidebar = opaque(t.sidebar);
        // Opaque, glass or not: the desktop no longer shows through.
        assert_eq!(t.sidebar.a, 1., "{name}");
        let mut grounds = Vec::new();
        for (ground, behind) in [
            ("window", t.surface),
            ("raised", t.raised),
            ("sidebar", sidebar),
        ] {
            grounds.push((ground.to_string(), behind));
            grounds.push((format!("hovered {ground}"), over(t.hover, behind)));
            grounds.push((format!("selected on {ground}"), over(t.selected, behind)));
        }
        for (role, ink) in [
            ("text", t.text),
            ("text2", t.text2),
            ("text3", t.text3),
            ("faint", t.faint),
        ] {
            for (ground, behind) in &grounds {
                check(
                    format!("{name} {role} on {ground}"),
                    contrast(ink, *behind),
                    HIGH_TEXT_CONTRAST,
                );
            }
        }
        for (ground, behind) in [
            ("window", t.surface),
            ("raised", t.raised),
            ("sidebar", sidebar),
        ] {
            for (role, line) in [
                ("border", t.border),
                ("border_strong", t.border_strong),
                ("control edge", t.control_edge),
                ("key's edge", t.kbd_border),
            ] {
                check(
                    format!("{name} {role} on {ground}"),
                    contrast(over(line, behind), behind),
                    NON_TEXT_CONTRAST,
                );
            }
            check(
                format!("{name} focus on {ground}"),
                contrast(t.focus, behind),
                TEXT_CONTRAST,
            );
            check(
                format!("{name} error on {ground}"),
                contrast(t.error, behind),
                HIGH_TEXT_CONTRAST,
            );
        }
        check(
            format!("{name} sidebar counts"),
            contrast(t.accent_text, sidebar),
            HIGH_TEXT_CONTRAST,
        );
        // The sidebar's own text, on it, and as `in_sidebar` draws it (again).
        let side = t.in_sidebar();
        assert!(side.heightened);
        for (role, ink) in [
            ("text", side.text),
            ("text3", side.text3),
            ("faint", side.faint),
        ] {
            for (ground, behind) in [
                ("sidebar", sidebar),
                ("hovered sidebar", over(side.hover, sidebar)),
                ("selected on sidebar", over(side.selected, sidebar)),
            ] {
                check(
                    format!("{name} sidebar {role} on {ground}"),
                    contrast(ink, behind),
                    HIGH_TEXT_CONTRAST,
                );
            }
        }
        check(
            format!("{name} sidebar line"),
            contrast(over(side.border, sidebar), sidebar),
            NON_TEXT_CONTRAST,
        );
        // Worked out again, it is the same: washes don't deepen twice.
        assert_eq!(side.in_sidebar().selected.a, side.selected.a, "{name}");
        // An account's colour on the sidebar keeps to it too.
        let account = t.with_account_color(Some("#f2c94c"));
        check(
            format!("{name} account counts"),
            contrast(account.accent_text, sidebar),
            HIGH_TEXT_CONTRAST,
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn increased_contrast_keeps_what_already_reads_and_the_colours_chosen() {
    for (name, base) in every_theme() {
        let t = base.heightened();
        // The accent and what it marks stay the theme's own.
        assert_eq!(t.violet, base.violet, "{name}");
        assert_eq!(t.tints, base.tints, "{name}");
        // A preset's text already past it on every ground keeps its colour.
        if name.starts_with("Mono") {
            assert_eq!(t.text, base.text, "{name}");
        }
        // Levels of text stay in order: none brighter than the text itself.
        for ink in [t.text2, t.text3, t.faint] {
            assert!(
                contrast(ink, t.surface) <= contrast(t.text, t.surface) + 0.01,
                "{name}"
            );
        }
    }
}

#[test]
fn contrast_follows_the_system_or_the_choice_in_settings() {
    assert!(!Theme::of(false).heightened);
    set_display_options_for_tests(DisplayOptions {
        increase_contrast: true,
        ..Default::default()
    });
    let t = Theme::of(false);
    assert!(t.heightened);
    assert!(contrast(t.faint, t.surface) >= HIGH_TEXT_CONTRAST - 0.005);
    set_display_options_for_tests(DisplayOptions::default());
    assert!(!Theme::of(true).heightened);
    crate::display_prefs::set(DisplayPrefs {
        contrast: Contrast::Increased,
        ..DisplayPrefs::default()
    });
    assert!(Theme::of(true).heightened);
    crate::display_prefs::set(DisplayPrefs::default());
    assert!(!Theme::of(true).heightened);
}

#[test]
fn a_windows_contrast_theme_draws_the_interface_in_its_colours() {
    // Windows' Night sky and Desert.
    let night = ForcedColors {
        window: 0x000000,
        text: 0xffffff,
        button: 0x202020,
        highlight: 0xd6b4fd,
        highlight_text: 0x2b2b2b,
        link: 0x8080ff,
        disabled: 0xa6a6a6,
    };
    let desert = ForcedColors {
        window: 0xfffaef,
        text: 0x3d3d3d,
        button: 0xfffaef,
        highlight: 0x903909,
        highlight_text: 0xfff5e3,
        link: 0x1c5e75,
        disabled: 0x676767,
    };
    for (colors, dark) in [(night, true), (desert, false)] {
        let t = Theme::forced(colors);
        assert_eq!(t.dark, dark);
        assert_eq!(t.surface, c(colors.window, 1.));
        assert_eq!(t.sidebar, c(colors.button, 1.));
        for ink in [
            t.text,
            t.text2,
            t.text3,
            t.faint,
            t.error,
            t.control_edge,
            t.border,
        ] {
            assert_eq!(ink, c(colors.text, 1.));
        }
        assert_eq!(t.focus, c(colors.highlight, 1.));
        assert!(t.mono && t.side_plain && t.heightened);
        // The interface asks for it while the theme is on, with its buttons and links.
        set_display_options_for_tests(DisplayOptions {
            increase_contrast: true,
            forced_colors: Some(colors),
            ..Default::default()
        });
        let shown = Theme::of(!dark);
        assert_eq!(shown.surface, t.surface);
        assert_eq!(primary_button(), (colors.highlight, colors.highlight));
        assert_eq!(primary_words(), c(colors.highlight_text, 1.));
        assert_eq!(shown.link(), c(colors.link, 1.));
        set_display_options_for_tests(DisplayOptions::default());
    }
    assert_eq!(primary_words(), gpui::white());
}

/// The grounds a tinted row's words sit on: the row, under the pointer, selected and both,
/// then a note's pill, drawn on the plain surface of `base` (the theme before it was tinted).
fn tinted_grounds(base: &Theme, t: &Theme) -> Vec<Hsla> {
    let note = over(crate::notes::colors(base, None).0, base.surface);
    vec![
        t.surface,
        over(t.hover, t.surface),
        over(t.selected, t.surface),
        over(t.hover, over(t.selected, t.surface)),
        note,
    ]
}

/// Every theme's tinted rows' words at `words` on `tinted_grounds` and marks at `marks` on
/// its four row grounds; what fails, with theme, tint, role and ground, and the least ratio
/// of each role is printed (`--nocapture`).
fn tinted_failures(themes: Vec<(String, Theme)>, words: f32, marks: f32) -> Vec<String> {
    let mut failures = Vec::new();
    let mut lowest: Vec<(&str, f32, String)> = Vec::new();
    for (name, base) in themes {
        for tint in Tint::ALL {
            let t = base.tinted(tint).expect("tints outside a contrast theme");
            let grounds = tinted_grounds(&base, &t);
            for (role, ink, least, count) in [
                ("text", t.text, words, 5),
                ("text2", t.text2, words, 5),
                ("text3", t.text3, words, 5),
                ("faint", t.faint, words, 5),
                ("violet", t.violet, marks, 4),
                ("amber", t.amber, marks, 4),
                ("focus", t.focus, marks, 4),
            ] {
                for (n, ground) in grounds.iter().take(count).enumerate() {
                    let ratio = contrast(ink, *ground);
                    match lowest.iter_mut().find(|l| l.0 == role) {
                        Some(l) if l.1 <= ratio => {}
                        Some(l) => *l = (role, ratio, format!("{name} {tint:?}")),
                        None => lowest.push((role, ratio, format!("{name} {tint:?}"))),
                    }
                    if ratio < least - 0.005 {
                        failures.push(format!(
                            "{name} {tint:?} {role} on ground {n}: {ratio:.2} < {least}"
                        ));
                    }
                }
            }
        }
    }
    for (role, ratio, who) in lowest {
        println!("least {role} {ratio:.2} ({who})");
    }
    failures
}

#[test]
fn a_tinted_rows_words_and_marks_read_in_every_theme() {
    let failures = tinted_failures(every_theme(), TEXT_CONTRAST, NON_TEXT_CONTRAST);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn increased_contrast_brings_tinted_rows_to_seven_to_one() {
    let heightened = every_theme()
        .into_iter()
        .map(|(name, base)| (name, base.heightened()))
        .collect();
    // Marks at 3:1 as ever.
    let failures = tinted_failures(heightened, HIGH_TEXT_CONTRAST, NON_TEXT_CONTRAST);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    for (name, base) in every_theme() {
        for tint in Tint::ALL {
            let t = base.heightened().tinted(tint).unwrap();
            assert!(t.heightened, "{name} {tint:?}");
            for ground in tinted_grounds(&base.heightened(), &t) {
                for (role, line) in [("border", t.border), ("control edge", t.control_edge)] {
                    let ratio = contrast(over(line, ground), ground);
                    assert!(
                        ratio >= NON_TEXT_CONTRAST - 0.005,
                        "{name} {tint:?} {role}: {ratio:.2}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_contrast_theme_has_no_tints() {
    let desert = ForcedColors {
        window: 0xfffaef,
        text: 0x3d3d3d,
        button: 0xfffaef,
        highlight: 0x903909,
        highlight_text: 0xfff5e3,
        link: 0x1c5e75,
        disabled: 0x676767,
    };
    set_display_options_for_tests(DisplayOptions {
        increase_contrast: true,
        forced_colors: Some(desert),
        ..Default::default()
    });
    for tint in Tint::ALL {
        assert!(Theme::forced(desert).tinted(tint).is_none(), "{tint:?}");
        assert!(
            Theme::of_colors(Colors::Nimbra, false)
                .tinted(tint)
                .is_none()
        );
    }
    set_display_options_for_tests(DisplayOptions::default());
    assert!(
        Theme::of_colors(Colors::Nimbra, false)
            .tinted(Tint::Red)
            .is_some()
    );
}

#[test]
fn the_tints_are_the_designs() {
    let hues = [
        (Tint::Red, 0xe5484d, 0xff6369),
        (Tint::Orange, 0xf76b15, 0xff8b3e),
        (Tint::Yellow, 0xe2a336, 0xf5c451),
        (Tint::Green, 0x30a46c, 0x3dd68c),
        (Tint::Teal, 0x12a594, 0x0bd8b6),
        (Tint::Blue, 0x3e7bfa, 0x70a7ff),
        (Tint::Purple, 0x8e4ec6, 0xbf7af0),
        (Tint::Pink, 0xd6409f, 0xff7ab6),
    ];
    for (dark, mix) in [(false, 0.10), (true, 0.14)] {
        let base = Theme::of_colors(Colors::Nimbra, dark);
        for (tint, light_hex, dark_hex) in hues {
            let hex = if dark { dark_hex } else { light_hex };
            let hue = c(hex, 1.);
            assert_eq!(base.tint_hue(tint), hue, "{tint:?} dark {dark}");
            let t = base.tinted(tint).unwrap();
            assert_eq!(
                t.surface,
                mixed(base.surface, hue, mix),
                "{tint:?} dark {dark}"
            );
        }
    }
}

/// How far a selected tinted row is from its own ground, against how far a selected plain
/// row is from its: no less than 0.6 of it. What fails, and the least share (printed).
fn selected_failures(themes: Vec<(String, Theme)>) -> Vec<String> {
    let distance = |a: Hsla, b: Hsla| {
        let (a, b) = (gpui::Rgba::from(a), gpui::Rgba::from(b));
        ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
    };
    let mut failures = Vec::new();
    let mut least = (f32::MAX, String::new());
    for (name, base) in themes {
        let plain = distance(over(base.selected, base.surface), base.surface);
        for tint in Tint::ALL {
            let t = base.tinted(tint).unwrap();
            let tinted = distance(over(t.selected, t.surface), t.surface);
            if tinted / plain < least.0 {
                least = (tinted / plain, format!("{name} {tint:?}"));
            }
            if tinted < 0.6 * plain {
                failures.push(format!("{name} {tint:?}: {tinted:.4} < 0.6 x {plain:.4}"));
            }
        }
    }
    println!("least selected share {:.2} ({})", least.0, least.1);
    failures
}

#[test]
fn a_selected_tinted_row_is_as_clear_as_a_selected_plain_one() {
    let failures = selected_failures(every_theme());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_selected_tinted_row_is_as_clear_with_increased_contrast() {
    let heightened = every_theme()
        .into_iter()
        .map(|(name, base)| (name, base.heightened()))
        .collect();
    let failures = selected_failures(heightened);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_tinted_theme_keeps_what_the_theme_asked_with_has() {
    // What a tint does not touch is the asking theme's own, whatever one was asked before.
    let base = Theme::of_colors(Colors::Nimbra, false);
    let first = base.tinted(Tint::Red).unwrap();
    let other = Theme {
        error: c(0x123456, 1.),
        sidebar: c(0x654321, 1.),
        mono: !base.mono,
        ..base
    };
    let second = other.tinted(Tint::Red).unwrap();
    assert_eq!(second.error, other.error);
    assert_eq!(second.sidebar, other.sidebar);
    assert_eq!(second.mono, other.mono);
    assert_ne!(first.error, second.error);
    assert_eq!(second.surface, first.surface);
    // A change of what it works from is a new result.
    let dark = Theme::of_colors(Colors::Nimbra, true)
        .tinted(Tint::Red)
        .unwrap();
    assert_ne!(dark.surface, first.surface);
}

/// Every theme, and every theme with increased contrast.
fn every_theme_twice() -> Vec<(String, Theme)> {
    every_theme()
        .into_iter()
        .flat_map(|(name, base)| {
            let heightened = (format!("{name} increased"), base.heightened());
            [(name, base), heightened]
        })
        .collect()
}

#[test]
fn found_words_read_on_their_solid_fill_on_a_tinted_row() {
    let mut least = f32::MAX;
    for (name, base) in every_theme_twice() {
        for tint in Tint::ALL {
            let (words, fill) = base.tinted(tint).unwrap().found();
            assert_eq!(fill, base.tint_hue(Tint::Yellow), "{name} {tint:?}");
            assert_eq!(fill.a, 1., "{name} {tint:?}");
            let ratio = contrast(words, fill);
            assert!(ratio >= HIGH_TEXT_CONTRAST, "{name} {tint:?}: {ratio:.2}");
            least = least.min(ratio);
        }
    }
    println!("least found {least:.2}");
}

/// A snooze time on its chip, over the row at rest, under the pointer, selected and both.
/// The chip has its usual fill unless no words could reach the ratio on that.
#[test]
fn snooze_times_read_on_a_tinted_row() {
    let mut failures = Vec::new();
    let mut faded = Vec::new();
    let mut least = [f32::MAX; 2];
    for (name, base) in every_theme_twice() {
        let ratio = if base.heightened {
            HIGH_TEXT_CONTRAST
        } else {
            TEXT_CONTRAST
        };
        let strongest = c(if base.dark { 0xffffff } else { 0x000000 }, 1.);
        for tint in Tint::ALL {
            let t = base.tinted(tint).unwrap();
            let (fill, words) = t.snooze();
            let grounds = &tinted_grounds(&base, &t)[..4];
            let lowest = |words: Hsla, fill: Hsla| {
                grounds
                    .iter()
                    .map(|ground| contrast(words, over(fill, *ground)))
                    .fold(f32::MAX, f32::min)
            };
            let reached = lowest(words, fill);
            let kept = &mut least[usize::from(base.heightened)];
            *kept = kept.min(reached);
            if reached < ratio - 0.005 {
                failures.push(format!("{name} {tint:?}: {reached:.2} < {ratio}"));
            }
            let usual = t.amber.opacity(SNOOZE_FILL);
            if fill != usual {
                faded.push(format!("{name} {tint:?} {:.2}", fill.a));
                if fill.a > SNOOZE_FILL || lowest(strongest, usual) >= ratio {
                    failures.push(format!("{name} {tint:?}: faded for nothing"));
                }
            }
        }
    }
    println!("least snooze {least:.2?}; faded:\n{}", faded.join("\n"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_plain_rows_snooze_times_are_as_they_were() {
    for (name, t) in every_theme_twice() {
        assert!(t.snooze() == (t.amber.opacity(0.14), t.amber), "{name}");
    }
}

/// The edge of an open or picked row shows against the row and against the plain list beside
/// it, in every theme.
#[test]
fn the_open_rows_edge_shows() {
    let mut failures = Vec::new();
    let mut in_text = Vec::new();
    let mut least = (f32::MAX, String::new());
    for (name, base) in every_theme_twice() {
        let tinted = Tint::ALL.map(|tint| (format!("{name} {tint:?}"), base.tinted(tint).unwrap()));
        for (who, t) in [(format!("{name} plain"), base)].into_iter().chain(tinted) {
            let edge = t.row_edge();
            assert_eq!(edge.a, 1., "{who}");
            if edge != t.violet {
                assert_eq!(edge, t.text, "{who}");
                in_text.push(who.clone());
            }
            for ground in [over(t.selected, t.surface), base.surface] {
                let ratio = contrast(edge, ground);
                if ratio < least.0 {
                    least = (ratio, who.clone());
                }
                if ratio < NON_TEXT_CONTRAST - 0.005 {
                    failures.push(format!("{who}: {ratio:.2}"));
                }
            }
        }
    }
    println!(
        "least edge {:.2} ({}); in text: {in_text:?}",
        least.0, least.1
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // An accent that would not show there gives way to the text's colour.
    let base = Theme::of_colors(Colors::Nimbra, true).heightened();
    let unseen = Theme {
        violet: base.surface,
        ..base
    };
    assert_eq!(unseen.row_edge(), base.text);
}

/// The file chosen in Files flashes in the list's selected wash over its attachment card
/// (`reading::file_flash`).
#[test]
fn a_flashed_attachments_words_read_in_every_theme() {
    for (name, t) in every_theme() {
        let card = over(t.hover, t.surface);
        let flashed = over(t.selected, card);
        for (role, ink) in [("name", t.text), ("size", t.text3)] {
            let ratio = contrast(ink, flashed);
            assert!(ratio >= TEXT_CONTRAST - 0.005, "{name} {role}: {ratio:.2}");
        }
        assert!(contrast(flashed, card) > 1.05, "{name}: it shows");
    }
}

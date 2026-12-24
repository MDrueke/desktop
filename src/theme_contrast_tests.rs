//! Increased contrast (`Theme::heightened`) and a Windows contrast theme (`Theme::forced`):
//! every theme's text reaches `HIGH_TEXT_CONTRAST` and its lines `NON_TEXT_CONTRAST`
//! wherever they are drawn, and a contrast theme's colours are the interface's.

use super::*;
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

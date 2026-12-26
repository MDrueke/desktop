//! GPUI's keystrokes as WPE WebKit takes them (the emails' views and the editor's): an X
//! keysym (`keyval`), which gives the page `event.key` and drives WebKit's own editing keys
//! (arrows, Home, Ctrl+Z…), and a hardware keycode (XKB's, evdev's plus 8), which gives the
//! page `event.code`.
//!
//! GPUI does not say which physical key was pressed, so the keycode is the one the key has
//! on a US keyboard: right for letters and digits on the Latin layouts, which is what the
//! editor's shortcuts read (`pressed` in `src/editor.html` goes by `event.code`).

use gpui::Keystroke;

/// A key for `wpe_event_keyboard_new`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WpeKey {
    /// The X keysym.
    pub keyval: u32,
    /// XKB keycode (evdev + 8); 0 when the key has none on a US keyboard.
    pub keycode: u32,
}

/// WPE's modifier bits (`WPEModifiers`).
pub const CONTROL: u32 = 1 << 0;
pub const SHIFT: u32 = 1 << 1;
pub const ALT: u32 = 1 << 2;
pub const META: u32 = 1 << 3;

/// The modifiers of `keystroke` as WPE's bits. `shift` is whether Shift is held: GPUI
/// leaves it out of keystrokes for symbols (Shift+7 is "&"), and the page needs it.
pub fn modifiers(keystroke: &Keystroke, shift: bool) -> u32 {
    let m = &keystroke.modifiers;
    let mut bits = 0;
    if m.control {
        bits |= CONTROL;
    }
    if shift || m.shift {
        bits |= SHIFT;
    }
    if m.alt {
        bits |= ALT;
    }
    if m.platform {
        bits |= META;
    }
    bits
}

/// What a key-down sends WebKit (`None`: nothing, GPUI's input handler gets what it types).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyDown {
    pub key: WpeKey,
    pub modifiers: u32,
    /// The text the key ends a composition with (the second key of a dead-key sequence):
    /// the input method commits it in place of the key's own.
    pub ends: Option<String>,
}

/// The key-down for `keystroke`, `shift` as in [`modifiers`], `composing` whether the input
/// method is composing.
pub fn key_down(keystroke: &Keystroke, shift: bool, composing: bool) -> Option<KeyDown> {
    let m = &keystroke.modifiers;
    let plain = !m.control && !m.alt && !m.platform;
    // A character key that types nothing is the first of a dead-key sequence (GPUI names
    // it by what it shows, "'" for ´): the input method composes it, WebKit must not type it.
    if plain && keystroke.key_char.is_none() && named(&keystroke.key).is_none() {
        return None;
    }
    let key = wpe_key(keystroke, shift)?;
    Some(KeyDown {
        key,
        modifiers: modifiers(keystroke, shift),
        ends: (plain && composing)
            .then(|| keystroke.key_char.clone())
            .flatten(),
    })
}

/// The key WPE should get for `keystroke`, `shift` as in [`modifiers`]; `None` for one it
/// has no key for.
pub fn wpe_key(keystroke: &Keystroke, shift: bool) -> Option<WpeKey> {
    let key = keystroke.key.as_str();
    let shift = shift || keystroke.modifiers.shift;
    if let Some(found) = named(key) {
        return Some(found);
    }
    // What the key types, as the keysym: its character when it types one (with Shift,
    // AltGr or a compose sequence applied), else the key's own, as Shift makes it.
    let m = &keystroke.modifiers;
    let typed = (!m.control && !m.alt && !m.platform)
        .then_some(keystroke.key_char.as_deref())
        .flatten()
        .and_then(single);
    // A composed key is named by its keysym ("eacute"): it has a character, not a key.
    let base = single(key);
    let c = match (typed, base) {
        (Some(c), _) => c,
        (None, Some(base)) if shift => base.to_uppercase().next().unwrap_or(base),
        (None, Some(base)) => base,
        (None, None) => return None,
    };
    Some(WpeKey {
        keyval: keysym_for_char(c),
        keycode: base
            .and_then(|base| us_keycode(base.to_ascii_lowercase()))
            .unwrap_or(0),
    })
}

/// The one character of `text`, if it has exactly one.
fn single(text: &str) -> Option<char> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

/// Whether `keystroke` pastes (Ctrl+V, Shift+Insert): the system's clipboard is put in
/// WebKit's first. Ctrl+Shift+V is the editor's own Paste without formatting.
pub fn pastes(keystroke: &Keystroke) -> bool {
    let m = &keystroke.modifiers;
    match keystroke.key.as_str() {
        "v" => m.control && !m.shift && !m.alt && !m.platform,
        "insert" => m.shift && !m.control && !m.alt && !m.platform,
        _ => false,
    }
}

/// Whether a key pressed in the text is the app's all the same: Quit's, or Settings' as set in
/// Settings › Shortcuts. Never one that types.
pub fn is_apps(keystroke: &Keystroke, cx: &gpui::App) -> bool {
    let m = &keystroke.modifiers;
    if !(m.control || m.alt || m.platform) {
        return false;
    }
    let bound = cx.all_bindings_for_input(std::slice::from_ref(keystroke));
    bound.iter().any(|binding| {
        let action = binding.action().as_any();
        action.is::<crate::app::Quit>() || action.is::<crate::app::OpenSettings>()
    })
}

/// The keysym for a character: Latin-1 ones are their own code, any other is Unicode's
/// keysym range (0x1000000 plus the code point), as `xkb_utf32_to_keysym` falls back to.
pub fn keysym_for_char(c: char) -> u32 {
    let code = c as u32;
    match code {
        0x20..=0x7e | 0xa0..=0xff => code,
        _ => 0x0100_0000 | code,
    }
}

/// Keys GPUI names (`keystroke_from_xkb`): their keysyms and keycodes.
fn named(key: &str) -> Option<WpeKey> {
    let (keyval, keycode) = match key {
        "backspace" => (0xff08, 22),
        "tab" => (0xff09, 23),
        "enter" => (0xff0d, 36),
        "escape" => (0xff1b, 9),
        "space" => (0x20, 65),
        "delete" => (0xffff, 119),
        "insert" => (0xff63, 118),
        "home" => (0xff50, 110),
        "left" => (0xff51, 113),
        "up" => (0xff52, 111),
        "right" => (0xff53, 114),
        "down" => (0xff54, 116),
        "pageup" => (0xff55, 112),
        "pagedown" => (0xff56, 117),
        "end" => (0xff57, 115),
        "menu" => (0xff67, 135),
        // Dead keys, the first of a compose sequence: the page sees "Dead".
        "dead_grave" => (0xfe50, 0),
        "dead_acute" => (0xfe51, 0),
        "dead_circumflex" => (0xfe52, 0),
        "dead_tilde" => (0xfe53, 0),
        "dead_diaeresis" => (0xfe57, 0),
        "dead_cedilla" => (0xfe5b, 0),
        _ => {
            let n: u32 = key.strip_prefix('f')?.parse().ok()?;
            if !(1..=24).contains(&n) {
                return None;
            }
            // F1 to F10 sit together, F11 and F12 apart, and F13 up after them.
            let keycode = match n {
                1..=10 => 66 + n,
                11 => 95,
                12 => 96,
                _ => 191 + (n - 13),
            };
            (0xffbd + n, keycode)
        }
    };
    Some(WpeKey { keyval, keycode })
}

/// The keycode of the US key that types `c`, with or without Shift.
fn us_keycode(c: char) -> Option<u32> {
    const ROWS: [(&str, &str, u32); 4] = [
        ("1234567890-=", "!@#$%^&*()_+", 10),
        ("qwertyuiop[]", "QWERTYUIOP{}", 24),
        ("asdfghjkl;'`", "ASDFGHJKL:\"~", 38),
        ("\\zxcvbnm,./", "|ZXCVBNM<>?", 51),
    ];
    ROWS.iter().find_map(|(plain, shifted, first)| {
        plain
            .chars()
            .position(|k| k == c)
            .or_else(|| shifted.chars().position(|k| k == c))
            .map(|i| first + i as u32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(spelled: &'static str) -> Keystroke {
        Keystroke::parse(spelled).unwrap()
    }

    /// `spelled` with what it types, as GPUI reports a key press.
    fn typing(spelled: &'static str, typed: &str) -> Keystroke {
        let mut k = key(spelled);
        k.key_char = Some(typed.into());
        k
    }

    #[test]
    fn quit_and_settings_are_the_apps_in_the_text_wherever_settings_is() {
        use crate::app::{Compose, OpenSettings, Quit};
        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            cx.bind_keys([
                gpui::KeyBinding::new("ctrl-q", Quit, None),
                gpui::KeyBinding::new("ctrl-;", OpenSettings, None),
                gpui::KeyBinding::new("s", OpenSettings, None),
                gpui::KeyBinding::new("ctrl-n", Compose, None),
            ]);
            assert!(is_apps(&key("ctrl-q"), cx) && is_apps(&key("ctrl-;"), cx));
            // Typed, or the page's.
            for other in ["s", "q", "ctrl-n", "ctrl-,", "ctrl-b", "ctrl-shift-q"] {
                assert!(!is_apps(&key(other), cx), "{other}");
            }
        });
    }

    #[test]
    fn letters_type_themselves_on_their_us_keys() {
        assert_eq!(
            wpe_key(&typing("a", "a"), false),
            Some(WpeKey {
                keyval: 'a' as u32,
                keycode: 38
            })
        );
        assert_eq!(
            wpe_key(&typing("shift-a", "A"), true),
            Some(WpeKey {
                keyval: 'A' as u32,
                keycode: 38
            })
        );
        assert_eq!(wpe_key(&typing("z", "z"), false).unwrap().keycode, 52);
        assert_eq!(wpe_key(&typing("q", "q"), false).unwrap().keycode, 24);
        assert_eq!(wpe_key(&typing("m", "m"), false).unwrap().keycode, 58);
    }

    #[test]
    fn shortcuts_keep_their_letter_and_key() {
        // Ctrl+B, Ctrl+I, Ctrl+Z: the letter's own keysym, never a control character.
        for (spelled, letter, code) in [
            ("ctrl-b", 'b', 56),
            ("ctrl-i", 'i', 31),
            ("ctrl-z", 'z', 52),
            ("ctrl-y", 'y', 29),
        ] {
            assert_eq!(
                wpe_key(&key(spelled), false),
                Some(WpeKey {
                    keyval: letter as u32,
                    keycode: code
                }),
                "{spelled}"
            );
        }
        // Ctrl+Shift+Z is redo: the capital, as X gives it.
        assert_eq!(
            wpe_key(&key("ctrl-shift-z"), true).unwrap().keyval,
            'Z' as u32
        );
        assert_eq!(modifiers(&key("ctrl-shift-z"), true), CONTROL | SHIFT);
    }

    #[test]
    fn shifted_symbols_keep_shift_and_their_digit_key() {
        // Ctrl+Shift+7 (numbered list): GPUI says "ctrl-&" without Shift.
        let k = key("ctrl-&");
        assert!(!k.modifiers.shift);
        assert_eq!(
            wpe_key(&k, true),
            Some(WpeKey {
                keyval: '&' as u32,
                keycode: 16
            })
        );
        assert_eq!(modifiers(&k, true), CONTROL | SHIFT);
        assert_eq!(wpe_key(&typing("!", "!"), true).unwrap().keycode, 10);
        assert_eq!(wpe_key(&typing("?", "?"), true).unwrap().keycode, 61);
        assert_eq!(wpe_key(&typing("7", "7"), false).unwrap().keycode, 16);
    }

    #[test]
    fn editing_keys_are_named() {
        let cases = [
            ("left", 0xff51, 113),
            ("shift-left", 0xff51, 113),
            ("ctrl-right", 0xff53, 114),
            ("ctrl-shift-left", 0xff51, 113),
            ("up", 0xff52, 111),
            ("down", 0xff54, 116),
            ("home", 0xff50, 110),
            ("shift-end", 0xff57, 115),
            ("ctrl-home", 0xff50, 110),
            ("pageup", 0xff55, 112),
            ("pagedown", 0xff56, 117),
            ("tab", 0xff09, 23),
            ("shift-tab", 0xff09, 23),
            ("enter", 0xff0d, 36),
            ("backspace", 0xff08, 22),
            ("ctrl-backspace", 0xff08, 22),
            ("delete", 0xffff, 119),
            ("escape", 0xff1b, 9),
            ("space", 0x20, 65),
        ];
        for (spelled, keyval, keycode) in cases {
            assert_eq!(
                wpe_key(&key(spelled), false),
                Some(WpeKey { keyval, keycode }),
                "{spelled}"
            );
        }
        assert_eq!(modifiers(&key("shift-left"), false), SHIFT);
        assert_eq!(modifiers(&key("ctrl-shift-left"), false), CONTROL | SHIFT);
    }

    #[test]
    fn function_keys() {
        assert_eq!(
            wpe_key(&key("f1"), false),
            Some(WpeKey {
                keyval: 0xffbe,
                keycode: 67
            })
        );
        assert_eq!(
            wpe_key(&key("f10"), false),
            Some(WpeKey {
                keyval: 0xffc7,
                keycode: 76
            })
        );
        assert_eq!(
            wpe_key(&key("f11"), false),
            Some(WpeKey {
                keyval: 0xffc8,
                keycode: 95
            })
        );
        assert_eq!(
            wpe_key(&key("f12"), false),
            Some(WpeKey {
                keyval: 0xffc9,
                keycode: 96
            })
        );
        assert_eq!(wpe_key(&key("f25"), false), None);
    }

    #[test]
    fn composed_and_other_scripts_type_their_character() {
        // A compose sequence's result (´ then e) comes on the second key, "e".
        let mut composed = typing("e", "é");
        composed.key = "eacute".into();
        assert_eq!(
            wpe_key(&composed, false),
            Some(WpeKey {
                keyval: 0xe9,
                keycode: 0
            })
        );
        assert_eq!(
            wpe_key(&typing("e", "é"), false),
            Some(WpeKey {
                keyval: 0xe9,
                keycode: 26
            })
        );
        // Cyrillic on a Russian layout: GPUI gives the US key, and the letter typed.
        assert_eq!(
            wpe_key(&typing("a", "ф"), false),
            Some(WpeKey {
                keyval: 0x0100_0444,
                keycode: 38
            })
        );
        // AltGr+E on a German layout.
        assert_eq!(
            wpe_key(&typing("e", "€"), false).unwrap().keyval,
            0x0100_20ac
        );
        assert_eq!(
            wpe_key(&key("dead_acute"), false),
            Some(WpeKey {
                keyval: 0xfe51,
                keycode: 0
            })
        );
    }

    #[test]
    fn a_key_ends_a_composition_with_what_it_types() {
        let mut composed = typing("e", "é");
        composed.key = "eacute".into();
        let down = key_down(&composed, false, true).unwrap();
        assert_eq!(down.ends.as_deref(), Some("é"));
        // Not composing, it simply types.
        assert_eq!(
            key_down(&typing("e", "e"), false, false).unwrap().ends,
            None
        );
        // Shortcuts and keys that type nothing never end it.
        assert_eq!(key_down(&key("ctrl-z"), false, true).unwrap().ends, None);
        assert_eq!(key_down(&key("left"), false, true).unwrap().ends, None);
        // Keys WPE has no key for go to GPUI's input handler.
        assert_eq!(key_down(&key("dead_belowdot"), false, true), None);
        // A dead key (US international's ´, which GPUI calls "'") types nothing itself.
        assert_eq!(key_down(&key("'"), false, false), None);
        assert!(key_down(&typing("'", "'"), false, false).is_some());
        assert!(key_down(&key("ctrl-'"), false, false).is_some());
    }

    #[test]
    fn keysyms_for_characters() {
        assert_eq!(keysym_for_char(' '), 0x20);
        assert_eq!(keysym_for_char('~'), 0x7e);
        assert_eq!(keysym_for_char('ß'), 0xdf);
        assert_eq!(keysym_for_char('ÿ'), 0xff);
        assert_eq!(keysym_for_char('Ā'), 0x0100_0100);
        assert_eq!(keysym_for_char('😀'), 0x0101_f600);
    }

    #[test]
    fn pasting_keys() {
        assert!(pastes(&key("ctrl-v")));
        assert!(pastes(&key("shift-insert")));
        assert!(!pastes(&key("ctrl-shift-v")));
        assert!(!pastes(&key("v")));
        assert!(!pastes(&key("insert")));
        assert!(!pastes(&key("ctrl-insert")));
    }

    #[test]
    fn modifier_bits() {
        assert_eq!(modifiers(&key("a"), false), 0);
        assert_eq!(modifiers(&key("alt-a"), false), ALT);
        assert_eq!(modifiers(&key("super-a"), false), META);
        assert_eq!(modifiers(&key("a"), true), SHIFT);
    }
}

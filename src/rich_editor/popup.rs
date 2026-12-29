//! What the editor drops over its text: the toolbar's menus (font, size, colours,
//! alignment) and the link bars. `view.rs` draws and drives them.

use super::model::{Align, Family, Rgba, Size};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Font,
    Size,
    Color,
    Align,
}

impl MenuKind {
    pub fn named(name: &str) -> Option<MenuKind> {
        Some(match name {
            "font" => MenuKind::Font,
            "size" => MenuKind::Size,
            "color" => MenuKind::Color,
            "align" => MenuKind::Align,
            _ => return None,
        })
    }
}

pub enum Popup {
    /// A menu, its left edge `x` points from the editor's.
    /// Opened by a key, the keys go through its items: `at` is the one they are on.
    Menu {
        kind: MenuKind,
        x: f32,
        at: Option<usize>,
    },
    /// The bar that takes a link's address, or a picture's alt text (`alt`: the picture's
    /// block): what is typed, and where the cursor is in it.
    Link {
        text: String,
        cursor: usize,
        alt: Option<usize>,
        /// Everything typed is selected (Ctrl+A): the next typing or Delete replaces it.
        all: bool,
        /// The text being composed by the input method (bytes of `text`). Kept with the
        /// field, so it goes when the field does.
        composing: Option<Range<usize>>,
    },
}

/// What a button of a proofread's bar does (`view/fix.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixAct {
    Stop,
    Close,
    Previous,
    Next,
    /// Shows the text as it was, and the corrections again.
    Original,
    Reject,
    Accept,
    Undo,
    /// Puts back the word shown, or corrects it again.
    Swap,
    /// Asked of the app: the same again, or its settings.
    Again,
    Settings,
}

/// What a click on something in a popup does.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Font(Family),
    Size(Option<Size>),
    Align(Align),
    Text(Option<Rgba>),
    Highlight(Option<Rgba>),
    /// A proofread's.
    Fix(FixAct),
    LinkGo(String),
    LinkChange,
    LinkRemove,
    /// A click inside a popup that does nothing but keep it open.
    Keep,
    /// The signature's chip, or the row that adds one: the app's menu of signatures opens
    /// under `at` (view coordinates).
    /// Takes the quoted message out of the reply.
    RemoveQuote,
    /// Shows or folds the quoted message.
    ToggleQuote,
    /// The picture bar: a width, a place in the signature, the alt text, taking it out.
    PictureSize(PictureSize),
    PictureBeside,
    PictureAlt,
    PictureRemove,
    Signatures {
        at: (f32, f32),
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureSize {
    Small,
    Fit,
    Original,
    Full,
}

/// The widest a picture goes in at: the width most mail is laid out to.
pub const BEST_FIT: f32 = 600.;

/// A picture's width at each size, for one `natural` width in a column `room` wide:
/// Original is its own, Best fit no wider than that, 600 or the message, Small a third of
/// Best fit. `None` for Full width, which follows the message.
pub fn picture_width(size: PictureSize, natural: f32, room: f32) -> Option<f32> {
    let fit = natural.min(BEST_FIT).min(room);
    match size {
        PictureSize::Original => Some(natural),
        PictureSize::Fit => Some(fit),
        PictureSize::Small => Some(natural.min((fit / 3.).round().max(64.))),
        PictureSize::Full => None,
    }
}

pub const FAMILIES: [(Family, &str); 5] = [
    (Family::Sans, "compose-font-sans"),
    (Family::Serif, "compose-font-serif"),
    (Family::Fixed, "compose-font-fixed"),
    (Family::Wide, "compose-font-wide"),
    (Family::Narrow, "compose-font-narrow"),
];

pub const SIZES: [(Option<Size>, &str, f32); 4] = [
    (Some(Size::Small), "compose-size-small", 12.),
    (None, "compose-size-normal", 15.),
    (Some(Size::Large), "compose-size-large", 18.),
    (Some(Size::Huge), "compose-size-huge", 26.),
];

pub const ALIGNS: [(Align, &str); 3] = [
    (Align::Start, "compose-align-left"),
    (Align::Center, "compose-align-center"),
    (Align::End, "compose-align-right"),
];

/// The swatches of the colour menu (the page's, row by row).
/// How many colours a row of a grid has.
pub const ACROSS: usize = 8;

/// What a menu's items do, in the order they are drawn in.
pub fn menu_items(kind: MenuKind) -> Vec<Action> {
    let grid = |of: fn(Option<Rgba>) -> Action| {
        std::iter::once(of(None)).chain(COLORS.iter().map(move |hex| of(Some(swatch(hex)))))
    };
    match kind {
        MenuKind::Font => FAMILIES.iter().map(|(f, _)| Action::Font(*f)).collect(),
        MenuKind::Size => SIZES.iter().map(|(s, ..)| Action::Size(*s)).collect(),
        MenuKind::Align => ALIGNS.iter().map(|(a, _)| Action::Align(*a)).collect(),
        MenuKind::Color => grid(Action::Highlight).chain(grid(Action::Text)).collect(),
    }
}

/// Where `key` goes from item `at` of a menu: up and down go a row in a grid of colours,
/// one item elsewhere. `None` for a key that moves nowhere.
pub fn menu_step(kind: MenuKind, at: usize, key: &str) -> Option<usize> {
    let last = menu_items(kind).len() - 1;
    // Each grid of colours has the button that takes its colour off before it.
    let row = if kind == MenuKind::Color && !at.is_multiple_of(COLORS.len() + 1) {
        ACROSS
    } else {
        1
    };
    Some(match key {
        "down" => (at + row).min(last),
        "up" => at.saturating_sub(row),
        "right" => (at + 1).min(last),
        "left" => at.saturating_sub(1),
        "home" => 0,
        "end" => last,
        _ => return None,
    })
}

pub const COLORS: [&str; 64] = [
    "000000", "444444", "666666", "999999", "cccccc", "eeeeee", "f3f3f3", "ffffff", "ff0000",
    "ff9900", "ffff00", "00ff00", "00ffff", "0000ff", "9900ff", "ff00ff", "f4cccc", "fce5cd",
    "fff2cc", "d9ead3", "d0e0e3", "cfe2f3", "d9d2e9", "ead1dc", "ea9999", "f9cb9c", "ffe599",
    "b6d7a8", "a2c4c9", "9fc5e8", "b4a7d6", "d5a6bd", "e06666", "f6b26b", "ffd966", "93c47d",
    "76a5af", "6fa8dc", "8e7cc3", "c27ba0", "cc0000", "e69138", "f1c232", "6aa84f", "45818e",
    "3d85c6", "674ea7", "a64d79", "990000", "b45f06", "bf9000", "38761d", "134f5c", "0b5394",
    "351c75", "741b47", "660000", "783f04", "7f6000", "274e13", "0c343d", "073763", "20124d",
    "4c1130",
];

pub fn swatch(hex: &str) -> Rgba {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}

/// An address as the link bar takes it: a scheme is added where it has none (an address
/// with an @ is mail), and only http, https and mailto stay.
pub fn link_target(typed: &str) -> Option<String> {
    let typed = typed.trim();
    if typed.is_empty() || typed.contains(char::is_whitespace) {
        return None;
    }
    let lower = typed.to_ascii_lowercase();
    let full = if lower.starts_with("http:")
        || lower.starts_with("https:")
        || lower.starts_with("mailto:")
    {
        typed.to_string()
    } else if typed.contains('@') && !typed.contains('/') {
        format!("mailto:{typed}")
    } else if lower.contains(':') && !host_and_port(&lower) {
        // Another scheme (`javascript:`, `file:`).
        return None;
    } else {
        format!("https://{typed}")
    };
    super::html::safe_href(&full)
}

/// `host:port`, with a path after it or not (`localhost:8080`, `example.com:443/x`).
fn host_and_port(typed: &str) -> bool {
    let Some((host, rest)) = typed.split_once(':') else {
        return false;
    };
    let port = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
        && !port.is_empty()
        && port.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_go_through_a_menus_items() {
        assert_eq!(menu_step(MenuKind::Font, 0, "down"), Some(1));
        assert_eq!(menu_step(MenuKind::Font, 0, "up"), Some(0));
        assert_eq!(
            menu_step(MenuKind::Font, 1, "end"),
            Some(FAMILIES.len() - 1)
        );
        assert_eq!(menu_step(MenuKind::Font, 1, "x"), None);
        // In the grid a row down; from the button before it, into the grid.
        assert_eq!(menu_step(MenuKind::Color, 0, "down"), Some(1));
        assert_eq!(menu_step(MenuKind::Color, 1, "down"), Some(1 + ACROSS));
        let items = menu_items(MenuKind::Color);
        assert_eq!(items.len(), 2 * (COLORS.len() + 1));
        assert_eq!(items[COLORS.len() + 1], Action::Text(None));
    }

    #[test]
    fn typed_addresses_get_a_scheme() {
        assert_eq!(
            link_target("example.com").as_deref(),
            Some("https://example.com")
        );
        assert_eq!(
            link_target(" HTTP://a.example/x ").as_deref(),
            Some("HTTP://a.example/x")
        );
        assert_eq!(
            link_target("me@example.com").as_deref(),
            Some("mailto:me@example.com")
        );
        assert_eq!(
            link_target("mailto:me@example.com").as_deref(),
            Some("mailto:me@example.com")
        );
        assert_eq!(link_target("javascript:alert(1)"), None);
        assert_eq!(link_target("javascript:alert(document.cookie)"), None);
        assert_eq!(
            link_target("localhost:8080").as_deref(),
            Some("https://localhost:8080")
        );
        assert_eq!(
            link_target("example.com:443/x").as_deref(),
            Some("https://example.com:443/x")
        );
        assert_eq!(link_target("two words"), None);
        assert_eq!(link_target(""), None);
        assert_eq!(swatch("ff9900"), [255, 153, 0, 255]);
    }
}

use gpui::{Background, Hsla, Rgba, linear_color_stop, linear_gradient, rgb};

/// Hex colour with alpha.
pub fn c(hex: u32, a: f32) -> Hsla {
    Rgba { a, ..rgb(hex) }.into()
}

pub fn gradient(angle: f32, from: Hsla, to: Hsla) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(from, 0.),
        linear_color_stop(to, 1.),
    )
}

/// A colour that fades to transparent part-way along the gradient line.
pub fn fade(angle: f32, hex: u32, alpha: f32, end: f32) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(c(hex, alpha), 0.),
        linear_color_stop(c(hex, 0.), end),
    )
}

/// A `#rrggbb` colour (a label's), opaque.
pub fn hex_color(color: &str) -> Option<Hsla> {
    let hex = color.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    u32::from_str_radix(hex, 16).ok().map(|hex| c(hex, 1.))
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub sidebar: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub text2: Hsla,
    pub text3: Hsla,
    pub faint: Hsla,
    pub violet: Hsla,
    /// The accent as words on the sidebar (its unread counts): the accent, or an account's
    /// colour made readable as text (`with_account_color`).
    pub accent_text: Hsla,
    /// Where the keyboard is: the 2 pt edge inside the row or around the control a key moved
    /// to (`ui::keyboard_focus`), at `NON_TEXT_CONTRAST` on every background it sits on.
    pub focus: Hsla,
    /// The edge of a text field, and of a switch that is off when contrast is increased: the
    /// theme's ink at the least opacity that shows it at `NON_TEXT_CONTRAST`
    /// (`control_edge_alpha`). `border` and `border_strong` stay for dividers, cards, pills,
    /// secondary buttons and other switches.
    pub control_edge: Hsla,
    /// Rose for icons and fills.
    pub rose: Hsla,
    /// Rose as words (what went wrong): at `TEXT_CONTRAST` where `rose` is not.
    pub error: Hsla,
    pub amber: Hsla,
    pub mint: Hsla,
    pub sky: Hsla,
    /// Labels' colours, in turn: the accents, or Mono's plain icon colour.
    pub tints: [Hsla; 5],
    /// Mono: no colour where one isn't asked for, such as a Space's sidebar.
    pub mono: bool,
    /// The sidebar's text, from brightest to faintest, and whether its label icons are
    /// all in its plain colour (`in_sidebar`).
    pub side_text: [Hsla; 4],
    pub side_plain: bool,
    pub kbd_bg: Hsla,
    pub kbd_border: Hsla,
    pub shadow: Hsla,
    pub scrim: Hsla,
    /// What a tinted row draws differently (`tinted_for`). None on a plain one.
    pub on_tint: Option<OnTint>,
    /// Drawn with increased contrast (`heightened`, `forced`): what is worked out from it
    /// later (`in_sidebar`, `with_account_color`) keeps to the same ratios.
    pub heightened: bool,
}

/// A snooze chip's fill and words on a tinted row, and the row's edge when open or picked.
#[derive(Clone, Copy)]
pub struct OnTint {
    snooze: Hsla,
    snooze_words: Hsla,
    edge: Hsla,
}

/// How much amber is behind a snooze's time; on a tinted row, at most.
const SNOOZE_FILL: f32 = 0.14;

/// How opaque the sidebar is: 88% over the blur on macOS, and on Linux where the desktop
/// blurs what is behind windows; solid once the system reduces transparency, the desktop has
/// no blur or contrast is increased (`display_prefs::opaque_sidebar`). On Windows the window
/// is opaque (`ui::main_window_background`), and so is this colour: the app lays the blurred
/// desktop picture over it (`wallpaper_windows`).
fn sidebar_alpha() -> f32 {
    if !cfg!(target_os = "windows") && !crate::display_prefs::opaque_sidebar() {
        0.88
    } else {
        1.
    }
}

/// The contrast of text with increased contrast (WCAG's enhanced level, 1.4.6).
pub const HIGH_TEXT_CONTRAST: f32 = 7.0;

use crate::color_rules::Tint;
/// A set of colours, each with a light and a dark version (Settings › Appearance › Colors),
/// kept in core's settings beside the theme.
pub use crate::settings::ThemeColors as Colors;
use crate::settings::{CustomColors, CustomPalette};

/// The colours a version picks; the rest (hover, borders, keys) come from light or dark.
struct Palette {
    sidebar: u32,
    surface: u32,
    raised: u32,
    text: [u32; 4],
    /// Violet (the accent), rose, amber, mint, sky.
    accents: [u32; 5],
    /// Rose as words (`Theme::error`).
    error: u32,
    shadow: u32,
    scrim: u32,
    /// The sidebar's text (a preset's is its text) and whether its icons are plain.
    side_text: [u32; 4],
    side_plain: bool,
}

fn palette(colors: Colors, dark: bool) -> Palette {
    let p = |sidebar, surface, raised, text, (accents, error), shadow, scrim| Palette {
        sidebar,
        surface,
        raised,
        text,
        accents,
        error,
        shadow,
        scrim,
        side_text: text,
        side_plain: false,
    };
    match (colors, dark) {
        (Colors::Custom, dark) => custom_palette(&custom_side(dark), dark),
        (Colors::Nimbra, true) => p(
            0x101017,
            0x0e0e14,
            0x17171f,
            [0xf5f3ef, 0xc6c4ce, 0x918f9a, 0x898895],
            ([0x8b7cff, 0xff7ab6, 0xffb86b, 0x5ee6b0, 0x6cc4ff], 0xff7ab6),
            0x000000,
            0x050508,
        ),
        (Colors::Nimbra, false) => p(
            0xf4f2ee,
            0xffffff,
            0xffffff,
            [0x17161c, 0x45434d, 0x6a6872, 0x6f6d7a],
            ([0x6e5cf6, 0xe4528f, 0xe58a2e, 0x1faf7c, 0x2b93e0], 0xd6216d),
            0x1a1233,
            0xe7e3dd,
        ),
        // Black, white and greys; red only for what deletes.
        (Colors::Mono, true) => p(
            0x0a0a0a,
            0x000000,
            0x111111,
            [0xededed, 0xb4b4b4, 0x8f8f8f, 0x838383],
            ([0x808080, 0xe5484d, 0xa1a1a1, 0x8f8f8f, 0xb4b4b4], 0xe64d52),
            0x000000,
            0x000000,
        ),
        (Colors::Mono, false) => p(
            0xfafafa,
            0xffffff,
            0xffffff,
            [0x0a0a0a, 0x404040, 0x646464, 0x6a6a6a],
            ([0x171717, 0xdc2626, 0x737373, 0x525252, 0x8a8a8a], 0xdc2424),
            0x000000,
            0xf5f5f5,
        ),
        // Atom's One Dark and One Light.
        (Colors::One, true) => p(
            0x21252b,
            0x282c34,
            0x2c313a,
            [0xd7dae0, 0xabb2bf, 0xaeb1b8, 0xa0a6b1],
            ([0x61afef, 0xe06c75, 0xd19a66, 0x98c379, 0x56b6c2], 0xe68990),
            0x000000,
            0x181a1f,
        ),
        (Colors::One, false) => p(
            0xeaeaeb,
            0xfafafa,
            0xffffff,
            [0x232324, 0x383a42, 0x646772, 0x686971],
            ([0x4078f2, 0xe45649, 0xc18401, 0x50a14f, 0x0184bc], 0xd72f20),
            0x000000,
            0xe5e5e6,
        ),
        // Polar Night with Frost, and Snow Storm for light.
        (Colors::Nord, true) => p(
            0x292e39,
            0x2e3440,
            0x3b4252,
            [0xeceff4, 0xd8dee9, 0xb6becd, 0xb4bac5],
            ([0x88c0d0, 0xbf616a, 0xd08770, 0xa3be8c, 0x81a1c1], 0xdeaeb3),
            0x000000,
            0x242933,
        ),
        (Colors::Nord, false) => p(
            0xe5e9f0,
            0xeceff4,
            0xf8f9fb,
            [0x2e3440, 0x3b4252, 0x4c566a, 0x5d667a],
            ([0x5e81ac, 0xbf616a, 0xd08770, 0x7b9a62, 0x4c8ba3], 0xb54954),
            0x2e3440,
            0xd8dee9,
        ),
        // The IDEs' new UI: Dark and Light.
        (Colors::JetBrains, true) => p(
            0x2b2d30,
            0x1e1f22,
            0x2b2d30,
            [0xdfe1e5, 0xced0d6, 0x9b9fa4, 0x9b9fa4],
            ([0x548af7, 0xdb5c5c, 0xd6ae58, 0x5fad65, 0x2fc3d2], 0xe48383),
            0x000000,
            0x111214,
        ),
        (Colors::JetBrains, false) => p(
            0xf7f8fa,
            0xffffff,
            0xffffff,
            [0x000000, 0x494b57, 0x656976, 0x676e87],
            ([0x3574f0, 0xe55233, 0xc27d04, 0x208a3c, 0x1a9ead], 0xd03a1a),
            0x000000,
            0xebecf0,
        ),
        // Cool grey with a steel-blue accent and clay (shadcn/ui's Meridian).
        (Colors::Meridian, true) => p(
            0x15181d,
            0x111418,
            0x1c2027,
            [0xe8ebef, 0xc0c6cf, 0x8c94a0, 0x88919d],
            ([0x6b8db8, 0xd18866, 0xd9a55b, 0x6fae8e, 0x6fa8d6], 0xd18866),
            0x000000,
            0x0b0d10,
        ),
        (Colors::Meridian, false) => p(
            0xeef0f3,
            0xf8f9fb,
            0xffffff,
            [0x1b2330, 0x3c4656, 0x5d6573, 0x626b7a],
            ([0x3b608f, 0xb8694a, 0xb7862f, 0x3f8a64, 0x3f7fb5], 0xa65e41),
            0x1b2330,
            0xe2e5ea,
        ),
        // Catppuccin Mocha and Latte, with Mauve.
        (Colors::Catppuccin, true) => p(
            0x181825,
            0x1e1e2e,
            0x313244,
            [0xcdd6f4, 0xbac2de, 0xa6adc8, 0xa2a7bd],
            ([0xcba6f7, 0xf38ba8, 0xf9e2af, 0xa6e3a1, 0x89b4fa], 0xf38ba8),
            0x000000,
            0x11111b,
        ),
        (Colors::Catppuccin, false) => p(
            0xe6e9ef,
            0xeff1f5,
            0xf8f9fc,
            [0x4c4f69, 0x53566d, 0x5c5e71, 0x5d5f70],
            ([0x8839ef, 0xd20f39, 0xdf8e1d, 0x40a02b, 0x1e66f5], 0xc80e36),
            0x4c4f69,
            0xdce0e8,
        ),
        // Tokyo Night and Day; Day's text is darker than the original's, to read as well.
        (Colors::TokyoNight, true) => p(
            0x16161e,
            0x1a1b26,
            0x24283b,
            [0xc0caf5, 0xa9b1d6, 0x9ba0bc, 0x9a9fbc],
            ([0x7aa2f7, 0xf7768e, 0xe0af68, 0x9ece6a, 0x7dcfff], 0xf7768e),
            0x000000,
            0x0c0e14,
        ),
        (Colors::TokyoNight, false) => p(
            0xd0d5e3,
            0xe1e2e7,
            0xeef0f5,
            [0x27438a, 0x3f4d7f, 0x505678, 0x515779],
            ([0x186de3, 0xf52a65, 0x8c6c3e, 0x587539, 0x007197], 0xa63232),
            0x27438a,
            0xc1c9df,
        ),
        // Gruvbox, medium contrast, with its orange.
        (Colors::Gruvbox, true) => p(
            0x1d2021,
            0x282828,
            0x3c3836,
            [0xebdbb2, 0xd5c4a1, 0xbdae93, 0xb9ad9c],
            ([0xfe8019, 0xfb4934, 0xfabd2f, 0xb8bb26, 0x83a598], 0xfd9083),
            0x000000,
            0x1d2021,
        ),
        (Colors::Gruvbox, false) => p(
            0xf2e5bc,
            0xfbf1c7,
            0xf9f5d7,
            [0x3c3836, 0x504945, 0x665c54, 0x685d54],
            ([0xaf3a03, 0xcc241d, 0xb57614, 0x79740e, 0x076678], 0x9d0006),
            0x3c3836,
            0xebdbb2,
        ),
        // Rosé Pine and Rosé Pine Dawn, with Rose; Dawn's Rose and Love are darker, to read on
        // its light sidebar and to tell them apart.
        (Colors::RosePine, true) => p(
            0x1f1d2e,
            0x191724,
            0x26233a,
            [0xe0def4, 0xc3c0da, 0xa5a1bd, 0xa5a1bd],
            ([0xebbcba, 0xeb6f92, 0xf6c177, 0x9ccfd8, 0xc4a7e7], 0xeb6f92),
            0x000000,
            0x14121e,
        ),
        (Colors::RosePine, false) => p(
            0xf2e9e1,
            0xfaf4ed,
            0xfffaf3,
            [0x464261, 0x575279, 0x656079, 0x666179],
            ([0xbd726f, 0xa5466a, 0xea9d34, 0x56949f, 0x907aa9], 0xb83f39),
            0x464261,
            0xe6dbd1,
        ),
    }
}

/// `t` of the way from `a` to `b`, each `0xRRGGBB`.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let at = |shift: u32| {
        let (a, b) = ((a >> shift & 0xff) as f32, (b >> shift & 0xff) as f32);
        ((a + (b - a) * t).round() as u32) << shift
    };
    at(16) | at(8) | at(0)
}

/// The hover wash's opacity of the theme's ink (white in dark, black in light), and the
/// selected wash's of the accent.
fn hover_selected(dark: bool) -> (f32, f32) {
    if dark { (0.045, 0.13) } else { (0.035, 0.09) }
}

/// How much of a Space's colour its sidebar takes.
const SPACE_TINT: f32 = 0.08;

/// `a` with `t` of `b` mixed in (in RGB, as `mix`), `a`'s opacity kept.
pub fn mixed(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a_rgb, b_rgb) = (gpui::Rgba::from(a), gpui::Rgba::from(b));
    let at = |x: f32, y: f32| x + (y - x) * t;
    Hsla::from(gpui::Rgba {
        r: at(a_rgb.r, b_rgb.r),
        g: at(a_rgb.g, b_rgb.g),
        b: at(a_rgb.b, b_rgb.b),
        a: a_rgb.a,
    })
}

/// `top` laid over `base` by its opacity, opaque: what is seen where a wash covers a
/// background (`base` taken as opaque).
pub fn over(top: Hsla, base: Hsla) -> Hsla {
    mixed(Hsla { a: 1., ..base }, Hsla { a: 1., ..top }, top.a)
}

/// A colour's relative luminance, as WCAG defines it (its opacity left out).
pub fn luminance(color: Hsla) -> f32 {
    let rgb = gpui::Rgba::from(color);
    let linear = |c: f32| {
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb.r) + 0.7152 * linear(rgb.g) + 0.0722 * linear(rgb.b)
}

/// The contrast ratio of two colours, 1 to 21, as WCAG defines it.
pub fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The contrast WCAG asks of icons and other marks that are not text.
pub const NON_TEXT_CONTRAST: f32 = 3.0;

/// The contrast WCAG asks of text (under 18 pt, or 14 pt bold).
pub const TEXT_CONTRAST: f32 = 4.5;

/// `ink` as it reads on `behind`: as it is when it has `NON_TEXT_CONTRAST`, else darkened
/// (light theme) or lightened (dark) along its own hue just enough to, or as far as it goes.
pub fn readable_on(ink: Hsla, behind: Hsla, dark: bool) -> Hsla {
    readable_at(ink, &[behind], dark, NON_TEXT_CONTRAST)
}

/// `readable_on` at `TEXT_CONTRAST`: for words.
pub fn readable_text_on(ink: Hsla, behind: Hsla, dark: bool) -> Hsla {
    readable_at(ink, &[behind], dark, TEXT_CONTRAST)
}

/// `ink` at `ratio` against every one of `behind` (each a background darker than it in the
/// dark theme, lighter in light): as it is when it has it, else moved along its own hue
/// toward white (dark) or black (light) just enough to, or as far as it goes.
fn readable_at(ink: Hsla, behind: &[Hsla], dark: bool, ratio: f32) -> Hsla {
    let reads = |ink: Hsla| behind.iter().all(|b| contrast(ink, *b) >= ratio);
    if reads(ink) {
        return ink;
    }
    let with = |l: f32| Hsla { l, ..ink };
    let end = if dark { 1. } else { 0. };
    if !reads(with(end)) {
        return with(end);
    }
    // The least change that reads: between `ink`'s lightness (too faint) and `end`.
    let (mut faint, mut enough) = (ink.l, end);
    for _ in 0..24 {
        let mid = (faint + enough) / 2.;
        if reads(with(mid)) {
            enough = mid;
        } else {
            faint = mid;
        }
    }
    with(enough)
}

impl Theme {
    /// A word a search found, lit up: its ink and the amber behind it. The amber is as
    /// strong as lets the ink read on every background a row has. On a tinted row: black on
    /// solid yellow, which reads on any tint.
    pub fn found(&self) -> (Hsla, Hsla) {
        if self.on_tint.is_some() {
            return (c(0x000000, 1.), self.tint_hue(Tint::Yellow));
        }
        let ratio = if self.heightened {
            HIGH_TEXT_CONTRAST
        } else {
            TEXT_CONTRAST
        };
        let rows: Vec<Hsla> = [self.surface, self.raised]
            .into_iter()
            .flat_map(|ground| {
                let selected = over(self.selected, ground);
                [
                    ground,
                    over(self.hover, ground),
                    selected,
                    over(self.hover, selected),
                ]
            })
            .collect();
        // Percents, from the usual amber down to one that is still seen.
        for percent in (15..=40).rev().step_by(5) {
            let amber = self.amber.opacity(percent as f32 / 100.);
            let lit: Vec<Hsla> = rows.iter().map(|row| over(amber, *row)).collect();
            let ink = readable_at(self.text, &lit, self.dark, ratio);
            if percent == 15 || lit.iter().all(|lit| contrast(ink, *lit) >= ratio) {
                return (ink, amber);
            }
        }
        unreachable!("the last amber is always taken")
    }
}

/// `color` as `0xRRGGBB`.
fn to_hex(color: Hsla) -> u32 {
    let rgba = color.to_rgb();
    let channel = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    channel(rgba.r) << 16 | channel(rgba.g) << 8 | channel(rgba.b)
}

/// The least opacity of `ink` (`0xRRGGBB`) at which an edge in it shows at
/// `NON_TEXT_CONTRAST` on each of `grounds` and on a field's `hover` fill over each, in
/// steps of a hundredth.
fn control_edge_alpha(ink: u32, hover: f32, grounds: &[Hsla]) -> f32 {
    let shows = |a: f32| {
        grounds.iter().all(|ground| {
            let filled = over(c(ink, hover), *ground);
            [*ground, filled]
                .iter()
                .all(|g| contrast(over(c(ink, a), *g), *g) >= NON_TEXT_CONTRAST)
        })
    };
    (1..=100)
        .map(|n| n as f32 / 100.)
        .find(|a| shows(*a))
        .unwrap_or(1.)
}

/// `control_edge_alpha`, worked out once for the colours it is asked for again: a theme is
/// made many times a frame.
fn control_edge_once(ink: u32, hover: f32, grounds: [u32; 3]) -> f32 {
    type Kept = Vec<((u32, u32, [u32; 3]), f32)>;
    thread_local! {
        static KEPT: std::cell::RefCell<Kept> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let key = (ink, hover.to_bits(), grounds);
    KEPT.with_borrow_mut(|kept| {
        if let Some((_, alpha)) = kept.iter().find(|(of, _)| *of == key) {
            return *alpha;
        }
        // The light and dark of a few themes, as they are looked through in Settings.
        if kept.len() == 16 {
            kept.remove(0);
        }
        let alpha = control_edge_alpha(ink, hover, &grounds.map(|hex| c(hex, 1.)));
        kept.push((key, alpha));
        alpha
    })
}

thread_local! {
    /// The last theme heightened, by what it was made from: it is asked for many times a
    /// frame, and working it out takes a few thousand contrast sums.
    static HEIGHTENED: std::cell::RefCell<Option<(Vec<u32>, Theme)>> =
        const { std::cell::RefCell::new(None) };
}

/// `theme.heightened()`, worked out again only when `theme` differs from the last one.
fn heightened_once(theme: Theme) -> Theme {
    let key: Vec<u32> = [
        theme.sidebar,
        theme.surface,
        theme.raised,
        theme.hover,
        theme.selected,
        theme.text,
        theme.text2,
        theme.text3,
        theme.faint,
        theme.violet,
        theme.accent_text,
        theme.focus,
        theme.control_edge,
        theme.error,
        theme.side_text[0],
        theme.side_text[1],
        theme.side_text[2],
        theme.side_text[3],
    ]
    .iter()
    .flat_map(|h| [h.h, h.s, h.l, h.a].map(f32::to_bits))
    .chain([u32::from(theme.dark)])
    .collect();
    HEIGHTENED.with(|last| {
        let mut last = last.borrow_mut();
        if let Some((was, heightened)) = last.as_ref()
            && *was == key
        {
            return *heightened;
        }
        let heightened = theme.heightened();
        *last = Some((key, heightened));
        heightened
    })
}

/// A tint's full colour in the light theme and in the dark, as `0xRRGGBB`.
fn tint_hexes(tint: Tint) -> (u32, u32) {
    match tint {
        Tint::Red => (0xe5484d, 0xff6369),
        Tint::Orange => (0xf76b15, 0xff8b3e),
        Tint::Yellow => (0xe2a336, 0xf5c451),
        Tint::Green => (0x30a46c, 0x3dd68c),
        Tint::Teal => (0x12a594, 0x0bd8b6),
        Tint::Blue => (0x3e7bfa, 0x70a7ff),
        Tint::Purple => (0x8e4ec6, 0xbf7af0),
        Tint::Pink => (0xd6409f, 0xff7ab6),
    }
}

/// How much of its colour a tint gives a row's ground: light, dark.
fn tint_mix(dark: bool) -> f32 {
    if dark { 0.14 } else { 0.10 }
}

/// How many tinted themes are kept: a few themes' eight tints.
const TINTED_KEPT: usize = 64;

thread_local! {
    /// The tinted themes worked out, by what they were made from and the tint: a list asks for
    /// one on every row of every frame, and working it out takes a few thousand contrast sums.
    static TINTED: std::cell::RefCell<std::collections::HashMap<(
        [u32; TINTED_FROM],
        Tint,
    ), Theme>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// What `tinted_for` reads: the colours it works from, and the light or dark and contrast.
const TINTED_FROM: usize = 21 * 4 + 2;

/// `theme.tinted_for(tint)`, worked out again only when `theme` or `tint` differs from one
/// before. What is kept is the colours it changes; the rest are `theme`'s own.
fn tinted_once(theme: Theme, tint: Tint) -> Theme {
    // Everything `tinted_for` reads, so a change of theme, of light and dark or of contrast
    // never meets an old one.
    let from = [
        theme.surface,
        theme.raised,
        theme.hover,
        theme.selected,
        theme.border,
        theme.border_strong,
        theme.text,
        theme.text2,
        theme.text3,
        theme.faint,
        theme.violet,
        theme.focus,
        theme.control_edge,
        theme.rose,
        theme.amber,
        theme.kbd_border,
        theme.tints[0],
        theme.tints[1],
        theme.tints[2],
        theme.tints[3],
        theme.tints[4],
    ];
    let mut key = [0u32; TINTED_FROM];
    for (i, h) in from.iter().enumerate() {
        key[i * 4..i * 4 + 4].copy_from_slice(&[h.h, h.s, h.l, h.a].map(f32::to_bits));
    }
    key[TINTED_FROM - 2] = u32::from(theme.dark);
    key[TINTED_FROM - 1] = u32::from(theme.heightened);
    let tinted = TINTED.with(|kept| {
        let mut kept = kept.borrow_mut();
        if let Some(found) = kept.get(&(key, tint)) {
            return *found;
        }
        let tinted = theme.tinted_for(tint);
        if kept.len() >= TINTED_KEPT {
            kept.clear();
        }
        kept.insert((key, tint), tinted);
        tinted
    });
    theme.with_row_colours(&tinted)
}

#[cfg(test)]
#[path = "theme_contrast_tests.rs"]
mod contrast_tests;

/// How much deeper the hover and selected washes are with increased contrast.
const DEEPER_WASH: f32 = 1.6;

/// The hover wash in `ink` (`0xRRGGBB`) and the selected wash in `selected`'s colour, with
/// increased contrast: their usual opacity (`hover_selected`) made `DEEPER_WASH` deeper,
/// however many times it is worked out.
/// The selected wash is kept light enough for text in `ink`'s full colour (white or black)
/// to reach `HIGH_TEXT_CONTRAST` on it, hovered too, over each of `behind`.
fn heightened_washes(ink: u32, selected: Hsla, dark: bool, behind: &[Hsla]) -> (Hsla, Hsla) {
    let hover = c(ink, hover_selected(ink == 0xffffff).0 * DEEPER_WASH);
    let words = c(if ink == 0xffffff { 0xffffff } else { 0x000000 }, 1.);
    let room = |a: f32| {
        let tint = Hsla { a, ..selected };
        behind.iter().all(|b| {
            let row = over(tint, *b);
            contrast(words, row) >= HIGH_TEXT_CONTRAST + ROUNDING
                && contrast(words, over(hover, row)) >= HIGH_TEXT_CONTRAST + ROUNDING
        })
    };
    let mut tint = hover_selected(dark).1 * DEEPER_WASH;
    while tint > hover_selected(dark).1 && !room(tint) {
        tint -= 0.01;
    }
    (
        hover,
        Hsla {
            a: tint,
            ..selected
        },
    )
}

/// The least opacity of `ink` (`0xRRGGBB`) at which a line in it shows at `ratio` on each
/// of `grounds`, in steps of a hundredth.
fn edge_alpha(ink: u32, grounds: &[Hsla], ratio: f32) -> f32 {
    (1..=100)
        .map(|n| n as f32 / 100.)
        .find(|a| {
            grounds
                .iter()
                .all(|g| contrast(over(c(ink, *a), *g), *g) >= ratio)
        })
        .unwrap_or(1.)
}

/// `fill` as strong as it can be, `most` at most in steps of a hundredth, with `words` on it
/// at `ratio` over each of `grounds`; clear where they are not even without it.
fn strongest_fill(fill: Hsla, most: f32, words: Hsla, grounds: &[Hsla], ratio: f32) -> Hsla {
    let at = |a: f32| Hsla { a, ..fill };
    (0..=(most * 100.).round() as u32)
        .rev()
        .map(|n| at(n as f32 / 100.))
        .find(|fill| {
            grounds
                .iter()
                .all(|g| contrast(words, over(*fill, *g)) >= ratio)
        })
        .unwrap_or(at(0.))
}

/// `ink` moved toward `toward` (the theme's own text) just enough to read at `ratio` on each
/// of `grounds`: as it is when it does, `toward` where nothing short of it does. Keeps the
/// levels of text apart where there is room, and their colour.
fn toward_ratio(ink: Hsla, toward: Hsla, grounds: &[Hsla], ratio: f32) -> Hsla {
    let reads = |ink: Hsla| grounds.iter().all(|g| contrast(ink, *g) >= ratio);
    if reads(ink) {
        return ink;
    }
    if !reads(toward) {
        return toward;
    }
    let (mut faint, mut enough) = (0., 1.);
    for _ in 0..20 {
        let mid = (faint + enough) / 2.;
        if reads(mixed(ink, toward, mid)) {
            enough = mid;
        } else {
            faint = mid;
        }
    }
    mixed(ink, toward, enough)
}

fn hex(color: &str) -> Option<u32> {
    let hex = color.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    u32::from_str_radix(hex, 16).ok()
}

/// The colours a person picks, in the order Settings shows them: background and text,
/// sidebar and its text, accent and where the gradient ends, then alerts, stars and done.
pub const CUSTOM_ROLES: usize = 9;

/// A custom palette's colours by role (`CUSTOM_ROLES`), each `0xRRGGBB`: what was picked,
/// else Nimbra's own (the sidebar's text, else the text).
pub fn custom_hexes(side: &CustomPalette, dark: bool) -> [u32; CUSTOM_ROLES] {
    let base = preset_hexes(Colors::Nimbra, dark);
    let picked = [
        &side.background,
        &side.text,
        &side.sidebar,
        &side.sidebar_text,
        &side.accent,
        &side.gradient_end,
        &side.alert,
        &side.star,
        &side.done,
    ];
    let mut hexes: [u32; CUSTOM_ROLES] = std::array::from_fn(|i| hex(picked[i]).unwrap_or(base[i]));
    if hex(&side.sidebar_text).is_none() {
        hexes[3] = hexes[1];
    }
    hexes
}

/// A preset's colours by role (`CUSTOM_ROLES`), to start a custom palette from.
pub fn preset_hexes(colors: Colors, dark: bool) -> [u32; CUSTOM_ROLES] {
    if colors == Colors::Custom {
        return custom_hexes(&custom_side(dark), dark);
    }
    let p = palette(colors, dark);
    let [accent, alert, star, done, _] = p.accents;
    [
        p.surface,
        p.text[0],
        p.sidebar,
        p.side_text[0],
        accent,
        preset_primary(colors).1,
        alert,
        star,
        done,
    ]
}

/// Custom colours copied from a preset, in light and dark.
pub fn custom_from(colors: Colors) -> CustomColors {
    let side = |dark| {
        let [
            background,
            text,
            sidebar,
            sidebar_text,
            accent,
            gradient_end,
            alert,
            star,
            done,
        ] = preset_hexes(colors, dark).map(|hex| format!("#{hex:06x}"));
        CustomPalette {
            background,
            sidebar,
            text,
            sidebar_text,
            sidebar_icons_plain: colors == Colors::Mono,
            accent,
            gradient_end,
            alert,
            star,
            done,
        }
    };
    CustomColors {
        light: side(false),
        dark: side(true),
    }
}

/// Text from brightest to faintest: `text`, then less of it over `under`.
fn text_levels(text: u32, under: u32) -> [u32; 4] {
    let toward = |t| mix(under, text, t);
    [text, toward(0.8), toward(0.58), toward(0.37)]
}

/// The rest of a palette, worked out from the colours picked: dimmer text toward the
/// background (and the sidebar's toward the sidebar), a raised panel a little off the
/// background, and the label tint they leave out halfway between the accent and done.
fn custom_palette(side: &CustomPalette, dark: bool) -> Palette {
    let [
        background,
        text,
        sidebar,
        sidebar_text,
        accent,
        _,
        alert,
        star,
        done,
    ] = custom_hexes(side, dark);
    let raised = if dark {
        mix(background, text, 0.04)
    } else {
        mix(background, 0xffffff, 0.6)
    };
    // Where the dimmer text sits: the window, a panel, the sidebar, a field, and a selected
    // row (hovered too); the sidebar's own on it and its selected rows; errors in a window,
    // on a panel and in a field there.
    let (hover, selected) = hover_selected(dark);
    let ink = c(if dark { 0xffffff } else { 0x000000 }, hover);
    let row = over(c(accent, selected), c(background, 1.));
    let side_row = over(c(accent, selected), c(sidebar, 1.));
    let text_grounds = [
        grounds(background, raised, sidebar, dark),
        vec![row, over(ink, row)],
    ]
    .concat();
    let side_grounds = [c(sidebar, 1.), side_row, over(ink, side_row)];
    let error_grounds = [c(background, 1.), c(raised, 1.), over(ink, c(raised, 1.))];
    Palette {
        sidebar,
        surface: background,
        raised,
        text: readable_levels(text_levels(text, background), &text_grounds, dark),
        accents: [accent, alert, star, done, mix(accent, done, 0.5)],
        error: to_hex(readable_at(
            c(alert, 1.),
            &error_grounds,
            dark,
            TEXT_CONTRAST + ROUNDING,
        )),
        shadow: 0x000000,
        scrim: sidebar,
        side_text: readable_levels(text_levels(sidebar_text, sidebar), &side_grounds, dark),
        side_plain: side.sidebar_icons_plain,
    }
}

/// What a colour worked out to reach a ratio is given on top, so it still does once it is
/// rounded to `0xRRGGBB`.
const ROUNDING: f32 = 0.05;

/// What text sits on (opaque): the window, a raised panel, the sidebar and a field's hover
/// fill on each.
fn grounds(surface: u32, raised: u32, sidebar: u32, dark: bool) -> Vec<Hsla> {
    let hover = c(
        if dark { 0xffffff } else { 0x000000 },
        hover_selected(dark).0,
    );
    [surface, raised, sidebar]
        .into_iter()
        .flat_map(|hex| [c(hex, 1.), over(hover, c(hex, 1.))])
        .collect()
}

/// `levels` with its dimmer two (`text3`, `faint`) brought to `TEXT_CONTRAST` on `grounds`.
fn readable_levels(levels: [u32; 4], grounds: &[Hsla], dark: bool) -> [u32; 4] {
    let [text, text2, text3, faint] = levels;
    let lift = |hex: u32| {
        to_hex(readable_at(
            c(hex, 1.),
            grounds,
            dark,
            TEXT_CONTRAST + ROUNDING,
        ))
    };
    [text, text2, lift(text3), lift(faint)]
}

static CUSTOM: std::sync::Mutex<Option<CustomColors>> = std::sync::Mutex::new(None);

/// The custom colours (`Settings::custom_colors`) every window draws with when they are
/// chosen.
pub fn set_custom(custom: Option<CustomColors>) {
    *CUSTOM
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = custom;
}

fn custom_side(dark: bool) -> CustomPalette {
    let custom = CUSTOM
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let custom = custom.as_ref();
    custom
        .map(|c| if dark { &c.dark } else { &c.light })
        .cloned()
        .unwrap_or_default()
}

/// Whether the windows are dark: the custom gradient is the shown theme's (`primary`).
pub fn set_dark(dark: bool) {
    SHOWN_DARK.store(dark, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the windows are dark now (`set_dark`).
pub fn shown_dark() -> bool {
    SHOWN_DARK.load(std::sync::atomic::Ordering::Relaxed)
}

static SHOWN_DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The brand's gradient, as `0xRRGGBB` (glows, the progress bar): a preset's in both
/// themes, the custom one's in the theme shown. The primary button's is deeper
/// (`primary_button`).
pub fn primary() -> (u32, u32) {
    match colors() {
        Colors::Custom => {
            let dark = shown_dark();
            let hexes = custom_hexes(&custom_side(dark), dark);
            (hexes[4], hexes[5])
        }
        colors => preset_primary(colors),
    }
}

/// The primary button's gradient, as `0xRRGGBB`: deep enough at each end for its white
/// words (`TEXT_CONTRAST`). A preset's own; the custom one's ends darkened as far as they
/// need (`white_reads`).
pub fn primary_button() -> (u32, u32) {
    // A Windows contrast theme's highlight, with its own words (`primary_words`).
    if let Some(forced) = crate::integration::display_options().forced_colors {
        return (forced.highlight, forced.highlight);
    }
    button_for(colors(), primary())
}

/// The primary button's words: white, or a Windows contrast theme's words on its highlight.
pub fn primary_words() -> Hsla {
    match crate::integration::display_options().forced_colors {
        Some(forced) => c(forced.highlight_text, 1.),
        None => gpui::white(),
    }
}

/// `primary_button` for `colors`, whose brand gradient (`primary`) is `brand`.
fn button_for(colors: Colors, brand: (u32, u32)) -> (u32, u32) {
    match colors {
        Colors::Custom => (white_reads(brand.0), white_reads(brand.1)),
        Colors::Nimbra => (0x6e5cf6, 0xd6216d),
        Colors::Mono => preset_primary(Colors::Mono),
        Colors::One => (0x2f6cf1, 0x2069ff),
        Colors::Nord => (0x5477a3, 0x4f78a1),
        Colors::JetBrains => (0x2c6def, 0x2c6def),
        Colors::Meridian => (0x3b608f, 0x5177a8),
        Colors::Catppuccin => (0x8839ef, 0x1e66f5),
        Colors::TokyoNight => (0x3d59a1, 0x1b71e7),
        Colors::Gruvbox => (0xaf3a03, 0xc1540d),
        Colors::RosePine => (0xa66461, 0xa66461),
    }
}

/// `hex` darkened along its hue just enough for white words to read on it
/// (`TEXT_CONTRAST`): as it is when they do. Custom colours can be any; a preset's pass.
fn white_reads(hex: u32) -> u32 {
    let color = c(hex, 1.);
    let read = readable_at(color, &[gpui::white()], false, TEXT_CONTRAST + ROUNDING);
    if read == color { hex } else { to_hex(read) }
}

/// How far toward black the primary button goes when hovered (`ui::primary_fill`): darker,
/// so its white words read better rather than worse.
pub const PRIMARY_HOVER_DARKEN: f32 = 0.08;

/// A preset's gradient: Nimbra's violet to rose.
fn preset_primary(colors: Colors) -> (u32, u32) {
    match colors {
        Colors::Nimbra | Colors::Custom => (0x8b7cff, 0xff7ab6),
        Colors::Mono => (0x404040, 0x262626),
        Colors::One => (0x4078f2, 0x528bff),
        Colors::Nord => (0x5e81ac, 0x81a1c1),
        Colors::JetBrains => (0x3574f0, 0x3574f0),
        Colors::Meridian => (0x3b608f, 0x6b8db8),
        Colors::Catppuccin => (0x8839ef, 0x1e66f5),
        Colors::TokyoNight => (0x3d59a1, 0x7aa2f7),
        Colors::Gruvbox => (0xd65d0e, 0xfe8019),
        Colors::RosePine => (0xd7827e, 0xebbcba),
    }
}

static COLORS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The colours every window draws with.
pub fn set_colors(colors: Colors) {
    let at = Colors::ALL.iter().position(|c| *c == colors).unwrap_or(0);
    COLORS.store(at as u8, std::sync::atomic::Ordering::Relaxed);
}

pub fn colors() -> Colors {
    Colors::ALL[COLORS.load(std::sync::atomic::Ordering::Relaxed) as usize]
}

impl Theme {
    /// The theme with an account's colour (`AccountRef::color`, `#rrggbb`) for its accent,
    /// on the sidebar: what is selected is tinted with it as lightly as with the theme's
    /// own, and marks (the keyboard's edge, icons) and words (counts) take it made readable
    /// on the sidebar (`readable_on`, `readable_text_on`). As it is with no colour, or one
    /// that is not `#rrggbb`.
    pub fn with_account_color(self, color: Option<&str>) -> Self {
        match color.and_then(hex_color) {
            Some(color) => {
                let behind = Hsla {
                    a: 1.,
                    ..self.sidebar
                };
                let mark = readable_on(color, behind, self.dark);
                Self {
                    violet: mark,
                    focus: mark,
                    accent_text: if self.heightened {
                        readable_at(color, &[behind], self.dark, HIGH_TEXT_CONTRAST)
                    } else {
                        readable_text_on(color, behind, self.dark)
                    },
                    selected: Hsla {
                        a: self.selected.a,
                        ..color
                    },
                    ..self
                }
            }
            None => self,
        }
    }

    /// The sidebar's background in a Space's colour (`#rrggbb`): mixed into it at 8%, its
    /// opacity kept. The plain one with no colour, or with Mono.
    pub fn space_sidebar(&self, color: Option<&str>) -> Hsla {
        match color.and_then(hex_color) {
            Some(color) if !self.mono => mixed(self.sidebar, color, SPACE_TINT),
            _ => self.sidebar,
        }
    }

    /// The dark theme, or the light one, in the colours chosen: with increased contrast
    /// when asked for (`display_prefs::increased_contrast`), or in a Windows contrast
    /// theme's own colours while one is on.
    pub fn of(dark: bool) -> Self {
        if let Some(colors) = crate::integration::display_options().forced_colors {
            return Self::forced(colors);
        }
        let theme = Self::of_colors(colors(), dark);
        if crate::display_prefs::increased_contrast() {
            heightened_once(theme)
        } else {
            theme
        }
    }

    pub fn dark() -> Self {
        Self::of(true)
    }

    pub fn of_colors(colors: Colors, dark: bool) -> Self {
        Self::of_palette(colors, palette(colors, dark), dark)
    }

    /// A custom theme from its colours (`side`), without the ones chosen for the app.
    #[cfg(test)]
    fn of_custom(side: &CustomPalette, dark: bool) -> Self {
        Self::of_palette(Colors::Custom, custom_palette(side, dark), dark)
    }

    fn of_palette(colors: Colors, p: Palette, dark: bool) -> Self {
        let ink = if dark { 0xffffff } else { 0x000000 };
        let [text, text2, text3, faint] = p.text.map(|hex| c(hex, 1.));
        let [violet, rose, amber, mint, sky] = p.accents.map(|hex| c(hex, 1.));
        let (hover, selected) = hover_selected(dark);
        let (border, border_strong, kbd_bg, kbd_border, shadow, scrim) = if dark {
            (0.07, 0.13, 0.06, 0.10, 0.45, 0.66)
        } else {
            (0.07, 0.12, 0.04, 0.09, 0.14, 0.6)
        };
        let grounds = grounds(p.surface, p.raised, p.sidebar, dark);
        // The focus edge also sits inside a selected row.
        let selected_row = over(c(p.accents[0], selected), c(p.surface, 1.));
        let focus = readable_at(
            violet,
            &[grounds.as_slice(), &[selected_row]].concat(),
            dark,
            NON_TEXT_CONTRAST,
        );
        let tints = if colors == Colors::Mono {
            [text2; 5]
        } else {
            [violet, rose, amber, sky, mint]
        };
        let side_text = p.side_text.map(|hex| c(hex, 1.));
        Self {
            dark,
            sidebar: c(p.sidebar, sidebar_alpha()),
            surface: c(p.surface, 1.),
            raised: c(p.raised, 1.),
            hover: c(ink, hover),
            selected: c(p.accents[0], selected),
            border: c(ink, border),
            border_strong: c(ink, border_strong),
            text,
            text2,
            text3,
            faint,
            violet,
            accent_text: violet,
            focus,
            control_edge: c(
                ink,
                control_edge_once(ink, hover, [p.surface, p.raised, p.sidebar]),
            ),
            rose,
            error: c(p.error, 1.),
            amber,
            mint,
            sky,
            tints,
            mono: colors == Colors::Mono,
            side_text,
            side_plain: p.side_plain,
            kbd_bg: c(ink, kbd_bg),
            kbd_border: c(ink, kbd_border),
            shadow: c(p.shadow, shadow),
            scrim: c(p.scrim, scrim),
            on_tint: None,
            heightened: false,
        }
    }

    /// The theme with increased contrast (macOS Increase Contrast, a Linux desktop's high
    /// contrast, Settings › Appearance › Contrast › Increased): the same colours, made
    /// stronger. Every level of text at `HIGH_TEXT_CONTRAST` on the window, a panel, the
    /// sidebar, under the pointer and on a selected row; lines, edges and the keyboard's
    /// mark at `NON_TEXT_CONTRAST` and more; washes deeper; the sidebar opaque.
    pub fn heightened(self) -> Self {
        let ink = if self.dark { 0xffffff } else { 0x000000 };
        let sidebar = Hsla {
            a: 1.,
            ..self.sidebar
        };
        // Opaque whatever the globals say (`sidebar_alpha` reads them), as increased
        // contrast makes it on every system.
        let theme = Self { sidebar, ..self };
        let behind = [self.surface, self.raised, sidebar];
        let main = theme.heightened_on(&behind, ink);
        // The sidebar's own text, on the sidebar.
        let side = theme.in_sidebar_text_on(sidebar);
        Self {
            side_text: side,
            accent_text: readable_at(self.accent_text, &[sidebar], self.dark, HIGH_TEXT_CONTRAST),
            ..main
        }
    }

    /// `heightened` with its text, lines and washes worked out on `behind` (opaque) alone,
    /// `ink` the colour its lines and washes are drawn in.
    fn heightened_on(self, behind: &[Hsla], ink: u32) -> Self {
        let dark = self.dark;
        let (hover, selected) = heightened_washes(ink, self.selected, dark, behind);
        // Text sits on each background, under the pointer and on a selected row.
        let grounds: Vec<Hsla> = behind
            .iter()
            .flat_map(|b| {
                [
                    *b,
                    over(hover, *b),
                    over(selected, *b),
                    over(hover, over(selected, *b)),
                ]
            })
            .collect();
        let text = readable_at(self.text, &grounds, dark, HIGH_TEXT_CONTRAST);
        let level = |ink: Hsla| toward_ratio(ink, text, &grounds, HIGH_TEXT_CONTRAST);
        // Lines and edges: the least of the ink that shows at `NON_TEXT_CONTRAST`, and
        // control edges and keys a step past it.
        let edge = edge_alpha(ink, &grounds, NON_TEXT_CONTRAST);
        let strong = edge_alpha(ink, &grounds, TEXT_CONTRAST);
        Self {
            hover,
            selected,
            text,
            text2: level(self.text2),
            text3: level(self.text3),
            faint: level(self.faint),
            border: c(ink, edge),
            border_strong: c(ink, edge),
            control_edge: c(ink, strong.max(self.control_edge.a)),
            kbd_border: c(ink, strong),
            focus: readable_at(self.focus, &grounds, dark, TEXT_CONTRAST),
            error: readable_at(self.error, &grounds, dark, HIGH_TEXT_CONTRAST),
            heightened: true,
            ..self
        }
    }

    /// The sidebar's text levels at `HIGH_TEXT_CONTRAST` on `sidebar` (opaque), under the
    /// pointer and on a selected row there.
    fn in_sidebar_text_on(&self, sidebar: Hsla) -> [Hsla; 4] {
        let [text, text2, text3, faint] = self.side_text;
        let ink = if text.l > 0.5 { 0xffffff } else { 0x000000 };
        let (hover, selected) = heightened_washes(ink, self.selected, self.dark, &[sidebar]);
        let grounds = [
            sidebar,
            over(hover, sidebar),
            over(selected, sidebar),
            over(hover, over(selected, sidebar)),
        ];
        let dark = text.l > 0.5;
        let text = readable_at(text, &grounds, dark, HIGH_TEXT_CONTRAST);
        let level = |ink: Hsla| toward_ratio(ink, text, &grounds, HIGH_TEXT_CONTRAST);
        [text, level(text2), level(text3), level(faint)]
    }

    /// This theme for a row in `tint`: its `surface` the tint mixed in, its text, marks and
    /// lines readable there (at `TEXT_CONTRAST`, or `HIGH_TEXT_CONTRAST` with increased
    /// contrast). None in a Windows contrast theme, which has no tints.
    pub fn tinted(&self, tint: Tint) -> Option<Theme> {
        if crate::integration::display_options()
            .forced_colors
            .is_some()
        {
            return None;
        }
        Some(tinted_once(*self, tint))
    }

    /// A snooze chip's fill, and its icon and words.
    pub fn snooze(&self) -> (Hsla, Hsla) {
        match self.on_tint {
            Some(on) => (on.snooze, on.snooze_words),
            None => (self.amber.opacity(SNOOZE_FILL), self.amber),
        }
    }

    /// The edge of an open or picked row while rows may be tinted: solid, as its wash alone
    /// is close to some tints.
    pub fn row_edge(&self) -> Hsla {
        match self.on_tint {
            Some(on) => on.edge,
            None => self.edge_beside(self.surface),
        }
    }

    /// `row_edge` in a list whose plain rows are on `beside`: `violet` where that shows
    /// against both the lit row and `beside`, else the text's colour.
    fn edge_beside(&self, beside: Hsla) -> Hsla {
        let shows = [over(self.selected, self.surface), beside]
            .iter()
            .all(|ground| contrast(self.violet, *ground) >= NON_TEXT_CONTRAST);
        if shows { self.violet } else { self.text }
    }

    /// The tint at full strength: a swatch, and yellow behind found words (`found`).
    pub fn tint_hue(&self, tint: Tint) -> Hsla {
        let (light, dark) = tint_hexes(tint);
        c(if self.dark { dark } else { light }, 1.)
    }

    /// `self` with the colours of `row`, a tinted theme made from it, that `tinted_for`
    /// changes.
    fn with_row_colours(&self, row: &Theme) -> Theme {
        Self {
            surface: row.surface,
            raised: row.raised,
            hover: row.hover,
            selected: row.selected,
            border: row.border,
            border_strong: row.border_strong,
            control_edge: row.control_edge,
            kbd_border: row.kbd_border,
            text: row.text,
            text2: row.text2,
            text3: row.text3,
            faint: row.faint,
            violet: row.violet,
            amber: row.amber,
            rose: row.rose,
            focus: row.focus,
            tints: row.tints,
            on_tint: row.on_tint,
            ..*self
        }
    }

    /// `tinted`, worked out: the ground the tint mixed into `surface`, then the text, marks
    /// and lines moved only as far as they must to read on it (the row at rest, under the
    /// pointer, selected and both), and on a note, which is drawn on the plain surface.
    fn tinted_for(&self, tint: Tint) -> Theme {
        let dark = self.dark;
        let hue = self.tint_hue(tint);
        let mix = tint_mix(dark);
        let surface = mixed(self.surface, hue, mix);
        let raised = mixed(self.raised, hue, mix);
        // A note is drawn on the plain surface, so the tint and the washes stay out from
        // under it.
        let note = over(crate::notes::colors(self, None).0, self.surface);
        let ink = if dark { 0xffffff } else { 0x000000 };
        let (hover, selected) = if self.heightened {
            let (hover, selected) = heightened_washes(ink, self.selected, dark, &[surface]);
            let words = c(ink, 1.);
            let room = |hover: Hsla, selected: Hsla| {
                [
                    surface,
                    over(hover, surface),
                    over(selected, surface),
                    over(hover, over(selected, surface)),
                ]
                .iter()
                .all(|g| contrast(words, *g) >= HIGH_TEXT_CONTRAST + ROUNDING)
            };
            // How far a selected row is from the ground: in the plain theme (what the
            // increased contrast one started from), and here.
            let apart = |selected: Hsla, ground: Hsla| {
                let (a, b) = (Rgba::from(over(selected, ground)), Rgba::from(ground));
                ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
            };
            let wanted = 0.7 * apart(self.selected, self.surface);
            if room(hover, selected) && apart(selected, surface) >= wanted {
                (hover, selected)
            } else {
                // The wash that lightens the ground leaves no room for text in `ink` or
                // too little to see: one that darkens it (lightens, in the light theme)
                // does neither, as deep as selected is told apart.
                let against = c(if dark { 0x000000 } else { 0xffffff }, 1.);
                let deep = (1..=100)
                    .map(|n| n as f32 / 100.)
                    .find(|a| apart(Hsla { a: *a, ..against }, surface) >= wanted)
                    .unwrap_or(1.);
                (
                    Hsla {
                        a: hover.a,
                        ..against
                    },
                    Hsla { a: deep, ..against },
                )
            }
        } else {
            (self.hover, self.selected)
        };
        let row = [
            surface,
            over(hover, surface),
            over(selected, surface),
            over(hover, over(selected, surface)),
        ];
        let grounds: Vec<Hsla> = row.into_iter().chain([note, raised]).collect();
        let (words, marks) = if self.heightened {
            (HIGH_TEXT_CONTRAST, NON_TEXT_CONTRAST)
        } else {
            (TEXT_CONTRAST, NON_TEXT_CONTRAST)
        };
        let text = readable_at(self.text, &grounds, dark, words);
        let level = |ink: Hsla| toward_ratio(ink, text, &grounds, words);
        let mark = |ink: Hsla| readable_at(ink, &grounds, dark, marks);
        let mut tinted = Self {
            surface,
            raised,
            hover,
            selected,
            text,
            text2: level(self.text2),
            text3: level(self.text3),
            faint: level(self.faint),
            violet: mark(self.violet),
            amber: mark(self.amber),
            rose: mark(self.rose),
            focus: readable_at(
                self.focus,
                &grounds,
                dark,
                if self.heightened {
                    TEXT_CONTRAST
                } else {
                    marks
                },
            ),
            tints: self.tints.map(|t| readable_at(t, &grounds, dark, words)),
            ..*self
        };
        // Fades only where even white words would not read on the usual fill: with increased
        // contrast, in some dark themes.
        let snooze = strongest_fill(tinted.amber, SNOOZE_FILL, c(ink, 1.), &row, words);
        tinted.on_tint = Some(OnTint {
            edge: tinted.edge_beside(self.surface),
            snooze,
            snooze_words: readable_at(
                tinted.amber,
                &row.map(|ground| over(snooze, ground)),
                dark,
                words,
            ),
        });
        if self.heightened {
            // Lines the least of the ink that shows, as `heightened_on` draws them.
            let edge = edge_alpha(ink, &grounds, NON_TEXT_CONTRAST);
            let strong = edge_alpha(ink, &grounds, TEXT_CONTRAST);
            tinted.border = c(ink, edge);
            tinted.border_strong = c(ink, edge);
            tinted.control_edge = c(ink, strong.max(self.control_edge.a));
            tinted.kbd_border = c(ink, strong);
        }
        tinted
    }

    /// The interface in a Windows contrast theme's own colours (`GetSysColor`), as Windows'
    /// apps draw: its text colour for every level of text and every line, its window colour
    /// behind, its button colour for the sidebar, its highlight for what is selected (a
    /// wash, with the keyboard's mark in full) and the accent, its link colour for links.
    pub fn forced(colors: crate::integration::ForcedColors) -> Self {
        let text = c(colors.text, 1.);
        let window = c(colors.window, 1.);
        let highlight = c(colors.highlight, 1.);
        Self {
            dark: colors.dark(),
            sidebar: c(colors.button, 1.),
            surface: window,
            raised: window,
            hover: c(colors.highlight, 0.18),
            selected: c(colors.highlight, 0.32),
            border: text,
            border_strong: text,
            text,
            text2: text,
            text3: text,
            faint: text,
            violet: highlight,
            accent_text: text,
            focus: highlight,
            control_edge: text,
            rose: text,
            error: text,
            amber: text,
            mint: text,
            sky: text,
            tints: [text; 5],
            mono: true,
            side_text: [text; 4],
            side_plain: true,
            kbd_bg: window,
            kbd_border: text,
            shadow: c(0x000000, 0.),
            scrim: c(colors.window, 0.8),
            on_tint: None,
            heightened: true,
        }
    }

    /// Behind every other message of a striped list (Settings › Appearance).
    pub fn stripe(&self) -> Hsla {
        self.hover
    }

    /// A striped list's row under the pointer: as far from a stripe as a stripe is from the
    /// rows beside it.
    pub fn hover_striped(&self) -> Hsla {
        Hsla {
            a: self.hover.a * 2.,
            ..self.hover
        }
    }

    /// The theme in the sidebar: its own text, hover and lines that show on it (light
    /// ones on a dark sidebar), and with plain icons, every label not given a colour in
    /// its plain one.
    pub fn in_sidebar(self) -> Self {
        let [text, text2, text3, faint] = self.side_text;
        if [text, text2, text3, faint] == [self.text, self.text2, self.text3, self.faint]
            && !self.side_plain
        {
            return self;
        }
        let (ink, hover, border, border_strong) = if text.l > 0.5 {
            (0xffffff, 0.045, 0.07, 0.13)
        } else {
            (0x000000, 0.035, 0.07, 0.12)
        };
        let sided = Self {
            text,
            text2,
            text3,
            faint,
            hover: c(ink, hover),
            border: c(ink, border),
            border_strong: c(ink, border_strong),
            tints: if self.side_plain {
                [text2; 5]
            } else {
                self.tints
            },
            mono: self.mono || self.side_plain,
            ..self
        };
        if self.heightened {
            // Its text and lines on the sidebar alone, at the same ratios.
            let behind = Hsla {
                a: 1.,
                ..self.sidebar
            };
            sided.heightened_on(&[behind], ink)
        } else {
            sided
        }
    }

    /// With one-colour sidebar icons, every label not given a colour in the plain icon one,
    /// so menus that list labels match the sidebar.
    pub fn label_icons(self) -> Self {
        if !self.side_plain {
            return self;
        }
        Self {
            tints: [self.text2; 5],
            mono: true,
            ..self
        }
    }

    /// The dark surface as `[r, g, b]`, for the page under a darkened email (`dark_mail.js`).
    pub fn dark_surface() -> [u8; 3] {
        let p = palette(colors(), true);
        [
            (p.surface >> 16) as u8,
            (p.surface >> 8) as u8,
            p.surface as u8,
        ]
    }

    /// Words and icons on an accent colour (a swipe's buttons): white in both themes, as
    /// iOS's `OnAccent`.
    pub fn on_accent(&self) -> Hsla {
        gpui::white()
    }

    /// Words and icons on a swipe's button filled with `fill`: white where white reads
    /// (`TEXT_CONTRAST`), else `fill`'s own hue darkened until it does (the pale accents
    /// of a dark theme: mint, amber, sky).
    pub fn on_swipe(&self, fill: Hsla) -> Hsla {
        let white = gpui::white();
        if contrast(white, fill) >= TEXT_CONTRAST {
            return white;
        }
        readable_at(fill, &[fill], false, TEXT_CONTRAST)
    }

    /// A button that removes or replaces something: its fill, and its words on it at
    /// `TEXT_CONTRAST`. In light, white on the rose, darkened just enough; in dark, where
    /// the rose is pale, words of its own hue (`on_swipe`).
    pub fn removing(&self) -> (Hsla, Hsla) {
        if self.dark {
            return (self.rose, self.on_swipe(self.rose));
        }
        let white = gpui::white();
        (readable_text_on(self.rose, white, false), white)
    }

    /// Links in what is being written: the accent, or with a grey one (Mono, a custom set
    /// made from it), a plain link blue, so a link reads as one.
    pub fn link(&self) -> Hsla {
        if let Some(forced) = crate::integration::display_options().forced_colors {
            return c(forced.link, 1.);
        }
        match (self.mono || self.violet.s < 0.2, self.dark) {
            (true, true) => c(0x8ab4f8, 1.),
            (true, false) => c(0x1a73e8, 1.),
            _ => self.violet,
        }
    }

    /// A label's colour: the one it was given (`#rrggbb`, `label_colors`), else the tint of
    /// its place in the label list (in Mono, its plain colour).
    pub fn label_tint(&self, color: Option<&str>, index: usize) -> Hsla {
        match color.and_then(hex_color) {
            Some(given) => given,
            None => self.tints[index % self.tints.len()],
        }
    }

    /// `ink`, one of this theme's colours for a menu's icons, as `now` has it. One that is
    /// not the theme's (a label's own) stays.
    pub fn same_in(&self, now: &Self, ink: Hsla) -> Hsla {
        let inks = |t: &Self| {
            let words = [t.text, t.text2, t.text3, t.faint, t.violet, t.rose, t.error];
            words
                .into_iter()
                .chain(t.label_icons().tints)
                .chain(t.tints)
        };
        inks(self)
            .zip(inks(now))
            .find_map(|(was, now)| (was == ink).then_some(now))
            .unwrap_or(ink)
    }

    /// A label chip's colour.
    pub fn accent(&self, a: Accent) -> Hsla {
        match a {
            Accent::Violet => self.tints[0],
            Accent::Rose => self.tints[1],
            Accent::Amber => self.tints[2],
            Accent::Sky => self.tints[3],
            Accent::Mint => self.tints[4],
        }
    }
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Accent {
    Violet,
    Rose,
    #[allow(dead_code)]
    Amber,
    #[allow(dead_code)]
    Mint,
    Sky,
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub enum Tone {
    Violet,
    Rose,
    #[allow(dead_code)]
    Amber,
    #[allow(dead_code)]
    Mint,
    Sky,
    #[default]
    Graphite,
    /// A colour picked for someone (`Settings::avatar_colors`), as `0xRRGGBB`.
    Picked(u32),
}

impl Tone {
    pub fn gradient(self) -> Background {
        let (a, b) = self.stops();
        gradient(135., c(a, 1.), c(b, 1.))
    }

    /// The gradient's two colours, as `0xRRGGBB`: top left, then bottom right.
    pub fn stops(self) -> (u32, u32) {
        match self {
            Tone::Violet => (0x9b8cff, 0x5b47e0),
            Tone::Rose => (0xff9cc8, 0xe0457f),
            Tone::Amber => (0xffd08a, 0xf07d2e),
            Tone::Mint => (0x8bf0c7, 0x16a979),
            Tone::Sky => (0x9dd8ff, 0x2f7fe0),
            Tone::Graphite => (0x6d6c78, 0x2a2a33),
            // As the others run: a pale tint at the top left, and at the bottom right the
            // colour deeper and as vivid (black mixed in would grey it), so the initials
            // read on a light colour too.
            Tone::Picked(rgb) => (mix(rgb, 0xffffff, 0.4), deeper(rgb)),
        }
    }
}

/// `rgb` (`0xRRGGBB`) darker by a tenth of its lightness range and fully saturated toward its
/// own hue, as the built-in tones' second stops are.
fn deeper(rgb: u32) -> u32 {
    let color = c(rgb, 1.);
    let deep = gpui::hsla(
        color.h,
        (color.s + 0.2).min(1.),
        (color.l - 0.1).max(0.),
        1.,
    );
    to_hex(deep)
}

/// How much of a control shows while it can do nothing.
pub const DISABLED: f32 = 0.5;

pub const SANS: &str = "Geist";
pub const MONO: &str = "Geist Mono";
pub const SERIF: &str = "Instrument Serif";

/// The serif of Inbox zero's Classic look (Settings › Appearance), and nothing else: the
/// rest of the app is set in Geist. Instrument Serif has only the Latin alphabet (with
/// Hungarian's ő ű and Romanian's ș ț): Cyrillic, Greek and the Chinese, Japanese and
/// Korean scripts get a serif of each system that has them (on a system without it, GPUI
/// falls back to its own).
pub fn serif() -> &'static str {
    use crate::i18n::Language;
    let mac = cfg!(target_os = "macos");
    let windows = cfg!(target_os = "windows");
    match crate::i18n::language() {
        Language::Russian | Language::Ukrainian if mac => "PT Serif",
        Language::Russian | Language::Ukrainian if windows => "Georgia",
        Language::Russian | Language::Ukrainian => "Noto Serif",
        // Neither Instrument Serif nor PT Serif has Greek; Georgia has, with its italic.
        Language::Greek if mac || windows => "Georgia",
        Language::Greek => "Noto Serif",
        Language::Japanese if mac => "Hiragino Mincho ProN",
        Language::Japanese if windows => "Yu Mincho",
        Language::Japanese => "Noto Serif CJK JP",
        Language::ChineseSimplified if mac => "Songti SC",
        Language::ChineseSimplified if windows => "SimSun",
        Language::ChineseSimplified => "Noto Serif CJK SC",
        Language::ChineseTraditional if mac => "Songti TC",
        Language::ChineseTraditional if windows => "MingLiU",
        Language::ChineseTraditional => "Noto Serif CJK TC",
        Language::Korean if mac => "AppleMyungjo",
        Language::Korean if windows => "Batang",
        Language::Korean => "Noto Serif CJK KR",
        _ => SERIF,
    }
}

/// Whether the serif's italic is used: Chinese, Japanese and Korean have no italic, and a
/// slanted Mincho only looks broken.
pub fn serif_italic() -> bool {
    use crate::i18n::Language;
    !matches!(
        crate::i18n::language(),
        Language::Japanese
            | Language::ChineseSimplified
            | Language::ChineseTraditional
            | Language::Korean
    )
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_menus_icons_change_with_the_theme() {
        let of = |dark| Theme::of_colors(Colors::Nimbra, dark);
        for (was, now) in [(of(false), of(true)), (of(true), of(false))] {
            assert_ne!(was.text2, now.text2);
            assert_eq!(was.same_in(&now, was.text), now.text);
            assert_eq!(was.same_in(&now, was.text2), now.text2);
            assert_eq!(was.same_in(&now, was.text3), now.text3);
            for (was_tint, now_tint) in was.tints.into_iter().zip(now.tints) {
                assert_eq!(was.same_in(&now, was_tint), now_tint);
            }
            // A label's own colour is no theme's.
            let own = hex_color("#123456").unwrap();
            assert_eq!(was.same_in(&now, own), own);
        }
    }

    #[test]
    fn a_label_is_in_the_colour_it_was_given_else_its_places_tint() {
        let t = Theme::of_colors(Colors::Nimbra, true);
        assert_eq!(t.label_tint(Some("#4a86e8"), 3), c(0x4a86e8, 1.));
        assert_eq!(t.label_tint(None, 6), t.tints[1]);
        assert_eq!(t.label_tint(Some("blue"), 2), t.tints[2]);
        // Mono: plain unless given a colour, in the sidebar too.
        let mono = Theme::of_colors(Colors::Mono, false);
        assert_eq!(mono.label_tint(None, 0), mono.text2);
        assert_eq!(mono.label_tint(Some("#4a86e8"), 0), c(0x4a86e8, 1.));
        let side = mono.in_sidebar();
        assert_eq!(side.label_tint(None, 0), side.text2);
        assert_eq!(side.label_tint(Some("#4a86e8"), 0), c(0x4a86e8, 1.));
        assert_eq!(hex_color("#fb4c2f"), Some(c(0xfb4c2f, 1.)));
        assert_eq!(hex_color("#fb4c2"), None);
    }

    #[test]
    fn custom_colours_start_from_a_preset_and_work_out_the_rest() {
        set_custom(Some(custom_from(Colors::Nord)));
        for dark in [false, true] {
            let (nord, own) = (
                Theme::of_colors(Colors::Nord, dark),
                Theme::of_colors(Colors::Custom, dark),
            );
            assert_eq!(own.surface, nord.surface);
            assert_eq!(own.text, nord.text);
            assert_eq!(
                [own.violet, own.rose, own.amber, own.mint],
                [nord.violet, nord.rose, nord.amber, nord.mint]
            );
        }
        // A colour missing or not `#rrggbb` takes Nimbra's.
        let side = CustomPalette {
            accent: "teal".into(),
            ..Default::default()
        };
        assert_eq!(
            custom_hexes(&side, true),
            preset_hexes(Colors::Nimbra, true)
        );
        assert_eq!(mix(0x000000, 0xffffff, 0.5), 0x808080);
        // The sidebar's text is the text until picked; a preset's sidebar is as before.
        let side = CustomPalette {
            text: "#101010".into(),
            ..Default::default()
        };
        assert_eq!(custom_hexes(&side, true)[3], 0x101010);
        let nimbra = Theme::of_colors(Colors::Nimbra, true);
        assert_eq!(nimbra.in_sidebar().hover, nimbra.hover);
    }

    /// Every preset (and Custom from its defaults and from each preset), in both themes,
    /// keeps WCAG's minimums: text at 4.5:1 on what it sits on, the focus edge and control
    /// edges at 3:1, and the primary button's white words at 4.5:1 along its gradient, at
    /// rest and hovered.
    #[test]
    fn every_theme_keeps_its_contrast() {
        let mut failures = Vec::new();
        let mut check = |what: String, ratio: f32, least: f32| {
            if ratio < least - 0.005 {
                failures.push(format!("{what}: {ratio:.2} < {least}"));
            }
        };
        // Each theme with its primary button's gradient, built without the app's globals
        // (the colours chosen, the custom ones, the theme shown), which other tests set.
        let mut themes: Vec<(String, Theme, (u32, u32))> = Vec::new();
        for colors in Colors::ALL.into_iter().filter(|c| *c != Colors::Custom) {
            for dark in [false, true] {
                let button = button_for(colors, preset_primary(colors));
                themes.push((
                    format!("{colors:?}"),
                    Theme::of_colors(colors, dark),
                    button,
                ));
            }
        }
        // Custom, as a person starts it: Nimbra's own, then each preset copied.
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
                let hexes = custom_hexes(side, dark);
                let button = button_for(Colors::Custom, (hexes[4], hexes[5]));
                let theme = Theme::of_custom(side, dark);
                themes.push((format!("Custom from {from:?}"), theme, button));
            }
        }
        for (name, t, (from, to)) in themes {
            let dark = t.dark;
            {
                let theme = format!("{name} {}", if dark { "dark" } else { "light" });
                let opaque = |c: Hsla| Hsla { a: 1., ..c };
                let (surface, raised, sidebar) = (t.surface, t.raised, opaque(t.sidebar));
                let field = |g: Hsla| over(t.hover, g);
                let row = over(t.selected, surface);
                let row_hovered = over(t.hover, row);
                let text_grounds = [
                    ("window", surface),
                    ("raised", raised),
                    ("sidebar", sidebar),
                    ("field", field(surface)),
                    ("raised field", field(raised)),
                    ("selected row", row),
                ];
                for (role, ink) in [("text3", t.text3), ("faint", t.faint)] {
                    for (ground, behind) in text_grounds {
                        check(
                            format!("{theme} {role} on {ground}"),
                            contrast(ink, behind),
                            TEXT_CONTRAST,
                        );
                    }
                }
                // Errors show in a window, on a panel and in its fields (Settings, sheets).
                for (ground, behind) in [
                    ("window", surface),
                    ("raised", raised),
                    ("raised field", field(raised)),
                ] {
                    check(
                        format!("{theme} error on {ground}"),
                        contrast(t.error, behind),
                        TEXT_CONTRAST,
                    );
                }
                // A word a search found, on every row of the list and the search panel.
                let (found, amber) = t.found();
                for ground in [surface, raised] {
                    let selected = over(t.selected, ground);
                    for row in [
                        ground,
                        over(t.hover, ground),
                        selected,
                        over(t.hover, selected),
                    ] {
                        check(
                            format!("{theme} found words"),
                            contrast(found, over(amber, row)),
                            TEXT_CONTRAST,
                        );
                    }
                }
                check(
                    format!("{theme} text3 on a hovered selected row"),
                    contrast(t.text3, row_hovered),
                    TEXT_CONTRAST,
                );
                let side = t.in_sidebar();
                for (role, ink) in [("text3", side.text3), ("faint", side.faint)] {
                    check(
                        format!("{theme} sidebar {role}"),
                        contrast(ink, sidebar),
                        TEXT_CONTRAST,
                    );
                }
                for (ground, behind) in [
                    ("window", surface),
                    ("raised", raised),
                    ("sidebar", sidebar),
                    ("selected row", row),
                ] {
                    check(
                        format!("{theme} focus on {ground}"),
                        contrast(t.focus, behind),
                        NON_TEXT_CONTRAST,
                    );
                }
                for (ground, behind) in [
                    ("window", surface),
                    ("raised", raised),
                    ("sidebar", sidebar),
                    ("field", field(surface)),
                    ("raised field", field(raised)),
                    ("sidebar field", field(sidebar)),
                ] {
                    check(
                        format!("{theme} control edge on {ground}"),
                        contrast(over(t.control_edge, behind), behind),
                        NON_TEXT_CONTRAST,
                    );
                }
                // The button that removes something.
                let (fill, words) = t.removing();
                check(
                    format!("{theme} removing button"),
                    contrast(words, fill),
                    TEXT_CONTRAST,
                );
                // A swipe's word and icon on each accent it can be filled with.
                for (action, fill) in [
                    ("Done", t.mint),
                    ("Snooze", t.amber),
                    ("Trash", t.rose),
                    ("Read", t.sky),
                    ("violet", t.violet),
                ] {
                    check(
                        format!("{theme} swipe {action}"),
                        contrast(t.on_swipe(fill), fill),
                        TEXT_CONTRAST,
                    );
                }
            }
            for level in [0., 1.] {
                for step in 0..=10 {
                    let at = mixed(c(from, 1.), c(to, 1.), step as f32 / 10.);
                    let fill = mixed(at, gpui::black(), PRIMARY_HOVER_DARKEN * level);
                    check(
                        format!("{name} primary button at {step}/10, hover {level}"),
                        contrast(gpui::white(), fill),
                        TEXT_CONTRAST,
                    );
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// An account's colour on the light sidebar: marks at 3:1, its counts at 4.5:1, its
    /// selected wash in the colour itself; the dark sidebar keeps every colour as it is.
    #[test]
    fn an_accounts_colour_reads_on_the_sidebar() {
        for hex in nimbra_core::label_colors::PALETTE
            .iter()
            .map(|(_, hex)| *hex)
        {
            for dark in [false, true] {
                let t = Theme::of_colors(Colors::Nimbra, dark);
                let a = t.with_account_color(Some(hex));
                let sidebar = Hsla { a: 1., ..t.sidebar };
                assert!(
                    contrast(a.focus, sidebar) >= NON_TEXT_CONTRAST - 0.005,
                    "{hex}"
                );
                assert!(
                    contrast(a.violet, sidebar) >= NON_TEXT_CONTRAST - 0.005,
                    "{hex}"
                );
                assert!(
                    contrast(a.accent_text, sidebar) >= TEXT_CONTRAST - 0.005,
                    "{hex}"
                );
                let color = hex_color(hex).unwrap();
                assert_eq!(
                    a.selected,
                    Hsla {
                        a: t.selected.a,
                        ..color
                    }
                );
                if dark {
                    assert_eq!(a.violet, color, "{hex} stays as it is in dark");
                }
            }
        }
    }
}

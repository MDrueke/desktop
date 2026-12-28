//! An empty Space: the Space shown has no account yet. The sidebar shows the Space's
//! header where the search field would be (there is nothing to search); the list and the reader are one pane that says what
//! the Space is for, with Add account's provider cards (an account added there joins this
//! Space) and the accounts of the other Spaces, each with Move here.
//!
//! Narrow windows (tiling window managers size them well under `ui::MIN_WINDOW`): under
//! `WIDE` the two columns stack and the pane scrolls; the move rows give up their Space's
//! chip, then their button's label; at the narrowest the tile and headline step down.

use super::spaces::{CHIP_FILL, space_color, space_ink, space_letter};
use super::*;

/// The pane's width from which the columns sit side by side: two columns, their gap and
/// room at both sides.
pub(super) const WIDE: f32 = 2. * COLUMN + COLUMNS_GAP + 2. * SIDE;
/// A column, the gap between two, and the least room left at the pane's sides.
const COLUMN: f32 = 420.;
const COLUMNS_GAP: f32 = 40.;
const SIDE: f32 = 20.;
/// Under it, the hero (tile and headline) steps down a size.
const SMALL: f32 = 400.;
/// The move rows: under these column widths, their Space's chip goes, then the button's
/// label (its name for screen readers stays).
const ROW_CHIP: f32 = 400.;
const ROW_LABEL: f32 = 330.;
/// How many accounts the move column lists before "Show all".
const MOVE_FIRST: usize = 4;

/// How the pane is laid out at a width (design points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    /// The columns side by side (else stacked, the pane scrolling).
    pub wide: bool,
    /// A column's width.
    pub column: f32,
    /// The move rows show their Space's chip, and their button's label.
    pub chip: bool,
    pub label: bool,
    /// The tile and the headline at their smaller size.
    pub small: bool,
}

impl Layout {
    pub(super) fn at(width: f32) -> Self {
        let wide = width >= WIDE - 0.5;
        let column = if wide {
            COLUMN
        } else {
            (width - 2. * SIDE).clamp(0., COLUMN)
        };
        Layout {
            wide,
            column,
            chip: column >= ROW_CHIP,
            label: column >= ROW_LABEL,
            small: width < SMALL,
        }
    }
}

thread_local! {
    /// The Space whose move column shows every account ("Show all").
    static SHOWN_ALL: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// A Space's glyph at any size: its icon, else its letter at `letter` points.
fn glyph(space: &crate::settings::Space, size: f32, letter: f32, ink: Hsla) -> AnyElement {
    match space
        .icon
        .as_deref()
        .filter(|name| super::spaces::ICONS.contains(name))
    {
        Some(name) => icon(name, size, ink).into_any_element(),
        None => div()
            .text_size(dp(letter))
            .line_height(dp((letter * 1.2).round()))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .child(space_letter(&space.name))
            .into_any_element(),
    }
}

/// The hero tile's glyph colour on a tile of `color`: white where it reads at 3:1, else
/// the Space's colour deepened until it does (`readable_on`, as the switcher's items).
fn tile_ink(color: Hsla) -> Hsla {
    let white = gpui::white();
    let mid = crate::theme::mixed(color, gpui::black(), 0.05);
    if crate::theme::contrast(white, mid) >= crate::theme::NON_TEXT_CONTRAST {
        white
    } else {
        crate::theme::readable_on(color, mid, false)
    }
}

/// What a hero tile is drawn on: its colour, lit from the top (a Space's tile, the status
/// screen's icons), or the raised surface (a provider's logo, in its own colours).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Face {
    Tinted,
    Raised,
}

/// A big tile over an empty pane's headline, `(side, radius)`, lifted on a shadow and a
/// soft halo in `color` behind it: an empty Space's, and the status screen's. `wide` gives
/// the halo its larger size.
pub(super) fn hero_tile(
    t: &Theme,
    color: Hsla,
    (side, radius): (f32, f32),
    wide: bool,
    face: Face,
    glyph: AnyElement,
) -> Div {
    let white = gpui::white();
    let lift = if t.dark {
        shadow(color.opacity(0.45), 12., 40., -6.)
    } else {
        shadow(
            crate::theme::mixed(color, gpui::black(), 0.2).opacity(0.40),
            12.,
            36.,
            -8.,
        )
    };
    // A soft light behind the tile: GPUI has no blur, so a wide shadow of a shape that
    // draws nothing, centred on the tile.
    let (halo_w, halo_h) = if wide { (360., 140.) } else { (300., 120.) };
    let halo = div()
        .absolute()
        .left(dp(side / 2. - halo_w / 2.))
        .top(dp(side / 2. - halo_h / 2.))
        .w(dp(halo_w))
        .h(dp(halo_h))
        .rounded_full()
        // Tuned against the frame's 120 pt layer blur (a shadow's blur spreads its colour
        // thinner, so it starts stronger).
        .shadow(vec![shadow(
            color.opacity(if t.dark { 0.34 } else { 0.42 }),
            0.,
            140.,
            70.,
        )]);
    let tile = div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(side))
        .rounded(dp(radius))
        .border_1()
        .shadow(vec![lift])
        .map(|d| match face {
            Face::Tinted => d
                .bg(gpui::linear_gradient(
                    180.,
                    gpui::linear_color_stop(crate::theme::mixed(color, white, 0.22), 0.),
                    gpui::linear_color_stop(crate::theme::mixed(color, gpui::black(), 0.12), 1.),
                ))
                .border_color(if t.dark {
                    white.opacity(0.22)
                } else {
                    gpui::black().opacity(0.06)
                }),
            Face::Raised => d.bg(t.raised).border_color(t.border_strong),
        })
        .child(glyph);
    div().relative().flex_none().child(halo).child(tile)
}

/// The colour of a glyph on a tinted hero tile of `color`: white where it reads at 3:1,
/// else the colour deepened until it does.
pub(super) fn hero_ink(color: Hsla) -> Hsla {
    tile_ink(color)
}

impl Nimbra {
    /// The sidebar of an empty Space: the Space's header (its chip, its name, "No accounts
    /// yet") where the search field would be, on `SIDEBAR_INSET`. No search field: there
    /// is nothing in the Space to search.
    pub(super) fn empty_space_view(&self, t: &Theme) -> AnyElement {
        let id = self.settings.active_space_id().to_string();
        let Some(space) = self.settings.spaces.iter().find(|s| s.id == id).cloned() else {
            return div().into_any_element();
        };
        let color = space_color(t, &space);
        let fill = if space.color.is_some() {
            color.opacity(CHIP_FILL)
        } else {
            t.selected
        };
        let chip = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(28.))
            .rounded(dp(8.))
            .bg(fill)
            .child(glyph(&space, 16., 13., space_ink(t, &space, t.sidebar)));
        let header = div()
            .id("empty-space-header")
            .debug_selector(|| "empty-space-header".into())
            // For a screen reader, the Space's name over what the sidebar has (nothing yet).
            .role(gpui::Role::Heading)
            .aria_level(2)
            .aria_label(space.name.clone())
            .aria_description(t!("spaces-empty-sidebar"))
            .flex()
            .items_center()
            .gap(dp(10.))
            .py(dp(4.))
            .child(chip)
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text)
                            .truncate()
                            .child(space.name.clone()),
                    )
                    .child(meta(t!("spaces-empty-sidebar"), t.text3)),
            );
        div()
            .id("empty-space")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .px(dp(super::sidebar::SIDEBAR_INSET))
            .child(
                div()
                    .h(dp(super::sidebar::search_clear()))
                    .flex_none()
                    .on_mouse_down(MouseButton::Left, drag_or_zoom),
            )
            .child(header)
            .into_any_element()
    }

    /// The list and the reader of an empty Space, as one pane `width` wide: the wash and
    /// the halo in the Space's colour, its tile, what it is for, then Add an account and
    /// Move one here.
    pub(super) fn empty_space(&self, t: &Theme, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let id = self.settings.active_space_id().to_string();
        let Some(space) = self.settings.spaces.iter().find(|s| s.id == id).cloned() else {
            return div().flex_1().into_any_element();
        };
        let layout = Layout::at(width);
        let color = space_color(t, &space);
        // The wash: from the top, gone at 55% of the height.
        let wash = div().absolute().inset_0().bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(color.opacity(if t.dark { 0.05 } else { 0.10 }), 0.),
            gpui::linear_color_stop(color.opacity(0.), 0.55),
        ));
        let hero = self.empty_hero(t, &space, color, layout);
        let lede = div()
            .id("empty-space-line")
            .role(gpui::Role::Paragraph)
            .aria_label(t!("spaces-empty-line"))
            .max_w(dp(if layout.wide { 460. } else { 420. }))
            .text_size(dp(15.))
            .line_height(dp(24.))
            .text_color(t.text2)
            .text_center()
            .child(t!("spaces-empty-line"));
        let add = div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .w(dp(layout.column))
            .child(
                div()
                    .id("empty-space-add")
                    .role(gpui::Role::Heading)
                    .aria_level(2)
                    .aria_label(t!("spaces-empty-add"))
                    .pb(dp(4.))
                    .child(overline(
                        crate::i18n::upper(&t!("spaces-empty-add")),
                        t.text3,
                    )),
            )
            .child(self.account_choice_cards(t, t.raised, cx));
        let moves = self.empty_moves(t, &space, layout, cx);
        let columns = div()
            .flex()
            .justify_center()
            .gap(dp(if layout.wide { COLUMNS_GAP } else { 32. }))
            .when(layout.wide, |d| d.items_start())
            .when(!layout.wide, |d| d.flex_col().items_center())
            .child(add)
            .children(moves);
        let content = div()
            .debug_selector(|| "empty-space-content".into())
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .px(dp(SIDE))
            .child(hero)
            .child(div().h(dp(10.)))
            .child(lede)
            .child(div().h(dp(if layout.wide { 44. } else { 32. })))
            .child(columns);
        let keys = (layout.wide && self.settings.spaces.len() > 1).then(|| self.empty_keys(t));
        div()
            .id("empty-space-pane")
            .debug_selector(|| "empty-space-pane".into())
            .relative()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .overflow_hidden()
            .bg(t.surface)
            .child(wash)
            .child(
                div()
                    .id("empty-space-scroll")
                    .absolute()
                    .inset_0()
                    .overflow_y_scroll()
                    .child(
                        // At least the pane's height: wide, the content is centred and the
                        // key hint rests at the bottom while they fit; when they don't,
                        // the hint follows the content and scrolls with it, never over it.
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .w_full()
                            .min_h(gpui::relative(1.))
                            .map(|d| {
                                if layout.wide {
                                    d.pt(dp(40.))
                                } else {
                                    d.pt(dp(64.)).pb(dp(40.))
                                }
                            })
                            .when(layout.wide, |d| d.child(div().flex_1()))
                            .child(content)
                            .when(layout.wide, |d| d.child(div().flex_1()))
                            .children(keys),
                    ),
            )
            .into_any_element()
    }

    /// The tile (with its halo) and the headline.
    fn empty_hero(
        &self,
        t: &Theme,
        space: &crate::settings::Space,
        color: Hsla,
        layout: Layout,
    ) -> Div {
        let (side, radius, glyph_size, letter, title) = if layout.small {
            (56., 18., 26., 24., 19.)
        } else {
            (72., 22., 32., 30., 22.)
        };
        let tile = hero_tile(
            t,
            color,
            (side, radius),
            layout.wide,
            Face::Tinted,
            glyph(space, glyph_size, letter, tile_ink(color)),
        );
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(dp(22.))
            .child(tile)
            .child(
                title_text(
                    &t!("spaces-empty-title", name = space.name.as_str()),
                    title,
                    t.text,
                )
                .text_center()
                .max_w(dp(COLUMN))
                .id("empty-space-title")
                .role(gpui::Role::Heading)
                .aria_level(1)
                .aria_label(t!("spaces-empty-title", name = space.name.as_str())),
            )
    }

    /// Move one here: every account of the other Spaces (theirs in order, then the
    /// accounts'), the first few until "Show all". None when there are none.
    fn empty_moves(
        &self,
        t: &Theme,
        space: &crate::settings::Space,
        layout: Layout,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let others: Vec<(crate::settings::AccountRef, crate::settings::Space)> = self
            .settings
            .spaces
            .iter()
            .filter(|s| s.id != space.id)
            .flat_map(|s| {
                self.settings
                    .accounts_in_space(&s.id)
                    .map(move |a| (a.clone(), s.clone()))
            })
            .collect();
        if others.is_empty() {
            return None;
        }
        let all = SHOWN_ALL.with(|s| s.borrow().as_deref() == Some(space.id.as_str()));
        let shown = if all { others.len() } else { MOVE_FIRST };
        let total = others.len();
        let rows: Vec<AnyElement> = others
            .into_iter()
            .take(shown)
            .enumerate()
            .map(|(n, (account, from))| self.move_row(t, n, &account, &from, space, layout, cx))
            .collect();
        let more = (total > shown).then(|| {
            let (hover, id) = (t.hover, space.id.clone());
            div()
                .id("empty-space-show-all")
                .flex()
                .items_center()
                .gap(dp(4.))
                .px(dp(10.))
                .py(dp(8.))
                .rounded(dp(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text2)
                .role(gpui::Role::Button)
                .aria_label(t!("spaces-empty-show-all", n = total))
                .child(t!("spaces-empty-show-all", n = total))
                .child(icon("down", 14., t.text3))
                .on_click(cx.listener(move |_, _, _, cx| {
                    SHOWN_ALL.with(|s| *s.borrow_mut() = Some(id.clone()));
                    cx.notify();
                }))
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(dp(2.))
                .w(dp(layout.column))
                .child(
                    div()
                        .id("empty-space-move-heading")
                        .role(gpui::Role::Heading)
                        .aria_level(2)
                        .aria_label(t!("spaces-empty-move-heading"))
                        .pb(dp(8.))
                        .child(overline(
                            crate::i18n::upper(&t!("spaces-empty-move-heading")),
                            t.text3,
                        )),
                )
                .children(rows)
                .children(more.map(|m| div().flex().child(m))),
        )
    }

    /// An account of another Space, with Move here (the whole row moves it).
    #[allow(clippy::too_many_arguments)]
    fn move_row(
        &self,
        t: &Theme,
        n: usize,
        account: &crate::settings::AccountRef,
        from: &crate::settings::Space,
        here: &crate::settings::Space,
        layout: Layout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let initial = space_letter(&account.email);
        let face = match self.photos.get(&account.id) {
            Some(photo) => me_avatar(Some(photo), &initial, 28.),
            None => avatar(
                crate::data::tone_of(&account.email, &account.email),
                &initial,
                28.,
            )
            .into_any_element(),
        };
        let chip = layout.chip.then(|| {
            let color = space_color(t, from);
            let (fill, ring) = if from.color.is_some() {
                (color.opacity(0.12), color.opacity(0.20))
            } else {
                (t.hover, t.border)
            };
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(6.))
                .pl(dp(7.))
                .pr(dp(9.))
                .py(dp(3.))
                .max_w(dp(120.))
                .rounded_full()
                .bg(fill)
                .border_1()
                .border_color(ring)
                .child(div().flex_none().size(dp(6.)).rounded_full().bg(color))
                .child(meta(from.name.clone(), t.text2).truncate())
        });
        let (hover, raised, strong, bright, text2) =
            (t.hover, t.raised, t.border_strong, t.text, t.text2);
        let group = SharedString::from(format!("empty-move-{n}"));
        let button = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(6.))
            .pl(dp(if layout.label { 9. } else { 7. }))
            .pr(dp(if layout.label { 11. } else { 7. }))
            .py(dp(5.))
            .rounded(dp(8.))
            .border_1()
            .border_color(t.border)
            .text_color(text2)
            .group_hover(group.clone(), move |s| {
                s.bg(raised).border_color(strong).text_color(bright)
            })
            .child(
                icon("folder-input", 14., text2)
                    .group_hover(group.clone(), move |s| s.text_color(bright)),
            )
            .when(layout.label, |d| {
                d.child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .whitespace_nowrap()
                        .child(t!("spaces-empty-move")),
                )
            });
        let (account_id, to) = (account.id.clone(), here.id.clone());
        div()
            .id(("empty-space-move", n))
            .debug_selector(move || format!("empty-space-move-{n}"))
            .group(group)
            .flex()
            .items_center()
            .gap(dp(12.))
            .h(dp(48.))
            .pl(dp(10.))
            .pr(dp(8.))
            .rounded(dp(12.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .active(|s| s.opacity(0.8))
            .role(gpui::Role::Button)
            .aria_label(t!(
                "spaces-empty-move-a11y",
                address = account.email.as_str(),
                space = here.name.as_str()
            ))
            // The Space it is in now.
            .aria_description(from.name.clone())
            .child(face)
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text)
                    .truncate()
                    .child(account.email.clone()),
            )
            .children(chip)
            .child(button)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_account_space(&account_id, &to, cx);
            }))
            .into_any_element()
    }

    /// Under the pane: Switch Spaces with ⌃1 to ⌃n.
    fn empty_keys(&self, t: &Theme) -> Div {
        let n = self.settings.spaces.len().clamp(1, 9);
        let (first, last) = (
            super::spaces::space_key_label(0),
            super::spaces::space_key_label(n - 1),
        );
        // The sentence with marks where its keys go, each drawn as a key.
        let text = t!("spaces-empty-keys", first = "\u{1}", last = "\u{2}");
        let mut parts = div().flex().items_center().gap(dp(6.));
        let mut rest = text.as_ref();
        while let Some(at) = rest.find(['\u{1}', '\u{2}']) {
            let words = rest[..at].trim();
            if !words.is_empty() {
                parts = parts.child(meta(words.to_string(), t.text3));
            }
            let key = if rest[at..].starts_with('\u{1}') {
                &first
            } else {
                &last
            };
            parts = parts.child(kbd(t, key));
            rest = &rest[at + 1..];
        }
        if !rest.trim().is_empty() {
            parts = parts.child(meta(rest.trim().to_string(), t.text3));
        }
        // In the pane's flow, after the content: at least `KEYS_GAP` below it.
        div()
            .debug_selector(|| "empty-space-keys".into())
            .flex()
            .flex_none()
            .justify_center()
            .w_full()
            .pt(dp(KEYS_GAP))
            .pb(dp(28.))
            .child(parts)
    }
}

/// The least room between the content and the key hint under it.
pub(super) const KEYS_GAP: f32 = 24.;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_columns_stack_under_900_and_the_rows_give_way_step_by_step() {
        let wide = Layout::at(1100.);
        assert!(wide.wide && wide.chip && wide.label && !wide.small);
        assert_eq!(wide.column, COLUMN);
        assert!(Layout::at(WIDE).wide);
        // Stacked, one column of 420 while it fits.
        let at = Layout::at(640.);
        assert!(!at.wide && at.chip && at.label);
        assert_eq!(at.column, COLUMN);
        // Narrower: the column takes the pane less its sides; the chip goes first.
        let at = Layout::at(400.);
        assert_eq!(at.column, 360.);
        assert!(!at.chip && at.label && !at.small);
        // Then the button's label, and the hero steps down.
        let at = Layout::at(360.);
        assert!(!at.chip && !at.label && at.small);
        assert_eq!(at.column, 320.);
    }

    #[test]
    fn the_tiles_glyph_reads_on_every_colour() {
        for (name, hex) in nimbra_core::label_colors::PALETTE {
            let color = crate::theme::hex_color(hex).unwrap();
            let ink = tile_ink(color);
            let behind = crate::theme::mixed(color, gpui::black(), 0.05);
            let ratio = crate::theme::contrast(ink, behind);
            assert!(
                ratio >= crate::theme::NON_TEXT_CONTRAST - 0.01,
                "{name}: {ratio}"
            );
        }
    }
}

//! A Space's right-click menu in the switcher: Rename…, Icon (its submenu, beside it),
//! Color (the swatches in the menu itself), Mute or Unmute notifications, Hide from badge or
//! Show on badge, and Delete Space…
//! Drawn in the main window over the sidebar, opening upward from the pointer.

use super::spaces::{ICONS, space_color, space_glyph, space_letter};
use super::*;
use gpui::{Bounds, Pixels, point, px, size};

/// What the menu holds while it is open.
pub(super) struct SpaceMenu {
    /// The Space, by id (its place can change while the menu is open).
    pub(super) id: String,
    /// The pointer where it was right-clicked, from the content's corner (`csd::margin`):
    /// the menu's bottom left.
    at: (f32, f32),
    /// The Icon submenu is open beside it.
    icons: bool,
    /// The row ↑ and ↓ are on (`MenuRow`), if they were pressed.
    active: Option<usize>,
    /// The Icon submenu's cell the arrows are on.
    cell: Option<usize>,
    /// The Color row's swatches, scrolled sideways when they don't all fit.
    pub(super) swatches: crate::side_scroll::SideScroll,
}

/// The menu's rows, in the order ↑ and ↓ go through them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum MenuRow {
    Rename,
    Icon,
    Color,
    Mute,
    Badge,
    Delete,
}

const ROWS: [MenuRow; 6] = [
    MenuRow::Rename,
    MenuRow::Icon,
    MenuRow::Color,
    MenuRow::Mute,
    MenuRow::Badge,
    MenuRow::Delete,
];

/// What a key does in the menu, from the row the keys are on (`row`, in `ROWS`) and, with
/// the Icon submenu open, its cell (`cell`, of `cells`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum MenuKey {
    /// The keys move to this row.
    Row(usize),
    /// To this cell of the Icon submenu (opening it).
    Cell(usize),
    /// The submenu closes, back on the Icon row.
    Back,
    /// The colour before (-1) or after (1) the Space's.
    Color(isize),
    /// The row's action, as a click on it.
    Choose(MenuRow),
    /// The submenu's cell, as a click on it.
    Pick(usize),
    Close,
    /// Not the menu's.
    None,
}

/// A key in the Space menu, as the app's other menus take them: ↑ and ↓ move round the rows,
/// → opens the Icon submenu (or moves along the colours, or the cells), ← goes back, Return
/// or Space chooses and Esc closes (the submenu first).
pub(super) fn menu_key(
    key: &str,
    row: Option<usize>,
    cell: Option<usize>,
    cells: usize,
) -> MenuKey {
    let rows = ROWS.len();
    if let Some(cell) = cell {
        let across = CELLS_ACROSS;
        return match key {
            "escape" => MenuKey::Back,
            "left" if cell % across == 0 => MenuKey::Back,
            "left" => MenuKey::Cell(cell - 1),
            "right" => MenuKey::Cell((cell + 1).min(cells - 1)),
            "up" | "k" => MenuKey::Cell(cell.saturating_sub(across)),
            "down" | "j" => MenuKey::Cell((cell + across).min(cells - 1)),
            "enter" | "space" => MenuKey::Pick(cell),
            _ => MenuKey::None,
        };
    }
    match (key, row.map(|r| ROWS[r])) {
        ("escape", _) => MenuKey::Close,
        ("down" | "j", None) => MenuKey::Row(0),
        ("up" | "k", None) => MenuKey::Row(rows - 1),
        ("down" | "j", Some(_)) => MenuKey::Row((row.unwrap_or(0) + 1) % rows),
        ("up" | "k", Some(_)) => MenuKey::Row((row.unwrap_or(0) + rows - 1) % rows),
        ("right", Some(MenuRow::Icon)) => MenuKey::Cell(0),
        ("right", Some(MenuRow::Color)) => MenuKey::Color(1),
        ("left", Some(MenuRow::Color)) => MenuKey::Color(-1),
        ("enter" | "space", Some(MenuRow::Icon)) => MenuKey::Cell(0),
        ("enter" | "space", Some(MenuRow::Color)) => MenuKey::Close,
        ("enter" | "space", Some(row)) => MenuKey::Choose(row),
        _ => MenuKey::None,
    }
}

/// The menu's width and padding, its rows' height, and a divider's height with its padding.
const MENU_W: f32 = 260.;
const MENU_PAD: f32 = 6.;
const ROW_H: f32 = 32.;
const DIVIDER_H: f32 = 1. + 2. * 4.;
/// The Color block: its padding (top, right, bottom, left), heading line and gap, swatch and
/// the gap between swatches.
pub(super) const COLOR_PAD: (f32, f32, f32, f32) = (7., 10., 9., 10.);
pub(super) const COLOR_HEAD: f32 = 18.;
pub(super) const COLOR_GAP: f32 = 8.;
/// The Color row's height: its heading over its swatches.
pub(super) const COLOR_ROW: f32 = COLOR_PAD.0 + COLOR_HEAD + COLOR_GAP + SWATCH + COLOR_PAD.2;
pub(super) const SWATCH: f32 = 18.;
pub(super) const SWATCH_GAP: f32 = 6.;
/// The Color block's width with every swatch in view: the swatches, their gaps, its sides.
pub(super) const COLOR_STRIP: f32 =
    (PALETTE_SWATCHES + 1.) * SWATCH + PALETTE_SWATCHES * SWATCH_GAP + COLOR_PAD.1 + COLOR_PAD.3;
const PALETTE_SWATCHES: f32 = nimbra_core::label_colors::PALETTE.len() as f32;
/// A picked swatch: its ring's width, and the dot of the colour inside it.
const RING: f32 = 1.5;
const RING_DOT: f32 = 10.;
/// The Icon submenu: its padding, cells and the gap between them, five to a row.
const SUB_PAD: f32 = 8.;
const CELL: f32 = 32.;
const CELL_GAP: f32 = 4.;
const CELLS_ACROSS: usize = 5;

/// The menu's height: Rename, Icon, the Color block, a divider, Mute and Badge, a divider,
/// Delete.
fn menu_height() -> f32 {
    let color = COLOR_PAD.0 + COLOR_HEAD + COLOR_GAP + SWATCH + COLOR_PAD.2;
    2. * MENU_PAD + 5. * ROW_H + color + 2. * DIVIDER_H
}

impl Nimbra {
    /// Opens a Space's menu at the pointer (the switcher's right-click), `at` from the
    /// content's corner (`csd::margin`).
    pub(super) fn open_space_menu(&mut self, id: String, at: (f32, f32), cx: &mut Context<Self>) {
        self.close_menu_window(cx);
        // Its colour's swatch in view, if the row scrolls.
        let swatches = crate::side_scroll::SideScroll::default();
        if let Some(at) = self
            .settings
            .spaces
            .iter()
            .find(|s| s.id == id)
            .map(|s| swatch_index(s.color.as_deref()))
        {
            swatches.reveal(at);
        }
        self.space_menu = Some(SpaceMenu {
            id,
            at,
            icons: false,
            active: None,
            cell: None,
            swatches,
        });
        self.mail_views.hide();
        cx.notify();
    }

    /// Opened by a key (`keyboard_menus`): the keys on its first row, as a screen reader
    /// says it.
    pub(super) fn space_menu_from_keys(&mut self) {
        if let Some(menu) = &mut self.space_menu {
            menu.active = Some(0);
        }
    }

    pub(super) fn close_space_menu(&mut self, cx: &mut Context<Self>) {
        if self.space_menu.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn space_menu_icons(&mut self, open: bool, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.space_menu
            && menu.icons != open
        {
            menu.icons = open;
            if !open {
                menu.cell = None;
            }
            cx.notify();
        }
    }

    /// A key while the menu is open (taken before the window's own keys): whether the menu
    /// took it.
    pub(super) fn space_menu_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        if keystroke.modifiers.modified() {
            return false;
        }
        let Some(menu) = &self.space_menu else {
            return false;
        };
        let Some(space) = self
            .settings
            .spaces
            .iter()
            .find(|s| s.id == menu.id)
            .cloned()
        else {
            return false;
        };
        let cells = ICONS.len() + 1;
        let id = space.id.clone();
        match menu_key(&keystroke.key, menu.active, menu.cell, cells) {
            MenuKey::None => return false,
            MenuKey::Row(row) => {
                if let Some(menu) = &mut self.space_menu {
                    menu.active = Some(row);
                    menu.icons = false;
                    menu.cell = None;
                }
            }
            MenuKey::Cell(cell) => {
                if let Some(menu) = &mut self.space_menu {
                    menu.active = Some(1);
                    menu.icons = true;
                    menu.cell = Some(cell);
                }
            }
            MenuKey::Back => {
                if let Some(menu) = &mut self.space_menu {
                    menu.icons = false;
                    menu.cell = None;
                }
            }
            MenuKey::Color(by) => {
                let colors: Vec<Option<String>> = std::iter::once(None)
                    .chain(
                        nimbra_core::label_colors::PALETTE
                            .iter()
                            .map(|(_, hex)| Some(hex.to_string())),
                    )
                    .collect();
                let at = colors.iter().position(|c| *c == space.color).unwrap_or(0) as isize;
                let next = (at + by).clamp(0, colors.len() as isize - 1) as usize;
                self.set_space_color(&id, colors[next].clone(), cx);
                // The colour chosen in view, if the row scrolls.
                if let Some(menu) = &self.space_menu {
                    menu.swatches.reveal(next);
                }
            }
            MenuKey::Choose(row) => {
                self.close_space_menu(cx);
                match row {
                    MenuRow::Rename => self.open_space_sheet(Some(id), cx),
                    MenuRow::Mute => self.toggle_space_muted(&id, cx),
                    MenuRow::Badge => self.toggle_space_badge(&id, cx),
                    MenuRow::Delete => self.confirm = Some(Ask::DeleteSpace(id)),
                    MenuRow::Icon | MenuRow::Color => {}
                }
            }
            MenuKey::Pick(cell) => {
                self.close_space_menu(cx);
                let icon = cell
                    .checked_sub(1)
                    .and_then(|i| ICONS.get(i))
                    .map(|i| i.to_string());
                self.set_space_icon(&id, icon, cx);
            }
            MenuKey::Close => self.close_space_menu(cx),
        }
        cx.notify();
        true
    }

    /// The menu and, when open, its Icon submenu. A click outside closes it.
    pub(super) fn space_menu_view(
        &self,
        t: &Theme,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(menu) = &self.space_menu else {
            return div().into_any_element();
        };
        let Some(space) = self
            .settings
            .spaces
            .iter()
            .find(|s| s.id == menu.id)
            .cloned()
        else {
            return div().into_any_element();
        };
        let height = menu_height();
        let left = menu.at.0.min(viewport.0 - MENU_W - 8.).max(8.);
        let top = (menu.at.1 - height).max(8.);
        let muted = self.settings.muted_spaces.contains(&space.id);
        let off_badge = self.settings.unbadged_spaces.contains(&space.id);
        let hover = t.hover;
        let keyed = |row: MenuRow| menu.active.map(|a| ROWS[a]) == Some(row);
        // The row the keys are on is what a screen reader is told has the focus
        // (`aria_active_descendant`): in the icons, the cell; in Color, the picked swatch.
        let row = |id: &'static str, glyph: &'static str, label: SharedString, ink: Hsla| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(10.))
                .h(dp(ROW_H))
                .pl(dp(10.))
                .pr(dp(8.))
                .rounded(dp(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .role(gpui::Role::MenuItem)
                .aria_label(label.clone())
                .child(icon(glyph, 16., ink))
                .child(div().flex_1().text_color(ink).child(label))
        };
        let divider = || div().py(dp(4.)).child(div().h(dp(1.)).bg(t.border));
        let id = space.id.clone();
        let rename = row(
            "space-menu-rename",
            "pencil",
            t!("spaces-menu-rename"),
            t.text,
        )
        .when(keyed(MenuRow::Rename), |d| {
            d.bg(hover).aria_active_descendant()
        })
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if *hovered {
                this.space_menu_icons(false, cx)
            }
        }))
        .on_click(cx.listener({
            let id = id.clone();
            move |this, _, _, cx| {
                this.close_space_menu(cx);
                this.open_space_sheet(Some(id.clone()), cx);
            }
        }));
        let icon_row = row("space-menu-icon", "smile", t!("spaces-menu-icon"), t.text)
            .when(menu.icons || keyed(MenuRow::Icon), |d| d.bg(hover))
            .when(keyed(MenuRow::Icon) && menu.cell.is_none(), |d| {
                d.aria_active_descendant()
            })
            .aria_expanded(menu.icons)
            .child(icon("next", 14., t.text3))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if *hovered {
                    this.space_menu_icons(true, cx)
                }
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                let open = this.space_menu.as_ref().is_some_and(|m| m.icons);
                this.space_menu_icons(!open, cx)
            }));
        // Edge to edge of the menu, its swatches resting in line with the heading.
        let edge = MENU_PAD + COLOR_PAD.3;
        let swatches = crate::side_scroll::strip(
            "space-menu-swatches",
            &menu.swatches,
            swatch_look(SWATCH_GAP, edge, t.raised),
            std::iter::once((None, t!("spaces-color-none")))
                .chain(
                    nimbra_core::label_colors::PALETTE
                        .iter()
                        .map(|(name, hex)| (Some(*hex), color_name(name))),
                )
                .enumerate()
                .map(|(n, (hex, name))| {
                    let picked = space.color.as_deref() == hex;
                    let id = id.clone();
                    let side = menu.swatches.clone();
                    swatch(t, ("space-menu-color", n), hex, picked)
                        .role(gpui::Role::RadioButton)
                        .aria_label(name)
                        .aria_selected(picked)
                        .when(picked && keyed(MenuRow::Color), |d| {
                            d.aria_active_descendant()
                        })
                        .on_click(cx.listener(move |this, event, _, cx| {
                            // Not after a press that panned the row.
                            if side.clicks(event) {
                                this.set_space_color(&id, hex.map(str::to_string), cx)
                            }
                        }))
                }),
        )
        .mx(dp(-edge));
        let color_block = div()
            .id("space-menu-color")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("spaces-menu-color"))
            .flex()
            .flex_col()
            .gap(dp(COLOR_GAP))
            .pt(dp(COLOR_PAD.0))
            .pr(dp(COLOR_PAD.1))
            .pb(dp(COLOR_PAD.2))
            .pl(dp(COLOR_PAD.3))
            .rounded(dp(8.))
            .when(keyed(MenuRow::Color), |d| d.bg(hover))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if *hovered {
                    this.space_menu_icons(false, cx)
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .h(dp(COLOR_HEAD))
                    .child(icon("palette", 16., t.text))
                    .child(t!("spaces-menu-color")),
            )
            .child(swatches);
        let mute = if muted {
            row("space-menu-mute", "bell", t!("spaces-menu-unmute"), t.text)
        } else {
            row(
                "space-menu-mute",
                "bell-off",
                t!("spaces-menu-mute"),
                t.text,
            )
        }
        .when(keyed(MenuRow::Mute), |d| {
            d.bg(hover).aria_active_descendant()
        })
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if *hovered {
                this.space_menu_icons(false, cx)
            }
        }))
        .on_click(cx.listener({
            let id = id.clone();
            move |this, _, _, cx| {
                this.close_space_menu(cx);
                this.toggle_space_muted(&id, cx);
            }
        }));
        // Off the Dock badge, its new mail still notifying. A muted Space is off it anyway.
        let badge = if off_badge {
            row(
                "space-menu-badge",
                "mail-dot",
                t!("spaces-menu-badge-show"),
                t.text,
            )
        } else {
            row(
                "space-menu-badge",
                "eye-off",
                t!("spaces-menu-badge-hide"),
                t.text,
            )
        }
        .when(keyed(MenuRow::Badge), |d| {
            d.bg(hover).aria_active_descendant()
        })
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if *hovered {
                this.space_menu_icons(false, cx)
            }
        }))
        .on_click(cx.listener({
            let id = id.clone();
            move |this, _, _, cx| {
                this.close_space_menu(cx);
                this.toggle_space_badge(&id, cx);
            }
        }));
        let delete = row(
            "space-menu-delete",
            "trash",
            t!("spaces-menu-delete"),
            t.rose,
        )
        .when(keyed(MenuRow::Delete), |d| {
            d.bg(hover).aria_active_descendant()
        })
        .on_click(cx.listener({
            let id = id.clone();
            move |this, _, _, cx| {
                this.close_space_menu(cx);
                // Asked first: its accounts move to another Space.
                this.confirm = Some(Ask::DeleteSpace(id.clone()));
                cx.notify();
            }
        }));
        let shell = |d: Stateful<Div>| {
            d.absolute()
                .flex()
                .flex_col()
                .rounded(dp(12.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border_strong)
                .shadow(vec![shadow(
                    c(0x000000, if t.dark { 0.5 } else { 0.16 }),
                    14.,
                    36.,
                    -6.,
                )])
                .text_size(dp(13.))
                .text_color(t.text)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        };
        let panel = shell(div().id("space-menu"))
            .debug_selector(|| "space-menu".into())
            .left(dp(left))
            .top(dp(top))
            // Never wider than the window (a tiled one can be very narrow).
            .w(dp(MENU_W.min(viewport.0 - 16.).max(0.)))
            .p(dp(MENU_PAD))
            .role(gpui::Role::Menu)
            .aria_label(space.name.clone())
            .child(rename)
            .child(icon_row)
            .child(color_block)
            .child(divider())
            .child(mute)
            .child(badge)
            .child(divider())
            .child(delete);
        let sub = menu.icons.then(|| {
            let accent = space_color(t, &space);
            // The picked icon on its wash: readable in every colour (`space_ink`).
            let picked_ink = super::spaces::space_ink(t, &space, t.raised);
            let options: Vec<Option<&'static str>> = std::iter::once(None)
                .chain(ICONS.iter().copied().map(Some))
                .collect();
            let rows = options.chunks(CELLS_ACROSS).enumerate().map(|(r, chunk)| {
                div()
                    .flex()
                    .gap(dp(CELL_GAP))
                    .children(chunk.iter().enumerate().map(|(k, name)| {
                        let n = r * CELLS_ACROSS + k;
                        let name = *name;
                        let picked = match name {
                            None => !space.icon.as_deref().is_some_and(|i| ICONS.contains(&i)),
                            Some(name) => space.icon.as_deref() == Some(name),
                        };
                        let face = crate::settings::Space {
                            icon: name.map(str::to_string),
                            ..space.clone()
                        };
                        let ink = if picked { picked_ink } else { t.text2 };
                        let id = id.clone();
                        div()
                            .id(("space-menu-icon-cell", n))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(dp(CELL))
                            .rounded(dp(8.))
                            .cursor_pointer()
                            .when(picked, |d| d.bg(accent.opacity(super::spaces::CHIP_FILL)))
                            .when(menu.cell == Some(n) && !picked, |d| d.bg(hover))
                            .when(menu.cell == Some(n), |d| {
                                d.border_1()
                                    .border_color(t.border_strong)
                                    .aria_active_descendant()
                            })
                            .when(!picked, |d| d.hover(move |s| s.bg(hover)))
                            .role(gpui::Role::RadioButton)
                            .aria_label(match name {
                                Some(name) => SharedString::from(name),
                                None => t!("spaces-icon-letter"),
                            })
                            .aria_selected(picked)
                            .child(match name {
                                Some(_) => space_glyph(&face, 16., ink),
                                None => div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if picked { picked_ink } else { t.text2 })
                                    .child(space_letter(&face.name))
                                    .into_any_element(),
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.close_space_menu(cx);
                                this.set_space_icon(&id, name.map(str::to_string), cx);
                            }))
                    }))
            });
            let rows_n = options.len().div_ceil(CELLS_ACROSS) as f32;
            let sub_h = 2. * SUB_PAD + rows_n * CELL + (rows_n - 1.) * CELL_GAP;
            let sub_w =
                2. * SUB_PAD + CELLS_ACROSS as f32 * CELL + (CELLS_ACROSS as f32 - 1.) * CELL_GAP;
            // Beside the menu, level with its Icon row; on its left where there is no room.
            let right = left + MENU_W + 4.;
            let sub_left = if right + sub_w <= viewport.0 - 8. {
                right
            } else {
                // Over the menu where there is no room beside it either.
                (left - sub_w - 4.).max(8.)
            };
            let sub_top = (top + MENU_PAD + ROW_H - SUB_PAD)
                .min(viewport.1 - sub_h - 8.)
                .max(8.);
            shell(div().id("space-menu-icons"))
                .left(dp(sub_left))
                .top(dp(sub_top))
                .p(dp(SUB_PAD))
                .gap(dp(CELL_GAP))
                .role(gpui::Role::Menu)
                .aria_label(t!("spaces-menu-icon"))
                .children(rows)
        });
        div()
            .id("space-menu-outside")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_space_menu(cx)),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| this.close_space_menu(cx)),
            )
            .child(panel)
            .children(sub)
            .into_any_element()
    }
}

/// Home's right-click menu (the switcher before there are Spaces): one row, Hide the Space
/// switcher.
pub(super) struct HomeMenu {
    /// The pointer where it was right-clicked, from the content's corner (`csd::margin`):
    /// the menu's bottom left.
    at: (f32, f32),
    /// ↑ or ↓ put the keys on its row.
    active: bool,
}

/// Home's menu's height: its one row inside the padding.
const HOME_MENU_H: f32 = 2. * MENU_PAD + ROW_H;

impl Nimbra {
    pub(super) fn open_home_menu(&mut self, at: (f32, f32), cx: &mut Context<Self>) {
        self.close_menu_window(cx);
        self.close_space_menu(cx);
        self.home_menu = Some(HomeMenu { at, active: false });
        self.mail_views.hide();
        cx.notify();
    }

    pub(super) fn close_home_menu(&mut self, cx: &mut Context<Self>) {
        if self.home_menu.take().is_some() {
            cx.notify();
        }
    }

    /// Hide the Space switcher: the band goes, the sidebar is as before Spaces.
    pub(super) fn hide_space_switcher(&mut self, cx: &mut Context<Self>) {
        self.close_home_menu(cx);
        self.set_space_switcher(false, cx);
    }

    /// A key while Home's menu is open: ↑ and ↓ go to its row, Return or Space chooses it,
    /// Esc closes. Whether the menu took it.
    pub(super) fn home_menu_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        if keystroke.modifiers.modified() {
            return false;
        }
        let Some(menu) = &mut self.home_menu else {
            return false;
        };
        match keystroke.key.as_str() {
            "up" | "down" | "j" | "k" => menu.active = true,
            "enter" | "space" if menu.active => self.hide_space_switcher(cx),
            "escape" => self.close_home_menu(cx),
            _ => return false,
        }
        cx.notify();
        true
    }

    /// Home's menu, opening upward from the pointer. A click outside closes it.
    pub(super) fn home_menu_view(
        &self,
        t: &Theme,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(menu) = &self.home_menu else {
            return div().into_any_element();
        };
        let left = menu.at.0.min(viewport.0 - MENU_W - 8.).max(8.);
        let top = (menu.at.1 - HOME_MENU_H).max(8.);
        let hover = t.hover;
        let label = t!("spaces-hide-switcher");
        let row = div()
            .id("home-menu-hide")
            .debug_selector(|| "home-menu-hide".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .h(dp(ROW_H))
            .pl(dp(10.))
            .pr(dp(8.))
            .rounded(dp(8.))
            .cursor_pointer()
            .when(menu.active, |d| d.bg(hover).aria_active_descendant())
            .hover(move |s| s.bg(hover))
            .role(gpui::Role::MenuItem)
            .aria_label(label.clone())
            .child(icon("eye-off", 16., t.text2))
            .child(div().flex_1().text_color(t.text).child(label))
            .on_click(cx.listener(|this, _, _, cx| this.hide_space_switcher(cx)));
        let panel = div()
            .id("home-menu")
            .debug_selector(|| "home-menu".into())
            .absolute()
            .flex()
            .flex_col()
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.5 } else { 0.16 }),
                14.,
                36.,
                -6.,
            )])
            .text_size(dp(13.))
            .text_color(t.text)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .left(dp(left))
            .top(dp(top))
            .w(dp(MENU_W.min(viewport.0 - 16.).max(0.)))
            .p(dp(MENU_PAD))
            .role(gpui::Role::Menu)
            .aria_label(t!("spaces-home"))
            .child(row);
        div()
            .id("home-menu-outside")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_home_menu(cx)),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| this.close_home_menu(cx)),
            )
            .child(panel)
            .into_any_element()
    }
}

/// How a row of colour swatches `gap` apart is laid out on `material`: edge to edge of its
/// panel, the swatches resting `inset` in from its sides; a press anywhere on it pans it.
pub(super) fn swatch_look(gap: f32, inset: f32, material: Hsla) -> crate::side_scroll::Look {
    crate::side_scroll::Look {
        gap,
        inset: (inset, inset),
        item: SWATCH,
        material,
        reorders: None,
    }
}

/// A colour swatch: filled, or picked (a ring with a dot of the colour), or None (dashed).
pub(super) fn swatch(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    hex: Option<&str>,
    picked: bool,
) -> Stateful<Div> {
    swatch_of(t, id, hex.and_then(crate::theme::hex_color), picked)
}

/// `swatch` of a colour itself.
pub(super) fn swatch_of(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    color: Option<Hsla>,
    picked: bool,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(SWATCH))
        .rounded_full()
        .cursor_pointer();
    match (color, picked) {
        (Some(color), true) => base.child(picked_ring(t.text, color)),
        (Some(color), false) => base.bg(color),
        (None, picked) => {
            base.border_1()
                .border_dashed()
                .border_color(if picked { t.text } else { t.text3 })
        }
    }
}

/// A picked swatch's ring in `ink` with a dot of `color` inside, painted on one centre
/// (`ring_and_dot`): a border and a child laid out apart round to the pixel apart too, and
/// the dot sat off the ring's centre.
fn picked_ring(ink: Hsla, color: Hsla) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (ring, width, dot) = ring_and_dot(bounds, window.scale_factor(), crate::ui::zoom());
            window.paint_quad(gpui::quad(
                ring,
                ring.size.width / 2.,
                gpui::transparent_black(),
                width,
                ink,
                gpui::BorderStyle::Solid,
            ));
            window.paint_quad(gpui::fill(dot, color).corner_radii(dot.size.width / 2.));
        },
    )
    .absolute()
    .inset_0()
}

/// A picked swatch in `bounds` at `scale` device pixels a point and interface `zoom`: the
/// ring's bounds and width, and the dot's bounds. Whole device pixels, with the dot's size
/// of the ring's parity, so both have exactly one centre.
pub(super) fn ring_and_dot(
    bounds: Bounds<Pixels>,
    scale: f32,
    zoom: f32,
) -> (Bounds<Pixels>, Pixels, Bounds<Pixels>) {
    let device = |p: Pixels| f32::from(p) * scale;
    let outer = device(bounds.size.width.min(bounds.size.height)).round();
    let left = (device(bounds.center().x) - outer / 2.).round();
    let top = (device(bounds.center().y) - outer / 2.).round();
    let width = (RING * zoom * scale).round().max(1.);
    let mut dot = (RING_DOT * zoom * scale).round();
    if (outer - dot) % 2. != 0. {
        dot -= 1.;
    }
    let inset = (outer - dot) / 2.;
    let logical = |x: f32, y: f32, side: f32| {
        Bounds::new(
            point(px(x / scale), px(y / scale)),
            size(px(side / scale), px(side / scale)),
        )
    };
    (
        logical(left, top, outer),
        px(width / scale),
        logical(left + inset, top + inset, dot),
    )
}

/// A colour's place in a row of swatches: None first, then `label_colors::PALETTE`'s.
pub(super) fn swatch_index(hex: Option<&str>) -> usize {
    hex.and_then(|hex| {
        nimbra_core::label_colors::PALETTE
            .iter()
            .position(|(_, c)| *c == hex)
    })
    .map_or(0, |i| i + 1)
}

/// A palette colour's name, for screen readers (`label_colors::PALETTE`'s English names).
pub(super) fn color_name(name: &str) -> SharedString {
    crate::i18n::lookup(&format!("spaces-color-{}", name.to_lowercase()), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_swatchs_ring_and_dot_share_one_centre_at_every_scale() {
        for scale in [1., 1.25, 1.5, 1.75, 2., 3.] {
            for zoom in [0.85, 0.9, 1., 1.1, 1.25] {
                for x in [0., 10.3, 57.5, 101.66] {
                    let side = SWATCH * zoom;
                    let bounds = Bounds::new(point(px(x), px(x / 2.)), size(px(side), px(side)));
                    let (ring, width, dot) = ring_and_dot(bounds, scale, zoom);
                    let d = |p: Pixels| f32::from(p) * scale;
                    let whole = |p: Pixels| (d(p) - d(p).round()).abs() < 1e-3;
                    assert!(
                        [
                            ring.left(),
                            ring.top(),
                            ring.right(),
                            dot.left(),
                            dot.top(),
                            dot.right()
                        ]
                        .into_iter()
                        .all(whole),
                        "{scale} {zoom} {x}: {ring:?} {dot:?}"
                    );
                    assert!(d(width) >= 1.);
                    assert!((d(ring.center().x) - d(dot.center().x)).abs() < 1e-3);
                    assert!((d(ring.center().y) - d(dot.center().y)).abs() < 1e-3);
                    // The dot clear of the ring's line, and the ring within its swatch.
                    assert!(dot.left() - ring.left() > width, "{scale} {zoom}");
                    assert!((d(ring.size.width) - d(bounds.size.width)).abs() <= 1.);
                }
            }
        }
    }

    #[test]
    fn the_arrows_go_round_the_rows_and_into_the_icons() {
        let cells = ICONS.len() + 1;
        assert_eq!(menu_key("down", None, None, cells), MenuKey::Row(0));
        assert_eq!(menu_key("up", None, None, cells), MenuKey::Row(5));
        assert_eq!(menu_key("j", None, None, cells), MenuKey::Row(0));
        assert_eq!(menu_key("k", None, None, cells), MenuKey::Row(5));
        assert_eq!(menu_key("down", Some(5), None, cells), MenuKey::Row(0));
        assert_eq!(menu_key("up", Some(0), None, cells), MenuKey::Row(5));
        assert_eq!(menu_key("j", Some(5), None, cells), MenuKey::Row(0));
        assert_eq!(menu_key("k", Some(0), None, cells), MenuKey::Row(5));
        assert_eq!(menu_key("j", None, Some(1), cells), MenuKey::Cell(6));
        assert_eq!(menu_key("k", None, Some(6), cells), MenuKey::Cell(1));
        assert_eq!(menu_key("right", Some(1), None, cells), MenuKey::Cell(0));
        assert_eq!(menu_key("enter", Some(1), None, cells), MenuKey::Cell(0));
        assert_eq!(menu_key("right", Some(2), None, cells), MenuKey::Color(1));
        assert_eq!(menu_key("left", Some(2), None, cells), MenuKey::Color(-1));
        assert_eq!(
            menu_key("enter", Some(3), None, cells),
            MenuKey::Choose(MenuRow::Mute)
        );
        assert_eq!(
            menu_key("enter", Some(4), None, cells),
            MenuKey::Choose(MenuRow::Badge)
        );
        assert_eq!(
            menu_key("space", Some(0), None, cells),
            MenuKey::Choose(MenuRow::Rename)
        );
        assert_eq!(menu_key("escape", Some(3), None, cells), MenuKey::Close);
        assert_eq!(menu_key("right", Some(0), None, cells), MenuKey::None);
        // In the submenu: a grid five across.
        assert_eq!(menu_key("right", None, Some(0), cells), MenuKey::Cell(1));
        assert_eq!(menu_key("down", None, Some(1), cells), MenuKey::Cell(6));
        assert_eq!(menu_key("down", None, Some(12), cells), MenuKey::Cell(14));
        assert_eq!(menu_key("up", None, Some(3), cells), MenuKey::Cell(0));
        assert_eq!(menu_key("left", None, Some(6), cells), MenuKey::Cell(5));
        assert_eq!(menu_key("left", None, Some(5), cells), MenuKey::Back);
        assert_eq!(menu_key("escape", None, Some(7), cells), MenuKey::Back);
        assert_eq!(menu_key("enter", None, Some(7), cells), MenuKey::Pick(7));
    }
}

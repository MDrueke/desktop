//! New Space and Edit Space: a popover anchored above the switcher's +, with the Space's
//! name, icon and colour, and (for a new one) the accounts that move into it. Its Rename…,
//! Icon and Color in a Space's menu open it on that Space.

use super::spaces::{ICONS, space_color, space_glyph};
use super::*;

gpui::actions!(
    space_sheet,
    [
        /// Tab on a control of the sheet: the next one.
        SpaceSheetNext,
        /// Shift-Tab: the one before.
        SpaceSheetPrev,
        /// ← on the icons or the colours: the choice before.
        SpaceSheetLeft,
        /// →: the next choice.
        SpaceSheetRight,
        /// ↑: the icon above, the colour before, the account above.
        SpaceSheetUp,
        /// ↓: the icon below, the next colour, the account below.
        SpaceSheetDown,
        /// Return on a choice or an account: Create or Save, as in the name.
        SpaceSheetSubmit,
    ]
);

/// The sheet's keys, on its controls (`Stop`): Tab and Shift-Tab go through them, the
/// arrows through the icons, the colours and the accounts, and Return creates or saves.
/// Space ticks an account, and Return or Space presses a button (GPUI clicks a focused
/// element on either).
pub(crate) fn sheet_bindings() -> Vec<gpui::KeyBinding> {
    let stop = Some("SpaceSheetStop");
    let choice = Some("SpaceSheetChoice");
    vec![
        gpui::KeyBinding::new("tab", SpaceSheetNext, stop),
        gpui::KeyBinding::new("shift-tab", SpaceSheetPrev, stop),
        gpui::KeyBinding::new("left", SpaceSheetLeft, choice),
        gpui::KeyBinding::new("right", SpaceSheetRight, choice),
        gpui::KeyBinding::new("up", SpaceSheetUp, choice),
        gpui::KeyBinding::new("down", SpaceSheetDown, choice),
        gpui::KeyBinding::new("enter", SpaceSheetSubmit, choice),
    ]
}

/// A place the keyboard can be in the sheet, in the order Tab goes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Stop {
    Name,
    /// The icons: one stop, on the picked one; the arrows pick.
    Icon,
    /// The colours, the same.
    Color,
    /// An account's row, by its place.
    Account(usize),
    Cancel,
    /// Only with a name: greyed until then.
    Create,
}

/// What the sheet holds while it is open.
pub(super) struct SpaceSheet {
    /// The Space being edited; `None` for a new one.
    editing: Option<String>,
    pub(super) name: Entity<TextInput>,
    icon: Option<String>,
    color: Option<String>,
    /// The accounts ticked to move into the Space.
    pub(super) accounts: Vec<String>,
    /// Opened from Settings: drawn there, as a sheet, not in the main window.
    pub(super) in_settings: bool,
    /// The Color row's swatches, scrolled sideways when they don't all fit.
    swatches: crate::side_scroll::SideScroll,
    /// Its controls' focus handles, made once each (the name has its own).
    stops: std::cell::RefCell<HashMap<Stop, FocusHandle>>,
    _name_events: gpui::Subscription,
}

impl SpaceSheet {
    pub(super) fn stop(&self, stop: Stop, cx: &App) -> FocusHandle {
        if stop == Stop::Name {
            return self.name.read(cx).focus_handle(cx);
        }
        self.stops
            .borrow_mut()
            .entry(stop)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }
}

/// The icons to pick from, in order: the letter, then the glyphs.
fn icon_options() -> Vec<Option<&'static str>> {
    std::iter::once(None)
        .chain(ICONS.iter().copied().map(Some))
        .collect()
}

/// The place in `icon_options` of a Space's `icon`: the letter for none, or for one there
/// is no glyph for.
fn icon_at(icon: Option<&str>) -> usize {
    icon.and_then(|icon| ICONS.iter().position(|i| *i == icon))
        .map_or(0, |at| at + 1)
}

/// The colours to pick from, in order: none, then the palette.
fn color_options() -> Vec<Option<&'static str>> {
    std::iter::once(None)
        .chain(
            nimbra_core::label_colors::PALETTE
                .iter()
                .map(|(_, hex)| Some(*hex)),
        )
        .collect()
}

/// The icon an arrow goes to from `at` of `count`, in rows of `FIRST_ROW`: `across` and
/// `down` cells along. Past an end it stays; down to a shorter row, it takes its last.
fn icon_step(at: usize, across: isize, down: isize, count: usize) -> usize {
    let last = count.saturating_sub(1);
    match down {
        0 => at.saturating_add_signed(across).min(last),
        d if d < 0 => at.checked_sub(FIRST_ROW).unwrap_or(at),
        _ if at / FIRST_ROW < last / FIRST_ROW => (at + FIRST_ROW).min(last),
        _ => at,
    }
}

/// The popover: its width, padding, radius and the gap between its parts.
const SHEET_W: f32 = 320.;
const SHEET_PAD: f32 = 16.;
const SHEET_RADIUS: f32 = 14.;
const SHEET_GAP: f32 = 14.;
/// An icon cell, and a colour swatch.
const CELL: f32 = 28.;
const CELL_RADIUS: f32 = 7.;
/// The gap between colour swatches.
const SWATCH_GAP: f32 = 8.;
/// How far the focus ring is from the icons and the colours it goes round.
const ROW_RING: f32 = 4.;
/// Icon cells in the first row (the letter and seven icons); the rest go in the second.
const FIRST_ROW: usize = 8;

impl Nimbra {
    /// Opens the sheet in the main window: on the Space `editing`, or for a new one.
    pub(super) fn open_space_sheet(&mut self, editing: Option<String>, cx: &mut Context<Self>) {
        if let Some(focus) = self.open_space_sheet_in(editing, false, cx) {
            self.pending_focus = Some(focus);
        }
    }

    /// The sheet is open in the main window (not in Settings).
    pub(super) fn space_sheet_here(&self) -> bool {
        self.space_sheet.as_ref().is_some_and(|s| !s.in_settings)
    }

    /// Opens the sheet, in Settings (`in_settings`) or the main window. The name field's
    /// focus, for the window it is in to take.
    pub(super) fn open_space_sheet_in(
        &mut self,
        editing: Option<String>,
        in_settings: bool,
        cx: &mut Context<Self>,
    ) -> Option<FocusHandle> {
        let t = self.theme();
        let name = cx.new(|cx| {
            TextInput::translated(cx, || t!("spaces-name-placeholder"), t.faint, t.violet)
        });
        let space = editing
            .as_ref()
            .and_then(|id| self.settings.spaces.iter().find(|s| &s.id == id))
            .cloned();
        if editing.is_some() && space.is_none() {
            return None;
        }
        let (icon, color) = match &space {
            Some(space) => {
                let text = space.name.clone();
                name.update(cx, |input, cx| input.set(text, usize::MAX, cx));
                (space.icon.clone(), space.color.clone())
            }
            // The first colour no Space has yet.
            None => (
                None,
                nimbra_core::label_colors::PALETTE
                    .iter()
                    .map(|(_, hex)| hex.to_string())
                    .find(|hex| {
                        !self
                            .settings
                            .spaces
                            .iter()
                            .any(|s| s.color.as_deref() == Some(hex.as_str()))
                    }),
            ),
        };
        let events = cx.subscribe(&name, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.submit_space_sheet(cx),
            InputEvent::Changed => cx.notify(),
            _ => {}
        });
        let focus = name.read(cx).focus_handle(cx);
        self.space_sheet = Some(SpaceSheet {
            editing,
            name,
            icon,
            color,
            accounts: Vec::new(),
            in_settings,
            swatches: Default::default(),
            stops: Default::default(),
            _name_events: events,
        });
        self.close_menu_window(cx);
        self.close_space_menu(cx);
        self.close_home_menu(cx);
        if !in_settings {
            self.mail_views.hide();
        }
        cx.notify();
        Some(focus)
    }

    pub(super) fn close_space_sheet(&mut self, cx: &mut Context<Self>) {
        let here = self.space_sheet_here();
        self.space_sheet = None;
        if here {
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }

    /// Create (a new Space, with the accounts ticked, then shown) or Save. Nothing while the
    /// name is empty.
    pub(super) fn submit_space_sheet(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &self.space_sheet else {
            return;
        };
        let name = sheet.name.read(cx).text().trim().to_string();
        if name.is_empty() {
            return;
        }
        let (editing, icon, color, accounts, in_settings) = (
            sheet.editing.clone(),
            sheet.icon.clone(),
            sheet.color.clone(),
            sheet.accounts.clone(),
            sheet.in_settings,
        );
        self.close_space_sheet(cx);
        match editing {
            Some(id) => {
                let away = self.shown_away();
                self.settings
                    .update_space(&id, Some(name), Some(icon), Some(color));
                for account in &accounts {
                    self.settings.set_account_space(account, &id);
                }
                self.save_settings(cx);
                if !accounts.is_empty() {
                    self.spaces_changed(away, cx);
                }
            }
            None => {
                let id = self.settings.make_space(
                    &t!("spaces-first-name"),
                    &name,
                    icon,
                    color,
                    &accounts,
                );
                self.save_settings(cx);
                if !accounts.is_empty() {
                    self.spaces_changed(false, cx);
                }
                // From Settings, the new Space waits there; from the switcher, it is shown.
                if !in_settings {
                    self.switch_space(&id, cx);
                }
            }
        }
        cx.notify();
    }

    fn sheet_change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut SpaceSheet)) {
        if let Some(sheet) = &mut self.space_sheet {
            change(sheet);
            cx.notify();
        }
    }

    /// The accounts the sheet offers: every one on that isn't in its Space already.
    fn sheet_accounts(&self) -> Vec<&crate::settings::AccountRef> {
        let editing = self.space_sheet.as_ref().and_then(|s| s.editing.as_deref());
        self.settings
            .on_accounts()
            .filter(|a| editing.is_none_or(|id| self.settings.space_of(&a.id) != id))
            .collect()
    }

    /// The keys to the sheet's place `to`, in the window it is in.
    fn sheet_focus(&self, to: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.space_sheet else {
            return;
        };
        crate::ui::set_keyboard_focus(true);
        window.focus(&sheet.stop(to, cx), cx);
        cx.notify();
    }

    /// Tab (`by` 1) or Shift-Tab from `from`: the keys to the sheet's next place, round.
    fn space_sheet_step(
        &mut self,
        from: Stop,
        by: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &self.space_sheet else {
            return;
        };
        let named = !sheet.name.read(cx).text().trim().is_empty();
        let mut order = vec![Stop::Name, Stop::Icon, Stop::Color];
        order.extend((0..self.sheet_accounts().len()).map(Stop::Account));
        order.push(Stop::Cancel);
        if named {
            order.push(Stop::Create);
        }
        let at = order.iter().position(|s| *s == from).unwrap_or(0) as isize;
        let to = order[(at + by).rem_euclid(order.len() as isize) as usize];
        self.sheet_focus(to, window, cx);
    }

    /// An arrow on the sheet's `stop`: the icon or colour that way picked, as a click on it
    /// picks it, or the account above or below. Past an end nothing moves.
    fn space_sheet_arrow(
        &mut self,
        stop: Stop,
        (across, down): (isize, isize),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        crate::ui::set_keyboard_focus(true);
        match stop {
            Stop::Icon => self.sheet_change(cx, |sheet| {
                let options = icon_options();
                let to = icon_step(icon_at(sheet.icon.as_deref()), across, down, options.len());
                sheet.icon = options[to].map(str::to_string);
            }),
            Stop::Color => self.sheet_change(cx, |sheet| {
                let options = color_options();
                let at = options.iter().position(|c| *c == sheet.color.as_deref());
                // One row: ↑ and ↓ go along it as ← and → do.
                let to = at.map_or(0, |at| {
                    at.saturating_add_signed(across + down)
                        .min(options.len() - 1)
                });
                sheet.color = options[to].map(str::to_string);
                sheet.swatches.reveal(to);
            }),
            Stop::Account(at) => {
                let to = at.saturating_add_signed(down);
                if to != at && to < self.sheet_accounts().len() {
                    self.sheet_focus(Stop::Account(to), window, cx);
                }
            }
            Stop::Name | Stop::Cancel | Stop::Create => {}
        }
    }

    /// `el` as the sheet's place `stop`: Tab on it, and the arrows and Return where it is a
    /// choice. What has the focus is tracked apart: in a row of choices, the picked one.
    fn space_sheet_keys(&self, el: Stateful<Div>, stop: Stop, cx: &Context<Self>) -> Stateful<Div> {
        let el = el
            .on_action(cx.listener(move |this, _: &SpaceSheetNext, window, cx| {
                this.space_sheet_step(stop, 1, window, cx)
            }))
            .on_action(cx.listener(move |this, _: &SpaceSheetPrev, window, cx| {
                this.space_sheet_step(stop, -1, window, cx)
            }));
        if matches!(stop, Stop::Cancel | Stop::Create) {
            return el.key_context("SpaceSheetStop");
        }
        el.key_context("SpaceSheetStop SpaceSheetChoice")
            .on_action(cx.listener(move |this, _: &SpaceSheetLeft, window, cx| {
                this.space_sheet_arrow(stop, (-1, 0), window, cx)
            }))
            .on_action(cx.listener(move |this, _: &SpaceSheetRight, window, cx| {
                this.space_sheet_arrow(stop, (1, 0), window, cx)
            }))
            .on_action(cx.listener(move |this, _: &SpaceSheetUp, window, cx| {
                this.space_sheet_arrow(stop, (0, -1), window, cx)
            }))
            .on_action(cx.listener(move |this, _: &SpaceSheetDown, window, cx| {
                this.space_sheet_arrow(stop, (0, 1), window, cx)
            }))
            .on_action(cx.listener(|this, _: &SpaceSheetSubmit, _, cx| this.submit_space_sheet(cx)))
    }

    /// The popover, over the window, its bottom 2 pt above the switcher (or the footer, when
    /// there is no switcher yet). A click outside it cancels.
    pub(super) fn space_sheet_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(sheet) = &self.space_sheet else {
            return div().into_any_element();
        };
        let in_settings = sheet.in_settings;
        let band = if self.band_shown() { 36. } else { 0. };
        let bottom = self.sidebar_foot.get() + band + 2.;
        let shown = crate::settings::Space {
            id: String::new(),
            name: sheet.name.read(cx).text().to_string(),
            icon: sheet.icon.clone(),
            color: sheet.color.clone(),
        };
        let name_empty = shown.name.trim().is_empty();
        let accent = space_color(t, &shown);
        // The picked icon on its wash: readable in every colour (`space_ink`).
        let picked_ink = super::spaces::space_ink(t, &shown, t.raised);
        let hover = t.hover;
        let ring = |stop: Stop, radius: f32, cx: &App| {
            super::keyboard_menus::focus_ring(sheet.stop(stop, cx), radius, t.focus)
        };
        // The ring round a row of choices, clear of them.
        let row_ring = |stop: Stop, cx: &App| {
            div()
                .absolute()
                .inset(dp(-ROW_RING))
                .child(ring(stop, CELL_RADIUS + ROW_RING, cx))
        };
        let (icon_ring, color_ring) = (row_ring(Stop::Icon, cx), row_ring(Stop::Color, cx));
        let icon_focus = sheet.stop(Stop::Icon, cx);
        let color_focus = sheet.stop(Stop::Color, cx);
        let cell = |n: usize, name: Option<&'static str>, cx: &mut Context<Self>| {
            let picked = icon_at(shown.icon.as_deref()) == n;
            let face = crate::settings::Space {
                icon: name.map(str::to_string),
                ..shown.clone()
            };
            let ink = if picked { picked_ink } else { t.text3 };
            div()
                .id(("space-sheet-icon", n))
                .role(gpui::Role::RadioButton)
                .aria_label(super::spaces::icon_name(name))
                .aria_selected(picked)
                .when(picked, |d| d.track_focus(&icon_focus))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(CELL))
                .rounded(dp(CELL_RADIUS))
                .cursor_pointer()
                .when(picked, |d| d.bg(accent.opacity(super::spaces::CHIP_FILL)))
                .when(!picked, |d| d.hover(move |s| s.bg(hover)))
                // The letter cell, before there is a name, shows the default glyph.
                .child(space_glyph(&face, 16., ink))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sheet_change(cx, |sheet| sheet.icon = name.map(str::to_string))
                }))
        };
        let options = icon_options();
        let (first, rest) = options.split_at(FIRST_ROW.min(options.len()));
        let first: Vec<_> = first
            .iter()
            .enumerate()
            .map(|(n, name)| cell(n, *name, cx))
            .collect();
        let rest: Vec<_> = rest
            .iter()
            .enumerate()
            .map(|(n, name)| cell(FIRST_ROW + n, *name, cx))
            .collect();
        let icons = div()
            .id("space-sheet-icons")
            .role(gpui::Role::RadioGroup)
            .aria_label(t!("spaces-icon"))
            .map(|d| self.space_sheet_keys(d, Stop::Icon, cx))
            .relative()
            .flex()
            .flex_col()
            .gap(dp(4.))
            .child(div().flex().gap(dp(4.)).children(first))
            .child(div().flex().gap(dp(4.)).children(rest))
            .child(icon_ring);
        // Edge to edge of the popover, its swatches resting in line with the rest.
        let side = sheet.swatches.clone();
        // The focus is on the picked swatch, or the first with a colour not among them.
        let color_at = color_options()
            .iter()
            .position(|hex| *hex == shown.color.as_deref())
            .unwrap_or(0);
        let swatches = crate::side_scroll::strip(
            "space-sheet-swatches",
            &sheet.swatches,
            super::space_menu::swatch_look(SWATCH_GAP, SHEET_PAD, t.raised),
            std::iter::once((None, t!("spaces-color-none")))
                .chain(
                    nimbra_core::label_colors::PALETTE
                        .iter()
                        .map(|(name, hex)| (Some(*hex), super::space_menu::color_name(name))),
                )
                .enumerate()
                .map(|(n, (hex, label))| {
                    let picked = shown.color.as_deref() == hex;
                    super::space_menu::swatch(t, ("space-sheet-color", n), hex, picked)
                        .role(gpui::Role::RadioButton)
                        .aria_label(label)
                        .aria_selected(picked)
                        .when(n == color_at, |d| d.track_focus(&color_focus))
                        .on_click(cx.listener({
                            let side = side.clone();
                            move |this, event, _, cx| {
                                // Not after a press that panned the row.
                                if side.clicks(event) {
                                    this.sheet_change(cx, |sheet| {
                                        sheet.color = hex.map(str::to_string)
                                    })
                                }
                            }
                        }))
                }),
        )
        .mx(dp(-SHEET_PAD));
        let heading = |text: SharedString| meta(text, t.text3);
        // Every account on that isn't in it already: ticked, it moves here.
        let candidates = self.sheet_accounts();
        let accounts = (!candidates.is_empty()).then(|| {
            let rows: Vec<AnyElement> = candidates
                .into_iter()
                .enumerate()
                .map(|(n, account)| {
                    let ticked = sheet.accounts.contains(&account.id);
                    let initial = super::spaces::space_letter(&account.email);
                    let now = self.settings.space_of(&account.id);
                    let now = self
                        .settings
                        .spaces
                        .iter()
                        .find(|s| s.id == now)
                        .map(|s| s.name.clone())
                        .unwrap_or_default();
                    let id = account.id.clone();
                    div()
                        .id(("space-sheet-account", n))
                        .debug_selector(move || format!("space-sheet-account-{n}"))
                        .role(gpui::Role::CheckBox)
                        .aria_label(account.shown_name().to_string())
                        // The Space it is in now, as the row says.
                        .aria_description(now.clone())
                        .aria_toggled(if ticked {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .map(|d| self.space_sheet_keys(d, Stop::Account(n), cx))
                        .track_focus(&sheet.stop(Stop::Account(n), cx))
                        .relative()
                        .child(ring(Stop::Account(n), CELL_RADIUS, cx))
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        // As far from its sides as the box is from its top and bottom, out
                        // into the sheet's padding: the box stays under the heading.
                        .px(dp(6.))
                        .mx(dp(-6.))
                        .py(dp(5.))
                        .cursor_pointer()
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(dp(16.))
                                .rounded(dp(5.))
                                .when(ticked, |d| {
                                    d.bg(t.violet).child(icon("check", 12., t.on_accent()))
                                })
                                .when(!ticked, |d| d.border(dp(1.5)).border_color(t.border_strong)),
                        )
                        .child(match self.photos.get(&account.id) {
                            Some(photo) => me_avatar(Some(photo), &initial, 18.),
                            None => avatar(
                                crate::data::tone_of(&account.email, &account.email),
                                &initial,
                                18.,
                            )
                            .into_any_element(),
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .truncate()
                                .text_color(t.text)
                                .child(account.shown_name().to_string()),
                        )
                        .child(meta(now, t.text3))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let id = id.clone();
                            this.sheet_change(cx, move |sheet| {
                                if let Some(at) = sheet.accounts.iter().position(|a| *a == id) {
                                    sheet.accounts.remove(at);
                                } else {
                                    sheet.accounts.push(id);
                                }
                            })
                        }))
                        .into_any_element()
                })
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .child(heading(t!("spaces-accounts")))
                .child(div().flex().flex_col().children(rows))
                .child(meta(t!("spaces-accounts-note"), t.text3))
        });
        let editing = sheet.editing.is_some();
        let create = button(
            t,
            ButtonKind::Primary,
            &if editing {
                t!("spaces-save")
            } else {
                t!("spaces-create")
            },
            Some("↵"),
        )
        .id("space-sheet-create")
        .a11y_button(if editing {
            t!("spaces-save")
        } else {
            t!("spaces-create")
        })
        .map(|d| self.space_sheet_keys(d, Stop::Create, cx))
        .track_focus(&sheet.stop(Stop::Create, cx))
        .relative()
        .child(ring(Stop::Create, 10., cx))
        .press_soft()
        .when(name_empty, |d| d.opacity(0.4).cursor_default())
        // Greyed until it has a name.
        .aria_disabled(name_empty)
        .on_click(cx.listener(|this, _, _, cx| this.submit_space_sheet(cx)));
        let panel = div()
            .id("space-sheet")
            .debug_selector(|| "space-sheet".into())
            // Over the window, never wider than it: 12 pt in from both sides, at most its
            // own width (a tiled window can be narrower than the popover).
            .when(!in_settings, |d| {
                d.absolute()
                    .left(dp(12.))
                    .right(dp(12.))
                    .max_w(dp(SHEET_W))
                    .bottom(dp(bottom))
            })
            .role(gpui::Role::Dialog)
            .aria_label(if editing {
                t!("spaces-edit-title")
            } else {
                t!("spaces-new-title")
            })
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.close_space_sheet(cx)))
            .when(in_settings, |d| d.w(dp(SHEET_W)))
            .flex()
            .flex_col()
            .gap(dp(SHEET_GAP))
            .p(dp(SHEET_PAD))
            .rounded(dp(SHEET_RADIUS))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.5 } else { 0.16 }),
                14.,
                36.,
                -6.,
            )])
            .own_press()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(title_text(
                &if editing {
                    t!("spaces-edit-title")
                } else {
                    t!("spaces-new-title")
                },
                15.,
                t.text,
            ))
            .child(
                div()
                    // Tab in the name goes on through the sheet, in either window.
                    .capture_action(cx.listener(|this, _: &crate::input::Tab, window, cx| {
                        cx.stop_propagation();
                        this.space_sheet_step(Stop::Name, 1, window, cx);
                    }))
                    .capture_action(cx.listener(|this, _: &crate::input::BackTab, window, cx| {
                        cx.stop_propagation();
                        this.space_sheet_step(Stop::Name, -1, window, cx);
                    }))
                    .h(dp(36.))
                    .flex()
                    .items_center()
                    .px(dp(12.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .child(div().w_full().child(sheet.name.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(8.))
                    .child(heading(t!("spaces-icon")))
                    .child(icons),
            )
            .child(
                div()
                    .id("space-sheet-colors")
                    .role(gpui::Role::RadioGroup)
                    .aria_label(t!("spaces-color"))
                    .map(|d| self.space_sheet_keys(d, Stop::Color, cx))
                    .flex()
                    .flex_col()
                    .gap(dp(8.))
                    .child(heading(t!("spaces-color")))
                    .child(div().relative().child(swatches).child(color_ring)),
            )
            .children(accounts)
            .child(crate::ui::dialog_buttons(
                None,
                [
                    button(t, ButtonKind::Ghost, &t!("app-cancel"), None)
                        .id("space-sheet-cancel")
                        .a11y_button(t!("app-cancel"))
                        .map(|d| self.space_sheet_keys(d, Stop::Cancel, cx))
                        .track_focus(&sheet.stop(Stop::Cancel, cx))
                        .relative()
                        .child(ring(Stop::Cancel, 10., cx))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.close_space_sheet(cx)))
                        .into_any_element(),
                    create.into_any_element(),
                ],
            ));
        // In Settings, a sheet in the middle of its window, over a scrim.
        div()
            .id("space-sheet-outside")
            .absolute()
            .inset_0()
            .when(in_settings, |d| {
                d.flex().items_center().justify_center().bg(t.scrim)
            })
            .occlude()
            // Esc cancels, in Settings too (the main window's Cancel does there).
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    this.close_space_sheet(cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_space_sheet(cx)),
            )
            .child(panel)
            .into_any_element()
    }
}

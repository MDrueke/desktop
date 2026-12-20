//! New Space and Edit Space: a popover anchored above the switcher's +, with the Space's
//! name, icon and colour, and (for a new one) the accounts that move into it. Its Rename…,
//! Icon and Color in a Space's menu open it on that Space.

use super::spaces::{ICONS, space_color, space_glyph};
use super::*;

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
    _name_events: gpui::Subscription,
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
                let id = self
                    .settings
                    .add_space(&t!("spaces-first-name"), &name, icon, color);
                for account in &accounts {
                    self.settings.set_account_space(account, &id);
                }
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
            name: sheet.name.read(cx).text(),
            icon: sheet.icon.clone(),
            color: sheet.color.clone(),
        };
        let name_empty = shown.name.trim().is_empty();
        let accent = space_color(t, &shown);
        // The picked icon on its wash: readable in every colour (`space_ink`).
        let picked_ink = super::spaces::space_ink(t, &shown, t.raised);
        let hover = t.hover;
        let cell = |n: usize, name: Option<&'static str>, cx: &mut Context<Self>| {
            let picked = shown.icon.as_deref() == name
                || (name.is_none()
                    && !shown
                        .icon
                        .as_deref()
                        .is_some_and(|icon| ICONS.contains(&icon)));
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
        let options: Vec<Option<&'static str>> = std::iter::once(None)
            .chain(ICONS.iter().copied().map(Some))
            .collect();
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
            .flex()
            .flex_col()
            .gap(dp(4.))
            .child(div().flex().gap(dp(4.)).children(first))
            .child(div().flex().gap(dp(4.)).children(rest));
        // Edge to edge of the popover, its swatches resting in line with the rest.
        let side = sheet.swatches.clone();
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
        let editing_id = sheet.editing.clone().unwrap_or_default();
        let candidates: Vec<&crate::settings::AccountRef> = self
            .settings
            .on_accounts()
            .filter(|a| sheet.editing.is_none() || self.settings.space_of(&a.id) != editing_id)
            .collect();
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
                        .role(gpui::Role::CheckBox)
                        .aria_label(account.shown_name().to_string())
                        .aria_toggled(if ticked {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .px(dp(2.))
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
                            None => avatar(crate::data::tone_for(&account.email), &initial, 18.)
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
        .press_soft()
        .when(name_empty, |d| d.opacity(0.4).cursor_default())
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
                    .flex()
                    .flex_col()
                    .gap(dp(8.))
                    .child(heading(t!("spaces-color")))
                    .child(swatches),
            )
            .children(accounts)
            .child(crate::ui::dialog_buttons(
                None,
                [
                    button(t, ButtonKind::Ghost, &t!("app-cancel"), None)
                        .id("space-sheet-cancel")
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

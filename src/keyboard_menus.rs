//! What a right-click or a drag does, from the keyboard: the context menu of the thing the
//! keys are on (Shift+F10, the Menu key, or a screen reader's Show Menu), and
//! the sidebar's order and nesting with ⌥ and the arrows. Each goes through the function the
//! pointer's way uses (`open_row_menu`, `open_sidebar_menu`, `open_space_menu`,
//! `move_in_sidebar`, `place_label`, `nest_view`), so both stay one.

use super::*;
use gpui::{Bounds, Pixels};
use std::cell::Cell;

actions!(
    nimbra,
    [
        /// Shift+F10 or the Menu key: the menu a right-click on the row the
        /// keys are on opens, at the row.
        ContextMenu,
        /// The list's Unread filter on or off, as its tabs do.
        ToggleUnreadOnly,
        /// The composer's Discard button.
        DiscardDraft,
        /// ⌥↑ in the sidebar: the row a place up among those beside it.
        SidebarMoveUp,
        /// ⌥↓: a place down.
        SidebarMoveDown,
        /// ⌥→: the label goes inside the one above it.
        SidebarNest,
        /// ⌥←: the label comes out of the one it is in.
        SidebarUnnest,
    ]
);

/// What the keys are on, as drawn: where a menu opened by a key goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Keyed {
    /// A row of the list, by its index in the loaded threads.
    Row(usize),
    /// A row of the sidebar.
    Sidebar(Listed),
    /// An account's row in the sidebar, by its key (`glide::key_of` its id).
    Account(u64),
    /// A Space in the switcher, by its place.
    Space(usize),
    /// A smart mailbox in the sidebar, by its place.
    Smart(usize),
}

impl Keyed {
    fn slot(self) -> usize {
        match self {
            Keyed::Row(_) => 0,
            Keyed::Sidebar(_) => 1,
            Keyed::Space(_) => 2,
            Keyed::Account(_) => 3,
            Keyed::Smart(_) => 4,
        }
    }
}

/// Where the item the keys are on was drawn, by kind (`Keyed::slot`).
type Places = [Option<(Keyed, Bounds<Pixels>)>; 5];

thread_local! {
    /// Where each kind's keyed item was last drawn (window pixels): one of each, so it costs
    /// nothing per row.
    static PLACES: Cell<Places> = const { Cell::new([None; 5]) };
}

/// Laid over the item the keys are on: notes where it is drawn, for its menu.
pub(super) fn keyed_place(at: Keyed) -> impl IntoElement {
    gpui::canvas(
        move |bounds, _, _| {
            PLACES.with(|places| {
                let mut all = places.get();
                all[at.slot()] = Some((at, bounds));
                places.set(all);
            })
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Where `at` was last drawn, if it was the one drawn there last.
fn placed(at: Keyed) -> Option<Bounds<Pixels>> {
    PLACES
        .with(|places| places.get()[at.slot()])
        .filter(|(drawn, _)| *drawn == at)
        .map(|(_, bounds)| bounds)
}

/// A menu's place for `at`: under its left end, or, not drawn (scrolled away), the middle
/// of the window.
fn menu_place(at: Keyed, window: &Window) -> gpui::Point<Pixels> {
    match placed(at) {
        Some(bounds) => gpui::point(bounds.left() + gpui::px(12.), bounds.bottom()),
        None => {
            let size = window.viewport_size();
            gpui::point(size.width / 2., size.height / 3.)
        }
    }
}

/// In design points, as `menu_at` is.
fn design(at: gpui::Point<Pixels>) -> (f32, f32) {
    (from_screen(at.x), from_screen(at.y))
}

/// Laid over a control whose focus is `focus`: the focus ring Settings' controls and the
/// reader's stops have (`paint_ring`, corners `radius`), while it has the focus a key moved
/// to it. The composer's rows of buttons and the label sheet use it.
pub(crate) fn focus_ring(
    focus: gpui::FocusHandle,
    radius: f32,
    color: gpui::Hsla,
) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if crate::ui::keyboard_focus() && focus.is_focused(window) {
                crate::app::paint_ring(bounds, radius, 0., color, window);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// A screen reader's Show Menu on `el` (VoiceOver's VO+Shift+M, where AccessKit passes it
/// on) runs `open`, as Shift+F10 on it does.
pub(super) fn on_show_menu(
    el: Stateful<Div>,
    cx: &Context<Nimbra>,
    open: impl Fn(&mut Nimbra, &mut Window, &mut Context<Nimbra>) + 'static,
) -> Stateful<Div> {
    let this = cx.weak_entity();
    el.on_a11y_action(
        gpui::AccessibleAction::ShowContextMenu,
        move |_, window, cx| {
            this.update(cx, |this, cx| open(this, window, cx)).ok();
        },
    )
}

/// The window's keys for these (`Nimbra::render`).
pub(super) fn on_keys(d: Stateful<Div>, cx: &mut Context<Nimbra>) -> Stateful<Div> {
    d.on_action(
        cx.listener(|this, _: &ContextMenu, window, cx| this.open_context_menu_here(window, cx)),
    )
    .on_action(cx.listener(|this, _: &ToggleUnreadOnly, _, cx| this.toggle_unread_only(cx)))
    // The composer's Discard, in the main window (a message window's composer has its own).
    .on_action(cx.listener(|this, _: &DiscardDraft, _, cx| {
        if this.compose.is_some() {
            this.discard_compose(cx)
        }
    }))
    .on_action(cx.listener(|this, _: &SidebarMoveUp, _, cx| {
        if !this.move_keyed_row(-1, cx) {
            cx.propagate();
        }
    }))
    .on_action(cx.listener(|this, _: &SidebarMoveDown, _, cx| {
        if !this.move_keyed_row(1, cx) {
            cx.propagate();
        }
    }))
    .on_action(cx.listener(|this, _: &SidebarNest, _, cx| {
        if !this.nest_keyed_row(true, cx) {
            cx.propagate();
        }
    }))
    .on_action(cx.listener(|this, _: &SidebarUnnest, _, cx| {
        if !this.nest_keyed_row(false, cx) {
            cx.propagate();
        }
    }))
}

impl Nimbra {
    /// The menu a right-click on the sidebar's `row` opens: a label's (not one the server
    /// keeps, nor a shared mailbox's own Inbox or Sent), a mailbox's, or the Subscriptions
    /// page's.
    pub(super) fn sidebar_menu(&self, row: impl Into<Listed>) -> Option<Menu> {
        let Listed::Mailbox(view) = row.into() else {
            return Some(Menu::Subscriptions);
        };
        match view.base() {
            View::Label(index) => {
                let own = !view.is_every();
                let role = own
                    && self
                        .labels
                        .get(index)
                        .and_then(|l| l.shared.as_ref())
                        .is_some_and(|s| s.role.is_some());
                (!role && !self.label_row_fixed(own, index)).then_some(if own {
                    Menu::Label(index)
                } else {
                    Menu::EveryLabel(index)
                })
            }
            _ => Some(Menu::Mailbox(view)),
        }
    }

    /// Opens the menu of the sidebar's `row` at `at` (window pixels): a right-click
    /// there, or a key on it. False where it has none.
    pub(super) fn open_sidebar_menu(
        &mut self,
        row: Listed,
        at: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(menu) = self.sidebar_menu(row) else {
            return false;
        };
        self.menu_at = design(at);
        // A second right-click opens it again, never just closes it.
        self.menu_dismissed = None;
        self.toggle_menu(menu, window, cx);
        true
    }

    /// Shift+F10, the Menu key or a screen reader's Show Menu: the menu of the
    /// thing the keys are on, at it, with the keys on its first item.
    pub(super) fn open_context_menu_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette
            || self.menu_open()
            || self.space_menu.is_some()
            || self.home_menu.is_some()
            || self.window_covered()
        {
            return;
        }
        if let Some(at) = self.space_band_cursor() {
            self.open_space_menu_by_keys(at, window, cx);
            return;
        }
        match self.pane {
            Pane::Sidebar => match self.keyed_sidebar_row() {
                Some(SidebarRow::Account(id)) => self.open_account_menu_by_keys(id, window, cx),
                Some(SidebarRow::Section(section)) => {
                    if let Some(account) = crate::keyboard::section_account(section)
                        && self.client_for(Some(account)).is_some()
                    {
                        self.open_new_label_for(account.to_string(), cx);
                    }
                }
                Some(SidebarRow::Smart(id)) => {
                    let mut all = crate::smart_mailboxes::all().into_iter();
                    if let Some(at) = all.position(|mailbox| mailbox.id == id) {
                        self.open_smart_menu_by_keys(at, window, cx);
                    }
                }
                _ => {
                    if let Some(row) = self.keyed_listed() {
                        self.open_sidebar_menu_by_keys(row, window, cx);
                    }
                }
            },
            // The list is under the Subscriptions page.
            Pane::List if self.subscriptions.is_open() => {}
            Pane::List => {
                let groups = self.sender_groups_in(&self.shown_rows());
                let lit = (self.group_cursor.as_ref())
                    .and_then(|lit| groups.iter().find(|g| g.entry == *lit));
                let index = lit.map_or(self.selected, |group| group.rows[0]);
                if self.visible().contains(&index) {
                    self.open_row_menu_by_keys(index, window, cx);
                }
            }
        }
    }

    /// A row's menu, from a key or a screen reader, at the row.
    pub(super) fn open_row_menu_by_keys(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = menu_place(Keyed::Row(index), window);
        self.open_row_menu(index, at, window, cx);
        self.light_first_item(cx);
    }

    /// A sidebar row's menu, from a key or a screen reader, at the row.
    pub(super) fn open_sidebar_menu_by_keys(
        &mut self,
        row: Listed,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = menu_place(Keyed::Sidebar(row), window);
        if self.open_sidebar_menu(row, at, window, cx) {
            self.light_first_item(cx);
        }
    }

    /// Opens the menu of account `id`'s row in the sidebar (its colour, Edit account) at
    /// `at` (window pixels): a right-click there, or a key on it.
    pub(super) fn open_account_menu(
        &mut self,
        id: String,
        at: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu_at = design(at);
        self.menu_account = id;
        // A second right-click opens it again, never just closes it.
        self.menu_dismissed = None;
        self.toggle_menu(Menu::Account, window, cx);
    }

    /// An account's menu, from a key or a screen reader, at its row.
    pub(super) fn open_account_menu_by_keys(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = menu_place(Keyed::Account(crate::glide::key_of(&id)), window);
        self.open_account_menu(id, at, window, cx);
        self.light_first_item(cx);
    }

    /// The menu of the smart mailbox at place `at`, from a key or a screen reader, at its row.
    pub(super) fn open_smart_menu_by_keys(
        &mut self,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let place = menu_place(Keyed::Smart(at), window);
        self.open_smart_menu(at, place, window, cx);
        self.light_first_item(cx);
    }

    /// The menu of the Space at place `at` in the switcher, from a key or a screen reader:
    /// opening upward from its top left, as from the pointer.
    pub(super) fn open_space_menu_by_keys(
        &mut self,
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.settings.spaces.get(at).map(|s| s.id.clone()) else {
            return;
        };
        let place = placed(Keyed::Space(at))
            .map(|b| gpui::point(b.left(), b.top()))
            .unwrap_or_else(|| menu_place(Keyed::Space(at), window));
        // Drawn from the content's corner (`space_menu_view`).
        let place = place - crate::csd::margin(window.window_handle());
        self.open_space_menu(id, design(place), cx);
        self.space_menu_from_keys();
    }

    /// The menu just opened shows the keys on its first item, as the screen reader says.
    fn light_first_item(&mut self, cx: &mut Context<Self>) {
        let light = |popup: &mut MenuPopup, cx: &mut Context<MenuPopup>| {
            if popup.active.is_none() && !popup.items.is_empty() {
                popup.active = Some(0);
                cx.notify();
            }
        };
        if let Some(handle) = self.menu_window {
            handle.update(cx, |popup, _, cx| light(popup, cx)).ok();
        } else if let Some((view, ..)) = &self.menu_inline {
            view.update(cx, light);
        }
    }

    /// The row the sidebar's keys are on.
    fn keyed_sidebar_row(&self) -> Option<SidebarRow> {
        if self.pane != Pane::Sidebar {
            return None;
        }
        let rows = self.sidebar_now().rows();
        rows.get(self.sidebar_cursor.min(rows.len().saturating_sub(1)))
            .cloned()
    }

    /// The mailbox, label or Subscriptions row the sidebar's keys are on.
    fn keyed_listed(&self) -> Option<Listed> {
        match self.keyed_sidebar_row()? {
            SidebarRow::Mailbox(view) => Some(view.into()),
            SidebarRow::Subscriptions => Some(Listed::Subscriptions),
            _ => None,
        }
    }

    /// The list's Unread filter on, or off again.
    pub(super) fn toggle_unread_only(&mut self, cx: &mut Context<Self>) {
        // Drafts has no such tab.
        if self.subscriptions.is_open() || self.in_drafts() {
            return;
        }
        self.set_unread_only(!self.unread_only, cx);
    }

    /// The section of a mailbox's row in the sidebar ("split" or "mailbox").
    fn row_section(&self, row: Listed) -> &'static str {
        if self.sidebar_now().listed("split").contains(&row) {
            "split"
        } else {
            "mailbox"
        }
    }

    /// The row `by` places from `row` among those it can trade places with: a mailbox's
    /// section, or the labels beside a label (under the same one). None at an end.
    pub(super) fn sidebar_neighbour(&self, row: impl Into<Listed>, by: isize) -> Option<Listed> {
        let row = row.into();
        let beside = match row.view().filter(|v| matches!(v.base(), View::Label(_))) {
            Some(label) => (self.labels_beside(label).into_iter())
                .map(Listed::Mailbox)
                .collect(),
            None => self.sidebar_now().listed(self.row_section(row)),
        };
        let at = beside.iter().position(|r| *r == row)? as isize + by;
        usize::try_from(at)
            .ok()
            .and_then(|at| beside.get(at).copied())
    }

    /// Moves the sidebar's `row` a place up (`by` -1) or down (1), as dropping it there
    /// does. False at an end.
    pub(super) fn move_sidebar_row(
        &mut self,
        row: impl Into<Listed>,
        by: isize,
        cx: &mut Context<Self>,
    ) -> bool {
        let row = row.into();
        let Some(onto) = self.sidebar_neighbour(row, by) else {
            return false;
        };
        match (row, onto) {
            (Listed::Mailbox(label), Listed::Mailbox(onto))
                if matches!(label.base(), View::Label(_)) =>
            {
                self.place_label(label, onto, by > 0, cx)
            }
            _ => self.move_in_sidebar(self.row_section(row), row, onto, cx),
        }
        true
    }

    /// ⌥↑ or ⌥↓ in the sidebar: its row moves, and the keys with it.
    fn move_keyed_row(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let Some(row) = self.keyed_listed() else {
            return false;
        };
        if !self.move_sidebar_row(row, by, cx) {
            // At the end: the key is still the sidebar's.
            return true;
        }
        self.keys_on_sidebar_row(row);
        true
    }

    /// The label above `view` among those beside it, if `view` can go inside it.
    pub(super) fn nest_target(&self, view: View) -> Option<View> {
        let above = self.sidebar_neighbour(view, -1)?.view()?;
        self.can_nest(view, Some(above)).then_some(above)
    }

    /// The label `view` would come out to: the one its own is in, or the top. None at the
    /// top already.
    pub(super) fn unnest_target(&self, view: View) -> Option<Option<View>> {
        let target = self.label_parent_view(view)?;
        let out = self.label_parent_view(target);
        self.can_nest(view, out).then_some(out)
    }

    /// ⌥→ (`inside`) or ⌥←: the keyed label goes inside the one above it, or comes out of
    /// its own, on the server (with Undo), as a drop does.
    fn nest_keyed_row(&mut self, inside: bool, cx: &mut Context<Self>) -> bool {
        // In the Space switcher, along it: the Space a place right or left.
        if let Some(at) = self.space_band_cursor() {
            self.move_keyed_space(at, if inside { 1 } else { -1 }, cx);
            return true;
        }
        let Some(view) = self.keyed_listed().and_then(Listed::view) else {
            return false;
        };
        if !matches!(view.base(), View::Label(_)) {
            return false;
        }
        let parent = if inside {
            self.nest_target(view).map(Some)
        } else {
            self.unnest_target(view)
        };
        if let Some(parent) = parent {
            self.nest_view(view, parent, cx);
        }
        true
    }

    /// The Space at place `at` in the switcher a place along (`by` 1) or back, as dragging
    /// it there does; the keys go with it.
    pub(super) fn move_keyed_space(&mut self, at: usize, by: isize, cx: &mut Context<Self>) {
        let Some(id) = self.settings.spaces.get(at).map(|s| s.id.clone()) else {
            return;
        };
        let Some(to) = at
            .checked_add_signed(by)
            .filter(|to| *to < self.settings.spaces.len())
        else {
            return;
        };
        self.move_space(&id, to, cx);
        self.space_cursor = to;
        self.space_band_scroll.reveal(to);
    }

    /// The sidebar's keys on the row of `view`, where it is now.
    fn keys_on_sidebar_row(&mut self, row: Listed) {
        let (rows, row) = (self.sidebar_now().rows(), row.row());
        if let Some(at) = rows.iter().position(|r| *r == row) {
            self.sidebar_cursor = at;
            self.reveal_cursor.set(true);
        }
    }
}

/// What an item of a sidebar row's menu (a label's or a mailbox's) does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum SideAction {
    Edit,
    NewInside,
    MoveUp,
    MoveDown,
    Mute,
    Unmute,
    Delete,
    Hide,
    Show,
    ResetOrder,
    EmptyBin,
}

impl Nimbra {
    /// The label or mailbox a sidebar menu is for, as its row's view.
    fn side_view(menu: Menu) -> Option<View> {
        match menu {
            Menu::Label(index) => Some(View::Label(index)),
            Menu::EveryLabel(index) => Some(View::every(View::Label(index))),
            Menu::Mailbox(view) => Some(view),
            _ => None,
        }
    }

    /// The row a sidebar menu is for.
    fn side_row(menu: Menu) -> Option<Listed> {
        match menu {
            Menu::Subscriptions => Some(Listed::Subscriptions),
            _ => Self::side_view(menu).map(Listed::Mailbox),
        }
    }

    /// The items of a label's or mailbox's menu, in order: what is harmless first, deleting
    /// or emptying last.
    pub(super) fn side_actions(&self, menu: Menu) -> Vec<SideAction> {
        let Some(row) = Self::side_row(menu) else {
            return Vec::new();
        };
        let moves = [(SideAction::MoveUp, -1), (SideAction::MoveDown, 1)]
            .into_iter()
            .filter(|(_, by)| self.sidebar_neighbour(row, *by).is_some())
            .map(|(action, _)| action);
        let mut actions = Vec::new();
        match menu {
            Menu::Label(index) => {
                actions.push(SideAction::Edit);
                // Tags do not nest.
                if !self.labels.get(index).is_some_and(mail::Label::is_tag) {
                    actions.push(SideAction::NewInside);
                }
                actions.extend(moves);
                actions.push(SideAction::ResetOrder);
                actions.push(self.mute_action(menu));
                actions.push(SideAction::Delete);
            }
            Menu::EveryLabel(index) => {
                actions.push(SideAction::Edit);
                // Tags do not nest.
                if !self.every_label(index).is_some_and(|(_, l)| l.is_tag()) {
                    actions.push(SideAction::NewInside);
                }
                actions.extend(moves);
                actions.push(SideAction::ResetOrder);
                actions.push(self.mute_action(menu));
                actions.push(SideAction::Delete);
            }
            Menu::Mailbox(_) | Menu::Subscriptions => {
                let bar = self.sidebar_now();
                if bar.can_hide(row) {
                    actions.push(if bar.is_hidden(row) {
                        SideAction::Show
                    } else {
                        SideAction::Hide
                    });
                }
                actions.extend(moves);
                actions.push(SideAction::ResetOrder);
                if row.view().and_then(mail::Bin::of_view).is_some() && !self.is_demo() {
                    actions.push(SideAction::EmptyBin);
                }
            }
            _ => {}
        }
        actions
    }

    /// Mute, or Unmute when the label's new mail is muted already.
    fn mute_action(&self, menu: Menu) -> SideAction {
        if self.label_muted(&self.menu_label_ids(menu)) {
            SideAction::Unmute
        } else {
            SideAction::Mute
        }
    }

    /// The label a label's menu is for, as (account, label id) pairs: the shown account's,
    /// or each account's that has it, for All inboxes'.
    fn menu_label_ids(&self, menu: Menu) -> Vec<(String, String)> {
        match menu {
            Menu::Label(index) => self
                .labels
                .get(index)
                .map(|label| vec![(self.account_id.clone(), label.id.clone())])
                .unwrap_or_default(),
            Menu::EveryLabel(index) => self
                .every_labels
                .get(index)
                .map(|label| label.ids.clone())
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    /// Whether new mail with this label stays silent: in every account that has it.
    pub(super) fn label_muted(&self, ids: &[(String, String)]) -> bool {
        !ids.is_empty()
            && ids
                .iter()
                .all(|(account, label)| self.settings.is_label_muted(account, label))
    }

    /// Mutes or unmutes new mail with this label, in every account that has it.
    pub(super) fn mute_label(
        &mut self,
        ids: &[(String, String)],
        muted: bool,
        cx: &mut Context<Self>,
    ) {
        for (account, label) in ids {
            self.settings.mute_label(account, label, muted);
        }
        self.save_settings(cx);
        cx.notify();
    }

    /// The section a mailbox's Reset order puts back.
    fn reset_section(&self, view: View) -> &'static str {
        if super::mailbox::in_split(view.base()) && self.shows_split() {
            "split"
        } else {
            "mailbox"
        }
    }

    /// An item of a label's or mailbox's menu: its icon, words and colour.
    pub(super) fn side_item(
        &self,
        menu: Menu,
        action: SideAction,
        t: &Theme,
    ) -> (&'static str, SharedString, Hsla) {
        let folders = match menu {
            Menu::Label(index) => self.is_folder_view(View::Label(index)),
            Menu::EveryLabel(index) => self.is_folder_view(View::every(View::Label(index))),
            _ => false,
        };
        let tag = match menu {
            Menu::Label(index) => self.labels.get(index).is_some_and(mail::Label::is_tag),
            Menu::EveryLabel(index) => self.every_label(index).is_some_and(|(_, l)| l.is_tag()),
            _ => false,
        };
        let glyph = if folders { "folder" } else { "tag" };
        match action {
            SideAction::Edit => (glyph, t!("actions-menu-edit"), t.text2),
            SideAction::NewInside if folders => {
                (glyph, t!("actions-menu-new-folder-inside"), t.text2)
            }
            SideAction::NewInside => (glyph, t!("actions-menu-new-label-inside"), t.text2),
            SideAction::MoveUp => ("up", t!("actions-menu-move-up"), t.text2),
            SideAction::MoveDown => ("down", t!("actions-menu-move-down"), t.text2),
            SideAction::Mute => ("bell-off", t!("actions-menu-mute-notifications"), t.text2),
            SideAction::Unmute => ("bell", t!("actions-menu-unmute-notifications"), t.text2),
            SideAction::Delete if folders => ("trash", t!("actions-menu-delete-folder"), t.rose),
            SideAction::Delete if tag => ("trash", t!("actions-menu-delete-tag"), t.rose),
            SideAction::Delete => ("trash", t!("actions-menu-delete-label"), t.rose),
            SideAction::Hide => ("eye", t!("actions-menu-hide-from-sidebar"), t.text2),
            SideAction::Show => ("eye", t!("actions-menu-show-in-sidebar"), t.text2),
            SideAction::ResetOrder if matches!(menu, Menu::Label(_) | Menu::EveryLabel(_)) => {
                let section = if folders { "folders" } else { "labels" };
                (
                    "reload",
                    t!("actions-menu-reset-order", section = section),
                    t.text2,
                )
            }
            SideAction::ResetOrder => {
                let section = Self::side_view(menu).map_or("mailbox", |v| self.reset_section(v));
                (
                    "reload",
                    t!("actions-menu-reset-order", section = section),
                    t.text2,
                )
            }
            SideAction::EmptyBin => {
                let bin = match Self::side_view(menu).and_then(mail::Bin::of_view) {
                    Some(mail::Bin::Spam) => "spam",
                    _ => "trash",
                };
                ("trash", t!("actions-menu-empty-bin", bin = bin), t.rose)
            }
        }
    }

    /// Runs an item of a label's or mailbox's menu, from the menu or the palette.
    pub(super) fn run_side_action(
        &mut self,
        menu: Menu,
        action: SideAction,
        cx: &mut Context<Self>,
    ) {
        match menu {
            Menu::Label(_) => {
                // By id: the labels may have changed place since it opened.
                let Some(label) = self.menu_labels.first().cloned() else {
                    return;
                };
                let Some(now) = self.labels.iter().position(|l| l.id == label.id) else {
                    self.list_changed(cx);
                    return;
                };
                match action {
                    SideAction::Edit => self.open_edit_label(now, cx),
                    SideAction::NewInside if !label.is_tag() => self.open_new_label_inside(now, cx),
                    SideAction::MoveUp | SideAction::MoveDown => {
                        let by = if action == SideAction::MoveUp { -1 } else { 1 };
                        self.move_sidebar_row(View::Label(now), by, cx);
                    }
                    SideAction::ResetOrder => self.reset_sidebar_section("labels", cx),
                    SideAction::Mute | SideAction::Unmute => {
                        let ids = [(self.account_id.clone(), label.id.clone())];
                        self.mute_label(&ids, action == SideAction::Mute, cx);
                    }
                    SideAction::Delete => {
                        let shown = self.label_shown(&self.account_id, &label.name).to_string();
                        self.confirm = Some(Ask::DeleteLabel(label, shown));
                        cx.notify();
                    }
                    _ => {}
                }
            }
            Menu::EveryLabel(_) => {
                // By account+id: background label refreshes may shift `every_labels` while
                // the menu is open.
                let Some(label) = self.menu_every_label.clone() else {
                    return;
                };
                let Some(now) = self.every_labels.iter().position(|l| l.ids == label.ids) else {
                    self.list_changed(cx);
                    return;
                };
                let is_tag = self.every_label(now).is_some_and(|(_, l)| l.is_tag());
                match action {
                    SideAction::Edit => self.open_edit_every_label(now, cx),
                    SideAction::NewInside if !is_tag => self.open_new_every_label_inside(now, cx),
                    SideAction::MoveUp | SideAction::MoveDown => {
                        let by = if action == SideAction::MoveUp { -1 } else { 1 };
                        self.move_sidebar_row(View::every(View::Label(now)), by, cx);
                    }
                    SideAction::ResetOrder => {
                        let view = View::every(View::Label(now));
                        let section = self.sidebar_now().label_list_of(view);
                        self.reset_sidebar_section(section, cx)
                    }
                    SideAction::Mute | SideAction::Unmute => {
                        self.mute_label(&label.ids, action == SideAction::Mute, cx);
                    }
                    SideAction::Delete => {
                        self.ask_delete_every_label(label, cx);
                    }
                    _ => {}
                }
            }
            Menu::Mailbox(_) | Menu::Subscriptions => {
                let Some(row) = Self::side_row(menu) else {
                    return;
                };
                match (action, row.view()) {
                    (SideAction::Hide, _) => self.set_hidden(row, true, cx),
                    (SideAction::Show, _) => self.set_hidden(row, false, cx),
                    (SideAction::MoveUp, _) => {
                        self.move_sidebar_row(row, -1, cx);
                    }
                    (SideAction::MoveDown, _) => {
                        self.move_sidebar_row(row, 1, cx);
                    }
                    (SideAction::ResetOrder, view) => {
                        let section = view.map_or("mailbox", |v| self.reset_section(v));
                        self.reset_sidebar_section(section, cx);
                    }
                    (SideAction::EmptyBin, Some(view)) => self.ask_empty_bin(view, cx),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// The menu the open label has in the sidebar, for the palette's Edit and Delete.
    pub(super) fn open_label_menu(&self) -> Option<Menu> {
        self.sidebar_menu(self.mailbox)
            .filter(|menu| matches!(menu, Menu::Label(_) | Menu::EveryLabel(_)))
    }

    /// The palette's Edit label or Delete label, for the open label, as its menu's item.
    pub(super) fn run_open_label_action(&mut self, action: SideAction, cx: &mut Context<Self>) {
        let Some(menu) = self.open_label_menu() else {
            return;
        };
        match menu {
            Menu::Label(index) => {
                // As the menu holds it when it opens (`toggle_menu`).
                self.menu_labels = self.labels.get(index).cloned().into_iter().collect();
            }
            Menu::EveryLabel(index) => {
                self.menu_every_label = self.every_labels.get(index).cloned();
            }
            _ => {}
        }
        self.run_side_action(menu, action, cx);
    }
}

#[cfg(test)]
#[path = "keyboard_menus_tests.rs"]
mod tests;

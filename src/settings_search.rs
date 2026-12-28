//! Settings sidebar search. Only the query and language affect matching.
//! Recheck availability when drawing or choosing a result.
//!
//! The keyboard: ⌘F or Ctrl+F puts it in the field. There, ↓ goes to the first result, or
//! with no query to the first section; ↑ and ↓ move through the results, ↑ from the first
//! back to the field; Return goes to the result picked (the first while the field is the
//! place); Escape clears the query and gives the sections the keyboard again.
use super::*;

/// The results list's padding above its first result and below its last, kept as the list
/// scrolls with the arrows (`reveal_hit`).
const RESULTS_TOP: f32 = 5.;
const RESULTS_BOTTOM: f32 = 12.;

impl SettingsWindow {
    pub(super) fn search_field(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let focus = self.sidebar_search.read(cx).focus_handle(cx);
        let typed = !self.sidebar_search.read(cx).text().is_empty();
        // As the main window's: violet while you are in it, mint while a search is on and
        // you are elsewhere.
        crate::ui::search_frame(t, typed, focus.is_focused(window))
            .debug_selector(|| "settings-search".into())
            .flex_none()
            .mx(dp(12.))
            .mt(dp(3.))
            // With the lists' 5 under it: the 9 between them, and room for a ring.
            .mb(dp(4.))
            .text_color(t.text)
            .cursor(gpui::CursorStyle::IBeam)
            .relative()
            .child(icon("search", 16., t.text3))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(self.sidebar_search.clone()),
            )
            .when(typed, |d| {
                d.child(
                    crate::ui::search_end(t)
                        .id("settings-search-clear")
                        .stop(self.stops.get("settings-search-clear", cx), t)
                        .role(gpui::Role::Button)
                        .debug_selector(|| "settings-search-clear".into())
                        .labelled_tip(t.dark, t!("search-clear"), "Esc")
                        // Return or Space on it, or a click: the field again, empty.
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.clear_search(cx);
                            window.focus(&this.sidebar_search.read(cx).focus_handle(cx), cx);
                        })),
                )
            })
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
            })
    }

    /// Scrolls the results just enough to show result `ix` whole, keeping the list's own
    /// padding (`RESULTS_TOP`, `RESULTS_BOTTOM`) between it and the list's edge: the gap
    /// above the first result and below the last stays what it is before any scrolling,
    /// however the arrows came to them. GPUI's `scroll_to_item` would put it flush.
    fn reveal_hit(&self, ix: usize) {
        let scroll = &self.search_scroll;
        let Some(item) = scroll.bounds_for_item(ix) else {
            // Not laid out yet (a list just shown): it starts at the top anyway.
            scroll.scroll_to_item(ix);
            return;
        };
        let view = scroll.bounds();
        let (top, bottom) = (to_screen(RESULTS_TOP), to_screen(RESULTS_BOTTOM));
        let mut offset = scroll.offset();
        // `item` is where it lies unscrolled; on screen it is moved by `offset`.
        if item.top() + offset.y < view.top() + top {
            offset.y = view.top() + top - item.top();
        } else if item.bottom() + offset.y > view.bottom() - bottom {
            offset.y = view.bottom() - bottom - item.bottom();
        }
        offset.y = offset.y.min(px(0.));
        scroll.set_offset(offset);
    }

    pub(super) fn refresh_search(&mut self, cx: &mut Context<Self>) {
        self.search_hits = settings_metadata::search(&self.sidebar_search.read(cx).text());
        self.search_at = None;
        self.search_scroll.scroll_to_item(0);
    }

    /// ⌘F or Ctrl+F: the search field has the keyboard, its query selected to type over;
    /// in a window too narrow for both, the sections come back in place of the page. Not
    /// while a dialog is open or a key is being typed for a shortcut.
    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_open() || self.record.is_some() || self.over_color_rules(cx) {
            return;
        }
        crate::ui::set_keyboard_focus(true);
        if self.single {
            self.listing = true;
        }
        self.search_at = None;
        self.sidebar_search
            .update(cx, |input, cx| input.select_all_text(cx));
        window.focus(&self.sidebar_search.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    /// The sections have the keyboard again, on the section shown, once they are drawn in
    /// place of the results.
    pub(super) fn focus_sections(&mut self, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        self.pending_focus = Some(self.sidebar_focus.clone());
        cx.notify();
    }

    /// ↓ in the field with no query: the first section, shown and holding the sections'
    /// focus, as if ↑ had been pressed there until the top.
    fn enter_first_section(&mut self, cx: &mut Context<Self>) {
        let listing = self.listing;
        self.show(Tab::DRAWN[0], None, cx);
        self.listing = listing;
        self.focus_sections(cx);
    }

    /// A Return or Space repeating from being held down, on the control it just gave the
    /// focus (a chosen result's, or the one a colour rule's menu, question or form was opened
    /// from): kept from that control. GPUI presses a focused control when
    /// the key comes up after a key-down on it, and the repeats would be that key-down.
    /// A fresh key press ends the guard.
    pub(super) fn held_on_target(&mut self, event: &gpui::KeyDownEvent, window: &mut Window) {
        let Some(target) = &self.held_target else {
            return;
        };
        let stroke = &event.keystroke;
        let activation =
            matches!(stroke.key.as_str(), "enter" | "space") && !stroke.modifiers.modified();
        if event.is_held && activation && target.is_focused(window) {
            window.prevent_default();
        } else if !event.is_held {
            self.held_target = None;
        }
    }

    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) -> bool {
        if self.sidebar_search.read(cx).text().is_empty() {
            return false;
        }
        self.sidebar_search
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.search_hits.clear();
        self.search_at = None;
        cx.notify();
        true
    }

    // Account and platform availability can change while the query stays put.
    pub(super) fn available_hits(&self, cx: &App) -> Vec<&'static SettingMeta> {
        let owner = self.owner.read(cx);
        self.search_hits
            .iter()
            .copied()
            .filter(|s| s.is_available(owner))
            .collect()
    }

    pub(super) fn search_event(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        if matches!(event, InputEvent::Changed) {
            self.refresh_search(cx);
            cx.notify();
            return;
        }
        if self.sidebar_search.read(cx).text().trim().is_empty() {
            if matches!(event, InputEvent::Down) {
                self.enter_first_section(cx);
            }
            return;
        }
        let hits = self.available_hits(cx);
        let count = hits.len();
        if count == 0 {
            return;
        }
        let at = self.search_at.map(|at| at.min(count - 1));
        match event {
            InputEvent::Down => {
                let next = at.map_or(0, |at| (at + 1).min(count - 1));
                self.search_at = Some(next);
                self.reveal_hit(next);
            }
            // From the first result, back to the field.
            InputEvent::Up => {
                self.search_at = at.and_then(|at| at.checked_sub(1));
                self.reveal_hit(self.search_at.unwrap_or(0));
            }
            InputEvent::Enter => self.choose_result(hits[at.unwrap_or(0)], true, cx),
            _ => return,
        }
        cx.notify();
    }

    /// The page with `setting`, its control focused and scrolled into view. `by_key` when
    /// Return chose it: the key, still down, is kept from pressing that control.
    pub(super) fn choose_result(
        &mut self,
        setting: &SettingMeta,
        by_key: bool,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_open() || self.record.is_some() || !setting.is_available(self.owner.read(cx))
        {
            return;
        }
        if setting.tab == Tab::Accounts {
            self.editing_account = None;
        }
        if setting.tab == Tab::Shortcuts {
            self.sc_search
                .update(cx, |input, cx| input.set(String::new(), 0, cx));
        }
        self.show(setting.tab, None, cx);
        // A control in a fold on Diagnostics: the fold opened, to show it.
        self.reveal_in_diagnostics(setting.id);
        // Use the same scroll and focus ring as keyboard navigation. Never click the control.
        crate::ui::set_keyboard_focus(true);
        let target = self.stops.handle(setting.target(self.owner.read(cx)), cx);
        self.held_target = by_key.then(|| target.clone());
        self.pending_focus = Some(target);
        self.stops.reveal();
    }

    pub(super) fn search_results(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let hits = self.available_hits(cx);
        let count = hits.len();
        // The keyboard stays in the search field while ↑ and ↓ light a result: the lit one
        // claims the field's focus for a screen reader (the combobox pattern).
        let field = self.sidebar_search.read(cx).focus_handle(cx);
        let speaking = speaking();
        let selected_index = self
            .search_at
            .map(|at| at.min(hits.len().saturating_sub(1)));
        div()
            .id("settings-results")
            .debug_selector(|| "settings-results".into())
            .role(gpui::Role::ListBox)
            .aria_label(t!("settings-search"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .overflow_y_scroll()
            .track_scroll(&self.search_scroll)
            .px(dp(12.))
            // Room above the first result for its focus ring (2 outside the row), which
            // the scrolling list would otherwise cut off; kept while scrolling (`reveal_hit`).
            .pt(dp(RESULTS_TOP))
            .pb(dp(RESULTS_BOTTOM))
            .gap(dp(2.))
            .when(hits.is_empty(), |d| {
                d.child(
                    div()
                        .id("settings-search-empty")
                        // Nothing found, said as the query changes.
                        .role(gpui::Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(t!("settings-search-empty"))
                        .debug_selector(|| "settings-search-empty".into())
                        .p(dp(10.))
                        .text_color(t.text3)
                        .child(t!("settings-search-empty")),
                )
            })
            .children(hits.into_iter().enumerate().map(|(i, setting)| {
                let selected = selected_index == Some(i);
                div()
                    .id(("settings-result", i))
                    // Its section and its name, as drawn; picked by ↑ and ↓ as selected.
                    .role(gpui::Role::ListBoxOption)
                    .when(speaking, |d| {
                        d.aria_label(crate::a11y::spoken_join([
                            setting.tab.label(),
                            setting.label(),
                        ]))
                    })
                    .aria_selected(selected)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    // ↑ and ↓ move it while the field keeps the keyboard: a screen reader
                    // hears the one picked as focused.
                    .when(selected, |d| d.aria_active_descendant_of(&field))
                    .debug_selector(|| format!("settings-result-{}", setting.id))
                    .flex()
                    .flex_none()
                    .items_start()
                    .gap(dp(10.))
                    .px(dp(10.))
                    .py(dp(8.))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(t.selected))
                    .when(!selected, |d| d.hover(|s| s.bg(t.hover)))
                    .press(t)
                    .child(div().flex_none().pt(dp(1.)).child(icon(
                        setting.tab.icon(),
                        16.,
                        if selected { t.violet } else { t.text2 },
                    )))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .flex()
                            .flex_col()
                            .gap(dp(2.))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text)
                                    .child(setting.tab.label()),
                            )
                            .child(meta(setting.label(), t.text2)),
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.choose_result(setting, false, cx)),
                    )
            }))
    }
}

#[cfg(test)]
mod a11y_tests {
    //! Settings search for a screen reader: the result lit by ↑ and ↓ is what it hears as
    //! focused, while the keyboard stays in the field.
    use super::*;
    use crate::app::a11y_tests::{A11yTree, redraw};

    #[test]
    fn the_lit_result_is_announced_as_focused_while_the_field_keeps_the_keyboard() {
        let mut app = gpui::TestAppContext::single();
        let (_one, settings, mut scx) =
            super::super::settings_ai::a11y_tests::open_on(&mut app, Tab::General);
        scx.simulate_keystrokes("secondary-f");
        scx.simulate_input("appearance");
        scx.simulate_keystrokes("down");
        scx.run_until_parked();
        redraw(&mut scx);
        assert_eq!(
            settings.read_with(&scx, |s, _| s.search_at).unwrap(),
            Some(0)
        );
        let tree = A11yTree::of(&mut scx);
        let focused = tree
            .focused()
            .unwrap_or_else(|| panic!("nothing focused:\n{}", tree.dump()));
        assert_eq!(focused.role(), "ListBoxOption", "{}", tree.dump());
        assert_eq!(focused.selected(), Some(true));
        assert_eq!(
            (focused.position_in_set(), focused.size_of_set().is_some()),
            (Some(1), true)
        );
        assert!(focused.label().is_some_and(|l| !l.is_empty()));
    }
}

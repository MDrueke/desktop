//! The shortcuts window (?, Help › Keyboard Shortcuts): every key, in tabs. A window of its
//! own, as Settings is: it stays open beside the mail until it is closed.

use crate::keyboard::{Piece, SHORTCUT_TABS, pieces};

use super::*;

/// The window's width, and the height of one row of the table.
const CARD_W: f32 = 760.;
const ROW_H: f32 = 42.;
const TABLE_HEAD: f32 = 34.;
/// The tab bar's segments: their height, the space around and between them, and the
/// padding beside each label.
const TAB_H: f32 = 28.;
const TAB_INSET: f32 = 3.;
const TAB_GAP: f32 = 2.;
const TAB_PAD: f32 = 14.;
/// The padding at the top, below the traffic lights, and at the sides and bottom.
const PAD_TOP: f32 = 52.;
const PAD: f32 = 28.;
/// The window without its table: padding, title and hint, tab bar, and the gaps between.
const CARD_CHROME: f32 = PAD_TOP + PAD + 39. + 6. + 22. + 20. + (TAB_H + 2. * TAB_INSET + 2.) + 20.;
/// How long a switch of tab moves the highlight and the table's height.
const SWITCH: Duration = crate::ui::PILL_SLIDE;

/// The most rows a tab has: the window is as tall as the tallest and does not scroll.
const MOST_ROWS: usize = 10;

/// A tab: its name, and for each row its keys and what they do.
struct SheetTab {
    name: SharedString,
    rows: Vec<(Vec<Piece>, SharedString)>,
}

/// The tabs as they are now: Nimbra's own (`SHORTCUT_TABS`), then the quick actions that
/// have a key, when there are any.
fn sheet_tabs() -> Vec<SheetTab> {
    let mut tabs: Vec<SheetTab> = SHORTCUT_TABS
        .iter()
        .map(|(name, rows)| SheetTab {
            name: crate::i18n::lookup(name, None),
            rows: rows
                .iter()
                .map(|(caps, action)| (pieces(caps), crate::i18n::lookup(action, None)))
                .collect(),
        })
        .collect();
    let mut rows: Vec<(Vec<Piece>, SharedString)> = crate::quick_actions::current()
        .into_iter()
        .filter_map(|action| {
            let key = crate::quick_actions::key_of(&action)?;
            let key = Piece::Key(crate::shortcuts::glyph(&key));
            Some((vec![key], action.name.into()))
        })
        .collect();
    if rows.len() > MOST_ROWS {
        let more = rows.split_off(MOST_ROWS - 1).len();
        let words = Piece::Word(format!("+{more}"));
        rows.push((vec![words], t!("quick-sheet-more")));
    }
    if !rows.is_empty() {
        tabs.push(SheetTab {
            name: t!("settings-quick-actions"),
            rows,
        });
    }
    tabs
}

/// A tab's table height: its head and rows, and the border.
fn table_height(tab: &SheetTab) -> f32 {
    TABLE_HEAD + tab.rows.len() as f32 * ROW_H + 2.
}

/// The tab a number key shows: 1 is the first.
fn tab_number(key: &str) -> Option<usize> {
    let n: usize = key.parse().ok().filter(|_| key.len() == 1)?;
    n.checked_sub(1)
}

pub(super) struct ShortcutsSheet {
    owner: gpui::WeakEntity<Nimbra>,
    tab: usize,
    /// The tab shown before the last switch, when that was, and how many switches so far
    /// (each switch animates once, from where the last one ended).
    from_tab: usize,
    switched: Option<std::time::Instant>,
    switches: usize,
    dark: bool,
    focus: gpui::FocusHandle,
}

impl ShortcutsSheet {
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.remove_window();
        self.owner
            .update(cx, |owner, _| owner.shortcuts_window = None)
            .ok();
    }

    fn show_tab(&mut self, tab: usize, cx: &mut Context<Self>) {
        if tab < sheet_tabs().len() && tab != self.tab {
            self.from_tab = self.tab;
            self.tab = tab;
            self.switched = Some(std::time::Instant::now());
            self.switches += 1;
            cx.notify();
        }
    }

    fn key(&mut self, event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let typed = event.keystroke.key_char.as_deref();
        // The key that opened it closes it too, as changed in Settings.
        let pressed = event.keystroke.unparse(crate::shortcuts::OS);
        if crate::shortcuts::keys("shortcuts").contains(&pressed) {
            return self.close(window, cx);
        }
        match (key, typed) {
            ("escape", _) | (_, Some("?")) => self.close(window, cx),
            ("left", _) => self.show_tab(self.tab.saturating_sub(1), cx),
            ("right", _) => self.show_tab(self.tab + 1, cx),
            // 1 to the number of tabs: show_tab ignores a number past the last.
            (key, _) if let Some(n) = tab_number(key) => self.show_tab(n, cx),
            _ => {}
        }
    }

    /// Whether a switch of tab is still moving (and the Mac allows motion).
    fn switching(&self) -> bool {
        self.switches > 0
            && self.switched.is_some_and(|at| at.elapsed() < SWITCH)
            && !crate::system::reduces_motion()
    }

    /// The tabs: a segmented control like the list's All / Unread, its highlight sliding from
    /// the old tab to the new one.
    fn tabs(&self, t: &Theme, tabs: &[SheetTab], cx: &mut Context<Self>) -> Stateful<Div> {
        let widths: Vec<f32> = tabs
            .iter()
            .map(|tab| {
                (text_width(&tab.name, 13., crate::theme::SANS, cx) + 2. * TAB_PAD + 2.).ceil()
            })
            .collect();
        let spot = |tab: usize| {
            let x: f32 = widths[..tab].iter().map(|w| w + TAB_GAP).sum();
            (x, widths[tab])
        };
        let pill = div()
            .absolute()
            .top(dp(TAB_INSET))
            .h(dp(TAB_H))
            .rounded(dp(7.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.25 } else { 0.08 }),
                1.,
                3.,
                0.,
            )]);
        let pill = crate::ui::sliding_pill(
            pill,
            ("shortcut-tab-pill", self.switches),
            TAB_INSET,
            spot(self.from_tab),
            spot(self.tab),
            self.switched,
        );
        div()
            .id("shortcut-tabs")
            .role(gpui::Role::TabList)
            .aria_label(t!("shortcuts-sheet-title"))
            .relative()
            .flex()
            .flex_none()
            .gap(dp(TAB_GAP))
            .p(dp(TAB_INSET))
            .rounded(dp(10.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .child(pill)
            .children(tabs.iter().enumerate().map(|(i, tab)| {
                div()
                    .id(("shortcut-tab", i))
                    // The tab shown is said as focused: the window has the keyboard, and
                    // ← and → move between them.
                    .role(gpui::Role::Tab)
                    .aria_label(tab.name.clone())
                    .aria_selected(i == self.tab)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(tabs.len())
                    .when(i == self.tab, |d| d.aria_active_descendant())
                    .w(dp(widths[i]))
                    .h(dp(TAB_H))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if i == self.tab { t.text } else { t.text3 })
                    .child(tab.name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| this.show_tab(i, cx)))
            }))
    }

    /// The table of one tab: keys on the left, what they do on the right.
    /// As tall as its rows, growing or shrinking to the next tab's over the switch.
    fn table(&self, t: &Theme, tabs: &[SheetTab]) -> gpui::AnyElement {
        let shown = &tabs[self.tab];
        let rows = &shown.rows;
        let (to_h, from_h) = (table_height(shown), table_height(&tabs[self.from_tab]));
        let cell_head = |label: SharedString| {
            div()
                .flex_1()
                .child(mono(label, t.text3).text_size(dp(10.5)))
        };
        let table = div()
            .id("shortcut-table")
            .role(gpui::Role::List)
            .aria_label(shown.name.clone())
            .flex()
            .flex_col()
            .flex_none()
            .rounded(dp(12.))
            .border_1()
            .border_color(t.border)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(dp(TABLE_HEAD))
                    .px(dp(14.))
                    .bg(t.hover)
                    // GPUI clips to a rectangle, not the table's rounded corners: the band
                    // rounds its own, inside the border (12 less its 1).
                    .rounded_t(dp(11.))
                    .child(cell_head(t!("shortcuts-sheet-key")))
                    .child(cell_head(t!("shortcuts-sheet-action"))),
            )
            .children(rows.iter().enumerate().map(|(i, (keys, action))| {
                div()
                    .id(("shortcut-row", i))
                    // What it does, and its keys as words ("G then I", "⌘K").
                    .role(gpui::Role::ListItem)
                    .aria_label(action.clone())
                    .aria_keyshortcuts(spoken_keys(keys))
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(rows.len())
                    .flex()
                    .items_center()
                    .h(dp(ROW_H))
                    .px(dp(14.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(div().flex_1().flex().items_center().gap(dp(6.)).children(
                        keys.iter().map(|piece| match piece {
                            Piece::Key(key) => kbd(t, key),
                            Piece::Word(word) => meta(word.clone(), t.text3),
                        }),
                    ))
                    .child(div().flex_1().text_color(t.text2).child(action.clone()))
            }));
        if self.switching() {
            table
                .with_animation(
                    ("shortcut-table", self.switches),
                    Animation::new(SWITCH).with_easing(ease_out_quint()),
                    move |d, delta| d.h(dp(from_h + (to_h - from_h) * delta)),
                )
                .into_any_element()
        } else {
            table.h(dp(to_h)).into_any_element()
        }
    }
}

/// A row's keys as a screen reader is told them: each key as it is written here (⌘ as
/// Ctrl off the Mac), the words between them as they are.
fn spoken_keys(keys: &[Piece]) -> String {
    keys.iter()
        .map(|piece| match piece {
            Piece::Key(key) => crate::shortcuts::shown(key),
            Piece::Word(word) => word.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Render for ShortcutsSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        let t = Theme::of(self.dark);
        // A quick action deleted meanwhile may take the last tab with it.
        let tabs = sheet_tabs();
        self.tab = self.tab.min(tabs.len() - 1);
        self.from_tab = self.from_tab.min(tabs.len() - 1);
        // The hint under the title, in one piece: "Press ? to open this again".
        let hint: SharedString = {
            let key = crate::shortcuts::label("shortcuts");
            if key.is_empty() {
                t!("shortcuts-sheet-open-from-help")
            } else {
                format!(
                    "{} {} {}",
                    t!("shortcuts-sheet-press-before"),
                    crate::shortcuts::shown(&key),
                    t!("shortcuts-sheet-press-after")
                )
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .into()
            }
        };
        let root = div()
            .id("shortcuts-sheet")
            .role(gpui::Role::Dialog)
            .aria_label(t!("shortcuts-sheet-title"))
            .aria_description(hint)
            // Its last pixels at a fractional scale (`ui::backdrop`).
            .children(crate::ui::backdrop(t.raised))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                this.key(event, window, cx)
            }))
            .size_full()
            .flex()
            .flex_col()
            .gap(dp(20.))
            .pt(dp(PAD_TOP))
            .px(dp(PAD))
            .pb(dp(PAD))
            .bg(t.raised)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(6.))
                    .child(
                        title_text(&t!("shortcuts-sheet-title"), 22., t.text)
                            .id("shortcuts-title")
                            .role(gpui::Role::Heading)
                            .aria_level(1)
                            .aria_label(t!("shortcuts-sheet-title")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .text_size(dp(13.))
                            .text_color(t.text3)
                            .map(|d| {
                                let key = crate::shortcuts::label("shortcuts");
                                if key.is_empty() {
                                    d.child(t!("shortcuts-sheet-open-from-help"))
                                } else {
                                    d.child(t!("shortcuts-sheet-press-before"))
                                        .child(kbd(&t, &key))
                                        .child(t!("shortcuts-sheet-press-after"))
                                }
                            }),
                    ),
            )
            // In a row of its own, so the tab bar is only as wide as its tabs.
            .child(div().flex().child(self.tabs(&t, &tabs, cx)))
            .child(self.table(&t, &tabs))
            // Its own frame where the desktop draws none (`csd`).
            .children(crate::csd::frame(window, &t, true, |window, cx| {
                window.dispatch_action(Box::new(crate::HideWindow), cx)
            }));
        crate::csd::window(window, &t, root)
    }
}

impl Nimbra {
    /// ? and Help › Keyboard Shortcuts: the shortcuts window, brought forward if it is open.
    pub(super) fn open_shortcuts(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = &self.shortcuts_window
            && handle
                .update(cx, |_, window, _| window.activate_window())
                .is_ok()
        {
            return;
        }
        let owner = cx.weak_entity();
        let dark = self.dark;
        let tallest = sheet_tabs().iter().map(table_height).fold(0., f32::max);
        // Opened once this update is over, as Settings is.
        cx.defer(move |cx| {
            let size = gpui::size(to_screen(CARD_W), to_screen(CARD_CHROME + tallest));
            // Over the main window, on its display.
            let (display_id, bounds) = crate::popup::over_main_window(size, cx);
            let me = owner.clone();
            let opened = cx.open_window_sync(
                gpui::WindowOptions {
                    is_resizable: false,
                    ..crate::ui::app_window(
                        t!("shortcuts-sheet-window"),
                        gpui::WindowBounds::Windowed(bounds),
                        display_id,
                        16.,
                    )
                },
                |window, cx| {
                    cx.new(|cx| {
                        let focus = cx.focus_handle();
                        window.focus(&focus, cx);
                        // NIMBRA_SHORTCUTS_TAB=<n> switches to tab n a second after opening
                        // (screenshots of the switch).
                        if let Some(tab) = std::env::var("NIMBRA_SHORTCUTS_TAB")
                            .ok()
                            .and_then(|v| v.parse::<usize>().ok())
                        {
                            cx.spawn(async move |this, cx| {
                                cx.background_executor().timer(Duration::from_secs(1)).await;
                                this.update(cx, |this: &mut ShortcutsSheet, cx| {
                                    this.show_tab(tab, cx)
                                })
                                .ok();
                            })
                            .detach();
                        }
                        ShortcutsSheet {
                            owner,
                            tab: 0,
                            from_tab: 0,
                            switched: None,
                            switches: 0,
                            dark,
                            focus,
                        }
                    })
                },
            );
            me.update(cx, |n, _| n.shortcuts_window = opened.ok()).ok();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_key_reaches_every_tab() {
        for tab in 0..SHORTCUT_TABS.len() {
            assert_eq!(tab_number(&(tab + 1).to_string()), Some(tab));
        }
        assert_eq!(tab_number("0"), None);
        assert_eq!(tab_number("12"), None);
        assert_eq!(tab_number("a"), None);
    }

    #[test]
    fn the_window_is_as_tall_as_ten_rows() {
        let tallest = sheet_tabs().iter().map(table_height).fold(0., f32::max);
        assert_eq!(tallest, TABLE_HEAD + 10. * ROW_H + 2.);
    }

    /// The sheet as a window of GPUI's test app, focused, with no app behind it.
    fn open_sheet(
        cx: &mut gpui::TestAppContext,
    ) -> (Entity<ShortcutsSheet>, &mut gpui::VisualTestContext) {
        cx.add_window_view(|window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            ShortcutsSheet {
                owner: gpui::WeakEntity::new_invalid(),
                tab: 0,
                from_tab: 0,
                switched: None,
                switches: 0,
                dark: false,
                focus,
            }
        })
    }

    #[test]
    fn number_and_arrow_keys_switch_the_tab() {
        let mut app = gpui::TestAppContext::single();
        let (sheet, cx) = open_sheet(&mut app);
        let tab = |cx: &mut gpui::VisualTestContext| sheet.read_with(cx, |sheet, _| sheet.tab);

        cx.simulate_keystrokes("2");
        assert_eq!(tab(cx), 1);
        cx.simulate_keystrokes("right");
        assert_eq!(tab(cx), 2);
        cx.simulate_keystrokes("left left left");
        assert_eq!(tab(cx), 0, "left stops at the first tab");
        cx.simulate_keystrokes(&SHORTCUT_TABS.len().to_string());
        assert_eq!(tab(cx), SHORTCUT_TABS.len() - 1);
        cx.simulate_keystrokes("right");
        assert_eq!(
            tab(cx),
            SHORTCUT_TABS.len() - 1,
            "right stops at the last tab"
        );
    }

    #[test]
    fn escape_closes_the_window() {
        let mut app = gpui::TestAppContext::single();
        let (_, cx) = open_sheet(&mut app);
        assert_eq!(cx.windows().len(), 1);
        cx.simulate_keystrokes("escape");
        assert!(cx.windows().is_empty());
    }

    #[test]
    fn quick_actions_with_a_key_have_a_tab_and_the_tabs_fit() {
        let app = gpui::TestAppContext::single();
        let _one = crate::app::app_tests::one_app();
        assert_eq!(sheet_tabs().len(), SHORTCUT_TABS.len());
        let action = |n: usize, key: Option<String>| crate::quick_actions::QuickAction {
            id: format!("quick-{n}"),
            name: format!("Action {n}"),
            key,
            read: Some(true),
            ..Default::default()
        };
        crate::quick_actions::set_current(vec![action(1, None), action(2, Some("q".into()))]);
        let tabs = sheet_tabs();
        assert_eq!(tabs.len(), SHORTCUT_TABS.len() + 1);
        let last = tabs.last().unwrap();
        assert_eq!(last.rows.len(), 1);
        assert_eq!(last.rows[0].1.as_ref(), "Action 2");
        // Never more rows than the window has room for.
        let many = |n: usize| action(n, Some(format!("q {}", (b'a' + n as u8) as char)));
        crate::quick_actions::set_current((0..14).map(many).collect());
        let tabs = sheet_tabs();
        let rows = &tabs.last().unwrap().rows;
        assert_eq!(rows.len(), MOST_ROWS);
        assert_eq!(rows[MOST_ROWS - 1].0, [Piece::Word("+5".into())]);
        // Side by side within the window, in English and German.
        for language in [
            crate::i18n::Language::English,
            crate::i18n::Language::German,
        ] {
            let names = SHORTCUT_TABS
                .iter()
                .map(|(name, _)| *name)
                .chain(["settings-quick-actions"]);
            let wide: f32 = app.update(|cx| {
                names
                    .map(|name| {
                        let words = crate::i18n::lookup_in(language, name).unwrap();
                        text_width(&words, 13., crate::theme::SANS, cx) + 2. * TAB_PAD + 4.
                    })
                    .sum()
            });
            assert!(wide <= CARD_W - 2. * PAD, "{}: {wide}", language.id());
        }
    }
}

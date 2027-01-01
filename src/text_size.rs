//! The mail text size: the Aa button over each message opens a small window with a slider
//! (a small A, the sizes, a big A), a window of its own like the toolbar menus so it lies
//! over the email's web view. ⌘+, ⌘- and ⌘0 change the same size, and Settings ›
//! Appearance shows the same slider. Only the emails' text changes, and the message being
//! written (`Nimbra::sync_editor` zooms its page): the list, the headers and the rest of
//! the window keep their size (⌥⌘+ and ⌥⌘- zoom everything).

use super::*;
use crate::settings::TextSize;

/// The card: its width, and its height (border, padding, the slider row, the gap, the
/// footer).
const WIDTH: f32 = 268.;
const HEIGHT: f32 = 2. + 2. * 12. + ROW + 10. + ROW;
const ROW: f32 = 22.;
/// The slider's thumb, and how far its centre stays from the track's ends.
const THUMB: f32 = 16.;
const INSET: f32 = 7.;

/// What the size is called, in the popover and in Settings.
pub(super) fn size_name(size: TextSize) -> SharedString {
    match size {
        TextSize::Small => t!("settings-text-size-small"),
        TextSize::Default => t!("settings-text-size-default"),
        TextSize::Medium => t!("settings-text-size-medium"),
        TextSize::Large => t!("settings-text-size-large"),
        TextSize::ExtraLarge => t!("settings-text-size-extra-large"),
        TextSize::Huge => t!("settings-text-size-huge"),
        TextSize::Largest => t!("settings-text-size-largest"),
    }
}

/// Where each message's Aa button is drawn, by window and message: left, bottom and right,
/// in the window's points.
pub(super) type Anchors =
    std::rc::Rc<std::cell::RefCell<HashMap<(gpui::WindowId, usize), (f32, f32, f32)>>>;

/// An invisible layer over a message's Aa button that records where it is drawn.
pub(super) fn anchor(anchors: &Anchors, message: usize) -> impl IntoElement {
    let anchors = anchors.clone();
    gpui::canvas(
        move |bounds, window, _| {
            anchors.borrow_mut().insert(
                (window.window_handle().window_id(), message),
                (
                    from_screen(bounds.left()),
                    from_screen(bounds.bottom()),
                    from_screen(bounds.right()),
                ),
            );
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// What a slider needs to keep between frames: where its track was drawn, and whether the
/// pointer is dragging its thumb.
#[derive(Clone, Default)]
pub(super) struct SliderState {
    track: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    dragging: std::rc::Rc<std::cell::Cell<bool>>,
}

impl SliderState {
    /// The size under `x` (window pixels), from where the track was drawn.
    fn size_at(&self, x: gpui::Pixels) -> Option<TextSize> {
        let track = self.track.get()?;
        let width = f32::from(track.size.width);
        if width <= 0. {
            return None;
        }
        let along = (f32::from(x - track.left()) / width).clamp(0., 1.);
        let last = TextSize::ALL.len() - 1;
        Some(TextSize::ALL[(along * last as f32).round() as usize])
    }
}

/// The small A, the slider over every size and the big A. A click on either A is a step;
/// a click or a drag on the track picks the size under the pointer.
pub(super) fn slider<V: 'static>(
    t: &Theme,
    id: &'static str,
    size: TextSize,
    state: &SliderState,
    cx: &mut Context<V>,
    pick: impl Fn(&mut V, TextSize, &mut Context<V>) + Clone + 'static,
) -> Div {
    slider_in(t, id, size, state, false, cx, pick)
}

/// `slider`, its track said as focused when `keys` (the popover, whose arrows move it):
/// a screen reader then lands on the slider, not the popover around it.
fn slider_in<V: 'static>(
    t: &Theme,
    id: &'static str,
    size: TextSize,
    state: &SliderState,
    keys: bool,
    cx: &mut Context<V>,
    pick: impl Fn(&mut V, TextSize, &mut Context<V>) + Clone + 'static,
) -> Div {
    let at = size.index();
    let last = TextSize::ALL.len() - 1;
    let along = at as f32 / last as f32;
    let letter = |name: &'static str, size_pt: f32, by: isize, cx: &mut Context<V>| {
        let pick = pick.clone();
        div()
            .id((id, usize::from(by > 0)))
            .role(gpui::Role::Button)
            .aria_label(if by > 0 {
                t!("menu-view-bigger-text")
            } else {
                t!("menu-view-smaller-text")
            })
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(dp(ROW))
            .min_w(dp(16.))
            .text_size(dp(size_pt))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(t.text2)
            .cursor_pointer()
            .hover({
                let bright = t.text;
                move |s| s.text_color(bright)
            })
            .child(name)
            .on_click(cx.listener(move |this, _, _, cx| {
                pick(this, size.step(by), cx);
            }))
    };
    let track_state = state.clone();
    let (down, moving) = (state.clone(), state.clone());
    let (pick_down, pick_move) = (pick.clone(), pick.clone());
    let stop = state.dragging.clone();
    let stop_out = state.dragging.clone();
    let steps = (0..=last).map(|i| {
        let reached = i <= at;
        div()
            .absolute()
            .top(dp(7.5))
            .left(gpui::relative(i as f32 / last as f32))
            .ml(dp(-1.5))
            .size(dp(3.))
            .rounded_full()
            .bg(if reached {
                t.text.opacity(0.55)
            } else {
                t.text3.opacity(0.8)
            })
    });
    // For a screen reader, a slider over the sizes, by name, that its increment and
    // decrement actions step.
    let me = cx.entity().downgrade();
    let pick_step = pick.clone();
    let step = move |by: isize| {
        let (me, pick) = (me.clone(), pick_step.clone());
        move |_: Option<&gpui::accesskit::ActionData>, _: &mut Window, cx: &mut App| {
            me.update(cx, |this, cx| pick(this, size.step(by), cx)).ok();
        }
    };
    // Only the popover's track is the slider: Settings' row is one around it already
    // (`settings-text-size-keys`), and two would be said twice.
    let track = div()
        .id((id, 100usize))
        .when(keys, |d| {
            d.role(gpui::Role::Slider)
                .aria_label(t!("reading-text-size"))
                .aria_value(size_name(size))
                .aria_numeric_value(at as f64)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(last as f64)
                .aria_numeric_value_step(1.)
                .on_a11y_action(gpui::AccessibleAction::Increment, step(1))
                .on_a11y_action(gpui::AccessibleAction::Decrement, step(-1))
                .aria_active_descendant()
        })
        .flex_1()
        .h(dp(18.))
        .px(dp(INSET))
        .cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                cx.stop_propagation();
                down.dragging.set(true);
                if let Some(size) = down.size_at(event.position.x) {
                    pick_down(this, size, cx);
                }
            }),
        )
        .on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                if !moving.dragging.get() {
                    return;
                }
                if event.pressed_button != Some(gpui::MouseButton::Left) {
                    moving.dragging.set(false);
                    return;
                }
                if let Some(size) = moving.size_at(event.position.x) {
                    pick_move(this, size, cx);
                }
            }),
        )
        .on_mouse_up(gpui::MouseButton::Left, move |_, _, _| stop.set(false))
        .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, _| stop_out.set(false))
        .child(
            div()
                .relative()
                .size_full()
                // Where the track is, for the pointer: its ends are the first and last size.
                .child(
                    gpui::canvas(
                        move |bounds, _, _| track_state.track.set(Some(bounds)),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(
                    div()
                        .absolute()
                        .top(dp(7.))
                        .left(dp(-INSET))
                        .right(dp(-INSET))
                        .h(dp(4.))
                        .rounded(dp(2.))
                        .bg(t.border_strong),
                )
                // Filled up to the thumb's centre: the track's end before the first size,
                // then the part to the size picked.
                .child(
                    div()
                        .absolute()
                        .top(dp(7.))
                        .left(dp(-INSET))
                        .w(dp(INSET + 2.))
                        .h(dp(4.))
                        .rounded_l(dp(2.))
                        .bg(t.violet),
                )
                .child(
                    div()
                        .absolute()
                        .top(dp(7.))
                        .left_0()
                        .w(gpui::relative(along))
                        .h(dp(4.))
                        .bg(t.violet),
                )
                .children(steps)
                .child(
                    div()
                        .absolute()
                        .top(dp(1.))
                        .left(gpui::relative(along))
                        .ml(dp(-THUMB / 2.))
                        .size(dp(THUMB))
                        .rounded_full()
                        .bg(t.text)
                        .shadow(vec![shadow(gpui::hsla(0., 0., 0., 0.35), 1., 3., 0.)]),
                ),
        );
    div()
        .flex()
        .items_center()
        .gap(dp(12.))
        .h(dp(ROW))
        .child(letter("A", 12., -1, cx))
        .child(track)
        .child(letter("A", 19., 1, cx))
}

/// The Aa button's popover.
pub(super) struct TextSizePopup {
    owner: gpui::WeakEntity<Nimbra>,
    slider: SliderState,
    focus: gpui::FocusHandle,
    was_active: bool,
    opened: std::time::Instant,
    /// The size shown, kept from the owner: reading the owner while drawing would panic
    /// when it is the one updating (it opens this window from its own update).
    size: TextSize,
    _owner_changes: Option<gpui::Subscription>,
    _activation: gpui::Subscription,
}

impl TextSizePopup {
    /// Closes it, and tells the owner, so a click on the Aa button that closed it does not
    /// open it again straight away.
    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.owner
            .update(cx, |owner, _| {
                owner.text_size_window = None;
                owner.text_size_dismissed = Some(std::time::Instant::now());
            })
            .ok();
        window.remove_window();
    }

    fn size(&self, _cx: &App) -> TextSize {
        self.size
    }

    fn pick(&mut self, size: TextSize, cx: &mut Context<Self>) {
        self.owner
            .update(cx, |owner, cx| owner.set_text_size(size, cx))
            .ok();
        self.size = size;
        cx.notify();
    }

    fn key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let size = self.size(cx);
        match event.keystroke.key.as_str() {
            "escape" | "enter" => self.dismiss(window, cx),
            "left" | "down" => self.pick(size.step(-1), cx),
            "right" | "up" => self.pick(size.step(1), cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for TextSizePopup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        let t = Theme::of(crate::theme::shown_dark());
        let size = self.size(cx);
        let slider = slider_in(
            &t,
            "popover-size",
            size,
            &self.slider,
            true,
            cx,
            |this: &mut Self, size, cx| this.pick(size, cx),
        );
        let name = t!("settings-text-size-named", size = size_name(size));
        let label = div()
            .id("text-size-name")
            // Back to the default size, while it is another (the slider says the size).
            .when(size != TextSize::Default, |d| {
                d.role(gpui::Role::Button)
                    .aria_label(t!("settings-text-size-back-to-default"))
                    .aria_keyshortcuts(crate::shortcuts::shown("⌘0"))
            })
            .flex_1()
            .min_w(dp(0.))
            .text_size(dp(12.))
            .line_height(dp(16.))
            .text_color(t.text3)
            .child(name)
            .when(size != TextSize::Default, |d| {
                let bright = t.text2;
                d.cursor_pointer()
                    .hover(move |s| s.text_color(bright))
                    .tooltip(tip(t.dark, &t!("settings-text-size-back-to-default"), "⌘0"))
                    .on_click(cx.listener(|this, _, _, cx| this.pick(TextSize::Default, cx)))
            });
        div()
            .id("text-size")
            .role(gpui::Role::Dialog)
            .aria_label(t!("reading-text-size"))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .size_full()
            .p(dp(MENU_MARGIN))
            .font_family(crate::theme::SANS)
            .text_color(t.text)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(10.))
                    .size_full()
                    .py(dp(12.))
                    .px(dp(14.))
                    .rounded(dp(12.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(menus::popup_shadows(&t))
                    .child(slider)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(4.))
                            .h(dp(ROW))
                            .child(label)
                            .child(kbd(&t, "⌘−"))
                            .child(kbd(&t, "⌘+")),
                    ),
            )
    }
}

impl Nimbra {
    /// Shows emails' text at `size`, in every window, and keeps it.
    pub(super) fn set_text_size(&mut self, size: TextSize, cx: &mut Context<Self>) {
        if self.settings.reader_text == size {
            return;
        }
        self.settings.reader_text = size;
        self.save_settings(cx);
        cx.refresh_windows();
        cx.notify();
    }

    /// ⌘+ and ⌘-: the next text size up or down, stopping at either end, said in a toast
    /// unless the popover is open to show it.
    pub(super) fn step_text_size(&mut self, by: isize, cx: &mut Context<Self>) {
        let size = self.settings.reader_text.step(by);
        self.set_text_size(size, cx);
        if self.text_size_window.is_none() {
            self.notice = Some(t!("settings-text-size-named", size = size_name(size)));
        }
        cx.notify();
    }

    /// ⌘0: the default text size, said in a toast as ⌘+ and ⌘- say theirs.
    pub(super) fn default_text_size(&mut self, cx: &mut Context<Self>) {
        self.set_text_size(TextSize::Default, cx);
        self.step_text_size(0, cx);
    }

    /// Text size in message `message`'s ⋯ menu: opens the popover by its button, or closes it.
    pub(super) fn toggle_text_size(
        &mut self,
        message: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let just_dismissed = self
            .text_size_dismissed
            .take()
            .is_some_and(|at| at.elapsed() < Duration::from_millis(400));
        if let Some(handle) = self.text_size_window.take() {
            menus::remove_popup(handle, cx);
            return;
        }
        if just_dismissed {
            return;
        }
        let area = crate::csd::content_area(window);
        let (area_left, area_right) = (from_screen(area.left()), from_screen(area.right()));
        let anchored = self
            .text_size_anchors
            .borrow()
            .get(&(window.window_handle().window_id(), message))
            .copied();
        // Under the button, or over it with no room there (`menus::menu_room`), ending a
        // little past its right edge.
        let (left, top) = match anchored {
            Some((_, bottom, right)) => (
                right + 8. - WIDTH,
                menus::drop_top(bottom, 30., 6., HEIGHT, menus::menu_room(window, cx)),
            ),
            None => (area_right - WIDTH - 20., from_screen(area.top()) + 120.),
        };
        let left = left.min(area_right - WIDTH - 8.).max(area_left + 8.);
        let origin = window.bounds().origin;
        let bounds = gpui::Bounds::new(
            gpui::point(
                origin.x + to_screen(left - MENU_MARGIN),
                origin.y + to_screen(top - MENU_MARGIN),
            ),
            gpui::size(
                to_screen(WIDTH + 2. * MENU_MARGIN),
                to_screen(HEIGHT + 2. * MENU_MARGIN),
            ),
        );
        let owner = cx.weak_entity();
        let owner_entity = cx.entity();
        let size = self.settings.reader_text;
        let display_id = crate::popup::display_of(window, cx);
        let opened = crate::popup::open(cx, bounds, display_id, true, true, |window, cx| {
            cx.new(|cx| {
                crate::popup::close_on_outside_click(
                    window,
                    cx,
                    MENU_MARGIN,
                    TextSizePopup::dismiss,
                );
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                TextSizePopup {
                    owner,
                    slider: SliderState::default(),
                    focus,
                    was_active: false,
                    opened: std::time::Instant::now(),
                    // ⌘+ and ⌘- move the slider too.
                    size,
                    _owner_changes: Some(cx.observe(
                        &owner_entity,
                        |this: &mut TextSizePopup, owner, cx| {
                            this.size = owner.read(cx).settings.reader_text;
                            cx.notify()
                        },
                    )),
                    // Losing focus (switching apps with the keyboard, say) closes it.
                    _activation: cx.observe_window_activation(
                        window,
                        |this: &mut TextSizePopup, window, cx| {
                            if window.is_window_active() {
                                this.was_active = true;
                            } else if this.was_active
                                && this.opened.elapsed() > Duration::from_millis(500)
                            {
                                this.dismiss(window, cx);
                            }
                        },
                    ),
                }
            })
        });
        if let Ok(handle) = opened {
            self.text_size_window = Some(handle);
            self.text_size_for = Some(message);
        }
        cx.notify();
    }
}

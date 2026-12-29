//! The open conversation from the keyboard: Tab from the list moves the keys into the reading
//! pane (or a message's own window), Tab and Shift-Tab walk what can be pressed there in
//! reading order (a message's buttons, its links, invites, attachments, folded messages),
//! Return presses it (Space too, but on a link, where it pages as in a browser), and Esc,
//! or Tab past either end, gives the keys back to the list.
//!
//! Each control is a stop: a focus handle kept per control (`Scope`), so the focus stays on it
//! from one frame to the next. The order is where the stops were drawn, top to bottom and,
//! on one line, left to right, so it is the order they are read in whatever order the code
//! builds them. The ring round the focused stop is Settings' (`settings_keys`), shown only
//! once a key moved the focus (`ui::keyboard_focus`), and a stop the keyboard moves to is
//! scrolled into view.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Bounds, Div, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyBinding,
    ParentElement, Pixels, ScrollHandle, Stateful, StatefulInteractiveElement, Styled, Window,
    actions, canvas, px,
};

actions!(
    reader_keys,
    [
        /// Tab with the list (or a message's window) holding the keys: the open
        /// conversation's first stop in view.
        IntoReader,
        /// Shift-Tab there: its last stop in view.
        IntoReaderLast,
        /// Tab on a stop: the next one, or back to the list after the last.
        StopNext,
        /// Shift-Tab on a stop: the one before, or back to the list before the first.
        StopPrev,
        /// Return on a link: follows it, as a click does.
        PressLink,
    ]
);

/// What pressing a link does (Return on its stop, or a screen reader's press).
pub(crate) type Pressed = Rc<dyn Fn(&mut Window, &mut App)>;

/// The key context of every stop.
pub(crate) const STOP: &str = "ReaderStop";
/// And of a link's, which Return follows and Space leaves to page the message.
const LINK: &str = "ReaderStop ReaderLink";

/// The reader's keys. Before the shortcuts' table, so a key someone gave to something else
/// in Settings stays theirs outside the reader.
pub(crate) fn bindings() -> Vec<KeyBinding> {
    // The list has the keys: not the sidebar, a text field, an email that was clicked into
    // (Linux draws it in the app, `NimbraEmail`), or a stop already.
    let into = Some("Mail && !Sidebar && !TextInput && !NimbraEmail && !ReaderStop");
    let stop = Some("ReaderStop");
    let button = Some("ReaderStop && !ReaderLink");
    let link = Some("ReaderLink");
    vec![
        KeyBinding::new("tab", IntoReader, into),
        KeyBinding::new("shift-tab", IntoReaderLast, into),
        KeyBinding::new("tab", StopNext, stop),
        KeyBinding::new("shift-tab", StopPrev, stop),
        // GPUI presses the focused control on Return and Space itself: the window's own
        // Return (full view) and Space (page down) stay off while a stop has the keys.
        KeyBinding::new("enter", gpui::NoAction, button),
        KeyBinding::new("space", gpui::NoAction, button),
        KeyBinding::new("enter", PressLink, link),
    ]
}

/// The stops of one place's conversation (the reading pane, or a message's window).
#[derive(Clone, Default)]
pub(crate) struct Scope(Rc<Inner>);

#[derive(Default)]
struct Inner {
    /// One per control, made the first time it is drawn; dropped with the conversation.
    handles: RefCell<HashMap<ElementId, FocusHandle>>,
    /// The last conversation's, until the one after: a stop that had the keys as its
    /// conversation went is still known as one (`owns`), to give the keys back.
    retired: RefCell<Vec<FocusHandle>>,
    /// The conversation they belong to.
    thread: RefCell<String>,
    /// Where each stop was drawn in the last drawing of the conversation.
    placed: RefCell<Vec<(FocusHandle, Bounds<Pixels>)>>,
    /// Those that do not scroll with the rest (`Stop::fixed`): always in view.
    fixed: RefCell<Vec<FocusHandle>>,
    /// Where the conversation scrolls.
    scroll: RefCell<Option<ScrollHandle>>,
    /// The keyboard just moved to a stop: it is scrolled into view once.
    reveal: Cell<bool>,
    /// Where each link's own node goes (from the last drawing, in its paragraph).
    rects: RefCell<HashMap<ElementId, Bounds<Pixels>>>,
    /// How many times each id was asked for in this drawing: a second control of the same
    /// id (two messages' codes, say) is a stop of its own.
    drawn: RefCell<HashMap<ElementId, usize>>,
}

impl Scope {
    /// A drawing of `thread`, scrolled by `scroll`, starts: the stops say again where they
    /// are; another conversation's are dropped.
    pub(crate) fn begin(&self, thread: &str, scroll: &ScrollHandle) {
        let inner = &self.0;
        if *inner.thread.borrow() != thread {
            *inner.thread.borrow_mut() = thread.to_string();
            *inner.retired.borrow_mut() =
                inner.handles.borrow_mut().drain().map(|(_, h)| h).collect();
            inner.rects.borrow_mut().clear();
        }
        inner.placed.borrow_mut().clear();
        inner.fixed.borrow_mut().clear();
        inner.drawn.borrow_mut().clear();
        *inner.scroll.borrow_mut() = Some(scroll.clone());
    }

    /// Control `id`'s stop (its handle made once).
    pub(crate) fn stop(&self, id: impl Into<ElementId>, cx: &App) -> Stop {
        let id = id.into();
        let again = {
            let mut drawn = self.0.drawn.borrow_mut();
            let count = drawn.entry(id.clone()).or_insert(0);
            *count += 1;
            *count - 1
        };
        let id = match again {
            0 => id,
            n => ElementId::NamedChild(std::sync::Arc::new(id), n.to_string().into()),
        };
        let focus = self
            .0
            .handles
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| cx.focus_handle())
            .clone();
        Stop {
            focus,
            scope: self.clone(),
        }
    }

    /// A text field in the conversation, which has a focus of its own (`focus`), in the
    /// stops' order: laid over the field, it says where it is. The field's own Tab goes on
    /// from it (`StopNext`, `StopPrev`).
    pub(crate) fn field(&self, focus: FocusHandle) -> impl IntoElement + use<> {
        let scope = self.clone();
        canvas(
            move |bounds, window, _| scope.placed(&focus, bounds, window),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Whether the stop of control `id` has the keys.
    pub(crate) fn is_on(&self, id: &'static str, window: &Window) -> bool {
        let handles = self.0.handles.borrow();
        handles
            .get(&ElementId::from(id))
            .is_some_and(|h| h.is_focused(window))
    }

    /// Whether `focus` is one of these stops.
    pub(crate) fn owns(&self, focus: &FocusHandle) -> bool {
        self.0.handles.borrow().values().any(|h| h == focus)
            || self.0.retired.borrow().contains(focus)
    }

    /// Whether one of these stops has the keys.
    pub(crate) fn has_focus(&self, window: &Window) -> bool {
        self.0
            .handles
            .borrow()
            .values()
            .any(|h| h.is_focused(window))
    }

    /// The stops in reading order.
    fn order(&self) -> Vec<(FocusHandle, Bounds<Pixels>)> {
        let mut placed = self.0.placed.borrow().clone();
        // A stop drawn twice counts once, where it was first.
        let mut seen = Vec::<FocusHandle>::new();
        placed.retain(|(h, _)| {
            if seen.contains(h) {
                false
            } else {
                seen.push(h.clone());
                true
            }
        });
        let order = reading_order(&placed.iter().map(|(_, b)| *b).collect::<Vec<_>>());
        order.into_iter().map(|i| placed[i].clone()).collect()
    }

    /// Tab (or Shift-Tab, `!forward`) from outside: the first (last) stop in view, or the
    /// first (last) of all when none shows. False when there is none.
    pub(crate) fn enter(&self, forward: bool, window: &mut Window, cx: &mut App) -> bool {
        let order = self.order();
        let view = self.0.scroll.borrow().as_ref().map(|s| s.bounds());
        let in_view =
            |b: &Bounds<Pixels>| view.is_none_or(|v| b.bottom() > v.top() && b.top() < v.bottom());
        let fixed = self.0.fixed.borrow().clone();
        let shows = |h: &FocusHandle, b| fixed.contains(h) || in_view(b);
        let pick = if forward {
            order.iter().find(|(h, b)| shows(h, b)).or(order.first())
        } else {
            order
                .iter()
                .rev()
                .find(|(h, b)| shows(h, b))
                .or(order.last())
        };
        let Some((focus, _)) = pick else {
            return false;
        };
        self.focus(focus, window, cx);
        true
    }

    /// Tab (Shift-Tab) on a stop: the next (previous) one. False past either end, where
    /// the keys go back to where they came from.
    pub(crate) fn step(&self, forward: bool, window: &mut Window, cx: &mut App) -> bool {
        let order = self.order();
        let Some(at) = order.iter().position(|(h, _)| h.is_focused(window)) else {
            return false;
        };
        let next = if forward {
            order.get(at + 1)
        } else {
            at.checked_sub(1).and_then(|i| order.get(i))
        };
        match next {
            Some((focus, _)) => {
                self.focus(focus, window, cx);
                true
            }
            None => false,
        }
    }

    fn focus(&self, focus: &FocusHandle, window: &mut Window, cx: &mut App) {
        crate::ui::set_keyboard_focus(true);
        self.0.reveal.set(true);
        window.focus(focus, cx);
        window.refresh();
    }

    /// A stop was drawn at `bounds` (in its layer, or a link's in its paragraph's), and is
    /// brought into view if the keyboard just moved to it.
    fn placed(&self, focus: &FocusHandle, bounds: Bounds<Pixels>, window: &mut Window) {
        self.0.placed.borrow_mut().push((focus.clone(), bounds));
        if !self.0.reveal.get() || !focus.is_focused(window) {
            return;
        }
        self.0.reveal.set(false);
        if self.0.fixed.borrow().contains(focus) {
            return;
        }
        let Some(scroll) = self.0.scroll.borrow().clone() else {
            return;
        };
        let view = scroll.bounds();
        let margin = px(24.);
        let mut offset = scroll.offset();
        if bounds.top() < view.top() + margin {
            offset.y += view.top() + margin - bounds.top();
        } else if bounds.bottom() > view.bottom() - margin {
            // Never so far that its top goes out of view (a stop taller than the view).
            let down = (bounds.bottom() - (view.bottom() - margin))
                .min(bounds.top() - (view.top() + margin));
            offset.y -= down;
        } else {
            return;
        }
        offset.y = offset.y.min(px(0.));
        scroll.set_offset(offset);
        // A refresh during prepaint is ignored. Draw the new offset next frame.
        window.request_animation_frame();
    }
}

/// The order a reader reads boxes in: by line, top to bottom, and along a line, left to
/// right. Boxes are on one line when the next one's middle is within the line's first box.
pub(crate) fn reading_order(bounds: &[Bounds<Pixels>]) -> Vec<usize> {
    let mut by_top: Vec<usize> = (0..bounds.len()).collect();
    by_top.sort_by(|&a, &b| {
        bounds[a]
            .top()
            .partial_cmp(&bounds[b].top())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });
    let mut lines: Vec<Vec<usize>> = Vec::new();
    for i in by_top {
        let middle = bounds[i].center().y;
        match lines.last_mut() {
            Some(line) if middle >= bounds[line[0]].top() && middle <= bounds[line[0]].bottom() => {
                line.push(i)
            }
            _ => lines.push(vec![i]),
        }
    }
    lines
        .into_iter()
        .flat_map(|mut line| {
            line.sort_by(|&a, &b| {
                bounds[a]
                    .left()
                    .partial_cmp(&bounds[b].left())
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(a.cmp(&b))
            });
            line
        })
        .collect()
}

/// One control's stop.
pub(crate) struct Stop {
    pub(crate) focus: FocusHandle,
    scope: Scope,
}

impl Stop {
    /// One beside what scrolls (a bar over or under it): never scrolled into view.
    pub(crate) fn fixed(self) -> Self {
        self.scope.0.fixed.borrow_mut().push(self.focus.clone());
        self
    }
}

/// A control as a stop: it takes the keys, says where it is for the order, and has the
/// focus ring (`color`) round it (corners `radius`) once the keyboard moves to it.
pub(crate) trait AsStop: Sized {
    fn reader_stop(self, stop: Option<Stop>, radius: f32, color: gpui::Hsla) -> Self;
}

impl AsStop for Stateful<Div> {
    fn reader_stop(self, stop: Option<Stop>, radius: f32, color: gpui::Hsla) -> Self {
        let Some(Stop { focus, scope }) = stop else {
            return self;
        };
        let tracked = focus.clone();
        let painted = focus.clone();
        let layer = canvas(
            move |bounds, window, _| scope.placed(&focus, bounds, window),
            move |bounds, _, window, _| {
                if crate::ui::keyboard_focus() && painted.is_focused(window) {
                    crate::app::paint_ring(bounds, radius, 0., color, window);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        self.track_focus(&tracked)
            .key_context(STOP)
            .capture_any_mouse_down(keep_focus)
            .child(layer)
    }
}

/// A press with the pointer leaves the keys where they were: GPUI gives them to a focusable
/// element it presses, and then Return and Space would press that control again instead of
/// doing what they do in the window (full view, page down).
fn keep_focus(_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App) {
    let before = window.focused(cx);
    window.defer(cx, move |window, cx| match before {
        Some(focus) => window.focus(&focus, cx),
        None => window.blur(cx),
    });
}

/// A link in a paragraph, as a stop of its own: a node with no look laid where the link is
/// (from the last drawing), taking the keys, followed by Return through `open` (what a click
/// on it runs), and with the ring round the link's words once the keyboard is on it.
/// `range` is the link's in `layout`, the paragraph's text.
#[allow(clippy::too_many_arguments)]
pub(crate) fn link_stop(
    scope: &Scope,
    id: ElementId,
    label: gpui::SharedString,
    range: std::ops::Range<usize>,
    layout: gpui::TextLayout,
    open: Pressed,
    color: gpui::Hsla,
    cx: &App,
) -> impl IntoElement {
    let Stop { focus, scope } = scope.stop(id.clone(), cx);
    let at = scope.0.rects.borrow().get(&id).copied();
    let tracked = focus.clone();
    let painted = focus.clone();
    let rects_scope = scope.clone();
    let rect_id = id.clone();
    // Over the paragraph: works out where the link's words are, once they are laid out.
    let layer = canvas(
        move |block: Bounds<Pixels>, window, _| {
            let pieces = link_pieces(&layout, block, &range);
            if let Some(first) = pieces.first().copied() {
                let relative = Bounds::new(first.origin - block.origin, first.size);
                rects_scope.0.rects.borrow_mut().insert(rect_id, relative);
                rects_scope.placed(&focus, first, window);
            }
            pieces
        },
        move |_, pieces, window, _| {
            if crate::ui::keyboard_focus() && painted.is_focused(window) {
                for piece in pieces {
                    crate::app::paint_ring(piece, 4., 0., color, window);
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let at = at.unwrap_or_default();
    let press = open.clone();
    gpui::div()
        .child(layer)
        .child(
            gpui::div()
                .id(id)
                .role(gpui::Role::Link)
                .aria_label(label)
                .absolute()
                .left(at.origin.x)
                .top(at.origin.y)
                .w(at.size.width)
                .h(at.size.height)
                .track_focus(&tracked)
                .key_context(LINK)
                .capture_any_mouse_down(keep_focus)
                .on_action(move |_: &PressLink, window, cx| press(window, cx))
                .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
                    open(window, cx)
                }),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// Where a link's words are drawn: one box per line it runs over.
fn link_pieces(
    layout: &gpui::TextLayout,
    block: Bounds<Pixels>,
    range: &std::ops::Range<usize>,
) -> Vec<Bounds<Pixels>> {
    let height = layout.line_height();
    let (Some(start), Some(end)) = (
        layout.position_for_index(range.start),
        layout.position_for_index(range.end),
    ) else {
        return Vec::new();
    };
    let row = |top: Pixels, left: Pixels, right: Pixels| {
        Bounds::from_corners(gpui::point(left, top), gpui::point(right, top + height))
    };
    if end.y <= start.y {
        return vec![row(start.y, start.x, end.x.max(start.x + px(1.)))];
    }
    let mut pieces = vec![row(start.y, start.x, block.right())];
    let mut top = start.y + height;
    while top < end.y {
        pieces.push(row(top, block.left(), block.right()));
        top += height;
    }
    if end.x > block.left() {
        pieces.push(row(end.y, block.left(), end.x));
    }
    pieces
}

/// A link in an email shown in its own formatting (a web view), as a stop: a node with no
/// look and no room (so the web view keeps every click) at the link's place `at` (points,
/// from the email's top left), followed by Return through `open`. The page rings the link
/// itself (`ring`, told each frame whether the keyboard is on it), as nothing the app
/// draws shows over a web view. An email the app draws itself (Blitz's) has the app's own
/// ring round the link instead (`own_ring`, its colour), as a paragraph's link has
/// (`link_stop`). `label`: the link's words, for a screen reader, only where the page
/// itself isn't in the window's tree (then its own link is the one read).
#[allow(clippy::too_many_arguments)]
pub(crate) fn page_link_stop(
    scope: &Scope,
    id: ElementId,
    label: Option<gpui::SharedString>,
    at: Bounds<Pixels>,
    ring: Rc<dyn Fn(bool)>,
    own_ring: Option<gpui::Hsla>,
    open: Pressed,
    cx: &App,
) -> impl IntoElement {
    use gpui::prelude::FluentBuilder as _;
    let Stop { focus, scope } = scope.stop(id.clone(), cx);
    let (placed, painted, tracked) = (focus.clone(), focus.clone(), focus);
    let press = open.clone();
    let size = at.size;
    gpui::div()
        .id(id)
        .when_some(label, |d, label| d.role(gpui::Role::Link).aria_label(label))
        .absolute()
        .left(at.origin.x)
        .top(at.origin.y)
        .size_0()
        .track_focus(&tracked)
        .key_context(LINK)
        .on_action(move |_: &PressLink, window, cx| press(window, cx))
        .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
            open(window, cx)
        })
        .child(
            canvas(
                move |bounds: Bounds<Pixels>, window, _| {
                    scope.placed(&placed, Bounds::new(bounds.origin, size), window)
                },
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let on = crate::ui::keyboard_focus() && painted.is_focused(window);
                    match own_ring {
                        Some(color) if on => crate::app::paint_ring(
                            Bounds::new(bounds.origin, size),
                            4.,
                            0.,
                            color,
                            window,
                        ),
                        Some(_) => {}
                        None => ring(on),
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_0(),
        )
}

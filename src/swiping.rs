//! Two-finger swipes on the message list's rows, as on iOS: the row follows the fingers
//! with its buttons growing in beside it (`swipe.rs` has the sizes and decisions). The
//! buttons run what the list's keys run (E, H, Backspace, U, S), Undo included.
//!
//! The list's rows sit in a box that does not move (`rows`), which hears the trackpad
//! before the list scrolls. A gesture that starts over a row is held until its way is
//! clear (`swipe::Lock`): across, every one of its events is the row's (its small
//! movements up and down too, and its momentum), so the list neither scrolls nor pulls to
//! refresh; along, the list gets it, with what was held. The rows only say which one is
//! under the fingers: a row's own box moves as it slides, and the pointer leaves it. Only a
//! gesture's own fingers swipe: a mouse wheel and the momentum after a scroll never do.
//!
//! With Swipe with the mouse on (Settings › General), a press on a row is followed too
//! (`swipe::Press`): moved sideways, it slides the row as the fingers would, through the
//! same steps, and letting go of the button is lifting the fingers. Moved up or down it
//! does nothing, and its release is still a click unless it swiped.

use super::*;
use crate::swipe::{self, Phase, Release, Speed, Step, SwipeAction};
use std::time::Instant;

/// The row slid out of the list, and the gesture moving it.
#[derive(Default)]
pub(super) struct Swiping {
    lock: swipe::Lock,
    /// The row under the pointer for the event being handled (its index and `row_id`), as
    /// its box says before the list's does.
    hover: Option<(usize, usize)>,
    /// The row the fingers came down on, for this gesture.
    under: Option<(usize, usize)>,
    /// The row slid out: under the fingers, open on its buttons, or springing back.
    row: Option<Slid>,
    /// One springing shut as another is swiped.
    closing: Option<Slid>,
    /// One on its way out of the list after a full swipe, its action still to run.
    leaving: Option<Slid>,
    /// The mouse's last press on a row (with Swipe with the mouse on), and the row (its
    /// index and `row_id`); kept after the button comes up, so the click that follows
    /// knows whether it swiped.
    press: Option<(swipe::Press, (usize, usize))>,
}

impl Swiping {
    /// The mouse's last press on a row swiped it: its release is not a click.
    pub(super) fn swiped_by_mouse(&self) -> bool {
        self.press.is_some_and(|(press, _)| press.swiped())
    }

    /// The mouse's press was not for the row under it: moving on does not swipe that row.
    pub(super) fn forget_press(&mut self) {
        self.press = None;
    }
}

struct Slid {
    /// `row_id` of its thread.
    key: usize,
    /// Where the fingers have taken it, before the resistance.
    raw: f32,
    /// Where it is (positive: moved right, its left buttons out).
    offset: f32,
    /// The fingers are on it.
    tracking: bool,
    /// Past the full swipe's threshold, and since when (or when it came back under).
    past: bool,
    past_at: Option<Instant>,
    /// Springing from, to, since.
    settle: Option<(f32, f32, Instant)>,
    /// Leaving the list (a full swipe's Done or Trash): its action, and from, to, since.
    leaving: Option<(SwipeAction, f32, f32, Instant)>,
    speed: Speed,
    /// Where the fingers were (window coordinates), for the Snooze menu.
    at: gpui::Point<gpui::Pixels>,
}

impl Slid {
    fn new(key: usize, at: gpui::Point<gpui::Pixels>) -> Self {
        Slid {
            key,
            raw: 0.,
            offset: 0.,
            tracking: false,
            past: false,
            past_at: None,
            settle: None,
            leaving: None,
            speed: Speed::default(),
            at,
        }
    }

    /// Where it is drawn now.
    fn shown(&self) -> f32 {
        if let Some((_, from, to, since)) = self.leaving {
            return swipe::leaving(from, to, since.elapsed()).0;
        }
        match self.settle {
            Some((from, to, since)) => {
                swipe::settled(from, to, since.elapsed(), crate::system::reduces_motion())
            }
            None => self.offset,
        }
    }

    /// Still moving by itself: frames must keep coming.
    fn animating(&self) -> bool {
        self.leaving.is_some()
            || self
                .settle
                .is_some_and(|(_, _, since)| since.elapsed() < swipe::SETTLE)
            || self
                .past_at
                .is_some_and(|since| since.elapsed() < swipe::STRETCH)
    }

    /// 0 to 1 as the outermost button takes over the others (a full swipe), quickly and
    /// without a bounce; at once under Reduce Motion.
    fn stretch(&self) -> f32 {
        let p = match self.past_at {
            Some(since) if !crate::system::reduces_motion() => {
                let p = (since.elapsed().as_secs_f32() / swipe::STRETCH.as_secs_f32()).min(1.);
                1. - (1. - p).powi(3)
            }
            _ => 1.,
        };
        if self.past { p } else { 1. - p }
    }

    fn spring_to(&mut self, to: f32) {
        let from = self.shown();
        self.offset = to;
        self.raw = to;
        self.tracking = false;
        if self.past {
            self.past = false;
            self.past_at = Some(Instant::now());
        }
        self.settle = Some((from, to, Instant::now()));
    }

    /// Shut (or as good as), with nothing left to draw.
    fn at_rest_shut(&self) -> bool {
        self.leaving.is_none() && !self.tracking && self.offset == 0. && !self.animating()
    }
}

/// A button behind a swiped row: what it runs and how it looks.
struct Button {
    action: SwipeAction,
    icon: &'static str,
    label: SharedString,
    /// Its full name, in its tooltip.
    name: SharedString,
    shortcut: &'static str,
    color: Hsla,
}

/// The buttons for `mail`, swiped through `actions` (from the row out) in the mailbox
/// `base`. Only what does something there: Done where the thread can be done (`can_done`)
/// or moved back to the inbox, none in Scheduled (its messages are not threads), and in
/// Drafts only Discard and Star, the others being for mail received.
fn buttons_for(
    t: &Theme,
    actions: Vec<SwipeAction>,
    base: View,
    can_done: bool,
    mail: &Mail,
) -> Vec<Button> {
    if base == View::Scheduled {
        return vec![];
    }
    let back_to_inbox = matches!(
        base,
        View::Done | View::Spam | View::Trash | View::Snoozed | View::Reminders
    );
    let in_trash = base == View::Trash;
    let in_drafts = base == View::Drafts;
    actions
        .into_iter()
        .filter(|a| *a != SwipeAction::Done || can_done)
        .filter(|a| !in_drafts || matches!(a, SwipeAction::Trash | SwipeAction::Star))
        .map(|action| match action {
            SwipeAction::Done if back_to_inbox => Button {
                action,
                icon: "inbox",
                label: t!("actions-swipe-button-inbox"),
                name: t!("actions-swipe-button-inbox-tip"),
                shortcut: "mark-done",
                color: t.mint,
            },
            SwipeAction::Done | SwipeAction::None => Button {
                action,
                icon: "done",
                label: t!("actions-swipe-button-done"),
                name: t!("actions-swipe-button-done-tip"),
                shortcut: "mark-done",
                color: t.mint,
            },
            SwipeAction::Snooze => Button {
                action,
                icon: "clock",
                label: t!("actions-swipe-button-snooze"),
                name: t!("actions-swipe-button-snooze-tip"),
                shortcut: "snooze",
                color: t.amber,
            },
            SwipeAction::Trash if in_trash => Button {
                action,
                icon: "trash",
                label: t!("actions-swipe-button-delete"),
                name: t!("actions-swipe-button-delete-tip"),
                shortcut: "trash",
                color: t.rose,
            },
            SwipeAction::Trash if in_drafts => Button {
                action,
                icon: "trash",
                label: t!("compose-discard"),
                name: t!("reading-discard-draft"),
                shortcut: "trash",
                color: t.rose,
            },
            SwipeAction::Trash => Button {
                action,
                icon: "trash",
                label: t!("actions-swipe-button-trash"),
                name: t!("actions-swipe-button-trash-tip"),
                shortcut: "trash",
                color: t.rose,
            },
            SwipeAction::Read => Button {
                action,
                icon: if mail.unread { "mail-open" } else { "mail-dot" },
                label: if mail.unread {
                    t!("actions-swipe-button-read")
                } else {
                    t!("actions-swipe-button-unread")
                },
                name: if mail.unread {
                    t!("actions-swipe-button-read-tip")
                } else {
                    t!("actions-swipe-button-unread-tip")
                },
                shortcut: "mark-unread",
                color: t.sky,
            },
            SwipeAction::Star => Button {
                action,
                icon: crate::flags::icon(if mail.starred { "star-minus" } else { "star" }),
                label: if mail.starred {
                    t!("actions-swipe-button-unstar")
                } else {
                    t!("actions-swipe-button-star")
                },
                name: if mail.starred {
                    t!("actions-swipe-button-unstar-tip")
                } else {
                    t!("actions-swipe-button-star-tip")
                },
                shortcut: "toggle-star",
                color: t.violet,
            },
        })
        .collect()
}

/// The action a full swipe through `buttons` runs in `base`, if one may: the outermost
/// button. In Trash, Delete forever asks first, so never on a full swipe (as on iOS).
fn full_swipe_of(buttons: &[Button], right: bool, base: View) -> Option<SwipeAction> {
    let outer = if right {
        buttons.first()
    } else {
        buttons.last()
    }?;
    let asks = outer.action == SwipeAction::Trash && base == View::Trash;
    (!asks).then_some(outer.action)
}

impl Nimbra {
    /// The buttons a row shows swiped right (`right`) or left. Left, from the row out (the
    /// outermost, which a full swipe runs, last).
    fn swipe_buttons(&self, t: &Theme, index: usize, right: bool) -> Vec<Button> {
        let Some(mail) = self.mails.get(index) else {
            return vec![];
        };
        let actions = if right {
            self.swipes.right_buttons()
        } else {
            self.swipes.left_buttons()
        };
        buttons_for(
            t,
            actions,
            self.mailbox.base(),
            self.can_mark_done(index),
            mail,
        )
    }

    fn full_swipe(&self, index: usize, right: bool) -> Option<SwipeAction> {
        let buttons = self.swipe_buttons(&Theme::of(self.dark), index, right);
        full_swipe_of(&buttons, right, self.mailbox.base())
    }

    fn swipe_count(&self, index: usize, right: bool) -> usize {
        self.swipe_buttons(&Theme::of(self.dark), index, right)
            .len()
    }

    /// A row's width, the list's less its padding.
    fn swipe_width(&self) -> f32 {
        (self.list_w() - 1. - LIST_LEFT - LIST_RIGHT).max(1.)
    }

    /// The row listed for a thread's `row_id`, wherever it is now.
    fn swiped_row(&self, key: usize) -> Option<usize> {
        self.visible()
            .into_iter()
            .find(|i| row_id(&self.mails[*i], self.account_of(&self.mails[*i])) == key)
    }

    /// The row for `key` now: `hint` if it still is (rows move as others leave).
    fn swipe_index(&self, key: usize, hint: usize) -> Option<usize> {
        self.mails
            .get(hint)
            .filter(|m| row_id(m, self.account_of(m)) == key)
            .map(|_| hint)
            .or_else(|| self.swiped_row(key))
    }

    /// A trackpad event over the list's rows. True when the swipe took it (or holds it
    /// while the gesture's way is not yet clear): the list must not scroll with it.
    pub(super) fn swipe_wheel(
        &mut self,
        event: &gpui::ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let hover = self.swiping.hover.take();
        // A mouse's wheel turns in lines: never a swipe.
        let gpui::ScrollDelta::Pixels(delta) = event.delta else {
            return false;
        };
        let phase = match event.touch_phase {
            gpui::TouchPhase::Started => Phase::Started,
            gpui::TouchPhase::Moved => Phase::Moved,
            // Fingers the system took away end the gesture too, but run nothing (below).
            gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => Phase::Ended,
        };
        let (dx, dy) = (from_screen(delta.x), from_screen(delta.y));
        let now = Instant::now();
        // A new gesture while the last swipe never heard its fingers lift: it lets go first.
        if phase == Phase::Started {
            if self.swiping.lock.across() {
                self.let_go(window, cx);
            }
            self.swiping.under = hover;
        }
        let step = self.swiping.lock.step(phase, dx, dy, now);
        // Not over a row (a heading, the gap between two): the list's, at once.
        if phase == Phase::Started && (self.swiping.under.is_none() || self.in_scheduled()) {
            self.swiping.lock.give_up();
            return false;
        }
        match step {
            Step::Pass => false,
            Step::Swallow => true,
            Step::Hold => {
                // Pull to refresh still hears where the gesture began.
                if phase == Phase::Started {
                    self.pull_list(event, cx);
                }
                true
            }
            Step::Scroll(y) => {
                // On macOS, Began after MayBegin (or a first event with dy >= LOCK_AFTER)
                // resolves directly to Scroll; let pull-to-refresh hear the gesture start.
                if phase == Phase::Started {
                    self.pull_list(event, cx);
                }
                self.close_swipe(cx);
                // What was held back (this event's too), as the list would have scrolled.
                let at = self.list_scroll.offset();
                self.list_scroll
                    .set_offset(gpui::point(at.x, at.y + to_screen(y)));
                cx.notify();
                true
            }
            Step::Begin(x) => {
                if !self.begin_swipe(self.swiping.under, x, event.position, now, cx) {
                    self.swiping.lock.give_up();
                }
                true
            }
            Step::Track(dx) => {
                let hint = self.swiping.under.map_or(0, |(hint, _)| hint);
                self.track_held(hint, dx, event.position, now, cx);
                true
            }
            Step::End if event.touch_phase == gpui::TouchPhase::Cancelled => {
                // Nobody let go: whatever its length, the row goes back.
                self.spring_swipe(0.);
                cx.notify();
                true
            }
            Step::End => {
                self.let_go(window, cx);
                true
            }
        }
    }

    /// A swipe begins on the row `under` the fingers (or the pointer), this far across so
    /// far. False when it is not for that row (gone, or no buttons that way).
    fn begin_swipe(
        &mut self,
        under: Option<(usize, usize)>,
        x: f32,
        at: gpui::Point<gpui::Pixels>,
        now: Instant,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(index) = under.and_then(|(hint, key)| self.swipe_index(key, hint)) else {
            return false;
        };
        let key = row_id(&self.mails[index], self.account_of(&self.mails[index]));
        let right = x > 0.;
        // Back from open counts: a row open on its left buttons goes back left.
        let open = self
            .swiping
            .row
            .as_ref()
            .filter(|r| r.key == key && !r.at_rest_shut())
            .map(Slid::shown);
        let back = open.is_some_and(|o| (o > 0.) != right);
        if self.swipe_count(index, right) == 0 && !back {
            return false;
        }
        // Another row open: it springs shut.
        if let Some(mut other) = self.swiping.row.take() {
            if other.key != key {
                other.spring_to(0.);
                self.swiping.closing = Some(other);
            } else {
                self.swiping.row = Some(other);
            }
        }
        let mut row = self
            .swiping
            .row
            .take()
            .unwrap_or_else(|| Slid::new(key, at));
        row.raw = open.unwrap_or(0.);
        row.offset = row.raw;
        row.settle = None;
        row.tracking = true;
        row.speed = Speed::default();
        self.swiping.row = Some(row);
        // A pull to refresh begun by this gesture's start lets go.
        self.pull_armed = false;
        if self.pull > 0. {
            self.pull = 0.;
        }
        self.track_swipe(index, x, at, now);
        cx.notify();
        true
    }

    /// The swipe under way moved this much more; `hint` is where its row was listed.
    fn track_held(
        &mut self,
        hint: usize,
        dx: f32,
        at: gpui::Point<gpui::Pixels>,
        now: Instant,
        cx: &mut Context<Self>,
    ) {
        let index = self
            .swiping
            .row
            .as_ref()
            .and_then(|r| self.swipe_index(r.key, hint));
        if let Some(index) = index {
            self.track_swipe(index, dx, at, now);
            cx.notify();
        }
    }

    /// The mouse went down on a row (index and `row_id`), with Swipe with the mouse on.
    fn press_row(&mut self, under: (usize, usize), event: &gpui::MouseDownEvent) {
        let plain = !(event.modifiers.platform
            || event.modifiers.shift
            || event.modifiers.control
            || event.modifiers.alt);
        // A modifier's click picks rows (or opens the menu): never a swipe.
        self.swiping.press = (self.swipes.mouse && plain && !self.in_scheduled()).then(|| {
            let (x, y) = (from_screen(event.position.x), from_screen(event.position.y));
            (swipe::Press::down(x, y, Instant::now()), under)
        });
    }

    /// The window's own listeners for a press on a row: every move and the release, wherever
    /// the pointer is and whatever is under it. An element's listeners would miss some: a
    /// swipe button's click stops the release on its way up, and an open row's cover hides
    /// what is behind it from the pointer. A release missed would leave the press held, and
    /// the next drag anywhere in the window would swipe that row. Heard first (the capture
    /// phase), before any click on the row is.
    pub(super) fn mouse_swipe_events(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let moved = entity.clone();
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        moved.update(cx, |this, cx| this.mouse_swipe_move(event, window, cx));
                    }
                });
                let released = entity.clone();
                window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture && event.button == MouseButton::Left {
                        released.update(cx, |this, cx| {
                            this.mouse_swipe_up(window, cx);
                        });
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// The pointer moved anywhere in the window: a press on a row may swipe it.
    fn mouse_swipe_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((press, under)) = self.swiping.press.as_mut() else {
            return;
        };
        let under = *under;
        let now = Instant::now();
        let (x, y) = (from_screen(event.position.x), from_screen(event.position.y));
        let held = event.pressed_button == Some(MouseButton::Left);
        match press.moved(x, y, held, now) {
            Step::Begin(x) => {
                if !self.begin_swipe(Some(under), x, event.position, now, cx)
                    && let Some((press, _)) = self.swiping.press.as_mut()
                {
                    press.give_up();
                }
            }
            Step::Track(dx) => self.track_held(under.0, dx, event.position, now, cx),
            Step::End => self.mouse_let_go(now, window, cx),
            _ => {}
        }
    }

    /// The mouse button came up (or Esc): a row it swiped is let go, as when the fingers
    /// lift. True when it let one go.
    pub(super) fn mouse_swipe_up(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let now = Instant::now();
        let Some((press, _)) = self.swiping.press.as_mut() else {
            return false;
        };
        if press.up(now) != Step::End {
            return false;
        }
        self.mouse_let_go(now, window, cx);
        true
    }

    /// The button is up on a mouse's swipe: the row goes as when the fingers lift.
    fn mouse_let_go(&mut self, now: Instant, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(row) = self.swiping.row.as_mut().filter(|r| r.tracking) {
            row.speed.stop(now);
        }
        self.let_go(window, cx);
    }

    fn track_swipe(&mut self, index: usize, dx: f32, at: gpui::Point<gpui::Pixels>, now: Instant) {
        let width = self.swipe_width();
        let Some(raw) = self.swiping.row.as_ref().map(|r| r.raw + dx) else {
            return;
        };
        let right = raw > 0.;
        let count = self.swipe_count(index, right);
        let can_full = self.full_swipe(index, right).is_some();
        let offset = swipe::resisted(raw, width, count, can_full);
        let past = can_full && count > 0 && offset.abs() >= swipe::full_threshold(width, count);
        let Some(row) = self.swiping.row.as_mut() else {
            return;
        };
        row.raw = raw;
        row.offset = offset;
        row.at = at;
        row.speed.add(dx, now);
        if past != row.past {
            row.past = past;
            row.past_at = Some(now);
        }
    }

    /// The fingers lifted: the row runs its outermost action, stays open on its buttons,
    /// or springs back.
    fn let_go(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.swiping.row.as_mut().filter(|r| r.tracking) else {
            return;
        };
        row.tracking = false;
        let (key, offset, speed, past, at) =
            (row.key, row.offset, row.speed.get(), row.past, row.at);
        let Some(index) = self.swiped_row(key) else {
            self.swiping.row = None;
            cx.notify();
            return;
        };
        let right = offset > 0.;
        let count = self.swipe_count(index, right);
        match swipe::release(offset, speed, count, past) {
            Release::Run => {
                let action = self.full_swipe(index, right);
                match action {
                    // The row leaves the list: it slides out and its room closes first.
                    Some(action) if self.swipe_removes(action) => {
                        self.leave_swipe(action, index, at, window, cx)
                    }
                    Some(action) => {
                        self.spring_swipe(0.);
                        self.run_swipe(action, index, Some(at), window, cx);
                    }
                    None => self.spring_swipe(0.),
                }
            }
            Release::Open(to) => self.spring_swipe(to),
            Release::Close => self.spring_swipe(0.),
        }
        cx.notify();
    }

    /// Whether `action` takes the row out of the open mailbox (Done where it has a
    /// meaning there, Trash).
    fn swipe_removes(&self, action: SwipeAction) -> bool {
        match action {
            SwipeAction::Done => self.done_change().is_some() && !self.in_scheduled(),
            SwipeAction::Trash => !self.in_scheduled(),
            _ => false,
        }
    }

    /// A full swipe's Done or Trash: the row slides the rest of the way out, the room it
    /// leaves closes, then the action runs (at once under Reduce Motion).
    fn leave_swipe(
        &mut self,
        action: SwipeAction,
        index: usize,
        at: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut row) = self.swiping.row.take() else {
            return;
        };
        if crate::system::reduces_motion() {
            self.run_swipe(action, index, Some(at), window, cx);
            return;
        }
        // One already leaving goes at once.
        self.finish_leaving(window, cx);
        let from = row.shown();
        let to = (self.swipe_width() + LIST_LEFT + LIST_RIGHT).copysign(from);
        row.settle = None;
        row.leaving = Some((action, from, to, Instant::now()));
        let key = row.key;
        self.swiping.leaving = Some(row);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(swipe::leave_time()).await;
            this.update_in(cx, |this, window, cx| {
                if this.swiping.leaving.as_ref().is_some_and(|r| r.key == key) {
                    this.finish_leaving(window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The leaving row's action runs, on its thread wherever it is listed now.
    fn finish_leaving(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.swiping.leaving.take() else {
            return;
        };
        if let (Some((action, ..)), Some(index)) = (row.leaving, self.swiped_row(row.key)) {
            self.run_swipe(action, index, Some(row.at), window, cx);
        }
        cx.notify();
    }

    fn spring_swipe(&mut self, to: f32) {
        if let Some(row) = self.swiping.row.as_mut() {
            row.spring_to(to);
        }
    }

    /// The open row springs shut (a scroll, a click on it or another row).
    pub(super) fn close_swipe(&mut self, cx: &mut Context<Self>) {
        if let Some(row) = self
            .swiping
            .row
            .as_mut()
            .filter(|r| !r.tracking && r.offset != 0.)
        {
            row.spring_to(0.);
            cx.notify();
        }
    }

    /// What a swipe's button (or a full swipe) does, as the list's keys and quick actions
    /// do it, for row `index` (open or not): Undo is offered as for E and Backspace.
    fn run_swipe(
        &mut self,
        action: SwipeAction,
        index: usize,
        at: Option<gpui::Point<gpui::Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mails.get(index).is_none() || self.in_scheduled() {
            return;
        }
        let open = index == self.selected && self.picked.len() < 2;
        match action {
            SwipeAction::None => {}
            SwipeAction::Done => {
                if self.done_thread(index, cx) && open {
                    self.move_icons(Act::Done, &[index], cx);
                }
            }
            SwipeAction::Trash => {
                if self.trash_thread(index, cx) && open && self.mailbox.base() != View::Trash {
                    self.move_icons(Act::Trash, &[index], cx);
                }
            }
            // As the row's Snooze quick action: the menu is for the open thread.
            SwipeAction::Snooze => {
                self.selected = index;
                self.picked.clear();
                self.open_selected(cx);
                self.open_snooze(at, window, cx);
            }
            SwipeAction::Read => {
                let unread = !self.mails[index].unread;
                self.set_unread(index, unread, cx);
            }
            SwipeAction::Star => self.star_row(index, cx),
        }
        cx.notify();
    }

    /// S for one row, open or not.
    pub(super) fn star_row(&mut self, index: usize, cx: &mut Context<Self>) {
        let starred = !self.mails[index].starred;
        self.set_row_starred(index, starred, cx);
        self.move_icons(Act::Star, &[index], cx);
        // Starred first moves its row to the other section: the open one is kept in view.
        if index == self.selected {
            self.reveal_row.set(true);
        }
        cx.notify();
    }

    /// Row `index` as the list draws it, able to be swiped: slid by the fingers (or open on
    /// its buttons), the buttons in the room it leaves.
    pub(super) fn swipe_row(
        &self,
        t: &Theme,
        index: usize,
        row: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mail = &self.mails[index];
        let key = row_id(mail, self.account_of(mail));
        // The box stays where the row is listed as the row slides in it: it says which row
        // is under the pointer, for the list's box to act on (`swipe_wheel`).
        let mouse = self.swipes.mouse;
        let press = move |this: &mut Self,
                          event: &gpui::MouseDownEvent,
                          _: &mut Window,
                          _: &mut Context<Self>| {
            if event.button == MouseButton::Left {
                this.press_row((index, key), event);
            }
        };
        // With Swipe with the mouse on, it hears a press first, before the row (or a button
        // on it) does.
        let under = div()
            .relative()
            .on_scroll(cx.listener(move |this, _: &gpui::ScrollEvent, _, _| {
                this.swiping.hover = Some((index, key));
            }))
            .when(mouse, |d| d.capture_any_mouse_down(cx.listener(press)));
        let slid = [
            &self.swiping.leaving,
            &self.swiping.row,
            &self.swiping.closing,
        ]
        .into_iter()
        .flatten()
        .find(|r| r.key == key && !r.at_rest_shut());
        let Some(slid) = slid else {
            return under.child(row).into_any_element();
        };
        if slid.animating() {
            window.request_animation_frame();
        }
        let offset = slid.shown();
        // Leaving: its room closes, the buttons fading with it, and the gap under it goes
        // too, so the rows under it end where they will be without it.
        let closed = slid.leaving.map_or(0., |(_, from, to, since)| {
            swipe::leaving(from, to, since.elapsed()).1
        });
        let under = if slid.leaving.is_some() {
            under
                .flex_none()
                .overflow_hidden()
                .h(dp(self.row_text().height() * (1. - closed)))
                .mb(dp(-SLOT_GAP * closed))
                .opacity(1. - closed)
        } else {
            under
        };
        if offset.abs() < 0.5 {
            return under.child(row).into_any_element();
        }
        let right = offset > 0.;
        let buttons = self.swipe_buttons(t, index, right);
        let count = buttons.len();
        // Never wider than the row, inset as at its edge: past that (a row sliding out), the
        // button stays put over the row, its icon and word whole.
        let available = (offset.abs() - swipe::CONTENT_GAP - swipe::EDGE_INSET)
            .min(self.swipe_width() - 2. * swipe::EDGE_INSET)
            .max(0.);
        let stretch = slid.stretch();
        let height = self.row_text().height() * (1. - closed);
        let open = !slid.tracking;
        let layer = (available > 0. && count > 0).then(|| {
            let (width, gap) = swipe::button_size(available, count);
            div()
                .absolute()
                .top(dp(swipe::V_INSET))
                .bottom(dp(swipe::V_INSET))
                .w(dp(available))
                .map(|d| {
                    if right {
                        d.left(dp(swipe::EDGE_INSET))
                    } else {
                        d.right(dp(swipe::EDGE_INSET))
                    }
                })
                // The outermost drawn last: over the others as it takes over.
                .children(
                    {
                        let mut placed: Vec<_> = buttons
                            .into_iter()
                            .enumerate()
                            .map(|(n, button)| {
                                let outer = if right { n } else { count - 1 - n };
                                (outer, button)
                            })
                            .collect();
                        // Farthest from the edge first, the edge's (0) last, on either
                        // side: the one a full swipe runs covers the others.
                        placed.sort_by_key(|(outer, _)| std::cmp::Reverse(*outer));
                        placed
                    }
                    .into_iter()
                    .map(|(outer, button)| {
                        let stretch = if outer == 0 { stretch } else { 0. };
                        let w = width + (available - width) * stretch;
                        let from_edge = outer as f32 * (width + gap) * (1. - stretch);
                        self.swipe_button(
                            t,
                            key,
                            button,
                            w,
                            height - 2. * swipe::V_INSET,
                            stretch,
                            // Its icon and word gone before its room is too short for them.
                            (1. - 2. * closed).max(0.),
                            right,
                            open,
                            cx,
                        )
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .map(|d| {
                            if right {
                                d.left(dp(from_edge))
                            } else {
                                d.right(dp(from_edge))
                            }
                        })
                    }),
                )
        });
        // Open on its buttons, a click on the row shuts it instead of opening the thread.
        let shut = open.then(|| {
            div()
                .id(("swipe-shut", key))
                .absolute()
                .top_0()
                .bottom_0()
                .left(dp(offset.max(0.)))
                .right(dp((-offset).max(0.)))
                .block_mouse_except_scroll()
                .cursor_pointer()
                .own_press()
                .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                // Over the row, it takes the press `under` would hear.
                .when(mouse, |d| d.capture_any_mouse_down(cx.listener(press)))
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    if !this.swiping.swiped_by_mouse() {
                        this.close_swipe(cx);
                    }
                }))
        });
        // Where the row slides past the list's edge (its left swiped left, its right swiped
        // right) it fades into the list rather than ending in a hard cut: the list's colour,
        // from solid at the edge to clear, over the row whatever its own background. Never
        // wider than the row has moved, so a row barely moved is barely faded.
        let clear = Hsla { a: 0., ..t.surface };
        let fade = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(dp(offset.abs().min(swipe::EDGE_FADE)))
            .map(|d| {
                if right {
                    d.right_0()
                        .bg(crate::theme::gradient(270., t.surface, clear))
                } else {
                    d.left_0().bg(crate::theme::gradient(90., t.surface, clear))
                }
            });
        under
            .overflow_hidden()
            .child(row.left(dp(offset)))
            .child(fade)
            .children(shut)
            .children(layer)
            .into_any_element()
    }

    /// One button: a capsule in its action's colour, its icon over its word (the word
    /// fading in as the button reaches full width, and left out on a row too short for
    /// it). Taking over the row in a full swipe, the icon and word sit side by side, 20 in
    /// from the row's side.
    #[allow(clippy::too_many_arguments)]
    fn swipe_button(
        &self,
        t: &Theme,
        key: usize,
        button: Button,
        width: f32,
        height: f32,
        stretch: f32,
        content: f32,
        right: bool,
        clickable: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        const ICON: f32 = 16.;
        const LABEL_FROM: f32 = 56.;
        // White, or the fill's own hue deepened where white would not read on it.
        let on = t.on_swipe(button.color);
        let shown = ((width - LABEL_FROM) / (swipe::BUTTON_W - LABEL_FROM)).clamp(0., 1.);
        // Room for the word under the icon: the icon, a gap and a line, with some air.
        let tall = height >= ICON + 4. + 14. + 12.;
        let grown = (width / (ICON + 16.)).clamp(0., 1.);
        let side = stretch > 0.5;
        let word = div()
            .text_size(dp(11.5))
            .line_height(dp(14.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(on)
            .child(button.label);
        let action = button.action;
        div()
            .id(("swipe-button", key.wrapping_add(action as usize)))
            .flex()
            .flex_none()
            .items_center()
            .overflow_hidden()
            .w(dp(width.max(0.)))
            .h(dp(height))
            .rounded_full()
            .bg(button.color)
            .map(|d| {
                if side {
                    // Side by side, at the row's side of the stretched button.
                    let d = d.flex_row().gap(dp(6.));
                    if right {
                        d.justify_end().pr(dp(20.))
                    } else {
                        d.justify_start().pl(dp(20.))
                    }
                } else {
                    d.flex_col().justify_center()
                }
            })
            .child(div().flex_none().opacity(content).child(icon(
                button.icon,
                ICON * if crate::system::reduces_motion() {
                    1.
                } else {
                    0.5 + 0.5 * grown
                },
                on,
            )))
            .map(|d| {
                if side {
                    d.child(word.opacity(content))
                } else if tall {
                    // Under the icon, the word takes its room as it fades in: the icon alone
                    // sits in the middle, and moves up as the word comes, the two together in
                    // the middle.
                    d.child(
                        div()
                            .flex_none()
                            .h(dp((4. + 14.) * shown))
                            .pt(dp(4. * shown))
                            .child(word.opacity(content * shown)),
                    )
                } else {
                    d
                }
            })
            .when(clickable, |d| {
                d.cursor_pointer()
                    // Its full name and key for a screen reader too, as its tooltip says.
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        button.name,
                        crate::shortcuts::label(button.shortcut),
                    )
                    .own_press()
                    .on_click(
                        cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                            cx.stop_propagation();
                            // The release of a mouse's swipe that ended over it.
                            if this.swiping.swiped_by_mouse() {
                                return;
                            }
                            let Some(index) = this.swiped_row(key) else {
                                return;
                            };
                            match action {
                                SwipeAction::Done | SwipeAction::Trash => this.swiping.row = None,
                                _ => this.close_swipe(cx),
                            }
                            this.run_swipe(action, index, Some(event.position()), window, cx);
                        }),
                    )
            })
    }

    /// Settings › General: new swipe actions, kept next to the settings.
    pub(super) fn set_swipes(&mut self, swipes: crate::swipe::Swipes, cx: &mut Context<Self>) {
        self.swipes = swipes;
        self.swiping = Swiping::default();
        cx.background_spawn(async move { crate::swipe::save(swipes) })
            .detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    // `Nimbra` needs a running app, so these cover the slid row's state on its own. They
    // keep away from `shown()` while settling and `stretch()` once timed: both read Reduce
    // Motion from AppKit, which wants the main thread.
    use super::*;
    use std::time::Duration;

    fn slid() -> Slid {
        Slid::new(7, Default::default())
    }

    fn long_ago() -> Instant {
        Instant::now() - Duration::from_secs(5)
    }

    #[test]
    fn a_new_row_rests_shut() {
        let row = slid();
        assert_eq!(row.key, 7);
        assert_eq!(row.shown(), 0.);
        assert!(!row.animating());
        assert!(row.at_rest_shut());
    }

    #[test]
    fn a_row_under_the_fingers_or_left_open_is_not_at_rest() {
        let mut row = slid();
        row.tracking = true;
        assert!(!row.at_rest_shut());

        let mut row = slid();
        row.offset = -80.;
        assert_eq!(row.shown(), -80.);
        assert!(!row.at_rest_shut());
    }

    #[test]
    fn letting_go_springs_from_where_it_was_to_where_it_goes() {
        let mut row = slid();
        row.tracking = true;
        row.raw = -95.;
        row.offset = -80.;
        row.spring_to(0.);
        assert!(!row.tracking);
        assert_eq!((row.raw, row.offset), (0., 0.));
        let (from, to, _) = row.settle.expect("springing");
        assert_eq!((from, to), (-80., 0.));
        assert!(row.animating());
        assert!(!row.at_rest_shut());
    }

    #[test]
    fn letting_go_past_the_full_swipe_takes_its_button_back_in() {
        let mut row = slid();
        row.past = true;
        row.spring_to(0.);
        assert!(!row.past);
        assert!(
            row.past_at.is_some(),
            "the outer button shrinks back, animated"
        );
        assert!(row.animating());

        let mut row = slid();
        row.spring_to(-120.);
        assert!(row.past_at.is_none(), "never past: nothing to take back");
    }

    #[test]
    fn a_spring_long_done_leaves_the_row_at_rest() {
        let mut row = slid();
        row.settle = Some((-80., 0., long_ago()));
        row.past_at = Some(long_ago());
        assert!(!row.animating());
        assert!(row.at_rest_shut());

        row.settle = Some((0., -120., long_ago()));
        row.offset = -120.;
        assert!(!row.animating());
        assert!(!row.at_rest_shut(), "settled open, not shut");
    }

    #[test]
    fn a_leaving_row_slides_out_and_keeps_frames_coming_until_removed() {
        let mut row = slid();
        row.leaving = Some((SwipeAction::Trash, -200., -400., long_ago()));
        assert_eq!(row.shown(), -400.);
        assert!(row.animating());
        assert!(!row.at_rest_shut());
    }

    #[test]
    fn without_a_crossing_to_ease_the_stretch_is_whole_or_none() {
        let mut row = slid();
        assert_eq!(row.stretch(), 0.);
        row.past = true;
        assert_eq!(row.stretch(), 1.);
    }

    #[test]
    fn only_a_mouse_press_that_went_across_is_not_a_click() {
        let now = Instant::now();
        let mut swiping = Swiping::default();
        assert!(!swiping.swiped_by_mouse());

        let press = swipe::Press::down(100., 50., now);
        swiping.press = Some((press, (0, 7)));
        assert!(!swiping.swiped_by_mouse(), "pressed, not moved");

        let mut along = swipe::Press::down(100., 50., now);
        along.moved(101., 80., true, now);
        swiping.press = Some((along, (0, 7)));
        assert!(!swiping.swiped_by_mouse(), "up or down is no swipe");

        let mut across = swipe::Press::down(100., 50., now);
        across.moved(130., 51., true, now);
        across.up(now);
        swiping.press = Some((across, (0, 7)));
        assert!(
            swiping.swiped_by_mouse(),
            "still known after the button came up"
        );
    }

    fn buttons(actions: &[SwipeAction], base: View, can_done: bool, mail: &Mail) -> Vec<Button> {
        buttons_for(&Theme::of(false), actions.to_vec(), base, can_done, mail)
    }

    fn icons(buttons: &[Button]) -> Vec<&'static str> {
        buttons.iter().map(|b| b.icon).collect()
    }

    const LEFT: [SwipeAction; 2] = [SwipeAction::Snooze, SwipeAction::Trash];

    #[test]
    fn the_inbox_gets_done_right_and_snooze_then_trash_left() {
        let mail = Mail::default();
        let right = buttons(&[SwipeAction::Done], View::Inbox, true, &mail);
        assert_eq!(icons(&right), ["done"]);
        assert_eq!(
            full_swipe_of(&right, true, View::Inbox),
            Some(SwipeAction::Done)
        );

        let left = buttons(&LEFT, View::Inbox, true, &mail);
        assert_eq!(icons(&left), ["clock", "trash"]);
        assert_eq!(left[1].label, t!("actions-swipe-button-trash"));
        assert_eq!(
            full_swipe_of(&left, false, View::Inbox),
            Some(SwipeAction::Trash)
        );
    }

    #[test]
    fn done_is_left_out_where_the_thread_cannot_be_done() {
        let mail = Mail::default();
        let right = buttons(&[SwipeAction::Done], View::Search, false, &mail);
        assert!(right.is_empty());
        assert_eq!(full_swipe_of(&right, true, View::Search), None);

        let left = buttons(&LEFT, View::Search, false, &mail);
        assert_eq!(icons(&left), ["clock", "trash"], "only Done goes");
    }

    #[test]
    fn done_moves_back_to_the_inbox_from_where_mail_was_put_away() {
        let mail = Mail::default();
        for base in [
            View::Done,
            View::Spam,
            View::Trash,
            View::Snoozed,
            View::Reminders,
        ] {
            let right = buttons(&[SwipeAction::Done], base, true, &mail);
            assert_eq!(icons(&right), ["inbox"], "{base:?}");
            assert_eq!(right[0].label, t!("actions-swipe-button-inbox"));
            assert_eq!(right[0].action, SwipeAction::Done, "it runs what Done runs");
        }
        for base in [View::Inbox, View::Starred, View::Label(0), View::Search] {
            assert_eq!(
                icons(&buttons(&[SwipeAction::Done], base, true, &mail)),
                ["done"],
                "{base:?}"
            );
        }
    }

    #[test]
    fn in_trash_trash_deletes_forever_so_a_full_swipe_never_runs_it() {
        let mail = Mail::default();
        let left = buttons(&LEFT, View::Trash, true, &mail);
        assert_eq!(left[1].label, t!("actions-swipe-button-delete"));
        assert_eq!(full_swipe_of(&left, false, View::Trash), None);

        // Only Delete asks: another outermost button still runs on a full swipe.
        let left = buttons(
            &[SwipeAction::Trash, SwipeAction::Snooze],
            View::Trash,
            true,
            &mail,
        );
        assert_eq!(
            full_swipe_of(&left, false, View::Trash),
            Some(SwipeAction::Snooze)
        );
        let right = buttons(&[SwipeAction::Trash], View::Trash, true, &mail);
        assert_eq!(full_swipe_of(&right, true, View::Trash), None);
    }

    #[test]
    fn a_full_swipe_runs_the_outermost_button() {
        let mail = Mail::default();
        let actions = [SwipeAction::Read, SwipeAction::Star];
        let row = buttons(&actions, View::Inbox, true, &mail);
        assert_eq!(
            full_swipe_of(&row, true, View::Inbox),
            Some(SwipeAction::Read)
        );
        assert_eq!(
            full_swipe_of(&row, false, View::Inbox),
            Some(SwipeAction::Star)
        );
        assert_eq!(full_swipe_of(&[], false, View::Inbox), None);
    }

    #[test]
    fn scheduled_messages_have_no_buttons() {
        let mail = Mail::default();
        let actions = [SwipeAction::Done, SwipeAction::Snooze, SwipeAction::Trash];
        assert!(buttons(&actions, View::Scheduled, true, &mail).is_empty());
    }

    #[test]
    fn drafts_are_only_discarded_or_starred() {
        let mail = Mail::default();
        let actions = [
            SwipeAction::Done,
            SwipeAction::Snooze,
            SwipeAction::Read,
            SwipeAction::Star,
            SwipeAction::Trash,
        ];
        let row = buttons(&actions, View::Drafts, true, &mail);
        assert_eq!(icons(&row), ["star", "trash"]);
        assert_eq!(row[1].name, t!("reading-discard-draft"));
    }

    #[test]
    fn read_and_star_offer_the_opposite_of_what_the_thread_is() {
        let actions = [SwipeAction::Read, SwipeAction::Star];
        let mut mail = Mail::default();
        let plain = buttons(&actions, View::Inbox, true, &mail);
        assert_eq!(icons(&plain), ["mail-dot", "star"]);
        assert_eq!(plain[0].label, t!("actions-swipe-button-unread"));
        assert_eq!(plain[1].label, t!("actions-swipe-button-star"));

        mail.unread = true;
        mail.starred = true;
        let marked = buttons(&actions, View::Inbox, true, &mail);
        assert_eq!(icons(&marked), ["mail-open", "star-minus"]);
        assert_eq!(marked[0].label, t!("actions-swipe-button-read"));
        assert_eq!(marked[1].label, t!("actions-swipe-button-unstar"));
    }
}

//! How long the notices at the bottom of a window stay (WCAG 2.2.1, Timing adjustable).
//!
//! - A notice that only says something stays long enough to read it (`reading_time`), and
//!   its time stands still while the pointer is over it: once the pointer leaves, it has
//!   what was left of it again, and a few seconds at least (`AFTER_HOVER`).
//! - One that reports a failure (`Nimbra::say_failure`) or offers a button that does something
//!   (`NoticeAction`) stays until it is put away: Dismiss, its button or Esc. A newer
//!   notice takes the place of one with a button, never of a failure: that one stays, with
//!   the newer over it (`Nimbra::standing_failures`).
//! - The Undo pill after a thread action stands still under the pointer too (Z still
//!   undoes once it has gone). A message's Undo send pill never waits: its bar counts down
//!   to the sending, which Settings › Composing sets.
//!
//! A screen reader is told each notice as it comes (a live region: a `Status`, an `Alert`
//! for a failure), so it does not need longer on screen: what has to be acted on stays.

use super::*;
use std::time::Instant;

/// What a notice has at least once the pointer leaves it.
pub(crate) const AFTER_HOVER: Duration = Duration::from_secs(4);

/// How long the Undo pill after a thread action shows (Z still undoes after).
pub(crate) const UNDO_SHOWN: Duration = Duration::from_secs(6);

/// Long enough to read `text`: 4 seconds, and one more for every 25 characters, 20 at most.
pub(crate) fn reading_time(text: &str) -> Duration {
    Duration::from_secs_f32((4. + text.chars().count() as f32 / 25.).min(20.))
}

/// The time a notice has left on screen.
#[derive(Default, Debug)]
pub(crate) struct NoticeClock {
    /// When its time is up: `None` for one that stays until it is put away, or while the
    /// pointer is over it.
    due: Option<Instant>,
    /// What was left of its time when the pointer came over it.
    paused: Option<Duration>,
    /// It stays until it is put away (a failure, or a button to act on).
    keep: bool,
}

impl NoticeClock {
    /// A notice comes: shown for `shown`, or kept until it is put away.
    pub(crate) fn start(&mut self, keep: bool, shown: Duration, now: Instant) {
        *self = Self {
            due: (!keep).then(|| now + shown),
            paused: None,
            keep,
        };
    }

    /// The pointer came over the notice (`on`), or left it. True when its time runs again,
    /// so a timer is to be set (`Nimbra::run_notice_clock`).
    pub(crate) fn hover(&mut self, on: bool, now: Instant) -> bool {
        if self.keep {
            return false;
        }
        match (on, self.due, self.paused) {
            (true, Some(due), None) => {
                self.paused = Some(due.saturating_duration_since(now));
                self.due = None;
                false
            }
            (false, None, Some(left)) => {
                self.paused = None;
                self.due = Some(now + left.max(AFTER_HOVER));
                true
            }
            _ => false,
        }
    }

    /// How long until its time is up: `None` while it doesn't run (kept, under the
    /// pointer, or gone).
    pub(crate) fn wait(&self, now: Instant) -> Option<Duration> {
        self.due.map(|due| due.saturating_duration_since(now))
    }

    /// Its time is up.
    pub(crate) fn up(&self, now: Instant) -> bool {
        self.due.is_some_and(|due| now >= due)
    }

    /// It stays until it is put away.
    pub(crate) fn kept(&self) -> bool {
        self.keep
    }
}

/// Which of the window's notices a clock is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Slot {
    /// The main window's (`Nimbra::notice`).
    Main,
    /// The one over a message window (`Nimbra::window_notice`).
    OverWindow,
    /// The Undo pill after a thread action (`Nimbra::open_undo`).
    Undo,
}

/// A failure said, kept until it is put away (`Nimbra::put_away`), whatever is said after it.
#[derive(Clone, Debug)]
pub(crate) struct Failure {
    pub(crate) text: SharedString,
    /// Its button, if it has one.
    action: Option<NoticeAction>,
    /// Why the mailbox did not load: it goes by itself once it does (`say_load_failure`).
    passing: bool,
}

/// How many failures show under a newer notice at once: the others show as these are put
/// away.
const STANDING: usize = 3;

impl Nimbra {
    /// Says `text` as a failure: it stays until it is put away, and a screen reader is told
    /// it at once (an `Alert`).
    pub(crate) fn say_failure(&mut self, text: impl Into<SharedString>) {
        let text = text.into();
        self.keep_failure(text.clone(), false);
        self.notice = Some(text);
    }

    /// `say_failure` for a mailbox that did not load: it goes once one does
    /// (`mailbox_loaded`), or for the next that does not.
    pub(crate) fn say_load_failure(&mut self, text: impl Into<SharedString>) {
        let text = text.into();
        self.failures.retain(|failure| !failure.passing);
        self.keep_failure(text.clone(), true);
        self.notice = Some(text);
    }

    fn keep_failure(&mut self, text: SharedString, passing: bool) {
        self.failures.retain(|failure| failure.text != text);
        let action = self.notice_action.as_ref();
        let action = action.filter(|(of, _)| *of == text).map(|(_, a)| a.clone());
        self.failures.push(Failure {
            text,
            action,
            passing,
        });
    }

    /// The notice `text` is put away: by the user, or as what it says is over.
    pub(crate) fn put_away(&mut self, text: &SharedString) {
        self.failures.retain(|failure| failure.text != *text);
        if self.notice.as_ref() == Some(text) {
            self.notice = None;
        }
    }

    /// A mailbox loaded: why one did not is over, and so is what else was said, but for
    /// other failures and what became of the user's mail (`must_show`).
    pub(crate) fn mailbox_loaded(&mut self) {
        self.failures.retain(|failure| !failure.passing);
        let stays =
            |text: &SharedString| self.is_failure(text) || self.must_show.as_ref() == Some(text);
        if !self.notice.as_ref().is_some_and(stays) {
            self.notice = None;
        }
    }

    /// What is said now, to say again (`say_again`) after a listing that is not one.
    pub(crate) fn said_now(&self) -> (Option<SharedString>, Vec<Failure>) {
        (self.notice.clone(), self.failures.clone())
    }

    pub(crate) fn say_again(&mut self, said: (Option<SharedString>, Vec<Failure>)) {
        (self.notice, self.failures) = said;
    }

    /// The failures to show beside the notice: said before it and not put away since, the
    /// oldest first. Not one shown over an open message window.
    pub(crate) fn standing_failures(&self) -> Vec<(SharedString, Option<NoticeAction>)> {
        let over_window = |text: &SharedString| {
            self.window_notice
                .as_ref()
                .is_some_and(|(over, said)| said == text && self.window_frames.contains_key(over))
        };
        let standing: Vec<_> = self
            .failures
            .iter()
            .filter(|f| self.notice.as_ref() != Some(&f.text) && !over_window(&f.text))
            .map(|f| (f.text.clone(), f.action.clone()))
            .collect();
        let more = standing.len().saturating_sub(STANDING);
        standing.into_iter().skip(more).collect()
    }

    /// `say_failure` in the window something was asked in (`say_in`).
    pub(crate) fn say_failure_in(
        &mut self,
        shown_in: Option<gpui::AnyWindowHandle>,
        text: impl Into<SharedString>,
    ) {
        let text = text.into();
        self.keep_failure(text.clone(), false);
        self.say_in(shown_in, text);
    }

    /// `tell` for a failure: shown once Nimbra is in use again, and kept until put away.
    pub(crate) fn tell_failure(&mut self, text: impl Into<SharedString>) {
        let text = text.into();
        self.keep_failure(text.clone(), false);
        self.tell(text);
    }

    /// `fail` for a change to the user's mail the server refused: kept until put away, also
    /// when the mailbox is listed again, as it is right after a change.
    pub(crate) fn fail_change(&mut self, error: anyhow::Error, cx: &mut Context<Self>) {
        let said = SharedString::from(crate::app::error_text(&error));
        self.fail(error, cx);
        if self.notice.as_ref() == Some(&said) && self.is_failure(&said) {
            self.say_failure(said.clone());
            self.must_show = Some(said);
        }
    }

    /// The button of the notice showing in the main window, or else of the newest failure
    /// under it, with the text, when it has one: also the top row of the command palette,
    /// the keyboard's way to it.
    pub(crate) fn shown_notice_action(&self) -> Option<(SharedString, NoticeAction)> {
        let notice = self
            .notice_shown
            .as_ref()
            .filter(|_| self.notice_window.is_some())
            .and_then(|shown| Some((shown.clone(), self.action_of(shown)?)));
        notice.or_else(|| {
            let mut standing = self.standing.iter().rev();
            standing.find_map(|(text, _)| Some((text.clone(), self.action_of(text)?)))
        })
    }

    /// The notice shown with this button: the main one, or a failure under it.
    pub(crate) fn said_with(&self, action: &NoticeAction) -> Option<SharedString> {
        let standing = self.standing.iter().map(|(text, _)| text);
        let mut shown = self.notice.iter().chain(standing);
        shown
            .find(|text| self.action_of(text).as_ref() == Some(action))
            .cloned()
    }

    /// The button of the notice with this text, if it has one.
    fn action_of(&self, text: &SharedString) -> Option<NoticeAction> {
        let failures = self.failures.iter().filter(|failure| failure.text == *text);
        self.notice_action
            .iter()
            .filter(|(of, _)| of == text)
            .map(|(_, action)| action.clone())
            .chain(failures.filter_map(|failure| failure.action.clone()))
            .next()
    }

    /// What a screen reader is told of the notice `text`: it, and for one with a button,
    /// that the button is in the command palette too (`shown_notice_action`).
    pub(crate) fn notice_spoken(&self, text: &SharedString) -> SharedString {
        let Some(action) = self.action_of(text) else {
            return text.clone();
        };
        let key = crate::shortcuts::shown(&crate::shortcuts::label("command-palette"));
        let palette = t!(
            "actions-notice-in-palette-a11y",
            action = action.label(),
            key = key
        );
        format!("{text} {palette}").into()
    }

    /// The notice with this text reports a failure (`say_failure`).
    pub(crate) fn is_failure(&self, text: &SharedString) -> bool {
        self.failures.iter().any(|failure| failure.text == *text)
    }

    fn clock(&mut self, slot: Slot) -> &mut NoticeClock {
        match slot {
            Slot::Main => &mut self.notice_clock,
            Slot::OverWindow => &mut self.window_notice_clock,
            Slot::Undo => &mut self.undo_clock,
        }
    }

    fn slot_gen(&self, slot: Slot) -> usize {
        match slot {
            Slot::Main => self.notice_gen,
            Slot::OverWindow => self.window_notice_gen,
            Slot::Undo => self.undo_gen,
        }
    }

    /// Starts the clock of the notice now in `slot`: `shown` long, or kept until put away.
    pub(crate) fn start_notice_clock(
        &mut self,
        slot: Slot,
        keep: bool,
        shown: Duration,
        cx: &mut Context<Self>,
    ) {
        let now = cx.background_executor().now();
        self.clock(slot).start(keep, shown, now);
        self.run_notice_clock(slot, cx);
    }

    /// The pointer came over the notice in `slot`, or left it: its time stands still
    /// meanwhile.
    pub(crate) fn notice_hovered(&mut self, slot: Slot, on: bool, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if self.clock(slot).hover(on, now) {
            self.run_notice_clock(slot, cx);
        }
    }

    /// Waits for the time of the notice in `slot` to be up, then puts it away; stops
    /// while it is under the pointer (`notice_hovered` sets it going again), or once
    /// another has come in its place.
    fn run_notice_clock(&mut self, slot: Slot, cx: &mut Context<Self>) {
        let shown = self.slot_gen(slot);
        cx.spawn(async move |this, cx| {
            loop {
                let wait = this
                    .update(cx, |this, cx| {
                        let now = cx.background_executor().now();
                        (this.slot_gen(slot) == shown)
                            .then(|| this.clock(slot).wait(now))
                            .flatten()
                    })
                    .ok()
                    .flatten();
                let Some(wait) = wait else {
                    break;
                };
                cx.background_executor().timer(wait).await;
                let over = this.update(cx, |this, cx| {
                    let now = cx.background_executor().now();
                    if this.slot_gen(slot) != shown {
                        return true;
                    }
                    if !this.clock(slot).up(now) {
                        return false;
                    }
                    *this.clock(slot) = NoticeClock::default();
                    this.time_up(slot, cx);
                    true
                });
                if !matches!(over, Ok(false)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// The notice in `slot` has had its time.
    fn time_up(&mut self, slot: Slot, cx: &mut Context<Self>) {
        match slot {
            Slot::Main => {
                // Only the one that was shown: a newer one waits for its own frame.
                if self.notice.is_some() && self.notice == self.notice_shown {
                    self.notice = None;
                }
                cx.notify();
            }
            Slot::OverWindow => self.close_window_notice(cx),
            Slot::Undo => self.close_undo(cx),
        }
    }

    /// Esc in the main window: puts away the notice showing at its bottom when it is one
    /// that stays (a failure, or a button to act on). One that goes by itself leaves Esc to
    /// what it does otherwise (closing the open thread, say). False when none is put away.
    pub(crate) fn dismiss_notice(&mut self, cx: &mut Context<Self>) -> bool {
        let kept = self
            .notice
            .clone()
            .filter(|_| self.notice_window.is_some() && self.notice_clock.kept());
        // The newest first: the notice, then the failures under it.
        let Some(text) = kept.or_else(|| Some(self.standing.last()?.0.clone())) else {
            return false;
        };
        self.put_away(&text);
        cx.notify();
        true
    }

    /// Esc in the message window `here`: puts away the notice over it. False when none is
    /// showing there.
    pub(crate) fn dismiss_window_notice(
        &mut self,
        here: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> bool {
        let shown = self.window_notice_popup.is_some()
            && self
                .window_notice_shown
                .as_ref()
                .is_some_and(|(over, _)| *over == here);
        if shown {
            self.close_window_notice(cx);
        }
        shown
    }

    /// The main window's notice said to a screen reader from the main window itself, when it
    /// is shown in a pop-up of its own (macOS, Windows): the pop-up never has the focus, and
    /// a live region is said from the window that has it. Drawn in the main window (Linux),
    /// the notice is its own live region, so nothing is added and nothing is said twice.
    pub(crate) fn notice_echo(&self) -> Option<gpui::AnyElement> {
        if !crate::a11y::listening() || !matches!(self.notice_window, Some(Floating::Window(_))) {
            return None;
        }
        let text = self.notice_shown.clone()?;
        Some(said(
            "notice-said",
            self.notice_spoken(&text),
            self.is_failure(&text),
        ))
    }

    /// The Undo pill's words, said from the main window when the pill is a pop-up of its own
    /// (macOS, Windows), politely; drawn in the main window, it says them itself.
    pub(crate) fn undo_echo(&self) -> Option<gpui::AnyElement> {
        if !crate::a11y::listening() || !matches!(self.undo_window, Some(Floating::Window(_))) {
            return None;
        }
        Some(said("undo-said", self.undo_said.clone()?, false))
    }

    /// The same for the notice over the message window `here` (always in a pop-up).
    pub(crate) fn window_notice_echo(
        &self,
        here: gpui::AnyWindowHandle,
    ) -> Option<gpui::AnyElement> {
        if !crate::a11y::listening() || self.window_notice_popup.is_none() {
            return None;
        }
        let (over, text) = self.window_notice_shown.clone()?;
        (over == here).then(|| {
            let failed = self.is_failure(&text);
            said("window-notice-said", text, failed)
        })
    }
}

/// A notice's words for a screen reader only, said as they come: politely, or at once for
/// a failure. Takes no room.
pub(crate) fn said(id: &'static str, text: SharedString, failed: bool) -> gpui::AnyElement {
    use crate::a11y::live_of;
    let role = notice_role(failed);
    div()
        .id(id)
        .absolute()
        .size_0()
        .role(role)
        .when_some(live_of(role), |d, live| d.aria_live(live))
        .aria_label(text)
        .into_any_element()
}

/// What a notice is to a screen reader: a status, or an alert for a failure.
pub(crate) fn notice_role(failed: bool) -> gpui::Role {
    if failed {
        gpui::Role::Alert
    } else {
        gpui::Role::Status
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, seconds: f32) -> Instant {
        start + Duration::from_secs_f32(seconds)
    }

    #[test]
    fn a_short_notice_has_four_seconds_and_a_long_one_twenty_at_most() {
        assert_eq!(reading_time(""), Duration::from_secs(4));
        assert_eq!(reading_time(&"a".repeat(50)), Duration::from_secs(6));
        assert_eq!(reading_time(&"a".repeat(5000)), Duration::from_secs(20));
    }

    #[test]
    fn its_time_stands_still_under_the_pointer() {
        let start = Instant::now();
        let mut clock = NoticeClock::default();
        clock.start(false, Duration::from_secs(10), start);
        assert_eq!(clock.wait(start), Some(Duration::from_secs(10)));
        // Over it after 2 s: 8 left, and no timer meanwhile.
        assert!(!clock.hover(true, at(start, 2.)));
        assert_eq!(clock.wait(at(start, 60.)), None);
        assert!(!clock.up(at(start, 60.)));
        // Left a minute later: the 8 seconds again.
        assert!(clock.hover(false, at(start, 62.)));
        assert_eq!(clock.wait(at(start, 62.)), Some(Duration::from_secs(8)));
        assert!(!clock.up(at(start, 69.)));
        assert!(clock.up(at(start, 70.)));
    }

    #[test]
    fn after_the_pointer_leaves_there_are_a_few_seconds_at_least() {
        let start = Instant::now();
        let mut clock = NoticeClock::default();
        clock.start(false, Duration::from_secs(5), start);
        clock.hover(true, at(start, 4.5));
        assert!(clock.hover(false, at(start, 30.)));
        assert_eq!(clock.wait(at(start, 30.)), Some(AFTER_HOVER));
    }

    #[test]
    fn a_kept_notice_never_runs_out() {
        let start = Instant::now();
        let mut clock = NoticeClock::default();
        clock.start(true, Duration::from_secs(5), start);
        assert!(clock.kept());
        assert_eq!(clock.wait(start), None);
        assert!(!clock.up(at(start, 3600.)));
        assert!(!clock.hover(true, at(start, 1.)));
        assert!(!clock.hover(false, at(start, 2.)));
        assert!(!clock.up(at(start, 3600.)));
    }

    #[test]
    fn hovering_twice_or_leaving_twice_changes_nothing() {
        let start = Instant::now();
        let mut clock = NoticeClock::default();
        clock.start(false, Duration::from_secs(10), start);
        clock.hover(true, at(start, 1.));
        clock.hover(true, at(start, 5.));
        assert!(clock.hover(false, at(start, 6.)));
        assert!(!clock.hover(false, at(start, 7.)));
        assert_eq!(clock.wait(at(start, 6.)), Some(Duration::from_secs(9)));
    }
}

#[cfg(test)]
#[path = "notices_tests.rs"]
mod window_tests;

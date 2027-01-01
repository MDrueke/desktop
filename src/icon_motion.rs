//! The short move an action's icon makes as the action is done, from its key as from its
//! button: the star pops, Done's tick lands, the bin shakes, the clock turns, and the plane
//! leaves the Undo pill with the message. Once, under half a second, and not at all with
//! Reduce motion; nothing waits for it, and nothing moves under the pointer alone.

use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, Context, IntoElement, Svg, Transformation, ease_out_quint,
    point, size,
};

use super::{Nimbra, ThreadKey};
use crate::ui::to_screen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Star,
    Done,
    Trash,
    Snooze,
    /// A message on its way, which Undo can't stop any more.
    Sent,
}

/// Where an icon is at some point of its move, off its place: to the right and down in
/// points, turned clockwise in degrees, and its size and opacity against its own.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    x: f32,
    y: f32,
    turn: f32,
    size: f32,
    alpha: f32,
}

/// In its place.
const REST: Pose = Pose {
    x: 0.,
    y: 0.,
    turn: 0.,
    size: 1.,
    alpha: 1.,
};

impl Pose {
    fn toward(self, to: Pose, by: f32) -> Pose {
        let mix = |from: f32, to: f32| from + (to - from) * by;
        Pose {
            x: mix(self.x, to.x),
            y: mix(self.y, to.y),
            turn: mix(self.turn, to.turn),
            size: mix(self.size, to.size),
            alpha: mix(self.alpha, to.alpha),
        }
    }

    fn transformation(self) -> Transformation {
        Transformation::rotate(gpui::radians(self.turn.to_radians()))
            .with_scaling(size(self.size, self.size))
            .with_translation(point(to_screen(self.x), to_screen(self.y)))
            .with_alpha(self.alpha)
    }
}

impl Act {
    fn lasts(self) -> Duration {
        Duration::from_millis(match self {
            Act::Star | Act::Trash => 320,
            Act::Done => 280,
            Act::Snooze | Act::Sent => 450,
        })
    }

    /// How far along its poses it is, `time` being the share of its time gone by.
    fn way(self, time: f32) -> f32 {
        match self {
            // Slowing down, its swings would all be in the first few frames, too quick to see.
            Act::Trash => time,
            _ => ease_out_quint()(time),
        }
    }

    /// The poses it goes through, each at its share of the way.
    fn poses(self) -> &'static [(f32, Pose)] {
        const fn turned(turn: f32) -> Pose {
            Pose { turn, ..REST }
        }
        const fn sized(size: f32, turn: f32, alpha: f32) -> Pose {
            Pose {
                size,
                turn,
                alpha,
                ..REST
            }
        }
        const AWAY: Pose = Pose {
            x: 14.,
            y: -14.,
            alpha: 0.,
            ..REST
        };
        match self {
            Act::Star => {
                const {
                    &[
                        (0., sized(0.6, -20., 1.)),
                        (0.45, sized(1.25, 6., 1.)),
                        (1., REST),
                    ]
                }
            }
            Act::Done => {
                const {
                    &[
                        (0., sized(0.4, 0., 0.)),
                        (0.5, sized(1.2, 0., 1.)),
                        (1., REST),
                    ]
                }
            }
            Act::Trash => {
                const {
                    &[
                        (0., REST),
                        (0.25, turned(-12.)),
                        (0.55, turned(9.)),
                        (1., REST),
                    ]
                }
            }
            Act::Snooze => const { &[(0., REST), (1., turned(360.))] },
            // It does not come back: the message is gone.
            Act::Sent => const { &[(0., REST), (1., AWAY)] },
        }
    }

    fn pose(self, way: f32) -> Pose {
        let poses = self.poses();
        let next = poses.iter().position(|(at, _)| *at > way);
        let Some(next) = next.filter(|next| *next > 0) else {
            // At the start, or at the end.
            return poses[next.map_or(poses.len() - 1, |_| 0)].1;
        };
        let ((from_at, from), (to_at, to)) = (poses[next - 1], poses[next]);
        from.toward(to, (way - from_at) / (to_at - from_at))
    }
}

/// An icon's move under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Motion {
    act: Act,
    /// Counts the moves: each new one starts from its beginning.
    turn: usize,
}

impl Motion {
    /// The plane leaving the Undo pill, which each message has its own of.
    pub(super) const SENT: Motion = Motion {
        act: Act::Sent,
        turn: 0,
    };
}

/// `glyph`, making its `motion` if it has one.
pub(super) fn with_motion(glyph: Svg, motion: Option<Motion>) -> AnyElement {
    let Some(Motion { act, turn }) = motion else {
        return glyph.into_any_element();
    };
    if crate::system::reduces_motion() {
        return glyph
            .with_transformation(act.pose(1.).transformation())
            .into_any_element();
    }
    glyph
        .with_animation(
            ("icon-motion", turn),
            Animation::new(act.lasts()),
            move |glyph, time| glyph.with_transformation(act.pose(act.way(time)).transformation()),
        )
        .into_any_element()
}

/// The last action done on conversations, whose icons move for it.
#[derive(Default)]
pub(super) struct Moves {
    last: Option<(Act, Instant)>,
    /// What it was done to: only their own icons move.
    threads: Vec<ThreadKey>,
    turn: usize,
}

impl Moves {
    pub(super) fn start(&mut self, act: Act, threads: Vec<ThreadKey>) {
        self.last = Some((act, Instant::now()));
        self.threads = threads;
        self.turn += 1;
    }

    /// `act`'s move, while it lasts: for a button that stays as the next conversation opens.
    pub(super) fn of(&self, act: Act) -> Option<Motion> {
        // A frame or two more than it lasts, as it starts with the first frame drawn.
        const SLACK: Duration = Duration::from_millis(100);
        let (last, at) = self.last?;
        (last == act && at.elapsed() < act.lasts() + SLACK).then_some(Motion {
            act,
            turn: self.turn,
        })
    }

    /// `act`'s move, for the icon of a conversation it was done to.
    pub(super) fn on(&self, act: Act, thread: &ThreadKey) -> Option<Motion> {
        self.of(act).filter(|_| self.threads.contains(thread))
    }
}

impl Nimbra {
    /// The icons of `act` move, for `rows`.
    pub(super) fn move_icons(&mut self, act: Act, rows: &[usize], cx: &mut Context<Self>) {
        let rows = rows.iter().filter_map(|&row| self.mails.get(row));
        let threads: Vec<_> = rows.map(|mail| self.thread_key(mail)).collect();
        if threads.is_empty() {
            return;
        }
        self.icon_moves.start(act, threads);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACTS: [Act; 5] = [Act::Star, Act::Done, Act::Trash, Act::Snooze, Act::Sent];

    #[test]
    fn an_icon_ends_in_its_place_and_the_plane_goes() {
        for act in ACTS {
            let end = act.pose(1.);
            if act == Act::Sent {
                assert_eq!(end.alpha, 0.);
            } else {
                // A full turn is where it began.
                let turn = end.turn % 360.;
                assert_eq!(Pose { turn, ..end }, REST, "{act:?}");
            }
            assert!(act.lasts() < Duration::from_millis(500), "{act:?}");
        }
    }

    #[test]
    fn a_move_never_jumps() {
        for act in ACTS {
            for step in 0..100 {
                let (a, b) = (
                    act.pose(step as f32 / 100.),
                    act.pose((step + 1) as f32 / 100.),
                );
                assert!((a.turn - b.turn).abs() < 5., "{act:?} at {step}");
                assert!((a.size - b.size).abs() < 0.05, "{act:?} at {step}");
                assert!((a.x - b.x).abs() < 1., "{act:?} at {step}");
                assert!((a.y - b.y).abs() < 1., "{act:?} at {step}");
                assert!((a.alpha - b.alpha).abs() < 0.05, "{act:?} at {step}");
            }
        }
    }

    #[test]
    fn the_bin_shakes_long_enough_to_be_seen() {
        let frames = (Act::Trash.lasts().as_secs_f32() * 60.) as usize;
        let turned = |frame: &usize| {
            let time = *frame as f32 / frames as f32;
            Act::Trash.pose(Act::Trash.way(time)).turn.abs() > 4.
        };
        // Of the 19 it is drawn for.
        assert!((0..=frames).filter(turned).count() >= 10);
    }

    #[test]
    fn each_key_moves_its_icon() {
        use crate::app::app_tests::{open_the_top, signed_in};
        use nimbra_core::testing::Fake;
        let fake = Fake::new("me@example.com");
        for (id, at) in [("a", 3_000), ("b", 2_000), ("c", 1_000)] {
            fake.add(Fake::thread(id, &["INBOX"], at));
        }
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        open_the_top(cx);
        assert!(nimbra.read_with(cx, |n, _| n.icon_moves.last.is_none()));
        for (key, act) in [
            ("s", Act::Star),
            ("e", Act::Done),
            ("backspace", Act::Trash),
            ("h", Act::Snooze),
        ] {
            cx.simulate_keystrokes(key);
            cx.run_until_parked();
            let last = nimbra.read_with(cx, |n, _| n.icon_moves.last.map(|(act, _)| act));
            assert_eq!(last, Some(act), "{key}");
        }
        // H again closes the menu: nothing more moves.
        let turn = nimbra.read_with(cx, |n, _| n.icon_moves.turn);
        cx.update(|window, cx| nimbra.update(cx, |n, cx| n.open_snooze(None, window, cx)));
        assert_eq!(nimbra.read_with(cx, |n, _| n.icon_moves.turn), turn);
    }

    #[test]
    fn only_what_was_acted_on_moves() {
        let key = |id: &str| (id.to_string(), "me@example.com".to_string());
        let mut moves = Moves::default();
        assert_eq!(moves.of(Act::Star), None);
        moves.start(Act::Star, vec![key("a")]);
        let first = moves.on(Act::Star, &key("a"));
        assert!(first.is_some());
        assert_eq!(moves.on(Act::Star, &key("b")), None);
        assert_eq!(moves.of(Act::Done), None);
        moves.start(Act::Star, vec![key("a")]);
        assert_ne!(moves.on(Act::Star, &key("a")), first, "it starts again");
    }
}

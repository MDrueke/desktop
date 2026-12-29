//! The Spaces' pages over the sidebar (`space_pager.rs` decides, this draws and runs them).
//!
//! While two fingers swipe across the sidebar its rows follow them, with the next Space's
//! (or the one before's) beside them, and the sidebar's tint blends between the two Spaces'
//! by how far the pages are. The Space is switched as soon as the fingers lift (the target
//! is known then); the pages settle on it after. A Space beside the one shown is drawn by
//! the sidebar's own code, with what it reads of the Space shown swapped for that Space's
//! (`PageScope`): its landing account and mailbox, their labels and counts, its every-
//! account labels and its scroll. Those are made once, when a swipe starts (and kept while
//! nothing they come from changed), never on each frame.
//!
//! A click on the switcher, ⌃1 to ⌃9, the palette or a notification switch at once too, and
//! the rows slide there on the same spring (`Pager::slide`): the Space left's page goes out
//! beside the new one's, made as the switch is (`ensure_page`) so the first frame has it,
//! and the tint blends by how far it has come in. Reduce Motion: no spring and no slide.

use super::*;
use crate::space_pager::{Outcome, tint_between};
use crate::swipe::Phase;
use std::time::Instant;

/// What the sidebar reads that belongs to the Space shown, for another Space: swapped in
/// (`swap_scope`) to draw its page, then swapped back.
pub(super) struct PageScope {
    /// What it was made from (`page_key`): made again when that changes.
    key: u64,
    active_space: String,
    account_id: String,
    mailbox: View,
    labels: Vec<mail::Label>,
    counts: HashMap<String, (u32, u32)>,
    every_labels: Vec<nimbra_core::listing::NamedLabel>,
    query: String,
    pane: Pane,
    scroll: gpui::ScrollHandle,
    tops: super::sidebar_docks::Tops,
}

/// The pages beside the Space shown, drawn this frame: how far the Space shown's page is
/// from its place, and each other page's, in pages (-1 is one page to the left).
pub(super) struct PagerFrame {
    shown: f32,
    others: Vec<(f32, usize, AnyElement)>,
}

/// A page's element id, from its Space's id: the same whichever place the Space is at, so
/// the page shown keeps its state when a swipe starts or ends around it.
pub(crate) fn page_id(space: &str) -> usize {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    space.hash(&mut hasher);
    hasher.finish() as usize
}

impl PagerFrame {
    /// The Space shown's page's offset (tests).
    #[cfg(test)]
    pub(super) fn shown_at(&self) -> f32 {
        self.shown
    }

    /// The other pages' offsets (tests).
    #[cfg(test)]
    pub(super) fn others_at(&self) -> Vec<f32> {
        self.others.iter().map(|(offset, _, _)| *offset).collect()
    }

    /// The page shown (`page`, already drawn) and the others, side by side, `width` each,
    /// moved by where the pages are. The others take no clicks: they are only seen.
    pub(super) fn compose(self, page: AnyElement, width: f32) -> AnyElement {
        let place = move |offset: f32, el: AnyElement| {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(dp(offset * width))
                .w(dp(width))
                .flex()
                .flex_col()
                .child(el)
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .overflow_hidden()
            .child(place(self.shown, page))
            .children(self.others.into_iter().map(|(offset, id, el)| {
                place(offset, el)
                    .id(("space-page", id))
                    .child(div().absolute().inset_0().occlude())
            }))
            .into_any_element()
    }
}

/// How long a switch took to its first frame, and the frames of a swipe: counted only in
/// debug builds, and logged without names.
#[derive(Default)]
pub(super) struct SwipePerf {
    switched: Option<Instant>,
    frames: u32,
    build: std::time::Duration,
    build_max: std::time::Duration,
    gap_max: std::time::Duration,
    first: Option<Instant>,
    last: Option<Instant>,
}

impl Nimbra {
    /// The Space shown's place in the switcher.
    pub(super) fn space_index(&self) -> usize {
        let id = self.settings.active_space_id();
        self.settings
            .spaces
            .iter()
            .position(|s| s.id == id)
            .unwrap_or(0)
    }

    /// The sidebar's background at `now`: the Space shown's tint, blended with the next
    /// one's by how far a swipe moved the pages, or with the Space left's by how far a
    /// switch's slide has come.
    pub(super) fn space_sidebar_at(&self, t: &Theme, now: Instant) -> Hsla {
        let spaces = &self.settings.spaces;
        let tint = |i: usize| t.space_sidebar(spaces.get(i).and_then(|s| s.color.as_deref()));
        if let Some(slid) = self.space_pager.slid_at(now) {
            return crate::theme::mixed(tint(slid.from), tint(self.space_index()), slid.fraction());
        }
        if self.space_pager.moving()
            && let Some((a, b, f)) = tint_between(self.space_pager.position_at(now), spaces.len())
        {
            return crate::theme::mixed(tint(a), tint(b), f);
        }
        tint(self.space_index())
    }

    /// Makes `id` the Space shown in the settings, for every way of switching: its scroll
    /// comes back with it, and the rows slide to it from the Space left's (not after a
    /// swipe, whose pages are already there, nor with Reduce Motion).
    pub(super) fn show_space(&mut self, id: &str) {
        let left = self.settings.active_space_id().to_string();
        if left == id {
            return;
        }
        let now = Instant::now();
        let from = self.space_index();
        // Each Space keeps where its sidebar was scrolled to.
        let scroll = self.space_scrolls.remove(id).unwrap_or_default();
        let kept = std::mem::replace(&mut self.sidebar_scroll, scroll);
        self.space_scrolls.insert(left, kept);
        self.sidebar_glide = None;
        self.settings.switch_space(id);
        let to = self.space_index();
        let instant = crate::system::reduces_motion() || !self.spaces_shown();
        // The page going out, made now as it was left, for the slide's first frame.
        if let Some(out) = self.space_pager.slide(from, to, instant, now)
            && let Some(out) = self.settings.spaces.get(out).map(|s| s.id.clone())
        {
            self.ensure_page(&out);
        }
        self.space_pager.sync(to);
        // Its item in the switcher in view, however it was switched to.
        self.space_band_scroll.reveal(to);
        if cfg!(debug_assertions) {
            self.swipe_perf.switched = Some(now);
        }
    }

    /// What the sidebar of the Space `id` is made from: when it changes, its page is made
    /// again (`page_scope`).
    fn page_key(&self, id: &str) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        id.hash(&mut hasher);
        for account in self.settings.accounts_in_space(id) {
            account.id.hash(&mut hasher);
            let labels = self.labels_of(&account.id);
            (labels.as_ptr() as usize, labels.len()).hash(&mut hasher);
            if let Some(counts) = self.account_counts.get(&account.id) {
                counts.len().hash(&mut hasher);
                counts
                    .values()
                    .fold(0u64, |sum, (u, t)| sum + u64::from(*u) + u64::from(*t))
                    .hash(&mut hasher);
            }
        }
        if let Some(place) = self.space_places.get(id) {
            (&place.account, place.view, &place.label, &place.every_label).hash(&mut hasher);
        }
        (self.is_demo(), self.mailbox.number(), self.labels.len()).hash(&mut hasher);
        hasher.finish()
    }

    /// The Space `id`'s sidebar as switching to it would show it: its landing (`landing`),
    /// that account's labels and counts, its accounts' labels by name, and its scroll.
    fn page_scope(&self, id: &str, key: u64) -> PageScope {
        let preferred = self
            .settings
            .default_account()
            .filter(|a| self.settings.space_of(a) == id)
            .map(str::to_string);
        // The sample without its Spaces' own mail: only the scope changes. With it, where
        // the sample Space opens (`sample_landing`).
        let sample = self.sample_with_spaces().then(|| self.sample_landing(id));
        let landing = (!self.is_demo())
            .then(|| {
                spaces::landing(
                    &self.settings,
                    id,
                    self.space_places.get(id),
                    preferred.as_deref(),
                )
            })
            .flatten();
        let account_id = match (&landing, &sample) {
            (Some(l), _) => l.account.clone(),
            (None, Some((account, _))) => account.clone(),
            (None, None) => self.account_id.clone(),
        };
        let labels = self.labels_of(&account_id).to_vec();
        let counts = if account_id == self.account_id {
            self.counts.clone()
        } else {
            self.account_counts
                .get(&account_id)
                .cloned()
                .unwrap_or_default()
        };
        let every_labels = nimbra_core::listing::labels_by_name(
            self.settings
                .accounts_in_space(id)
                .map(|a| (a.id.as_str(), self.labels_of(&a.id))),
        );
        let mailbox = match &landing {
            None => sample.map_or(self.mailbox, |(_, view)| view),
            Some(landing) => match (&landing.view, &landing.place) {
                (Some(view), _) => *view,
                (None, Some(place)) => {
                    let label = place
                        .label
                        .as_ref()
                        .and_then(|l| labels.iter().position(|x| &x.id == l))
                        .map(View::Label);
                    let every = place.every_label.as_ref().and_then(|name| {
                        let name = name.to_lowercase();
                        every_labels
                            .iter()
                            .position(|l| l.name.to_lowercase() == name)
                            .map(|i| View::every(View::Label(i)))
                    });
                    label.or(every).unwrap_or(View::Inbox)
                }
                (None, None) => View::Inbox,
            },
        };
        PageScope {
            key,
            active_space: id.to_string(),
            account_id,
            mailbox,
            labels,
            counts,
            every_labels,
            query: String::new(),
            pane: Pane::List,
            scroll: self.space_scrolls.get(id).cloned().unwrap_or_default(),
            tops: Default::default(),
        }
    }

    /// Swaps the Space shown's state with a page's: twice puts it back.
    pub(super) fn swap_scope(&mut self, scope: &mut PageScope) {
        use std::mem::swap;
        swap(&mut self.settings.active_space, &mut scope.active_space);
        swap(&mut self.account_id, &mut scope.account_id);
        swap(&mut self.mailbox, &mut scope.mailbox);
        swap(&mut self.labels, &mut scope.labels);
        swap(&mut self.counts, &mut scope.counts);
        swap(&mut self.every_labels, &mut scope.every_labels);
        swap(&mut self.query, &mut scope.query);
        swap(&mut self.pane, &mut scope.pane);
        swap(&mut self.sidebar_scroll, &mut scope.scroll);
        swap(&mut self.sidebar_tops, &mut scope.tops);
        self.sidebar_preview = !self.sidebar_preview;
    }

    /// The pages of the Spaces before and after the one shown, made now if what they come
    /// from changed: when a swipe starts, so its first frame has them.
    pub(super) fn warm_space_pages(&mut self) {
        let index = self.space_index();
        let spaces = &self.settings.spaces;
        let near: Vec<String> = [index.checked_sub(1), Some(index + 1)]
            .into_iter()
            .flatten()
            .filter_map(|i| spaces.get(i).map(|s| s.id.clone()))
            .collect();
        for id in near {
            self.ensure_page(&id);
        }
        // Spaces gone or renamed away.
        let ids: Vec<&str> = self.settings.spaces.iter().map(|s| s.id.as_str()).collect();
        self.space_pages.retain(|id, _| ids.contains(&id.as_str()));
    }

    fn ensure_page(&mut self, id: &str) {
        let key = self.page_key(id);
        if self.space_pages.get(id).is_none_or(|page| page.key != key) {
            let scope = self.page_scope(id, key);
            self.space_pages.insert(id.to_string(), scope);
        }
    }

    /// This frame's pages beside the Space shown, while they move; `None` at rest.
    pub(super) fn pager_frame(&mut self, t: &Theme, cx: &mut Context<Self>) -> Option<PagerFrame> {
        if !self.spaces_shown() || !self.space_pager.moving() {
            return None;
        }
        let now = Instant::now();
        if let Some(slid) = self.space_pager.slid_at(now) {
            // A switch's slide: the Space left's page beside the one shown, and no other.
            let mut others = Vec::new();
            if slid.left.abs() < 1.0
                && let Some(id) = self.settings.spaces.get(slid.from).map(|s| s.id.clone())
                && let Some(page) = self.page_of(&id, t, cx)
            {
                others.push((slid.left, page_id(&id), page));
            }
            return Some(PagerFrame {
                shown: slid.shown,
                others,
            });
        }
        let position = self.space_pager.position_at(now);
        let index = self.space_index();
        let last = self.settings.spaces.len().checked_sub(1)?;
        let (lo, hi) = (
            position.floor().clamp(0.0, last as f32) as usize,
            position.ceil().clamp(0.0, last as f32) as usize,
        );
        let mut others = Vec::new();
        for i in lo..=hi {
            if i == index || (i as f32 - position).abs() >= 1.0 {
                continue;
            }
            let id = self.settings.spaces[i].id.clone();
            if let Some(page) = self.page_of(&id, t, cx) {
                others.push((i as f32 - position, page_id(&id), page));
            }
        }
        Some(PagerFrame {
            shown: index as f32 - position,
            others,
        })
    }

    /// The Space `id`'s page, drawn from its `PageScope`: made when the swipe started or
    /// the switch was made; only a Space never warmed is made here.
    fn page_of(&mut self, id: &str, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.space_pages.contains_key(id) {
            self.ensure_page(id);
        }
        let mut scope = self.space_pages.remove(id)?;
        self.swap_scope(&mut scope);
        let (page, _) = self.sidebar_page(t, cx);
        self.swap_scope(&mut scope);
        self.space_pages.insert(id.to_string(), scope);
        Some(page)
    }

    /// A trackpad or wheel event over the sidebar's rows, before they scroll. Whether the
    /// Spaces' pager took it (the rows must not scroll with it).
    pub(super) fn space_scroll(
        &mut self,
        event: &gpui::ScrollEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.spaces_shown() || self.window_covered() || self.space_menu.is_some() {
            return false;
        }
        let now = Instant::now();
        let pages = self.settings.spaces.len();
        let index = self.space_index();
        match event.delta {
            // A mouse's wheel: sideways, a Space a burst.
            gpui::ScrollDelta::Lines(lines) => {
                if lines.x.abs() <= lines.y.abs() {
                    return false;
                }
                let line = 20.;
                if let Some(step) = self.space_pager.wheel(lines.x * line, lines.y * line, now) {
                    let to = (index as isize + step as isize).clamp(0, pages as isize - 1);
                    if to as usize != index {
                        let id = self.settings.spaces[to as usize].id.clone();
                        self.switch_space(&id, cx);
                    }
                }
                true
            }
            gpui::ScrollDelta::Pixels(delta) => {
                let phase = match event.touch_phase {
                    gpui::TouchPhase::Started => Phase::Started,
                    gpui::TouchPhase::Moved => Phase::Moved,
                    gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => Phase::Ended,
                };
                let (dx, dy) = (from_screen(delta.x), from_screen(delta.y));
                self.space_step(phase, dx, dy, now, cx)
            }
        }
    }

    /// One step of a trackpad gesture over the sidebar, in points (`space_scroll`).
    pub(super) fn space_step(
        &mut self,
        phase: Phase,
        dx: f32,
        dy: f32,
        now: Instant,
        cx: &mut Context<Self>,
    ) -> bool {
        let pages = self.settings.spaces.len();
        let index = self.space_index();
        // Fingers down: the Spaces beside are made ready before they can show.
        if phase == Phase::Started {
            self.warm_space_pages();
        }
        let instant = crate::system::reduces_motion();
        let unit = self.side_w();
        let was_moving = self.space_pager.moving();
        let outcome = self
            .space_pager
            .scroll(phase, dx, dy, unit, index, pages, instant, now);
        match outcome {
            Outcome::Pass => false,
            Outcome::Taken => {
                if self.space_pager.moving() || was_moving {
                    self.sidebar_moved(cx);
                }
                true
            }
            Outcome::Scroll(y) => {
                // What was held back, as the rows would have scrolled.
                let at = self.sidebar_scroll.offset();
                self.sidebar_scroll
                    .set_offset(gpui::point(at.x, at.y + to_screen(y)));
                self.notify_sidebar(cx);
                true
            }
            Outcome::Land(target) => {
                if target != index
                    && let Some(id) = self.settings.spaces.get(target).map(|s| s.id.clone())
                {
                    self.switch_space(&id, cx);
                    // The Space left is now the page beside, as it was left.
                    self.warm_space_pages();
                }
                self.sidebar_moved(cx);
                true
            }
        }
    }

    /// The pages moved: the sidebar alone is drawn again, or the window when the sidebar
    /// floats (its panel has the tint).
    fn sidebar_moved(&self, cx: &mut Context<Self>) {
        if self.sidebar_floats() {
            cx.notify();
        } else {
            self.notify_sidebar(cx);
        }
    }

    /// After the sidebar is drawn: the next frame while its pages or tint move, and (debug
    /// builds) how long it took.
    pub(super) fn space_frame(
        &mut self,
        built: std::time::Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = Instant::now();
        let moving = self.space_pager.tick(now);
        if moving {
            let floats = self.sidebar_floats();
            let target = if floats {
                None
            } else {
                self.panes.as_ref().map(|p| p.sidebar.downgrade())
            };
            let nimbra = cx.entity().downgrade();
            window.on_next_frame(move |_, cx| match target {
                Some(sidebar) => {
                    sidebar.update(cx, |_, cx| cx.notify()).ok();
                }
                None => {
                    nimbra.update(cx, |_, cx| cx.notify()).ok();
                }
            });
        }
        if cfg!(debug_assertions) {
            self.measure_frame(moving, built, now, window);
        }
    }

    /// Debug builds: the time from a switch to its first frame, and a swipe's frames.
    fn measure_frame(
        &mut self,
        moving: bool,
        built: std::time::Duration,
        now: Instant,
        window: &mut Window,
    ) {
        let perf = &mut self.swipe_perf;
        if let Some(switched) = perf.switched.take() {
            // Drawn: the window's next frame starts once this one is on screen.
            window.on_next_frame(move |_, _| {
                eprintln!(
                    "nimbra: space switch drawn in {:.1} ms",
                    switched.elapsed().as_secs_f64() * 1000.
                );
            });
        }
        if moving {
            if let Some(last) = perf.last {
                perf.gap_max = perf.gap_max.max(now.saturating_duration_since(last));
            }
            perf.first.get_or_insert(now);
            perf.last = Some(now);
            perf.frames += 1;
            perf.build += built;
            perf.build_max = perf.build_max.max(built);
        } else if perf.frames > 0 {
            let span = perf
                .last
                .zip(perf.first)
                .map_or(0., |(l, f)| l.saturating_duration_since(f).as_secs_f64());
            let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.;
            eprintln!(
                "nimbra: space swipe {} frames in {:.0} ms ({:.0} fps), sidebar built in {:.2} ms on average, {:.2} ms at most, longest gap {:.1} ms",
                perf.frames,
                span * 1000.,
                if span > 0. {
                    f64::from(perf.frames - 1) / span
                } else {
                    0.
                },
                ms(perf.build) / f64::from(perf.frames),
                ms(perf.build_max),
                ms(perf.gap_max),
            );
            *perf = SwipePerf::default();
        }
    }
}

impl Nimbra {
    /// Debug builds (`NIMBRA_SCREEN=space-swipe-play`): plays swipes over the sidebar as a
    /// trackpad sends them (an event every 8 ms), then switches with keys, so the log has
    /// their timings.
    pub(super) fn play_space_swipes(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let timer = cx.background_executor().clone();
            let wait = |ms: u64| timer.timer(std::time::Duration::from_millis(ms));
            let step = |phase: Phase, dx: f32, cx: &mut gpui::AsyncApp| {
                this.update(cx, |this, cx| {
                    this.space_step(phase, dx, 0., Instant::now(), cx);
                })
                .ok();
            };
            wait(3000).await;
            // Across to the next Space, and back, slow and flicked.
            for (dx, steps) in [(-8.0, 26), (8.0, 26), (-24.0, 6), (24.0, 6)] {
                step(Phase::Started, 0., cx);
                for _ in 0..steps {
                    wait(8).await;
                    step(Phase::Moved, dx, cx);
                }
                wait(8).await;
                step(Phase::Ended, 0., cx);
                wait(1200).await;
            }
            for by in [1, 1, -1, -1] {
                this.update(cx, |this, cx| this.step_space(by, cx)).ok();
                wait(800).await;
            }
        })
        .detach();
    }
}

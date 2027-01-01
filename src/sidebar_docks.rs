//! The titles of the sidebar's sections stay in view: one scrolled past docks at the top, one
//! still to come at the bottom, in order, and a click on a docked title scrolls to its
//! section. The rows between are cut where the docked titles start, rather than covered, as
//! the sidebar can be see-through. Settings › Appearance › Sidebar turns it off.

use super::*;
use crate::ui::{from_screen, to_screen};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

/// A docked title's height.
pub(super) const DOCK_H: f32 = 26.;
/// A title's own height, its room for the keyboard's ring with it.
const TITLE_H: f32 = 18.;
/// From the top of a docked title to the title itself: in the middle.
const DOCK_PAD: f32 = (DOCK_H - TITLE_H) / 2.;
/// The share of the sidebar docked titles take at most: in a lower window none dock.
const MOST: f32 = 1. / 3.;

/// Where each section's title is, from the top of what scrolls (design points), as the
/// sidebar was last laid out.
pub(super) type Tops = Rc<RefCell<HashMap<&'static str, f32>>>;

/// The sidebar scrolling to a section's title (`Nimbra::go_to_section`).
pub(super) struct Glide {
    key: &'static str,
    began: Instant,
    from: gpui::Pixels,
    /// Where it last scrolled to: anywhere else now, something else scrolled it.
    at: gpui::Pixels,
    /// The frames drawn since it got there and its section stopped unfolding.
    rested: usize,
}

/// How many titles dock at the top and at the bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Docks {
    pub above: usize,
    pub below: usize,
}

/// Whether `titles` titles dock at all in a sidebar `view` tall.
fn fits(titles: usize, view: f32) -> bool {
    titles > 0 && titles as f32 * DOCK_H <= view * MOST
}

/// The titles at `tops` that dock with the sidebar, `view` tall, scrolled `scroll` down. Each
/// docks just as it gets to its place among the docked ones, so it never jumps.
fn docks(tops: &[f32], scroll: f32, view: f32) -> Docks {
    let n = tops.len();
    if !fits(n, view) {
        return Docks::default();
    }
    // Less than half a point is a rounding, not a scroll.
    let above = |(i, top): (usize, &f32)| top - scroll < i as f32 * DOCK_H + DOCK_PAD - 0.5;
    let below =
        |(i, top): (usize, &f32)| top - scroll > view - (n - i) as f32 * DOCK_H + DOCK_PAD + 0.5;
    let above = tops.iter().enumerate().take_while(|t| above(*t)).count();
    let below = tops
        .iter()
        .enumerate()
        .rev()
        .take_while(|t| below(*t))
        .count();
    Docks {
        above,
        below: below.min(n - above),
    }
}

/// How far down the sidebar is scrolled with title `i`, at `top`, right where it docks: its
/// section starts there. The first one's is the very top, with what is over it.
fn scroll_to(i: usize, top: f32) -> f32 {
    if i == 0 {
        0.
    } else {
        (top - i as f32 * DOCK_H - DOCK_PAD).max(0.)
    }
}

/// How deep the rows may fade under the docked titles and over those at the bottom: never
/// over a title about to dock there.
fn fades(tops: &[f32], docks: Docks, scroll: f32, view: f32) -> (f32, f32) {
    let shown = &tops[docks.above..tops.len() - docks.below];
    let top = shown
        .first()
        .map_or(f32::MAX, |top| top - scroll - docks.above as f32 * DOCK_H);
    let bottom = shown.last().map_or(f32::MAX, |top| {
        view - docks.below as f32 * DOCK_H - (top + TITLE_H - scroll)
    });
    (top.max(0.), bottom.max(0.))
}

/// Notes where the title of `key` is laid out, in `tops`.
pub(super) fn note_top(
    key: &'static str,
    tops: Tops,
    scroll: gpui::ScrollHandle,
) -> impl IntoElement {
    gpui::canvas(
        move |bounds, _, _| {
            let top = bounds.top() - scroll.bounds().top() - scroll.offset().y;
            tops.borrow_mut().insert(key, from_screen(top));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

impl Nimbra {
    /// The places of `keys`' titles, once all are known.
    fn title_tops(&self, keys: &[&'static str]) -> Option<Vec<f32>> {
        let tops = self.sidebar_tops.borrow();
        keys.iter().map(|key| tops.get(key).copied()).collect()
    }

    /// How far the sidebar is scrolled down, and how tall it is. A wheel past an end leaves the
    /// offset out there until the sidebar is laid out: this is where it will be.
    fn sidebar_view(&self) -> (f32, f32) {
        let scroll = &self.sidebar_scroll;
        let end = scroll.max_offset().y.max(px(0.));
        (
            from_screen((-scroll.offset().y).clamp(px(0.), end)),
            from_screen(scroll.bounds().size.height),
        )
    }

    /// Where the sidebar's rows show: between the titles docked now. Something dragged near
    /// its top or bottom scrolls them (`drag_over_sidebar`).
    pub(super) fn undocked_view(&self) -> gpui::Bounds<gpui::Pixels> {
        let mut view = self.sidebar_scroll.bounds();
        if !self.sidebar_prefs.titles_in_view {
            return view;
        }
        let Some(tops) = self.title_tops(&self.sidebar_now().titles()) else {
            return view;
        };
        let (scroll, height) = self.sidebar_view();
        let docks = docks(&tops, scroll, height);
        let above = to_screen(docks.above as f32 * DOCK_H);
        view.origin.y += above;
        view.size.height -= above + to_screen(docks.below as f32 * DOCK_H);
        view
    }

    /// The room docked titles take at most at the top and bottom with `row` in view: those of
    /// its section and before it, and those after it (`sidebar_margins`).
    pub(super) fn docked_around(&self, row: &SidebarRow) -> (f32, f32) {
        if !self.sidebar_prefs.titles_in_view {
            return (0., 0.);
        }
        let rows = self.sidebar_now().rows();
        let title = |r: &&SidebarRow| matches!(r, SidebarRow::Section(_));
        let all = rows.iter().filter(title).count();
        if !fits(all, self.sidebar_view().1) {
            return (0., 0.);
        }
        let to = rows.iter().position(|r| r == row).unwrap_or(0);
        let before = rows[..to].iter().filter(title).count();
        let own = usize::from(title(&row));
        (before as f32 * DOCK_H, (all - before - own) as f32 * DOCK_H)
    }

    /// The sidebar's rows (`scrolled`) between the section titles docked over and under them:
    /// `titles`, in order, each by its key and name.
    pub(super) fn docked(
        &self,
        t: &Theme,
        scrolled: Stateful<Div>,
        mut titles: Vec<(&'static str, SharedString)>,
        cx: &mut Context<Self>,
    ) -> Div {
        if !self.sidebar_prefs.titles_in_view {
            titles.clear();
        }
        let keys: Vec<&'static str> = titles.iter().map(|(key, _)| *key).collect();
        let (scroll, view) = self.sidebar_view();
        let (shown, fade) = match self.title_tops(&keys) {
            Some(tops) => {
                let shown = docks(&tops, scroll, view);
                (shown, fades(&tops, shown, scroll, view))
            }
            None => (Docks::default(), (f32::MAX, f32::MAX)),
        };
        let (above, below) = (shown.above as f32 * DOCK_H, shown.below as f32 * DOCK_H);
        let faded = |room: f32| sidebar::SIDEBAR_FADE.min(room * crate::ui::zoom());
        let faded = (faded(fade.0), faded(fade.1));
        let mut rows: Vec<Option<AnyElement>> = titles
            .into_iter()
            .enumerate()
            .map(|(i, (key, title))| {
                let up = i < shown.above;
                (up || i >= keys.len() - shown.below)
                    .then(|| self.docked_title(t, key, title, up, cx).into_any_element())
            })
            .collect();
        let under: Vec<AnyElement> = rows
            .split_off(keys.len() - shown.below)
            .into_iter()
            .flatten()
            .collect();
        let over: Vec<AnyElement> = rows.into_iter().flatten().collect();
        let fade_below = self.band_shown() || shown.below > 0;
        // The scrolled rows keep their size and place, and only this shows of them.
        let rows = div()
            .absolute()
            .left_0()
            .right_0()
            .top(dp(above))
            .bottom(dp(below))
            .overflow_hidden()
            .child(
                scrolled
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(dp(-above))
                    .bottom(dp(-below)),
            )
            .child(crate::erase::fade(
                faded.0,
                sidebar::SIDEBAR_CLEAR,
                t.sidebar,
                self.sidebar_scroll.clone(),
            ))
            // Over the Space switcher, which has no line above it as the footer has,
            // and over docked titles: the rows still below fade out there too.
            .when(fade_below, |d| {
                d.child(crate::erase::fade_at(
                    crate::erase::Edge::Bottom,
                    faded.1,
                    sidebar::SIDEBAR_CLEAR,
                    t.sidebar,
                    self.sidebar_scroll.clone(),
                ))
            });
        // The desktop picture on both fades too (`wallpaper_windows`).
        #[cfg(target_os = "windows")]
        let rows = {
            use crate::erase::Edge;
            let glass = |edge, height| {
                let scroll = self.sidebar_scroll.clone();
                crate::wallpaper_windows::fade(edge, height, sidebar::SIDEBAR_CLEAR, scroll)
            };
            rows.children(glass(Edge::Top, faded.0))
                .when(fade_below, |d| d.children(glass(Edge::Bottom, faded.1)))
        };
        div()
            .relative()
            .flex_1()
            .min_h(dp(0.))
            .child(rows)
            .child(div().absolute().top_0().left_0().right_0().children(over))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .children(under),
            )
            .child(self.docks_checked(keys, shown))
    }

    /// Once the sidebar is laid out: draws it again if other titles dock now than were drawn
    /// (`shown`), as after a section folded or the window changed its size.
    fn docks_checked(&self, keys: Vec<&'static str>, shown: Docks) -> impl IntoElement + use<> {
        let (tops, scroll) = (self.sidebar_tops.clone(), self.sidebar_scroll.clone());
        gpui::canvas(
            move |_, window, _| {
                let tops = tops.borrow();
                let tops: Option<Vec<f32>> = keys.iter().map(|k| tops.get(k).copied()).collect();
                let now = docks(
                    &tops.unwrap_or_default(),
                    from_screen(-scroll.offset().y),
                    from_screen(scroll.bounds().size.height),
                );
                if now != shown {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
    }

    /// A section's title docked at the top (`up`) or bottom, drawn as the title itself, with
    /// an arrow to where its section is. Only the title itself is there for a screen reader.
    fn docked_title(
        &self,
        t: &Theme,
        key: &'static str,
        title: SharedString,
        up: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let bright = t.text2;
        div()
            .id(("docked-section", sidebar::view_key_for_section(key)))
            .debug_selector(move || format!("docked-{key}"))
            .group("docked")
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .h(dp(DOCK_H))
            .px(dp(SIDEBAR_INSET + 10.))
            .cursor_pointer()
            .child(
                crate::ui::overline(title, t.text3)
                    .group_hover("docked", move |s| s.text_color(bright)),
            )
            .child(
                icon(if up { "up" } else { "down" }, 11., t.text3)
                    .group_hover("docked", move |s| s.text_color(bright)),
            )
            // A nested label dropped on the Labels' title goes back to the top here too.
            .when(crate::keyboard::lists_labels(key) && !self.is_demo(), |d| {
                self.unnest_on(d, key, t.hover, cx)
            })
            // The wheel over it scrolls the rows, as beside it.
            .on_scroll(cx.listener(|this, event: &gpui::ScrollEvent, window, cx| {
                let scroll = &this.sidebar_scroll;
                let (now, max) = (scroll.offset(), scroll.max_offset().y.max(px(0.)));
                let by = event.delta.pixel_delta(window.line_height()).y;
                let to = (now.y + by).clamp(-max, px(0.));
                if to != now.y {
                    scroll.set_offset(gpui::point(now.x, to));
                    this.notify_sidebar(cx);
                }
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.go_to_section(key, cx)))
    }

    /// Scrolls to the section `key`, unfolded if it was folded away.
    pub(super) fn go_to_section(&mut self, key: &'static str, cx: &mut Context<Self>) {
        if self.settings.collapsed.iter().any(|k| k == key) {
            self.toggle_fold(key, cx);
        }
        let at = self.sidebar_scroll.offset().y;
        self.sidebar_glide = Some(Glide {
            key,
            began: Instant::now(),
            from: at,
            at,
            rested: 0,
        });
        self.notify_sidebar(cx);
    }

    /// As the sidebar is drawn: a step of its way to a section (`go_to_section`), and the
    /// next frame for the one after. Where it goes is looked up at each step, as the section
    /// may still unfold. Scrolled by anything else, it stops.
    pub(super) fn glide_sidebar(&mut self, window: &mut Window) {
        let Some(mut glide) = self.sidebar_glide.take() else {
            return;
        };
        let now = self.sidebar_scroll.offset();
        if (now.y - glide.at).abs() > px(1.) {
            return;
        }
        let keys = self.sidebar_now().titles();
        let (Some(i), Some(tops)) = (
            keys.iter().position(|key| *key == glide.key),
            self.title_tops(&keys),
        ) else {
            return;
        };
        let max = self.sidebar_scroll.max_offset().y.max(px(0.));
        let to = (-to_screen(scroll_to(i, tops[i]))).clamp(-max, px(0.));
        let gone = if crate::system::reduces_motion() {
            1.
        } else {
            (glide.began.elapsed().as_secs_f32() / sidebar::FOLD.as_secs_f32()).min(1.)
        };
        let y = glide.from + (to - glide.from) * super::reading::ease_in_out(gone);
        self.sidebar_scroll.set_offset(gpui::point(now.x, y));
        glide.at = y;
        if gone >= 1. && self.fold_moving(glide.key).is_none() {
            glide.rested += 1;
        }
        // Unfolded rows count only once they are laid out: a frame more.
        if glide.rested < 3 {
            self.sidebar_glide = Some(glide);
            self.sidebar_frame(window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Accounts, Mailbox, Folders with 40 rows and Tags, in a sidebar 500 tall.
    const TOPS: [f32; 4] = [100., 300., 600., 1850.];
    const VIEW: f32 = 500.;

    fn at(scroll: f32) -> (usize, usize) {
        let docks = docks(&TOPS, scroll, VIEW);
        (docks.above, docks.below)
    }

    #[test]
    fn titles_out_of_view_dock_at_their_end_and_every_title_always_shows() {
        assert_eq!(at(0.), (0, 2));
        assert_eq!(at(400.), (2, 1));
        assert_eq!(at(900.), (3, 1));
        assert_eq!(at(1500.), (3, 0));
        for scroll in 0..1500 {
            let scroll = scroll as f32;
            let (above, below) = at(scroll);
            // Those not docked are clear of those that are.
            for top in &TOPS[above..TOPS.len() - below] {
                let y = top - scroll;
                assert!(y >= above as f32 * DOCK_H, "{scroll}");
                assert!(y + TITLE_H <= VIEW - below as f32 * DOCK_H, "{scroll}");
            }
        }
    }

    #[test]
    fn a_title_docks_right_where_it_is() {
        // Folders gets to the third place at the top, its title in the middle of it.
        let there = scroll_to(2, TOPS[2]);
        assert_eq!(TOPS[2] - there, 2. * DOCK_H + DOCK_PAD);
        assert_eq!(at(there), (2, 1));
        assert_eq!(at(there + 1.), (3, 1));
        // The first one's section is the very top.
        assert_eq!(scroll_to(0, TOPS[0]), 0.);
    }

    #[test]
    fn none_dock_where_they_would_take_too_much_room() {
        assert_eq!(docks(&TOPS, 400., 4. * DOCK_H * 2.), Docks::default());
        assert_eq!(docks(&TOPS, 400., 0.), Docks::default());
        assert_eq!(docks(&[], 0., VIEW), Docks::default());
    }

    #[test]
    fn the_fade_ends_before_a_title_about_to_dock() {
        let scroll = scroll_to(2, TOPS[2]) - 10.;
        let docks = docks(&TOPS, scroll, VIEW);
        let (top, _) = fades(&TOPS, docks, scroll, VIEW);
        assert_eq!(top, 10. + DOCK_PAD);
    }
}

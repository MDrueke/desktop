//! Tooltips. On the Mac and Windows each is a small click-through window of its own: the
//! email and the message being written are native web views, above all GPUI draws, and
//! would cut a tooltip off where the two meet. Linux draws its web views itself, so its
//! tooltips are drawn in the window.
//!
//! GPUI still decides when one shows and goes. The view it shows is empty; that view opens
//! the window, and takes it away when GPUI lets go of it. GPUI does not always let go: when
//! the element under the pointer disappears (the sidebar sliding away) its tooltip state is
//! never freed, as it refers to itself. So the window also goes once its owner has drawn a
//! frame without that view. It never asks for one: with nothing drawn, nothing disappeared.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyView, AnyWindowHandle, App, Bounds, Context, Div, FontWeight, IntoElement, Pixels, Point,
    Render, SharedString, TextRun, Window, WindowId, div, point, prelude::*, px, size,
};

use crate::theme::{Theme, c};
use crate::ui::{dp, from_screen, kbd, shadow, to_screen};

/// See-through room around the bubble, for its shadow.
const MARGIN: f32 = 28.;
/// Between the pointer and the bubble.
const GAP: f32 = 7.;
/// A line of the label's height.
const LINE: f32 = 16.;
/// Looks that find it left out of its owner's last frame before the window goes.
const MISSES: u8 = 2;
/// How far the pointer may go before the tooltip gives up. GPUI hears nothing once the
/// pointer is over the email, so would otherwise leave it showing.
const REACH: (f32, f32) = (260., 60.);
/// Each tooltip is a window of its own (see the module).
const OWN_WINDOW: bool = cfg!(any(target_os = "macos", target_os = "windows"));

/// The widest a card's text goes before it wraps: a short line to read.
const CARD: f32 = 272.;
/// Around a card's text, at its sides and above and below.
const CARD_PADDING: (f32, f32) = (12., 9.);
/// Above and below the line between a card's two parts.
const RULE_GAP: f32 = 8.;

/// A tooltip that explains rather than names: what it is, what that means, and who or what
/// it is about under a line.
#[derive(Clone, Debug)]
pub struct Card {
    pub title: SharedString,
    pub detail: SharedString,
    /// The first is its name, the others what is known of it. Empty for none.
    pub about: Vec<SharedString>,
}

/// How a line of a card looks.
struct Look {
    size: f32,
    line: f32,
    /// Room above it.
    above: f32,
    /// What it says first: stronger than the rest, which is quieter.
    strong: bool,
}

impl Card {
    /// What a card says, each with its look: its two parts.
    fn parts(&self) -> [Vec<(SharedString, Look)>; 2] {
        let look = |size, line, above, strong| Look {
            size,
            line,
            above,
            strong,
        };
        let about = self.about.iter().enumerate().map(|(i, text)| {
            let look = if i == 0 {
                look(12., 16., 0., true)
            } else {
                look(11.5, 16., 1., false)
            };
            (text.clone(), look)
        });
        [
            vec![
                (self.title.clone(), look(13., 18., 0., true)),
                (self.detail.clone(), look(12., 17., 2., false)),
            ],
            about.collect(),
        ]
    }
}

/// What a tooltip shows.
#[derive(Clone, Debug)]
pub enum Content {
    /// A few words, and the key that does the same (empty for none).
    Label(SharedString, SharedString),
    Card(Card),
}

pub struct Tip {
    dark: bool,
    content: Content,
    popup: Option<AnyWindowHandle>,
    drawn: Rc<Drawn>,
}

/// The last frame of its window a tooltip was drawn in.
struct Drawn {
    owner: WindowId,
    frame: Cell<u64>,
}

impl Drawn {
    fn new(owner: WindowId) -> Self {
        Self {
            owner,
            frame: Cell::new(crate::ui::frames(owner)),
        }
    }

    /// It is in the frame being drawn. GPUI draws a tooltip after all else in its window, so
    /// the count goes no further in this frame.
    fn mark(&self) {
        self.frame.set(crate::ui::frames(self.owner));
    }

    /// Its window has drawn a frame without it since.
    fn left_out(&self) -> bool {
        crate::ui::frames(self.owner) != self.frame.get()
    }
}

/// Builds a tooltip that is a few words, for `ui::tip`.
pub fn label(
    dark: bool,
    label: SharedString,
    key: SharedString,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    #[cfg(test)]
    fit::note(|| Content::Label(label.clone(), crate::shortcuts::shown(&key).into()));
    move |window, cx| {
        let key = crate::shortcuts::shown(&key).into();
        show(dark, Content::Label(label.clone(), key), window, cx)
    }
}

/// Builds a tooltip that is a `Card`, as `ui::tip` does one that is a few words.
pub fn card(dark: bool, card: Card) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    #[cfg(test)]
    fit::note(|| Content::Card(card.clone()));
    move |window, cx| show(dark, Content::Card(card.clone()), window, cx)
}

fn show(dark: bool, content: Content, window: &mut Window, cx: &mut App) -> AnyView {
    let tip = cx.new(|cx| {
        cx.on_release(|tip: &mut Tip, cx| {
            if let Some(popup) = tip.popup.take() {
                cx.defer(move |cx| {
                    popup.update(cx, |_, window, _| window.remove_window()).ok();
                });
            }
        })
        .detach();
        Tip {
            dark,
            content,
            popup: None,
            drawn: Rc::new(Drawn::new(window.window_handle().window_id())),
        }
    });
    if OWN_WINDOW {
        let (weak, at) = (tip.downgrade(), window.mouse_position());
        // Never while a window draws: opening one clears the elements being drawn.
        window.defer(cx, move |window, cx| {
            if let Some(tip) = weak.upgrade() {
                tip.update(cx, |tip, cx| tip.open(at, window, cx));
            }
        });
    }
    tip.into()
}

impl Tip {
    fn open(&mut self, at: Point<Pixels>, owner: &mut Window, cx: &mut Context<Self>) {
        if !owner.is_window_active() {
            return;
        }
        let view = owner.viewport_size();
        let (view_w, view_h) = (from_screen(view.width), from_screen(view.height));
        let (width, height, wraps) = room(&self.content, view_w, owner);

        // Below and right of the pointer, flipped where that leaves the window.
        let (mut x, mut y) = (from_screen(at.x) + 1., from_screen(at.y) + GAP);
        if x + width > view_w {
            x = (from_screen(at.x) - width - 1.).max(0.);
        }
        if y + height > view_h {
            y = (from_screen(at.y) - height - GAP).max(0.);
        }
        // Where the window's top left goes. On the Mac, on the screen as AppKit has it: the
        // window is moved there once open. On Windows, in GPUI's coordinates for the owner's
        // display, and the window opens there (as the address suggestions do).
        let (x, y) = (x - MARGIN, y - MARGIN);
        let (origin, corner) = if cfg!(target_os = "macos") {
            let Some(corner) = crate::blur::screen_point(owner, x, y) else {
                return;
            };
            (point(px(0.), px(0.)), Some(corner))
        } else {
            (
                owner.bounds().origin + point(to_screen(x), to_screen(y)),
                None,
            )
        };

        let (parent, dark) = (owner.window_handle(), self.dark);
        let content = self.content.clone();
        let drawn = self.drawn.clone();
        // On its window's display, so it is drawn at that display's scale where it is moved.
        let display_id = crate::popup::display_of(owner, cx);
        let opened = crate::popup::open(
            cx,
            Bounds::new(
                origin,
                size(
                    to_screen(width + 2. * MARGIN),
                    to_screen(height + 2. * MARGIN),
                ),
            ),
            display_id,
            false,
            true,
            |window, cx| {
                crate::blur::click_through(window);
                // GPUI's window coordinates are per display; the screen's own are not.
                if let Some(corner) = corner {
                    crate::blur::move_to(window, corner);
                }
                cx.new(|cx| {
                    let from = crate::blur::screen_pointer();
                    cx.spawn_in(window, async move |this, cx| {
                        let mut missed = 0;
                        loop {
                            cx.background_executor()
                                .timer(Duration::from_millis(80))
                                .await;
                            missed = if drawn.left_out() { missed + 1 } else { 0 };
                            let keep = this.update_in(cx, |_: &mut Popup, window, cx| {
                                let active = parent
                                    .update(cx, |_, owner, _| owner.is_window_active())
                                    .unwrap_or(false);
                                let now = crate::blur::screen_pointer();
                                let near = (now.0 - from.0).abs() <= f64::from(REACH.0)
                                    && (now.1 - from.1).abs() <= f64::from(REACH.1);
                                let keep =
                                    active && near && missed < MISSES && !crate::blur::mouse_down();
                                if !keep {
                                    window.remove_window();
                                }
                                keep
                            });
                            if !matches!(keep, Ok(true)) {
                                break;
                            }
                        }
                    })
                    .detach();
                    Popup {
                        dark,
                        content,
                        wraps,
                    }
                })
            },
        );
        self.popup = opened.ok().map(Into::into);
    }
}

impl Render for Tip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        self.drawn.mark();
        if OWN_WINDOW {
            div() // the window shows it
        } else {
            // The outer padding keeps the tooltip off the pointer.
            div()
                .pt(dp(6.))
                .whitespace_nowrap()
                .child(bubble(self.dark, &self.content))
        }
    }
}

struct Popup {
    dark: bool,
    content: Content,
    /// Its label has a line wider than the app's window, which goes on to the next.
    wraps: bool,
}

impl Render for Popup {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        div()
            .size_full()
            .p(dp(MARGIN))
            .when(!self.wraps, |d| d.whitespace_nowrap())
            .child(bubble(self.dark, &self.content).size_full())
    }
}

/// How wide and tall `bubble` is with this content, at most `most` wide (design points),
/// and whether a line of its label has to wrap for that.
fn room(content: &Content, most: f32, window: &Window) -> (f32, f32, bool) {
    // How wide `text` is, and how many lines it takes when none is wider than `wrap`.
    let shape = |text: SharedString, font: gpui::Font, size: f32, wrap: Option<f32>| {
        let run = TextRun {
            len: text.len(),
            font,
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let lines = window
            .text_system()
            .shape_text(text, px(size), &[run], wrap.map(px), None)
            .unwrap_or_default();
        lines.iter().fold((0f32, 0), |(width, count), line| {
            (
                width.max(line.width().into()),
                count + line.wrap_boundaries().len() + 1,
            )
        })
    };
    let measure =
        |text, family: &'static str, size, wrap| shape(text, gpui::font(family), size, wrap);
    let (label, key) = match content {
        Content::Label(label, key) => (label, key),
        Content::Card(card) => {
            let around = 2. * CARD_PADDING.0 + 2.;
            let wrap = CARD.min(most - around).max(1.);
            let (mut widest, mut height) = (0f32, 2. * CARD_PADDING.1 + 2.);
            for (text, look) in card.parts().into_iter().flatten() {
                let mut font = gpui::font(crate::theme::SANS);
                if look.strong {
                    font.weight = FontWeight::MEDIUM;
                }
                let (width, lines) = shape(text, font, look.size, Some(wrap));
                widest = widest.max(width);
                height += look.above + lines as f32 * look.line;
            }
            if !card.about.is_empty() {
                height += 2. * RULE_GAP + 1.;
            }
            return ((widest.ceil() + 1.).min(wrap) + around, height, true);
        }
    };
    // The same paddings as `bubble`: around the label, then around the key.
    let (tail, least) = if key.is_empty() {
        (10., 0.)
    } else {
        // As `ui::kbd` draws it: its symbols as 11pt icons, the rest as text, a hair
        // between each.
        let (mut keys, mut parts, mut run) = (0., 0., String::new());
        for ch in key.chars().chain(['\0']) {
            let symbol = crate::ui::key_symbol(ch).is_some();
            if (symbol || ch == '\0') && !run.is_empty() {
                let text = std::mem::take(&mut run).into();
                keys += measure(text, crate::theme::MONO, 11., None).0;
                parts += 1.;
            }
            if symbol {
                keys += 11.;
                parts += 1.;
            } else if ch != '\0' {
                run.push(ch);
            }
        }
        let keys = (keys + 1.5 * (parts - 1f32).max(0.)).ceil() + 1.;
        // The key is mono 11 at medium, in 5pt of padding and a border, at least 18 wide.
        (8. + (keys + 12.).max(18.) + 6., 20.)
    };
    let around = 10. + tail + 2.;
    let (text, mut lines) = measure(label.clone(), crate::theme::SANS, 12., None);
    let mut width = around + text.ceil() + 1.;
    let wraps = width > most;
    if wraps {
        width = most;
        let wrap = (most - around).max(1.);
        lines = measure(label.clone(), crate::theme::SANS, 12., Some(wrap)).1;
    }
    // 5pt of padding above and below, and the border.
    let height = (lines.max(1) as f32 * LINE).max(least) + 12.;
    (width, height, wraps)
}

fn bubble(dark: bool, content: &Content) -> Div {
    let t = Theme::of(dark);
    let bubble = div()
        .rounded(dp(8.))
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        // Close and faint: a tooltip is small, and a wide soft shadow under it read as a
        // smudge on the dark theme.
        .shadow(vec![shadow(
            c(0x000000, if dark { 0.3 } else { 0.1 }),
            1.,
            4.,
            0.,
        )])
        .font_family(crate::theme::SANS)
        .text_color(t.text);
    match content {
        Content::Label(label, key) => bubble
            .flex()
            .items_center()
            .gap(dp(8.))
            .pl(dp(10.))
            .pr(dp(if key.is_empty() { 10. } else { 6. }))
            .py(dp(5.))
            .text_size(dp(12.))
            .line_height(dp(LINE))
            .child(div().min_w_0().child(label.clone()))
            .when(!key.is_empty(), |d| d.child(kbd(&t, key))),
        Content::Card(card) => {
            let part = |lines: Vec<(SharedString, Look)>| {
                div()
                    .flex()
                    .flex_col()
                    .children(lines.into_iter().map(|(text, look)| {
                        div()
                            .pt(dp(look.above))
                            .text_size(dp(look.size))
                            .line_height(dp(look.line))
                            .map(|d| {
                                if look.strong {
                                    d.font_weight(FontWeight::MEDIUM)
                                } else {
                                    d.text_color(t.text2)
                                }
                            })
                            .child(text)
                    }))
            };
            let [what, about] = card.parts();
            bubble
                .whitespace_normal()
                .max_w(dp(CARD + 2. * CARD_PADDING.0 + 2.))
                .px(dp(CARD_PADDING.0))
                .py(dp(CARD_PADDING.1))
                .child(part(what))
                .when(!about.is_empty(), |d| {
                    d.child(div().my(dp(RULE_GAP)).h(px(1.)).bg(t.border))
                        .child(part(about))
                })
        }
    }
}

/// Whether tooltips have the room their words need, for the user flows (`flow_tests`): all
/// those of what is drawn, with no need to point at each.
#[cfg(test)]
pub mod fit {
    use super::*;
    use gpui::{Painted, Size};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, PoisonError};

    thread_local! {
        static NOTED: RefCell<Option<Vec<Content>>> = const { RefCell::new(None) };
    }

    /// Adds the tooltip of something being drawn, if they are being noted.
    pub(super) fn note(content: impl FnOnce() -> Content) {
        NOTED.with_borrow_mut(|noted| {
            if let Some(noted) = noted {
                noted.push(content());
            }
        });
    }

    /// Notes this thread's tooltips from now on, and gives those since the last time.
    pub fn noted() -> Vec<Content> {
        NOTED.replace(Some(Vec::new())).unwrap_or_default()
    }

    impl Content {
        /// Its words, as a report names it.
        pub fn words(&self) -> String {
            match self {
                Content::Label(label, _) => label.to_string(),
                Content::Card(card) => format!("{}\n{}", card.title, card.detail),
            }
        }

        /// How far its words go out of its background over `owner`, if they do. Each is
        /// drawn once in a process, however many flows have it.
        pub fn out(&self, owner: &mut Window, cx: &mut App) -> Option<Pixels> {
            type Known = HashMap<String, Option<Pixels>>;
            static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Mutex::default);
            let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
            let most = from_screen(owner.viewport_size().width);
            let this = format!("{self:?} in {most} at {}", crate::ui::zoom());
            if let Some(out) = known().get(&this) {
                return *out;
            }
            let (width, height, wraps) = room(self, most, owner);
            let out = self.out_of(size(width, height), wraps, cx);
            known().insert(this, out);
            out
        }

        /// The same, in a window with this room for it.
        pub(super) fn out_of(&self, room: Size<f32>, wraps: bool, cx: &mut App) -> Option<Pixels> {
            let room = room.map(|side| to_screen(side + 2. * MARGIN));
            let options = gpui::WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(Bounds::new(
                    Point::default(),
                    room,
                ))),
                focus: false,
                show: false,
                ..Default::default()
            };
            let content = self.clone();
            gpui::note_painted();
            // It is drawn as it opens.
            let popup = cx
                .open_window_sync(options, |_, cx| {
                    cx.new(|_| Popup {
                        dark: true,
                        content,
                        wraps,
                    })
                })
                .expect("a tooltip's window");
            let painted = gpui::note_painted();
            popup
                .update(cx, |_, window, _| window.remove_window())
                .expect("the tooltip's window");
            let bubble = painted.iter().find_map(|painted| match painted {
                Painted::Quad { bounds, .. } => Some(*bounds),
                Painted::Text { .. } => None,
            });
            let bubble = bubble.expect("a tooltip's background");
            let rows = painted.iter().filter_map(|painted| match painted {
                Painted::Text { rows, .. } => Some(rows),
                Painted::Quad { .. } => None,
            });
            let out = rows.flatten().fold(px(0.), |out, row| {
                out.max(bubble.left() - row.left())
                    .max(bubble.top() - row.top())
                    .max(row.right() - bubble.right())
                    .max(row.bottom() - bubble.bottom())
            });
            // What is less is a letter's own edge.
            (out > px(1.5)).then_some(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window a tooltip is drawn in has the room its bubble takes, for one line or
    /// several, with a key, and with a line too long for the app's window.
    #[gpui::test]
    fn a_tooltip_has_room_for_all_its_lines(cx: &mut gpui::TestAppContext) {
        let cx = cx.add_empty_window();
        let mut heights = Vec::new();
        for (label, key, most) in [
            ("Archive", "", 900.),
            ("Archive", "E", 900.),
            (
                "Not verified\nIts authority is not trusted.\nmira@example.com\nExample CA",
                "",
                900.,
            ),
            ("Two\nlines", "E", 900.),
            (
                "Not verified\nIts certificate comes from an authority that is not trusted",
                "",
                200.,
            ),
        ] {
            let content = Content::Label(label.into(), key.into());
            let (width, height, wraps) = cx.update(|window, _| room(&content, most, window));
            assert_eq!(wraps, most == 200., "{label}");
            assert!(width <= most, "{label}");
            cx.draw(point(px(0.), px(0.)), size(px(width), px(900.)), |_, _| {
                div().flex().flex_col().child(
                    div()
                        .debug_selector(|| "bubble".into())
                        .when(!wraps, |d| d.whitespace_nowrap())
                        .child(bubble(true, &content)),
                )
            });
            let bubble = cx.debug_bounds("bubble").unwrap();
            assert_eq!(f32::from(bubble.size.height), height, "{label}");
            heights.push(height);
        }
        assert_eq!(heights[..4], [28., 32., 76., 44.]);
        assert!(heights[4] > 44.);
    }

    #[gpui::test]
    fn a_card_has_room_for_all_it_says(cx: &mut gpui::TestAppContext) {
        let cx = cx.add_empty_window();
        let about = ["Mira Kovač", "mira@example.com", "Issued by Example CA"];
        for (detail, about) in [
            ("Encrypted for you.", &about[..0]),
            (
                "Its certificate comes from an authority that is not trusted here.",
                &about,
            ),
        ] {
            let content = Content::Card(Card {
                title: "Not verified".into(),
                detail: detail.into(),
                about: about.iter().map(|&line| line.into()).collect(),
            });
            for most in [900., 180.] {
                let (width, height, _) = cx.update(|window, _| room(&content, most, window));
                assert!(width <= most);
                cx.draw(point(px(0.), px(0.)), size(px(width), px(900.)), |_, _| {
                    div().flex().flex_col().child(
                        div()
                            .debug_selector(|| "card".into())
                            .child(bubble(true, &content)),
                    )
                });
                let card = cx.debug_bounds("card").unwrap();
                assert_eq!(f32::from(card.size.height), height, "{detail} in {most}");
            }
        }
    }

    #[gpui::test]
    fn a_tooltip_out_of_its_background_is_seen(cx: &mut gpui::TestAppContext) {
        let lines = Content::Label("Not verified\nwhy\nwhose\nuntil when".into(), "".into());
        cx.add_empty_window().update(|window, cx| {
            // The room of one line, as every tooltip had.
            assert!(lines.out_of(size(200., 28.), false, cx).is_some());
            assert!(lines.out_of(size(20., 76.), false, cx).is_some());
            assert_eq!(lines.out(window, cx), None);
        });
    }

    /// A window with one button, that can go away, and its tooltip once it shows.
    struct Owner {
        button: bool,
        draws: usize,
        tip: Rc<std::cell::RefCell<Option<gpui::WeakEntity<Tip>>>>,
    }

    impl Render for Owner {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::ui::apply_zoom(window);
            self.draws += 1;
            let tip = self.tip.clone();
            div().size_full().when(self.button, |d| {
                d.child(div().id("button").size(px(40.)).tooltip(move |window, cx| {
                    let label = Content::Label("Archive".into(), "E".into());
                    let view = show(true, label, window, cx);
                    let shown = view.clone().downcast::<Tip>().expect("a tooltip");
                    *tip.borrow_mut() = Some(shown.downgrade());
                    view
                }))
            })
        }
    }

    /// Its window is not drawn again for it, and one frame without its button is enough to
    /// tell it is gone, though nothing is drawn after.
    #[gpui::test]
    fn a_tooltip_is_left_out_only_once_a_frame_is_drawn_without_it(cx: &mut gpui::TestAppContext) {
        let tip = Rc::default();
        let (owner, cx) = cx.add_window_view(|_, _| Owner {
            button: true,
            draws: 0,
            tip: Rc::clone(&tip),
        });
        cx.simulate_mouse_move(point(px(20.), px(20.)), None, gpui::Modifiers::default());
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        let shown = tip.borrow().clone().expect("the tooltip shows");
        // Held, as GPUI holds it once its button is gone.
        let shown = shown.upgrade().expect("the tooltip is still there");
        let drawn = shown.read_with(cx, |tip, _| tip.drawn.clone());
        assert!(!drawn.left_out());

        let draws = owner.read_with(cx, |owner, _| owner.draws);
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        assert_eq!(owner.read_with(cx, |owner, _| owner.draws), draws);
        assert!(!drawn.left_out());

        // A frame it is in.
        owner.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(owner.read_with(cx, |owner, _| owner.draws), draws + 1);
        assert!(!drawn.left_out());

        // One it is not in, and no other.
        owner.update(cx, |owner, cx| {
            owner.button = false;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(owner.read_with(cx, |owner, _| owner.draws), draws + 2);
        assert!(drawn.left_out());
    }
}

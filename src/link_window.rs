//! Where a link in an email goes, on Windows: a small click-through window over the email.
//!
//! An email there is a window of its own over the app's. The app drew the address and had a
//! hole cut for it in that window (`MailViews::peek_hole`), and each time one was cut or
//! closed Windows drew the email again under the pointer, which stopped for a moment: at
//! every step on or off a link. A window above the email leaves the email's alone.
//!
//! The app still draws the address (`reading::emails_link_peek`), in the same place under
//! the email, and this window shows over it. It is not made for a window that is not the one
//! in use: Windows keeps it just above its owner, so it would bring that one up over another
//! app (`popup::held_back`). The address has its hole there.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, Bounds, Context, IntoElement, Pixels, Render, Window, WindowHandle, div,
    point, prelude::*, px, size,
};

use crate::theme::Theme;
use crate::ui::dp;

/// The address is in a window of its own (see the module).
const OWN_WINDOW: bool = cfg!(target_os = "windows");
/// Around the address in its window, so its edge is never cut at a scale such as 125%.
const MARGIN: Pixels = px(2.);
/// How often the window looks whether it is still wanted.
const LOOK: Duration = Duration::from_millis(150);
/// Looks with no link to show before the window goes. Kept a while: making one takes longer
/// than showing another link in it, and the pointer often comes back.
const IDLE: u8 = 20;

/// A link's address as it shows: where it goes, and where in its window (window pixels).
#[derive(Clone, PartialEq)]
struct Shown {
    link: String,
    dark: bool,
    at: Bounds<Pixels>,
}

/// The address window of one of the app's windows.
pub struct LinkWindow {
    own: bool,
    wanted: Option<Shown>,
    /// The window, and where it was opened. One wanted elsewhere is another window
    /// (`popup::open`).
    popup: Option<(WindowHandle<Popup>, Bounds<Pixels>)>,
}

impl Default for LinkWindow {
    fn default() -> Self {
        LinkWindow {
            own: OWN_WINDOW,
            wanted: None,
            popup: None,
        }
    }
}

impl LinkWindow {
    /// Whether the addresses of `window`'s links show in a window of their own now, and need
    /// no hole in the email.
    pub fn takes(&self, window: &Window) -> bool {
        self.own && window.is_window_active()
    }

    #[cfg(test)]
    fn shows(&self, cx: &App) -> Option<String> {
        let (popup, _) = self.popup.as_ref()?;
        popup.read(cx).ok()?.shown.as_ref().map(|s| s.link.clone())
    }
}

/// Shows `link`, drawn by the app at `at` in `window`, or nothing.
pub fn show(
    links: &Rc<RefCell<LinkWindow>>,
    link: Option<(&str, bool, Bounds<Pixels>)>,
    window: &Window,
    cx: &mut App,
) {
    {
        let mut state = links.borrow_mut();
        let wanted = link
            .filter(|_| state.takes(window))
            .map(|(link, dark, at)| Shown {
                link: link.to_string(),
                dark,
                at,
            });
        // Gone by itself (`Popup::look`): opened again.
        let gone = wanted.is_some()
            && !(state.popup.as_ref())
                .is_some_and(|(popup, _)| cx.windows().contains(&(*popup).into()));
        if state.wanted == wanted && !gone {
            return;
        }
        state.wanted = wanted;
    }
    // Never while a window draws: opening one clears the elements being drawn.
    let links = links.clone();
    window.defer(cx, move |window, cx| place(&links, window, cx));
}

/// Has the window show what is wanted now, opening it, or opening it again elsewhere.
fn place(links: &Rc<RefCell<LinkWindow>>, host: &mut Window, cx: &mut App) {
    let (shown, popup) = {
        let state = links.borrow();
        (state.wanted.clone(), state.popup)
    };
    let Some(at) = shown.as_ref().map(|shown| shown.at) else {
        if let Some((popup, _)) = popup {
            popup.update(cx, |view, _, cx| view.set(None, cx)).ok();
        }
        return;
    };
    // To the window's right edge, so every address of this place fits in the same window.
    let margin = point(MARGIN, MARGIN);
    let bounds = Bounds::new(
        crate::csd::content_bounds(host).origin + at.origin - margin,
        size(
            (host.viewport_size().width - at.origin.x).max(at.size.width) + 2. * MARGIN,
            at.size.height + 2. * MARGIN,
        ),
    );
    if let Some((popup, opened)) = popup {
        let same = opened == bounds;
        let there = popup.update(cx, |view, window, cx| {
            if same {
                view.set(shown.clone(), cx);
            } else {
                window.remove_window();
            }
        });
        if same && there.is_ok() {
            return;
        }
    }
    let owner = host.window_handle();
    let display = crate::popup::display_of(host, cx);
    let opened = crate::popup::open(cx, bounds, display, false, true, |window, cx| {
        crate::blur::click_through(window);
        crate::popup::draw_from(window, bounds.origin);
        cx.new(|cx| {
            Popup::look(owner, window, cx);
            Popup { shown }
        })
    });
    let mut state = links.borrow_mut();
    // None to be had: the address shows through a hole again.
    state.own = opened.is_ok();
    state.popup = opened.ok().map(|popup| (popup, bounds));
    if !state.own {
        host.refresh();
    }
}

struct Popup {
    shown: Option<Shown>,
}

impl Popup {
    fn set(&mut self, shown: Option<Shown>, cx: &mut Context<Self>) {
        if self.shown != shown {
            self.shown = shown;
            cx.notify();
        }
    }

    /// The window goes once its owner is closed, put away or no longer the one in use (it
    /// may not draw again to say so), and when no link has shown for a while.
    fn look(owner: AnyWindowHandle, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let mut idle = 0;
            loop {
                cx.background_executor().timer(LOOK).await;
                let keep = this.update_in(cx, |popup, window, cx| {
                    let in_use = owner
                        .update(cx, |_, owner, _| owner.is_window_active())
                        .unwrap_or(false);
                    idle = if popup.shown.is_some() { 0 } else { idle + 1 };
                    let keep = in_use && idle < IDLE;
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
    }
}

impl Render for Popup {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        div()
            .size_full()
            .p(MARGIN)
            .font_family(crate::theme::SANS)
            .line_height(dp(18.))
            .children(self.shown.as_ref().map(|shown| {
                crate::app::reading::link_pill(&Theme::of(shown.dark), &shown.link)
                    .w(shown.at.size.width)
                    .h(shown.at.size.height)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_links_address_shows_in_one_window_over_the_email(cx: &mut gpui::TestAppContext) {
        let links = Rc::new(RefCell::new(LinkWindow::default()));
        links.borrow_mut().own = true;
        let at = |x: f32, w: f32| Bounds::new(point(px(x), px(500.)), size(px(w), px(24.)));
        let cx = cx.add_empty_window();
        let show_link = |link, cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| {
                window.activate_window();
                show(&links, link, window, cx);
            });
            cx.run_until_parked();
            let windows = cx.windows().len();
            let shown = cx.update(|_, cx| links.borrow().shows(cx));
            (windows, shown)
        };
        let (one, two) = ("https://one.example/", "https://two.example/long");
        // Nothing to show: no window.
        assert_eq!(show_link(None, cx), (1, None));
        assert_eq!(
            show_link(Some((one, true, at(8., 120.))), cx),
            (2, Some(one.into()))
        );
        let first = links.borrow().popup.map(|(popup, _)| popup.window_id());
        // Off the link and on another, with a longer address: the same window.
        assert_eq!(show_link(None, cx), (2, None));
        assert_eq!(
            show_link(Some((two, true, at(8., 200.))), cx),
            (2, Some(two.into()))
        );
        let now = links.borrow().popup.map(|(popup, _)| popup.window_id());
        assert_eq!(now, first);
        // Shown elsewhere (the sidebar went): one window still, in the new place.
        assert_eq!(
            show_link(Some((two, true, at(40., 200.))), cx),
            (2, Some(two.into()))
        );
        // No link for a while: the window goes, and comes back with the next one.
        show_link(None, cx);
        for _ in 0..=IDLE {
            cx.executor().advance_clock(LOOK);
            cx.run_until_parked();
        }
        assert_eq!(cx.windows().len(), 1);
        assert_eq!(
            show_link(Some((two, true, at(40., 200.))), cx),
            (2, Some(two.into()))
        );
    }
}

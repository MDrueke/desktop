//! The message a reply or forward quotes: not editable, drawn below the text by the same
//! view that draws received mail (Blitz or WebKit, `webview::HtmlView`), so it looks as it
//! does in the reader: tables, pictures and all.
//!
//! The editor lays the quote out as a box of its own, as tall as the view says it is, and
//! each frame puts the view there (`place`), cut to what of the editor is on screen.

use std::cell::Cell;
use std::rc::Rc;

use futures::StreamExt as _;
use futures::channel::mpsc::unbounded;
use gpui::{App, Bounds, Hitbox, Pixels, Window};

use crate::webview::HtmlView;

enum Message {
    /// The page has loaded: it can be measured.
    Loaded,
    Failed,
    /// How tall the page is.
    Height(f32),
}

pub struct Quote {
    view: Rc<HtmlView>,
    /// The page's height in points; 0 until measured.
    height: Rc<Cell<f32>>,
    failed: Rc<Cell<bool>>,
    _listener: gpui::Task<()>,
}

impl Quote {
    /// A view showing `html`; `wake` asks for a frame once its height is known.
    pub fn new(
        window: &Window,
        cx: &mut App,
        html: &str,
        dark: bool,
        darken: bool,
        surface: [u8; 3],
        wake: impl Fn(&mut App) + 'static,
    ) -> Option<Quote> {
        let (tx, mut rx) = unbounded::<Message>();
        let loaded = tx.clone();
        let ended = tx.clone();
        let view = HtmlView::with_events_over(
            window,
            move || {
                let _ = loaded.unbounded_send(Message::Loaded);
            },
            move || {
                let _ = ended.unbounded_send(Message::Failed);
            },
            |_| {},
            Some(surface),
        )?;
        view.set_dark_over(dark, dark && darken, surface);
        view.show(html, false, None);
        let (view, height) = (Rc::new(view), Rc::new(Cell::new(0.)));
        let (weak, seen) = (Rc::downgrade(&view), height.clone());
        let failed = Rc::new(Cell::new(false));
        let failure = failed.clone();
        let listener = cx.spawn(async move |cx| {
            while let Some(message) = rx.next().await {
                if super::debugging() {
                    eprintln!(
                        "quote: {}",
                        match &message {
                            Message::Loaded => "loaded".to_string(),
                            Message::Failed => "failed".to_string(),
                            Message::Height(h) => format!("height {h}"),
                        }
                    );
                }
                match message {
                    Message::Failed => {
                        failure.set(true);
                        seen.set(0.);
                        cx.update(|cx| wake(cx));
                        break;
                    }
                    Message::Loaded => {
                        let Some(view) = weak.upgrade() else {
                            return;
                        };
                        let tx = tx.clone();
                        view.measure(move |height, _| {
                            let _ = tx.unbounded_send(Message::Height(height));
                        });
                    }
                    Message::Height(now) => {
                        if (seen.replace(now) - now).abs() > 0.5 {
                            cx.update(|cx| wake(cx));
                        }
                    }
                }
            }
        });
        Some(Quote {
            view,
            height,
            failed,
            _listener: listener,
        })
    }

    /// The page's height, once it is known.
    pub fn failed(&self) -> bool {
        self.failed.get()
    }

    pub fn set_zoom(&self, zoom: f32) {
        self.view.set_zoom(zoom);
    }

    pub fn height(&self) -> f32 {
        self.height.get()
    }

    /// Whether its page has its picture to show (`HtmlView::drawn`).
    pub fn drawn(&self) -> bool {
        self.view.drawn()
    }

    /// Where the pointer reaches it: `area` (window points), the part of it on screen.
    pub fn prepaint(&self, area: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Hitbox {
        self.view.prepaint(area, window, cx)
    }

    /// Puts the page at `full` (window points), `clip` of it showing, and draws it.
    pub fn paint(
        &self,
        full: Bounds<Pixels>,
        clip: Bounds<Pixels>,
        hitbox: Option<Hitbox>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let rect = |b: Bounds<Pixels>| {
            (
                f32::from(b.origin.x),
                f32::from(b.origin.y),
                f32::from(b.size.width),
                f32::from(b.size.height),
            )
        };
        self.view.paint_ahead(None);
        self.view.set_scale(window.scale_factor());
        let shown = hitbox.is_some() && clip.size.height > gpui::px(0.);
        self.view.set_visible(shown);
        self.view.place(rect(full), rect(clip));
        if let Some(hitbox) = hitbox.filter(|_| shown) {
            window.with_content_mask(Some(gpui::ContentMask { bounds: clip }), |window| {
                self.view.paint(hitbox, window, cx);
            });
        }
    }

    /// Whether the page is drawn into the app's own frame (Blitz's is; a WebKit view is a
    /// window of its own, which would show wherever it is put).
    fn draws_in_frame(&self) -> bool {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            matches!(&*self.view, HtmlView::Blitz(_))
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            false
        }
    }

    /// Has the page laid out and drawn for `full` without showing it (a folded quote), so
    /// that unfolding it has nothing left to do. Only what is near its top is drawn.
    pub fn warm(&self, full: Bounds<Pixels>, scale: f32) {
        if !self.draws_in_frame() {
            return;
        }
        self.view.set_visible(false);
        self.view.set_scale(scale);
        self.view.set_bounds(0., 0., f32::from(full.size.width), 0.);
        self.view.paint_ahead(Some(700.));
    }

    pub fn hide(&self) {
        self.view.paint_ahead(None);
        self.view.set_visible(false);
    }
}

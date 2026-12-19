//! A view's frames, from its engine's thread to the GPU (WPE's, `wpe/`, and Blitz's,
//! `blitz/`). Every frame the engine draws is folded into
//! the view's one frame waiting for the main thread (`Pending::post`), which takes it
//! (`Pending::take`) into the tiles it paints (`Frame`), letting the tiles it replaces go at
//! once. However far behind the main thread falls, and however long a window goes unpainted
//! (hidden, minimized, on another workspace) while an email animates, a view holds at most
//! one waiting frame and the tiles on screen.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use gpui::{Bounds, Pixels, RenderImage, Window, point, px, size};

/// How tall each piece of a frame is, in device pixels: only the pieces a frame changed are
/// copied and handed to the GPU again.
pub(crate) const TILE: i32 = 256;

/// What WebKit drew of a view that the main thread has not taken yet: its size in device
/// pixels, the tag of the scroll it was drawn at (`nimbra_wpe_view_scroll_to`), and the
/// newest pixels of each tile changed since (every tile when `full`): its index, its rows,
/// and its BGRA bytes.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Drawn {
    pub width: u32,
    pub height: u32,
    pub tag: f32,
    pub full: bool,
    pub tiles: Vec<(usize, u32, Vec<u8>)>,
}

impl Drawn {
    /// Folds a newer frame in: its tiles replace the same tiles here, and a full one (or one
    /// of another size) replaces everything. A frame can change other tiles than the one
    /// before it, so the tiles only this one changed stay.
    fn merge(&mut self, newer: Drawn) {
        if newer.full || (newer.width, newer.height) != (self.width, self.height) {
            *self = newer;
            return;
        }
        self.tiles
            .retain(|(index, ..)| newer.tiles.iter().all(|(new, ..)| new != index));
        self.tiles.extend(newer.tiles);
        self.tag = newer.tag;
    }
}

/// The frames waiting for the main thread, one a view, by its id.
#[derive(Default)]
pub(crate) struct Pending(Mutex<HashMap<u64, Drawn>>);

pub(crate) static PENDING: LazyLock<Pending> = LazyLock::new(Pending::default);

impl Pending {
    /// Hands view `id` a frame (WebKit's thread). True when none was waiting: then the main
    /// thread is to be told (`super::Event::Frame`), once for however many frames follow
    /// before it takes them.
    pub fn post(&self, id: u64, drawn: Drawn) -> bool {
        match self.lock().entry(id) {
            Entry::Occupied(mut waiting) => {
                waiting.get_mut().merge(drawn);
                false
            }
            Entry::Vacant(slot) => {
                slot.insert(drawn);
                true
            }
        }
    }

    /// Takes view `id`'s waiting frame, if it has one: also to let it go when the view is.
    pub fn take(&self, id: u64) -> Option<Drawn> {
        self.lock().remove(&id)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Drawn>> {
        // A frame half merged is still pixels to draw.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A view's frame on screen, as pieces (`TILE` device pixels tall) the GPU draws.
#[derive(Default)]
pub(crate) struct Frame {
    pub width: u32,
    pub height: u32,
    /// Where the page was scrolled to when it was drawn, in points (`anchor_for`).
    pub tag: f32,
    tiles: Vec<Option<Arc<RenderImage>>>,
}

impl Frame {
    /// Takes in what was drawn: the tiles it changed replace the old ones, let go of here.
    /// GPUI frees a dropped picture's place on the GPU itself (at its next effects), once no
    /// frame on screen paints it, so nothing waits for this view's next paint.
    pub fn take(&mut self, drawn: Drawn) {
        let Drawn {
            width,
            height,
            tag,
            full,
            tiles,
        } = drawn;
        if full || (self.width, self.height) != (width, height) {
            self.tiles.clear();
        }
        self.tiles
            .resize((height as usize).div_ceil(TILE as usize), None);
        self.width = width;
        self.height = height;
        self.tag = tag;
        for (index, rows, bytes) in tiles {
            let Some(slot) = self.tiles.get_mut(index) else {
                continue;
            };
            // BGRA, as GPUI draws.
            let Some(pixels) = image::RgbaImage::from_raw(width, rows, bytes) else {
                continue;
            };
            *slot = Some(Arc::new(RenderImage::new([image::Frame::new(pixels)])));
        }
    }

    /// Paints the tiles with the frame's top left at `origin` (window points), cut to `clip`
    /// when given (a frame drawn at the size before a resize is larger than its place). The
    /// frame was drawn at `scale` device pixels a point, and is fitted to the window's.
    pub fn paint(
        &self,
        origin: gpui::Point<Pixels>,
        clip: Option<Bounds<Pixels>>,
        scale: f32,
        window: &mut Window,
    ) {
        let width = self.width as f32 / scale;
        for (index, tile) in self.tiles.iter().enumerate() {
            let Some(tile) = tile else {
                continue;
            };
            let y = (index as i32 * TILE) as f32 / scale;
            let height = tile.size(0).height.0 as f32 / scale;
            let bounds = Bounds::new(
                point(origin.x, origin.y + px(y)),
                size(px(width), px(height)),
            );
            let _ = window.paint_image(
                clip.unwrap_or(bounds),
                bounds,
                Default::default(),
                tile.clone(),
                0,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame `width` pixels wide and `height` tall, with `tiles` filled with `byte`.
    fn drawn(width: u32, height: u32, full: bool, tiles: &[usize], byte: u8) -> Drawn {
        let tiles = tiles
            .iter()
            .map(|&index| {
                let rows = (TILE as u32).min(height - index as u32 * TILE as u32);
                (index, rows, vec![byte; (width * rows * 4) as usize])
            })
            .collect();
        Drawn {
            width,
            height,
            tag: byte as f32,
            full,
            tiles,
        }
    }

    fn indices(drawn: &Drawn) -> Vec<(usize, u8)> {
        let mut tiles: Vec<_> = drawn.tiles.iter().map(|t| (t.0, t.2[0])).collect();
        tiles.sort();
        tiles
    }

    #[test]
    fn frames_waiting_keep_the_newest_pixels_of_every_tile() {
        let pending = Pending::default();
        assert!(pending.post(1, drawn(4, 600, true, &[0, 1, 2], 1)));
        // Not told again until taken, however many frames come.
        assert!(!pending.post(1, drawn(4, 600, false, &[1], 2)));
        assert!(!pending.post(1, drawn(4, 600, false, &[2], 3)));
        let taken = pending.take(1).unwrap();
        assert!(taken.full);
        assert_eq!(taken.tag, 3.);
        assert_eq!(indices(&taken), [(0, 1), (1, 2), (2, 3)]);
        assert_eq!(pending.take(1), None);
        assert!(pending.post(1, drawn(4, 600, false, &[0], 4)));
    }

    #[test]
    fn a_full_frame_or_a_new_size_replaces_what_waits() {
        let pending = Pending::default();
        pending.post(1, drawn(4, 600, false, &[0, 2], 1));
        pending.post(1, drawn(4, 600, true, &[0, 1, 2], 2));
        assert_eq!(indices(&pending.take(1).unwrap()), [(0, 2), (1, 2), (2, 2)]);
        pending.post(1, drawn(4, 600, false, &[2], 1));
        pending.post(1, drawn(8, 300, false, &[0], 2));
        let taken = pending.take(1).unwrap();
        assert_eq!((taken.width, taken.height), (8, 300));
        assert_eq!(indices(&taken), [(0, 2)]);
    }

    #[test]
    fn views_wait_apart() {
        let pending = Pending::default();
        assert!(pending.post(1, drawn(4, 300, true, &[0, 1], 1)));
        assert!(pending.post(2, drawn(4, 300, true, &[0, 1], 2)));
        assert_eq!(pending.take(2).unwrap().tag, 2.);
        assert_eq!(pending.take(1).unwrap().tag, 1.);
    }

    #[test]
    fn a_waiting_frame_holds_no_more_than_one_frame_of_pixels() {
        let pending = Pending::default();
        let one_frame = 4 * 600 * 4;
        for byte in 0..100 {
            pending.post(1, drawn(4, 600, byte % 10 == 0, &[byte as usize % 3], byte));
        }
        let taken = pending.take(1).unwrap();
        let bytes: usize = taken.tiles.iter().map(|t| t.2.len()).sum();
        assert!(bytes <= one_frame, "{bytes} bytes waiting");
    }

    #[test]
    fn replaced_tiles_are_let_go_of_without_a_paint() {
        let mut frame = Frame::default();
        frame.take(drawn(4, 600, true, &[0, 1, 2], 1));
        assert_eq!(frame.tiles.len(), 3);
        let old: Vec<_> = frame.tiles.iter().flatten().map(Arc::downgrade).collect();
        frame.take(drawn(4, 600, false, &[1], 2));
        assert!(old[0].upgrade().is_some() && old[2].upgrade().is_some());
        assert!(old[1].upgrade().is_none());
        // A new size starts over: nothing of the old size is kept.
        frame.take(drawn(4, 300, true, &[0, 1], 3));
        assert_eq!(frame.tiles.len(), 2);
        assert!(old.iter().all(|tile| tile.upgrade().is_none()));
        assert_eq!(frame.tag, 3.);
    }
}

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
/// and its BGRA bytes. A frame that is not full keeps the tiles it does not change, also
/// when only its height changed, except those it lets go of (`dropped`, Blitz's only).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Drawn {
    pub width: u32,
    pub height: u32,
    pub tag: f32,
    pub full: bool,
    pub tiles: Vec<(usize, u32, Vec<u8>)>,
    pub dropped: Vec<usize>,
}

impl Drawn {
    /// Folds a newer frame in: its tiles replace the same tiles here, and a full one (or one
    /// of another width) replaces everything. A frame can change other tiles than the one
    /// before it, so the tiles only this one changed stay, unless it lets them go or they
    /// are past its height.
    fn merge(&mut self, newer: Drawn) {
        if newer.full || newer.width != self.width {
            *self = newer;
            return;
        }
        let count = tiles_in(newer.height);
        self.tiles.retain(|(index, ..)| {
            *index < count
                && !newer.dropped.contains(index)
                && newer.tiles.iter().all(|(new, ..)| new != index)
        });
        self.dropped
            .retain(|index| newer.tiles.iter().all(|(new, ..)| new != index));
        for index in newer.dropped {
            if !self.dropped.contains(&index) {
                self.dropped.push(index);
            }
        }
        self.tiles.extend(newer.tiles);
        self.height = newer.height;
        self.tag = newer.tag;
    }
}

/// How many tiles a frame `height` device pixels tall has.
fn tiles_in(height: u32) -> usize {
    (height as usize).div_ceil(TILE as usize)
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
    tiles: std::collections::BTreeMap<usize, Arc<RenderImage>>,
}

impl Frame {
    /// Whether any of it is drawn: there is something to paint.
    pub fn drawn(&self) -> bool {
        self.tiles.iter().any(Option::is_some)
    }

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
            dropped,
        } = drawn;
        if full || self.width != width {
            self.tiles.clear();
        }
        let count = tiles_in(height);
        if height < self.height {
            self.tiles.retain(|&index, _| index < count);
        }
        for index in dropped {
            self.tiles.remove(&index);
        }
        self.width = width;
        self.height = height;
        self.tag = tag;
        for (index, rows, bytes) in tiles {
            if index >= count {
                continue;
            }
            // BGRA, as GPUI draws.
            let Some(pixels) = image::RgbaImage::from_raw(width, rows, bytes) else {
                continue;
            };
            self.tiles.insert(
                index,
                Arc::new(RenderImage::new([image::Frame::new(pixels)])),
            );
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
        for (&index, tile) in &self.tiles {
            let y = index as f32 * TILE as f32 / scale;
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
            dropped: Vec::new(),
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
    fn a_tall_page_only_stores_the_tiles_received() {
        let mut frame = Frame::default();
        frame.take(drawn(4, 100_000_000, true, &[0, 100_000], 1));
        assert_eq!(frame.tiles.len(), 2);
    }

    #[test]
    fn replaced_tiles_are_let_go_of_without_a_paint() {
        let mut frame = Frame::default();
        frame.take(drawn(4, 600, true, &[0, 1, 2], 1));
        assert_eq!(frame.tiles.len(), 3);
        let old: Vec<_> = frame.tiles.values().map(Arc::downgrade).collect();
        frame.take(drawn(4, 600, false, &[1], 2));
        assert!(old[0].upgrade().is_some() && old[2].upgrade().is_some());
        assert!(old[1].upgrade().is_none());
        // A new size starts over: nothing of the old size is kept.
        frame.take(drawn(4, 300, true, &[0, 1], 3));
        assert_eq!(frame.tiles.len(), 2);
        assert!(old.iter().all(|tile| tile.upgrade().is_none()));
        assert_eq!(frame.tag, 3.);
    }

    #[test]
    fn a_frame_only_taller_or_shorter_keeps_its_tiles_but_those_let_go_of() {
        let pending = Pending::default();
        pending.post(1, drawn(4, 600, true, &[0, 1, 2], 1));
        let mut taller = drawn(4, 900, false, &[3], 2);
        taller.dropped = vec![2];
        pending.post(1, taller);
        let taken = pending.take(1).unwrap();
        assert_eq!(taken.height, 900);
        assert_eq!(indices(&taken), [(0, 1), (1, 1), (3, 2)]);
        // On screen too: the frame keeps tile 0 and 1, lets 2 go, and is as tall as told.
        let mut frame = Frame::default();
        frame.take(drawn(4, 600, true, &[0, 1, 2], 1));
        let kept = Arc::downgrade(&frame.tiles[&0]);
        let mut shorter = drawn(4, 300, false, &[], 2);
        shorter.dropped = vec![1];
        frame.take(shorter);
        assert_eq!(frame.tiles.len(), 1);
        assert!(kept.upgrade().is_some());
        assert!(!frame.tiles.contains_key(&1));
    }
}

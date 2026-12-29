//! Animated GIFs in a Blitz email. Blitz decodes a picture once, so it shows a GIF's first
//! frame; the next ones are put in its place here, when each is due. One frame at a time is
//! held, decoded from the file as it is needed, and only of the pictures that show.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use blitz_dom::node::RasterImageData;
use blitz_dom::{BaseDocument, NodeId, local_name};
use bytes::Bytes;
use image::AnimationDecoder as _;

/// The most GIFs played in one email, and the biggest one (pixels): others stay still.
const MOST: usize = 24;
const LARGEST: u64 = 2_000_000;

/// The shortest a frame stays, and how long one that asks for less does, as in browsers.
const SHORTEST: Duration = Duration::from_millis(20);
const USUAL: Duration = Duration::from_millis(100);

/// The GIFs an email's requests brought in, by the address the email named them by.
#[derive(Clone, Default)]
pub(super) struct Brought(Arc<Mutex<HashMap<String, Bytes>>>);

impl Brought {
    /// Keeps `bytes` when they are a GIF.
    pub(super) fn note(&self, named: &str, bytes: &Bytes) {
        if bytes.starts_with(b"GIF8") {
            let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if kept.len() < MOST {
                kept.insert(named.to_string(), bytes.clone());
            }
        }
    }

    fn take(&self) -> HashMap<String, Bytes> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// A GIF being played, in every picture of the email that shows it.
struct Playing {
    file: Bytes,
    frames: image::Frames<'static>,
    nodes: Vec<NodeId>,
    /// When its next frame is due.
    due: Instant,
    /// Times it is still to be played through; `None` for ever.
    left: Option<u32>,
    /// It has shown another frame than its first since it (re)started.
    moved: bool,
}

/// The GIFs of one email.
#[derive(Default)]
pub(super) struct Gifs {
    pub(super) brought: Brought,
    /// Files in whose pictures are not laid out yet.
    waiting: HashMap<String, Bytes>,
    playing: Vec<Playing>,
}

fn open(file: &Bytes) -> Option<(image::Frames<'static>, Option<u32>)> {
    let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(file.clone())).ok()?;
    let (width, height) = image::ImageDecoder::dimensions(&decoder);
    if u64::from(width) * u64::from(height) > LARGEST {
        return None;
    }
    let left = match decoder.loop_count() {
        image::metadata::LoopCount::Infinite => None,
        image::metadata::LoopCount::Finite(times) => Some(times.get()),
    };
    Some((decoder.into_frames(), left))
}

/// How long a frame stays.
fn stays(frame: &image::Frame) -> Duration {
    let asked = Duration::from(frame.delay());
    if asked < SHORTEST { USUAL } else { asked }
}

impl Gifs {
    /// Starts those that came in since the last time, once their pictures are there. Called
    /// after a layout.
    pub(super) fn start(&mut self, doc: &BaseDocument) {
        self.waiting.extend(self.brought.take());
        if self.waiting.is_empty() {
            return;
        }
        let mut found: HashMap<String, Vec<NodeId>> = HashMap::new();
        let mut stack = vec![doc.root_node().id];
        while let Some(id) = stack.pop() {
            let Some(node) = doc.get_node(id) else {
                continue;
            };
            if node.data.is_element_with_tag_name(&local_name!("img"))
                && node
                    .element_data()
                    .is_some_and(|element| element.raster_image_data().is_some())
                && let Some(src) = node.attr(local_name!("src"))
                && let Ok(url) = url::Url::parse(src.trim())
                && self.waiting.contains_key(url.as_str())
            {
                found.entry(url.into()).or_default().push(id);
            }
            stack.extend(node.children.iter().copied());
        }
        for (url, nodes) in found {
            let Some(file) = self.waiting.remove(&url) else {
                continue;
            };
            let Some((mut frames, left)) = open(&file) else {
                continue;
            };
            // The first shows already; one alone never moves.
            let Some(Ok(first)) = frames.next() else {
                continue;
            };
            self.playing.push(Playing {
                file,
                frames,
                nodes,
                due: Instant::now() + stays(&first),
                left,
                moved: false,
            });
        }
    }

    /// When the next frame of one that shows (`seen`, CSS pixels) is due.
    pub(super) fn due(&self, doc: &BaseDocument, seen: (f32, f32)) -> Option<Instant> {
        self.playing
            .iter()
            .filter(|gif| shows(gif, doc, seen))
            .map(|gif| gif.due)
            .min()
    }

    /// Puts in the frames due in those that show; true when any changed.
    pub(super) fn tick(&mut self, doc: &mut BaseDocument, seen: (f32, f32)) -> bool {
        let now = Instant::now();
        let mut changed = false;
        self.playing.retain_mut(|gif| {
            if gif.due > now || !shows(gif, doc, seen) {
                return true;
            }
            let frame = match gif.frames.next() {
                Some(Ok(frame)) => {
                    gif.moved = true;
                    frame
                }
                // Its end: from the start again, unless it was played as often as it asks.
                Some(Err(_)) | None => {
                    gif.left = gif.left.map(|left| left.saturating_sub(1));
                    if gif.left == Some(0) {
                        return false;
                    }
                    let Some((mut frames, _)) = open(&gif.file) else {
                        return false;
                    };
                    let Some(Ok(first)) = frames.next() else {
                        return false;
                    };
                    // A single frame: nothing to play.
                    if !std::mem::replace(&mut gif.moved, false) {
                        return false;
                    }
                    gif.frames = frames;
                    first
                }
            };
            gif.due = now + stays(&frame);
            let picture = frame.into_buffer();
            let (width, height) = picture.dimensions();
            let data = RasterImageData::new(width, height, Arc::new(picture.into_raw()));
            for &id in &gif.nodes {
                if let Some(shown) = doc
                    .get_node_mut(id)
                    .and_then(|node| node.element_data_mut())
                    .and_then(|element| element.raster_image_data_mut())
                {
                    *shown = data.clone();
                    changed = true;
                }
            }
            true
        });
        changed
    }
}

fn shows(gif: &Playing, doc: &BaseDocument, (top, bottom): (f32, f32)) -> bool {
    gif.nodes.iter().any(|&id| {
        doc.get_client_bounding_rect(id).is_some_and(|rect| {
            rect.width > 0. && rect.y < bottom as f64 && rect.y + rect.height > top as f64
        })
    })
}

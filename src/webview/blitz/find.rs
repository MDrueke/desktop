//! What the find bar (`find_bar.rs`) marks in a Blitz email, where `find.js` marks a web
//! view's page: the words typed, wherever the text shows them. Nothing is changed in the
//! email: the marks are drawn over its text, so finding lays nothing out again.

use std::collections::HashSet;

use anyrender::{PaintScene as _, Scene};
use blitz_dom::{BaseDocument, NodeId};
use kurbo::{Affine, Rect};
use parley::{Affinity, Cursor, Selection};
use peniko::{Color, Fill, Mix};

/// The marks' colour (`find.js`).
const MARK: [u8; 3] = [245, 166, 35];

/// The words looked for, and where they are.
#[derive(Default)]
pub(super) struct Finding {
    pub words: String,
    /// The one marked strongest, counted from the first.
    pub lit: Option<usize>,
    /// Each one's boxes (CSS pixels), a line of text each.
    found: Vec<Vec<Rect>>,
}

impl Finding {
    /// Looks for them again, in the document as it is laid out now.
    pub(super) fn look(&mut self, doc: &BaseDocument) {
        self.found = find(doc, &self.words);
    }

    /// As `find.js` answers: how far down the page each one is.
    pub(super) fn answer(&self) -> String {
        let tops = self.found.iter().filter_map(|boxes| boxes.first());
        serde_json::Value::from_iter(tops.map(|at| at.y0)).to_string()
    }

    /// Draws the marks of a tile `rows` tall from row `from` down (device pixels). Over the
    /// text, so they darken a light page and lighten a dark one: the text stays as it was.
    pub(super) fn draw(&self, scene: &mut Scene, from: u32, rows: u32, scale: f64, dark: bool) {
        let (top, bottom) = (from as f64, (from + rows) as f64);
        for (i, boxes) in self.found.iter().enumerate() {
            let strength = match (dark, self.lit == Some(i)) {
                (false, true) => 1.,
                (false, false) => 0.45,
                (true, true) => 0.55,
                (true, false) => 0.25,
            };
            let mix = if dark { Mix::Screen } else { Mix::Multiply };
            for at in boxes {
                let at = at.scale_from_origin(scale);
                if at.y1 <= top || at.y0 >= bottom {
                    continue;
                }
                let at = at - kurbo::Vec2::new(0., top);
                let plain = Affine::IDENTITY;
                scene.push_layer(Fill::NonZero, mix, strength, plain, &at, None, None);
                let [r, g, b] = MARK;
                scene.fill(
                    Fill::NonZero,
                    plain,
                    Color::from_rgb8(r, g, b),
                    None,
                    &at,
                    anyrender::AntiAliasing::Enabled,
                );
                scene.pop_layer();
            }
        }
    }
}

/// Where the email shows `words`, in the order of its text, `MOST_FINDS` at most.
fn find(doc: &BaseDocument, words: &str) -> Vec<Vec<Rect>> {
    let mut found = Vec::new();
    if words.is_empty() {
        return found;
    }
    let scale = f64::from(doc.viewport().scale());
    // Blitz gives a table's cells twice (as its own, and as its rows').
    let mut taken = HashSet::new();
    for (root, _) in super::doc::inline_roots(doc) {
        if !taken.insert(root) {
            continue;
        }
        let Some(node) = doc.get_node(root) else {
            continue;
        };
        let Some(text) = node
            .element_data()
            .and_then(|element| element.inline_layout_data.as_ref())
        else {
            continue;
        };
        let ranges = crate::app::find_ranges(&text.text, words);
        if ranges.is_empty() || !seen(doc, root) {
            continue;
        }
        let Some(rect) = doc.get_client_bounding_rect(root) else {
            continue;
        };
        let layout = node.final_layout();
        let left = rect.x + f64::from(layout.border.left + layout.padding.left);
        let top = rect.y
            + f64::from(layout.border.top + layout.padding.top)
            + f64::from(text.block_offset);
        for range in ranges {
            let at = |byte| Cursor::from_byte_index(&text.layout, byte, Affinity::Downstream);
            let mut boxes = Vec::new();
            Selection::new(at(range.start), at(range.end)).geometry_with(&text.layout, |r, _| {
                let r = Rect::new(r.x0 / scale, r.y0 / scale, r.x1 / scale, r.y1 / scale);
                // Nobody sees text this small: an email's hidden preview (`find.js`).
                if r.width() > 0. && r.height() >= 2. {
                    boxes.push(r + kurbo::Vec2::new(left, top));
                }
            });
            if !boxes.is_empty() {
                found.push(boxes);
            }
            if found.len() == crate::webview::MOST_FINDS {
                return found;
            }
        }
    }
    found
}

/// Whether the text of `id` shows: none of it does in what is hidden, see-through or cut to
/// nothing, as the words an email hides for the lists' preview.
fn seen(doc: &BaseDocument, id: NodeId) -> bool {
    let mut next = Some(id);
    while let Some(node) = next.and_then(|id| doc.get_node(id)) {
        if let Some(style) = node.primary_styles() {
            use style::computed_values::visibility::T as Visibility;
            let around = style.get_box();
            let clips = !matches!(
                around.overflow_x,
                style::values::computed::Overflow::Visible
            );
            let size = node.final_layout().size;
            if style.get_effects().opacity == 0.
                || style.get_inherited_box().visibility != Visibility::Visible
                || clips && (size.width <= 1. || size.height <= 1.)
            {
                return false;
            }
        }
        next = node.parent;
    }
    true
}

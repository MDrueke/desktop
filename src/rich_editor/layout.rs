//! Where the editor's blocks stand once shaped: their heights, the caret's place, and the
//! character under a point. Built by `view.rs` on every paint from the document, the width
//! and the theme.

use std::ops::Range;

use gpui::{Bounds, Pixels, Point, WrappedLine, point, px};

use super::model::{Align, Pos};

/// A block shaped and placed. Coordinates are the content's own: the editor's top left is
/// the origin, whatever is scrolled.
pub struct BlockLayout {
    pub top: Pixels,
    pub height: Pixels,
    /// Where the text starts, and how wide a line may be.
    pub left: Pixels,
    pub wrap: Pixels,
    pub line_height: Pixels,
    /// The block's text a line at a time (a `\n` ends a line): each in its own wrapped
    /// layout, with the byte offset where it starts.
    pub lines: Vec<(usize, WrappedLine)>,
    /// What stands in the margin left of the first line: a bullet or a number.
    pub marker: Option<String>,
    /// A quote's bars, and the left edge of the first.
    pub bars: Vec<Pixels>,
    /// A picture's box, where the block is one.
    pub picture: Option<Bounds<Pixels>>,
    pub align: Align,
}

#[derive(Default)]
pub struct Layout {
    pub blocks: Vec<BlockLayout>,
    pub height: Pixels,
    pub width: Pixels,
    /// The signature's blocks as one box, where there is one; and the row that adds one
    /// where there is none (content coordinates).
    pub signature: Option<Bounds<Pixels>>,
    pub add_row: Option<Bounds<Pixels>>,
    /// The quoted message below the text: its button row and the page itself.
    pub quote_toggle: Option<Bounds<Pixels>>,
    pub quote_bar: Option<Bounds<Pixels>>,
    pub quote: Option<Bounds<Pixels>>,
    /// Where the quote would be while it is folded (it is drawn in the background).
    pub quote_folded: Option<Bounds<Pixels>>,
}

/// The rows a wrapped line is drawn in, as byte ranges of its text.
pub fn rows(line: &WrappedLine) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for boundary in line.wrap_boundaries() {
        let glyph = &line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
        out.push(start..glyph.index);
        start = glyph.index;
    }
    out.push(start..line.len());
    out
}

impl BlockLayout {
    /// How a line of it at `at` is painted: its alignment, and the room it is aligned in.
    pub fn paint_align(
        &self,
        at: gpui::Point<Pixels>,
    ) -> (gpui::TextAlign, Option<gpui::Bounds<Pixels>>) {
        let room = || {
            Some(gpui::Bounds::new(
                at,
                gpui::size(self.wrap, self.line_height),
            ))
        };
        match self.align {
            Align::Center => (gpui::TextAlign::Center, room()),
            Align::End => (gpui::TextAlign::Right, room()),
            _ => (gpui::TextAlign::Left, None),
        }
    }

    /// How far row `row` of `line` is moved in by the block's alignment.
    pub fn row_offset(&self, line: &WrappedLine, row: usize) -> Pixels {
        if matches!(self.align, Align::Start | Align::Justify) {
            return px(0.);
        }
        let all = rows(line);
        let Some(range) = all.get(row) else {
            return px(0.);
        };
        // Spaces that end a wrapped row hang past it.
        let text = line.text.as_ref();
        let end = text[..range.end.min(text.len())]
            .trim_end_matches(' ')
            .len()
            .max(range.start);
        let width = if end <= range.start {
            px(0.)
        } else {
            line.position_for_index(end, self.line_height)
                .map_or(px(0.), |p| p.x)
        };
        let room = (self.wrap - width).max(px(0.));
        match self.align {
            Align::Center => room / 2.,
            _ => room,
        }
    }

    /// The line holding byte `offset`, and the offset in it.
    pub fn line_at(&self, offset: usize) -> (usize, usize) {
        let mut found = 0;
        for (i, (start, _)) in self.lines.iter().enumerate() {
            if *start <= offset {
                found = i;
            }
        }
        (found, offset.saturating_sub(self.lines[found].0))
    }

    /// The top of line `index`, from the block's top.
    pub fn line_top(&self, index: usize) -> Pixels {
        self.lines[..index]
            .iter()
            .map(|(_, line)| line.size(self.line_height).height)
            .fold(px(0.), |a, b| a + b)
    }
}

impl Layout {
    /// Where the caret at `pos` stands: the top of its row in content coordinates, and the
    /// row's height.
    pub fn caret(&self, pos: Pos) -> Option<(Point<Pixels>, Pixels)> {
        let block = self.blocks.get(pos.block)?;
        if block.lines.is_empty() {
            return Some((point(block.left, block.top), block.line_height));
        }
        let (line_ix, local) = block.line_at(pos.offset);
        let line = &block.lines[line_ix].1;
        let local = local.min(line.len());
        let at = line
            .position_for_index(local, block.line_height)
            .unwrap_or_default();
        let row = (at.y / block.line_height).round() as usize;
        Some((
            point(
                block.left + at.x + block.row_offset(line, row),
                block.top + block.line_top(line_ix) + at.y,
            ),
            block.line_height,
        ))
    }

    /// The place nearest `at` (content coordinates).
    pub fn position_at(&self, at: Point<Pixels>) -> Pos {
        let Some(first) = self.blocks.first() else {
            return Pos::default();
        };
        if at.y < first.top {
            return Pos {
                block: 0,
                offset: 0,
            };
        }
        let mut chosen = self.blocks.len() - 1;
        for (i, block) in self.blocks.iter().enumerate() {
            if at.y < block.top + block.height {
                chosen = i;
                break;
            }
        }
        let block = &self.blocks[chosen];
        if block.lines.is_empty() {
            return Pos {
                block: chosen,
                offset: 0,
            };
        }
        let y = (at.y - block.top).max(px(0.));
        let mut line_ix = 0;
        let mut top = px(0.);
        for (i, (_, line)) in block.lines.iter().enumerate() {
            let height = line.size(block.line_height).height;
            line_ix = i;
            if y < top + height || i == block.lines.len() - 1 {
                break;
            }
            top += height;
        }
        let (start, line) = &block.lines[line_ix];
        let in_line = (y - top).max(px(0.));
        let row = ((in_line / block.line_height) as usize).min(rows(line).len() - 1);
        let local = point(at.x - block.left - block.row_offset(line, row), in_line);
        let local = point(local.x.max(px(0.)), local.y);
        let index = match line.closest_index_for_position(local, block.line_height) {
            Ok(i) | Err(i) => i,
        };
        Pos {
            block: chosen,
            offset: start + index.min(line.len()),
        }
    }

    /// The boxes `range` of `block`'s text is drawn in, one a row.
    pub fn boxes(&self, block: usize, range: Range<usize>) -> Vec<Bounds<Pixels>> {
        let Some(block) = self.blocks.get(block) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, (start, line)) in block.lines.iter().enumerate() {
            let top = block.top + block.line_top(i);
            for (r, row) in rows(line).into_iter().enumerate() {
                let from = range.start.max(start + row.start);
                let to = range.end.min(start + row.end);
                if from >= to {
                    continue;
                }
                let x_of = |at: usize| {
                    if at <= row.start {
                        return px(0.);
                    }
                    line.position_for_index(at, block.line_height)
                        .map_or(px(0.), |p| p.x)
                };
                let (left, right) = (x_of(from - start), x_of(to - start));
                out.push(Bounds::new(
                    point(
                        block.left + block.row_offset(line, r) + left,
                        top + block.line_height * r,
                    ),
                    gpui::size((right - left).max(px(0.)), block.line_height),
                ));
            }
        }
        out
    }

    /// The start and end, in the block's text, of the row holding `pos`.
    pub fn row_span(&self, pos: Pos) -> Option<Range<usize>> {
        let block = self.blocks.get(pos.block)?;
        if block.lines.is_empty() {
            return Some(0..0);
        }
        let (line_ix, local) = block.line_at(pos.offset);
        let (start, line) = &block.lines[line_ix];
        let all = rows(line);
        let last = all.len() - 1;
        let row = all
            .iter()
            .enumerate()
            // A place on a wrap belongs to the row it starts, except at the very end.
            .find(|(i, r)| local < r.end || *i == last)
            .map_or(last, |(i, _)| i);
        let r = &all[row];
        Some(start + r.start..start + r.end)
    }
}

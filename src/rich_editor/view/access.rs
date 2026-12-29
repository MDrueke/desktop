//! What a screen reader is told about the editor: one multi-line text field whose lines
//! are text runs (with each character's place, so it can follow the caret and read by word
//! and line), the pictures as images, and the selection. A screen reader can also move the
//! selection. Built only while one is running (`gpui::Window::is_a11y_active`).

use gpui::accesskit::{
    Node, NodeId, Rect, Role, TextDirection, TextPosition, TextSelection as AccessSelection,
};
use gpui::{A11ySubtreeBuilder, point, px};
use unicode_segmentation::UnicodeSegmentation;

use super::{NativeEditor, Pos, Selection};

/// A row of text as the screen reader has it: its node, and where it is in its block.
#[derive(Clone, Debug)]
pub(super) struct Row {
    pub id: NodeId,
    pub block: usize,
    /// The row's first byte in the block's text.
    pub start: usize,
    /// The row's text, without the line break that may end it.
    pub text: String,
    /// The last row of its line: a position at its end is in it, not in the next one.
    pub terminal: bool,
}

impl Row {
    fn end(&self) -> usize {
        self.start + self.text.len()
    }

    /// The position at character `index` of the row.
    fn pos(&self, index: usize) -> Pos {
        let byte = self
            .text
            .char_indices()
            .nth(index)
            .map_or(self.text.len(), |(i, _)| i);
        Pos {
            block: self.block,
            offset: self.start + byte,
        }
    }

    /// The character of this row that `pos` is at, when it is in it.
    fn index_of(&self, pos: Pos) -> Option<usize> {
        let inside = pos.block == self.block
            && pos.offset >= self.start
            && (pos.offset < self.end() || (self.terminal && pos.offset == self.end()));
        inside.then(|| {
            self.text
                .get(..pos.offset - self.start)
                .map_or(0, |before| before.chars().count())
        })
    }
}

/// The most characters one text run holds: its word starts are bytes.
const RUN: usize = 200;

/// `range` of `text`, cut into pieces of at most `RUN` characters.
fn chunks(text: &str, range: std::ops::Range<usize>) -> Vec<std::ops::Range<usize>> {
    let Some(row) = text.get(range.clone()) else {
        return vec![range];
    };
    let mut out = Vec::new();
    let mut from = range.start;
    let mut count = 0;
    for (i, _) in row.char_indices() {
        if count == RUN {
            out.push(from..range.start + i);
            from = range.start + i;
            count = 0;
        }
        count += 1;
    }
    out.push(from..range.end);
    out
}

/// The character index each word of `text` starts at, the space after a word counted with
/// it.
fn word_starts(text: &str) -> Box<[u8]> {
    let mut starts: Vec<u8> = Vec::new();
    let mut at = 0usize;
    let mut after_space = false;
    for piece in text.split_word_bounds() {
        let space = piece.chars().all(char::is_whitespace);
        // A word starts after the space that follows another, and the first piece starts one.
        if !(space && !starts.is_empty())
            && (starts.is_empty() || after_space || !space)
            && let Ok(i) = u8::try_from(at)
        {
            starts.push(i);
        }
        after_space = space;
        at += piece.chars().count();
    }
    starts.into_boxed_slice()
}

impl NativeEditor {
    /// The editor's text runs and pictures, as children of its text field's node; and the
    /// selection on that node.
    pub fn a11y(&self, tree: &mut A11ySubtreeBuilder) {
        let shared = &self.shared;
        let s = shared.state.borrow();
        let Some(placed) = s.placed else {
            return;
        };
        let blocks = &s.ed.doc.blocks;
        // The layout is the last frame's: not used if the document has changed since.
        if s.layout.blocks.len() != blocks.len() {
            return;
        }
        // A proofread's bar, said as it changes, and the button the keys are on.
        if let Some(fix) = &s.fix {
            let (says, button) = fix.spoken();
            for (i, words) in [Some(says), button].into_iter().flatten().enumerate() {
                let mut node = Node::new(Role::Status);
                node.set_live(gpui::accesskit::Live::Polite);
                node.set_label(words.clone());
                node.set_value(words);
                tree.push_child(tree.synthetic_node_id(("fix", i)), node);
            }
        }
        let origin = placed.origin - point(px(0.), s.scroll);
        let mut table: Vec<Row> = Vec::new();
        for (i, block) in blocks.iter().enumerate() {
            let lay = &s.layout.blocks[i];
            if let Some(picture) = lay.picture {
                let mut node = Node::new(Role::Image);
                if let super::Kind::Image(image) = &block.kind {
                    node.set_label(image.alt.clone());
                }
                let b = gpui::Bounds::new(origin + picture.origin, picture.size);
                node.set_bounds(Rect {
                    x0: f32::from(b.left()) as f64,
                    y0: f32::from(b.top()) as f64,
                    x1: f32::from(b.right()) as f64,
                    y1: f32::from(b.bottom()) as f64,
                });
                tree.push_child(tree.synthetic_node_id(("picture", i)), node);
                continue;
            }
            // More after this block: its end is a line break.
            let more = i + 1 < blocks.len();
            if lay.lines.is_empty() {
                let text = if more { "\n" } else { "" };
                let mut node = Node::new(Role::TextRun);
                node.set_value(text);
                node.set_text_direction(TextDirection::LeftToRight);
                let (x, y) = (
                    f32::from(origin.x + lay.left) as f64,
                    f32::from(origin.y + lay.top) as f64,
                );
                node.set_bounds(Rect {
                    x0: x,
                    y0: y,
                    x1: x,
                    y1: y + f32::from(lay.line_height) as f64,
                });
                node.set_character_lengths(if more { vec![1u8] } else { vec![] });
                node.set_character_positions(if more { vec![0f32] } else { vec![] });
                node.set_character_widths(if more { vec![0f32] } else { vec![] });
                node.set_word_starts(if more { vec![0u8] } else { vec![] });
                let id = tree.synthetic_node_id(("run", i, 0usize, 0usize));
                tree.push_child(id, node);
                table.push(Row {
                    id,
                    block: i,
                    start: 0,
                    text: String::new(),
                    terminal: true,
                });
                continue;
            }
            for (li, (line_start, line)) in lay.lines.iter().enumerate() {
                let ranges = super::rows(line);
                let line_top = lay.line_top(li);
                for (ri, row_range) in ranges.iter().enumerate() {
                    let row_x0 = line
                        .position_for_index(row_range.start, lay.line_height)
                        .map_or(0., |p| f32::from(p.x));
                    // A row longer than a node can describe (its offsets are bytes) is
                    // told in pieces.
                    let pieces = chunks(&line.text, row_range.clone());
                    let count = pieces.len();
                    for (ci, range) in pieces.into_iter().enumerate() {
                        let terminal = ri + 1 == ranges.len() && ci + 1 == count;
                        let Some(shown) = line.text.get(range.clone()) else {
                            continue;
                        };
                        let breaks = terminal && (li + 1 < lay.lines.len() || more);
                        let value = if breaks {
                            format!("{shown}\n")
                        } else {
                            shown.to_string()
                        };
                        // Each character's left edge and width, from the row's left.
                        let x_at = |byte: usize| {
                            line.position_for_index(range.start + byte, lay.line_height)
                                .map_or(0., |p| f32::from(p.x))
                        };
                        let x0 = x_at(0);
                        let end = shown.len();
                        let mut lengths = Vec::new();
                        let mut positions = Vec::new();
                        let mut widths = Vec::new();
                        let ends: Vec<usize> = shown
                            .char_indices()
                            .map(|(i, c)| i + c.len_utf8())
                            .collect();
                        for ((i, c), next) in shown.char_indices().zip(&ends) {
                            lengths.push(c.len_utf8() as u8);
                            let left = x_at(i) - x0;
                            positions.push(left);
                            // The row's last character ends where the row does.
                            let right = if *next >= end && !terminal {
                                left + f32::from(lay.line_height) * 0.5
                            } else {
                                (x_at(*next) - x0).max(left)
                            };
                            widths.push(right - left);
                        }
                        let width = positions
                            .last()
                            .zip(widths.last())
                            .map_or(0., |(p, w)| p + w);
                        if breaks {
                            lengths.push(1);
                            positions.push(width);
                            widths.push(0.);
                        }
                        let left = origin.x + lay.left + lay.row_offset(line, ri) + px(x0 - row_x0);
                        let top = origin.y + lay.top + line_top + lay.line_height * ri as f32;
                        let mut node = Node::new(Role::TextRun);
                        node.set_word_starts(word_starts(&value));
                        node.set_value(value);
                        node.set_text_direction(TextDirection::LeftToRight);
                        node.set_character_lengths(lengths);
                        node.set_character_positions(positions);
                        node.set_character_widths(widths);
                        node.set_bounds(Rect {
                            x0: f32::from(left) as f64,
                            y0: f32::from(top) as f64,
                            x1: f32::from(left) as f64 + width as f64,
                            y1: f32::from(top + lay.line_height) as f64,
                        });
                        let id = tree.synthetic_node_id(("run", i, li, ri, ci));
                        tree.push_child(id, node);
                        table.push(Row {
                            id,
                            block: i,
                            start: line_start + range.start,
                            text: shown.to_string(),
                            terminal,
                        });
                    }
                }
            }
        }
        // The selection, where both ends are in a row.
        let at = |pos: Pos| {
            table.iter().find_map(|row| {
                row.index_of(pos).map(|character_index| TextPosition {
                    node: row.id,
                    character_index,
                })
            })
        };
        if let (Some(anchor), Some(focus)) = (at(s.ed.sel.anchor), at(s.ed.sel.head)) {
            tree.parent_node()
                .set_text_selection(AccessSelection { anchor, focus });
        }
        drop(s);
        shared.a11y_rows.replace(table);
    }

    /// A screen reader moved the caret or the selection.
    pub fn a11y_select(&self, selection: AccessSelection) {
        let shared = &self.shared;
        let table = shared.a11y_rows.borrow();
        let find = |p: TextPosition| {
            table
                .iter()
                .find(|row| row.id == p.node)
                .map(|row| row.pos(p.character_index))
        };
        let (Some(anchor), Some(head)) = (find(selection.anchor), find(selection.focus)) else {
            return;
        };
        drop(table);
        let mut s = shared.state.borrow_mut();
        // Only where the places still are in the document.
        let ok = |p: Pos| {
            s.ed.doc
                .blocks
                .get(p.block)
                .is_some_and(|b| p.offset <= b.text.len() && b.text.is_char_boundary(p.offset))
        };
        if ok(anchor) && ok(head) {
            shared.set_selection(&mut s, Selection { anchor, head }, false);
        }
        drop(s);
        shared.poke();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_start_where_the_text_says() {
        assert_eq!(&*word_starts("Hello big world\n"), &[0, 6, 10]);
        assert_eq!(&*word_starts("a, b"), &[0, 1, 3]);
        assert_eq!(word_starts("").len(), 0);
    }

    #[test]
    fn a_row_finds_its_positions() {
        let row = Row {
            id: NodeId(1),
            block: 2,
            start: 10,
            text: "héllo".into(),
            terminal: false,
        };
        let pos = |offset| Pos { block: 2, offset };
        assert_eq!(row.index_of(pos(10)), Some(0));
        assert_eq!(row.index_of(pos(13)), Some(2));
        // The end belongs to the next row of a wrapped line, but to this one at a line's end.
        assert_eq!(row.index_of(pos(16)), None);
        let last = Row {
            terminal: true,
            ..row.clone()
        };
        assert_eq!(last.index_of(pos(16)), Some(5));
        assert_eq!(last.pos(2), pos(13));
        assert_eq!(last.pos(99), pos(16));
        assert_eq!(
            row.index_of(Pos {
                block: 3,
                offset: 10
            }),
            None
        );
    }

    #[test]
    fn a_long_row_is_told_in_pieces_a_run_can_hold() {
        let text = "é".repeat(450);
        let pieces = chunks(&text, 0..text.len());
        assert_eq!(pieces.len(), 3);
        assert!(
            pieces
                .iter()
                .all(|r| text[r.clone()].chars().count() <= RUN)
        );
        assert_eq!(pieces.last().map(|r| r.end), Some(text.len()));
        assert_eq!(chunks("short", 0..5), vec![0..5]);
    }
}

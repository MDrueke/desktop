//! The document the native message editor edits: blocks of text with marks, a selection,
//! and an undo history.
//!
//! Every edit goes through `Editor::replace_blocks`: it swaps a range of blocks for new ones
//! and records the blocks it took out, which is all undo needs. Typing joins one step until
//! something else is done.

use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation as _;

/// A colour as red, green, blue, alpha bytes.
pub type Rgba = [u8; 4];

/// The fonts the toolbar offers. Another font in loaded HTML is taken for the nearest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Sans,
    Serif,
    Fixed,
    Wide,
    Narrow,
}

/// The sizes the toolbar offers besides the message's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Size {
    Small,
    Large,
    Huge,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Justify,
}

/// A picture the editor shows: `id` names the bytes the app keeps (`nimbra-img:<id>`), or
/// `src` holds a `data:` address that was loaded with the message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Image {
    pub id: Option<String>,
    pub src: Option<String>,
    pub alt: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// As wide as the message (`width="100%"`, whatever width it is read at).
    pub full: bool,
    /// Where a click on it goes.
    pub link: Option<String>,
    /// The key of the decoded picture (`key`): a `data:` address can be megabytes, so it is
    /// hashed once. `src` and `id` are not changed once the picture is made.
    pub(super) key: std::sync::OnceLock<Option<String>>,
}

impl Image {
    /// A picture's name for caches: its id, else a hash of its `data:` address. `None` for
    /// a picture with neither.
    pub fn key(&self) -> Option<&str> {
        self.key
            .get_or_init(|| match (&self.id, &self.src) {
                (Some(id), _) => Some(format!("id:{id}")),
                (None, Some(src)) => {
                    use std::hash::{Hash as _, Hasher as _};
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    src.hash(&mut hasher);
                    Some(format!("src:{:x}", hasher.finish()))
                }
                _ => None,
            })
            .as_deref()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Paragraph,
    /// 1 to 3.
    Heading(u8),
    Item {
        ordered: bool,
        depth: u8,
    },
    /// A quote written in this message (`blockquote`), nested `depth` deep, from 1.
    Quote(u8),
    Pre,
    /// A picture on a line of its own.
    Image(Image),
}

/// What a stretch of text looks like beyond the block's own look.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<String>,
    pub color: Option<Rgba>,
    pub highlight: Option<Rgba>,
}

impl Marks {
    pub fn is_plain(&self) -> bool {
        *self == Marks::default()
    }
}

/// A stretch of a block's text with marks. A block lists only its marked stretches, in
/// order, never overlapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub range: Range<usize>,
    pub marks: Marks,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    pub text: String,
    pub runs: Vec<Run>,
    /// How far a paragraph is moved in (`margin-left`), in steps.
    pub indent: u8,
    pub align: Align,
    pub family: Option<Family>,
    pub size: Option<Size>,
    /// Part of the signature (the region the app shows its handle above).
    pub sig: bool,
    /// Drawn to the right of the picture block before it (a signature's picture beside its
    /// text): the text blocks that follow a picture block with this set.
    pub beside: bool,
}

impl Block {
    pub fn new(kind: Kind) -> Self {
        Block {
            kind,
            ..Block::default()
        }
    }

    pub fn paragraph(text: &str) -> Self {
        Block {
            text: text.to_string(),
            ..Block::default()
        }
    }

    pub fn is_text(&self) -> bool {
        !matches!(self.kind, Kind::Image(_))
    }

    /// The text covered by `range`'s marks in order, plain stretches included.
    pub fn segments(&self) -> Vec<(Range<usize>, Marks)> {
        let mut out = Vec::new();
        let mut at = 0;
        for run in &self.runs {
            if run.range.start > at {
                out.push((at..run.range.start, Marks::default()));
            }
            out.push((run.range.clone(), run.marks.clone()));
            at = run.range.end;
        }
        if at < self.text.len() {
            out.push((at..self.text.len(), Marks::default()));
        }
        out
    }

    /// Sets the runs from a cover of the text: plain stretches and empty ones are left
    /// out, neighbours with the same marks are joined.
    pub fn set_segments(&mut self, segments: Vec<(Range<usize>, Marks)>) {
        let mut runs: Vec<Run> = Vec::new();
        for (range, marks) in segments {
            if range.is_empty() || marks.is_plain() {
                continue;
            }
            match runs.last_mut() {
                Some(last) if last.range.end == range.start && last.marks == marks => {
                    last.range.end = range.end;
                }
                _ => runs.push(Run { range, marks }),
            }
        }
        self.runs = runs;
    }

    /// The marks of the character before `offset`, or after it at the start: what typing
    /// there continues.
    pub fn marks_at(&self, offset: usize) -> Marks {
        let probe = if offset > 0 { offset - 1 } else { 0 };
        self.runs
            .iter()
            .find(|run| run.range.contains(&probe))
            .map(|run| run.marks.clone())
            .unwrap_or_default()
    }

    /// Puts `text` in at `offset` with `marks`.
    pub fn insert(&mut self, offset: usize, text: &str, marks: &Marks) {
        // HTML import appends text nodes in order. Only the last run can change.
        if offset == self.text.len() {
            self.text.push_str(text);
            if !text.is_empty() && !marks.is_plain() {
                if let Some(last) = self.runs.last_mut()
                    && last.range.end == offset
                    && last.marks == *marks
                {
                    last.range.end = self.text.len();
                } else {
                    self.runs.push(Run {
                        range: offset..self.text.len(),
                        marks: marks.clone(),
                    });
                }
            }
            return;
        }
        let segments = self.segments();
        self.text.insert_str(offset, text);
        let len = text.len();
        let mut out = Vec::with_capacity(segments.len() + 2);
        let mut placed = false;
        for (range, m) in segments {
            if range.end <= offset {
                out.push((range, m));
            } else if range.start >= offset {
                if !placed {
                    out.push((offset..offset + len, marks.clone()));
                    placed = true;
                }
                out.push((range.start + len..range.end + len, m));
            } else {
                out.push((range.start..offset, m.clone()));
                out.push((offset..offset + len, marks.clone()));
                placed = true;
                out.push((offset + len..range.end + len, m));
            }
        }
        if !placed {
            out.push((offset..offset + len, marks.clone()));
        }
        self.set_segments(out);
    }

    /// Takes `range` out of the text.
    pub fn delete(&mut self, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let cut = range.len();
        let moved = |p: usize| {
            if p <= range.start {
                p
            } else if p >= range.end {
                p - cut
            } else {
                range.start
            }
        };
        let out = self
            .segments()
            .into_iter()
            .map(|(r, m)| (moved(r.start)..moved(r.end), m))
            .collect();
        self.text.replace_range(range, "");
        self.set_segments(out);
    }

    /// Cuts the block at `offset`: this keeps what is before it, the new block what is
    /// after it, with its marks.
    pub fn split_off(&mut self, offset: usize) -> Block {
        let segments = self.segments();
        let mut tail = Block {
            text: self.text.split_off(offset),
            ..self.clone()
        };
        let mut head = Vec::new();
        let mut rest = Vec::new();
        for (r, m) in segments {
            if r.end <= offset {
                head.push((r, m));
            } else if r.start >= offset {
                rest.push((r.start - offset..r.end - offset, m));
            } else {
                head.push((r.start..offset, m.clone()));
                rest.push((0..r.end - offset, m));
            }
        }
        self.set_segments(head);
        tail.set_segments(rest);
        tail
    }

    /// Adds `other`'s text to the end, its marks with it.
    pub fn append(&mut self, other: &Block) {
        let shift = self.text.len();
        self.text.push_str(&other.text);
        let mut segments = self.segments();
        segments.extend(
            other
                .segments()
                .into_iter()
                .map(|(r, m)| (r.start + shift..r.end + shift, m)),
        );
        self.set_segments(segments);
    }

    /// Changes the marks on `range`.
    pub fn mark(&mut self, range: Range<usize>, change: &dyn Fn(&mut Marks)) {
        if range.is_empty() {
            return;
        }
        let mut out = Vec::new();
        for (r, m) in self.segments() {
            if r.end <= range.start || r.start >= range.end {
                out.push((r, m));
                continue;
            }
            if r.start < range.start {
                out.push((r.start..range.start, m.clone()));
            }
            let mut inside = m.clone();
            change(&mut inside);
            out.push((r.start.max(range.start)..r.end.min(range.end), inside));
            if r.end > range.end {
                out.push((range.end..r.end, m));
            }
        }
        self.set_segments(out);
    }
}

/// A place in the text: block, then byte offset in the block's text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub block: usize,
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Pos,
    pub head: Pos,
}

impl Selection {
    pub fn caret(at: Pos) -> Self {
        Selection {
            anchor: at,
            head: at,
        }
    }

    pub fn is_caret(&self) -> bool {
        self.anchor == self.head
    }

    /// First and last place, whichever way the selection was made.
    pub fn ordered(&self) -> (Pos, Pos) {
        if self.anchor <= self.head {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doc {
    pub blocks: Vec<Block>,
}

impl Default for Doc {
    fn default() -> Self {
        Doc {
            blocks: vec![Block::default()],
        }
    }
}

/// One undo step: where `removed` blocks stood, and how many blocks took their place.
#[derive(Clone, Debug)]
struct Step {
    at: usize,
    removed: Vec<Block>,
    added: usize,
    before: Selection,
    after: Selection,
    /// A step of typing, which the next typing may join.
    typing: bool,
    /// It changed the signature, not the message: it goes when another signature comes.
    sig: bool,
}

#[derive(Debug, Default)]
pub struct Editor {
    pub doc: Doc,
    pub sel: Selection,
    /// Marks the next typed text takes, after a toolbar toggle with nothing selected.
    pub pending: Option<Marks>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// How many edits have been made, for what wants to know whether the text changed.
    pub revision: u64,
    pub signature_changed: bool,
    /// Shown, not edited (Settings' signature preview): every change is refused.
    pub read_only: bool,
    /// The signature holds what the blocks can't (a table, exact sizes): changes to it are
    /// refused, or it would be sent without.
    pub signature_locked: bool,
    /// The next text replaces what the input method composed so far: the same undo step.
    pub composing: bool,
}

const HISTORY: usize = 500;

pub(super) fn grapheme_before(text: &str, offset: usize) -> usize {
    text[..offset]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(i, _)| i)
}

pub(super) fn grapheme_after(text: &str, offset: usize) -> usize {
    text[offset..]
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| offset + g.len())
}

impl Editor {
    pub fn new(doc: Doc) -> Self {
        let mut doc = doc;
        if doc.blocks.is_empty() {
            doc.blocks.push(Block::default());
        }
        // The signature is the last blocks: marks on earlier ones (a loaded page that is
        // not as `emit` writes it) are not a region of their own.
        let from = doc.blocks.iter().rposition(|b| !b.sig).map_or(0, |i| i + 1);
        doc.blocks[..from].iter_mut().for_each(|b| b.sig = false);
        Editor {
            doc,
            ..Editor::default()
        }
    }

    /// Replaces the whole document; the history starts over.
    pub fn set_doc(&mut self, doc: Doc) {
        // The revision goes on counting: a layout made for the document before must not be
        // taken for this one's (a new signature after one not edited, both at 0).
        let revision = self.revision + 1;
        *self = Editor::new(doc);
        self.revision = revision;
    }

    /// Where the signature starts: the first of its blocks (they come last), or the number
    /// of blocks when there is none.
    pub fn boundary(&self) -> usize {
        self.doc
            .blocks
            .iter()
            .position(|b| b.sig)
            .unwrap_or(self.doc.blocks.len())
    }

    /// Puts `blocks` in as the signature, in place of the one there was. It is not an edit
    /// of the message: the history forgets only what was done to the signature before.
    pub fn set_signature(&mut self, mut blocks: Vec<Block>) {
        let boundary = self.boundary();
        self.doc.blocks.truncate(boundary);
        if self.doc.blocks.is_empty() {
            self.doc.blocks.push(Block::default());
        }
        for block in &mut blocks {
            block.sig = true;
        }
        self.doc.blocks.extend(blocks);
        // The message's own steps change blocks before the signature: they still fit.
        self.undo.retain(|step| !step.sig);
        self.redo.retain(|step| !step.sig);
        if let Some(step) = self.undo.last_mut() {
            step.typing = false;
        }
        self.pending = None;
        self.revision += 1;
        self.sel = Selection {
            anchor: self.clamp(self.sel.anchor),
            head: self.clamp(self.sel.head),
        };
    }

    /// The first and last place of the region `at` is in: the message or the signature.
    pub fn region(&self, at: Pos) -> (Pos, Pos) {
        let boundary = self.boundary();
        let (first, last) = if at.block >= boundary {
            (boundary, self.doc.blocks.len() - 1)
        } else {
            (0, boundary - 1)
        };
        (
            Pos {
                block: first,
                offset: 0,
            },
            Pos {
                block: last,
                offset: self.doc.blocks[last].text.len(),
            },
        )
    }

    /// The end of the message's text, above the signature.
    pub fn body_end(&self) -> Pos {
        self.region(Pos::default()).1
    }

    /// A selection reaching from the text into the signature (or back) stops at the edge of
    /// the region it began in: an edit over it never joins the two.
    fn keep_to_region(&mut self) {
        let Selection { anchor, head } = self.sel;
        if self.doc.blocks[anchor.block].sig == self.doc.blocks[head.block].sig {
            return;
        }
        let (first, last) = self.region(anchor);
        self.sel.head = if head < anchor { first } else { last };
    }

    /// Whether an edit at the selection would change a signature that can't be edited.
    pub fn locked_here(&self) -> bool {
        self.signature_locked && self.doc.blocks[self.sel.anchor.block].sig
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn clamp(&self, pos: Pos) -> Pos {
        let block = pos.block.min(self.doc.blocks.len() - 1);
        let text = &self.doc.blocks[block].text;
        let mut offset = pos.offset.min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        Pos { block, offset }
    }

    pub fn select(&mut self, selection: Selection) {
        self.sel = Selection {
            anchor: self.clamp(selection.anchor),
            head: self.clamp(selection.head),
        };
        self.pending = None;
        // A cursor move ends the typing step.
        if let Some(step) = self.undo.last_mut() {
            step.typing = false;
        }
    }

    /// Swaps `range` of blocks for `blocks`, recording how to undo it.
    fn replace_blocks(
        &mut self,
        range: Range<usize>,
        mut blocks: Vec<Block>,
        after: Selection,
        typing: bool,
    ) {
        let of_signature = self.doc.blocks[range.clone()]
            .iter()
            .chain(&blocks)
            .any(|b| b.sig);
        if self.read_only || (self.signature_locked && of_signature) {
            return;
        }
        // The message is never without a line to write on, signature or not.
        if blocks.is_empty()
            && range.start == 0
            && (range.end == self.boundary() || range.end == self.doc.blocks.len())
        {
            blocks.push(Block::default());
        }
        let before = self.sel;
        let added = blocks.len();
        let at = range.start;
        let removed: Vec<Block> = self.doc.blocks.splice(range, blocks).collect();
        self.signature_changed |= of_signature;
        self.sel = after;
        self.revision += 1;
        self.redo.clear();
        if typing
            && let Some(last) = self.undo.last_mut()
            && (last.typing || self.composing)
            && last.at == at
            && last.added == 1
            && removed.len() == 1
            && added == 1
        {
            last.after = after;
            return;
        }
        self.undo.push(Step {
            at,
            removed,
            added,
            before,
            after,
            typing,
            sig: of_signature,
        });
        if self.undo.len() > HISTORY {
            self.undo.remove(0);
        }
    }

    /// Puts `blocks` in the place of as many from `first` on, with the selection `after`: as
    /// one step to undo, or (`step` false) for a look, put back the same way before anything
    /// else changes.
    pub(super) fn put_blocks(
        &mut self,
        first: usize,
        blocks: Vec<Block>,
        after: Selection,
        step: bool,
    ) {
        let range = first..first + blocks.len();
        if step {
            self.replace_blocks(range, blocks, after, false);
        } else {
            self.doc.blocks.splice(range, blocks);
            self.sel = after;
            self.revision += 1;
        }
        self.pending = None;
    }

    /// Puts `step`'s blocks back and returns the step that undoes that.
    fn apply(&mut self, step: Step) -> Step {
        let count = step.removed.len();
        self.signature_changed |= step.removed.iter().any(|b| b.sig)
            || self.doc.blocks[step.at..step.at + step.added]
                .iter()
                .any(|b| b.sig);
        let taken: Vec<Block> = self
            .doc
            .blocks
            .splice(step.at..step.at + step.added, step.removed)
            .collect();
        if self.doc.blocks.is_empty() {
            self.doc.blocks.push(Block::default());
        }
        self.pending = None;
        self.revision += 1;
        Step {
            at: step.at,
            removed: taken,
            added: count,
            typing: false,
            ..step
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(step) = self.undo.pop() else {
            return false;
        };
        let inverse = self.apply(step);
        self.sel = self.clamp_sel(inverse.before);
        self.redo.push(inverse);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(step) = self.redo.pop() else {
            return false;
        };
        let inverse = self.apply(step);
        self.sel = self.clamp_sel(inverse.after);
        self.undo.push(inverse);
        true
    }

    fn clamp_sel(&self, sel: Selection) -> Selection {
        Selection {
            anchor: self.clamp(sel.anchor),
            head: self.clamp(sel.head),
        }
    }

    /// The marks typing at the caret takes.
    pub fn typing_marks(&self) -> Marks {
        if let Some(pending) = &self.pending {
            return pending.clone();
        }
        let (start, _) = self.sel.ordered();
        let mut marks = self.doc.blocks[start.block].marks_at(start.offset);
        // Typing at the edge of a link goes on outside it.
        if marks.link.is_some() {
            let block = &self.doc.blocks[start.block];
            let inside = block.runs.iter().any(|r| {
                r.marks.link == marks.link
                    && r.range.start < start.offset
                    && start.offset < r.range.end
            });
            if !inside {
                marks.link = None;
            }
        }
        marks
    }

    /// Types `text` at the caret, over the selection. A line break starts a new paragraph.
    pub fn insert_text(&mut self, text: &str) {
        if text.is_empty() && self.sel.is_caret() {
            return;
        }
        self.keep_to_region();
        // Nothing left to take out in this region.
        if (text.is_empty() && self.sel.is_caret()) || self.locked_here() {
            return;
        }
        let marks = self.typing_marks();
        let (start, end) = self.sel.ordered();
        let in_signature = self.doc.blocks[start.block].sig;
        let mut lines = text.split('\n').map(|l| l.trim_end_matches('\r'));
        let first = lines.next().unwrap_or("");
        let rest: Vec<&str> = lines.collect();

        // What is before the selection, and what is after it. A picture block has no text:
        // the typing replaces it.
        let text_of = |block: &Block| {
            if block.is_text() {
                block.clone()
            } else {
                Block::default()
            }
        };
        let mut head = text_of(&self.doc.blocks[start.block]);
        drop(head.split_off(start.offset.min(head.text.len())));
        let mut tail = text_of(&self.doc.blocks[end.block]);
        let tail = tail.split_off(end.offset.min(tail.text.len()));

        head.sig = in_signature;
        head.insert(head.text.len(), first, &marks);
        let mut blocks = vec![head];
        for line in &rest {
            let mut block = Block {
                kind: next_kind(&blocks[blocks.len() - 1].kind),
                sig: in_signature,
                ..Block::default()
            };
            block.insert(0, line, &marks);
            blocks.push(block);
        }
        let last = blocks.len() - 1;
        let caret = Pos {
            block: start.block + last,
            offset: blocks[last].text.len(),
        };
        blocks[last].append(&tail);
        let typing = rest.is_empty() && (self.sel.is_caret() || self.composing);
        self.replace_blocks(
            start.block..end.block + 1,
            blocks,
            Selection::caret(caret),
            typing,
        );
    }

    /// A selected picture has no text range. Cut still replaces it, including
    /// when it is the first line of the signature.
    pub fn cut_selection(&mut self) {
        if self.sel.is_caret() && !self.doc.blocks[self.sel.head.block].is_text() {
            let index = self.sel.head.block;
            let blank = Block {
                sig: self.doc.blocks[index].sig,
                ..Default::default()
            };
            self.replace_blocks(index..index + 1, vec![blank], self.sel, false);
        } else {
            self.delete_selection();
        }
    }

    /// Takes the selection out.
    pub fn delete_selection(&mut self) -> bool {
        if self.sel.is_caret() {
            return false;
        }
        self.insert_text("");
        true
    }

    /// Backspace.
    pub fn backspace(&mut self) {
        if self.read_only || self.locked_here() || self.delete_selection() {
            return;
        }
        let at = self.sel.head;
        let block = &self.doc.blocks[at.block];
        if block.is_text() && at.offset > 0 {
            let from = grapheme_before(&block.text, at.offset);
            self.sel = Selection {
                anchor: Pos {
                    block: at.block,
                    offset: from,
                },
                head: at,
            };
            self.delete_selection();
        } else {
            self.join_back(at.block);
        }
    }

    /// Backspace at the start of a block: a list item, heading or quote becomes a
    /// paragraph first, a paragraph joins the one before it, a picture is taken out.
    fn join_back(&mut self, index: usize) {
        let block = self.doc.blocks[index].clone();
        // The signature keeps to itself: Backspace at its start doesn't pull it into the text.
        if block.sig && index > 0 && !self.doc.blocks[index - 1].sig {
            return;
        }
        if block.is_text() && (!matches!(block.kind, Kind::Paragraph) || block.indent > 0) {
            self.plain_start(index);
        } else if !block.is_text() {
            let caret = match index.checked_sub(1).map(|i| &self.doc.blocks[i]) {
                Some(prev) if prev.is_text() => Pos {
                    block: index - 1,
                    offset: prev.text.len(),
                },
                _ => Pos {
                    block: index.saturating_sub(1),
                    offset: 0,
                },
            };
            self.replace_blocks(index..index + 1, Vec::new(), Selection::caret(caret), false);
        } else if index > 0 {
            let prev = self.doc.blocks[index - 1].clone();
            if prev.is_text() {
                let mut joined = prev;
                let offset = joined.text.len();
                joined.append(&block);
                let caret = Selection::caret(Pos {
                    block: index - 1,
                    offset,
                });
                self.replace_blocks(index - 1..index + 1, vec![joined], caret, false);
            } else {
                // Backspace after a picture takes the picture out.
                let caret = Selection::caret(Pos {
                    block: index - 1,
                    offset: 0,
                });
                self.replace_blocks(index - 1..index, Vec::new(), caret, false);
            }
        }
    }

    fn plain_start(&mut self, index: usize) {
        let mut block = self.doc.blocks[index].clone();
        block.kind = Kind::Paragraph;
        block.indent = 0;
        let after = Selection::caret(Pos {
            block: index,
            offset: 0,
        });
        self.replace_blocks(index..index + 1, vec![block], after, false);
    }

    /// Delete.
    pub fn delete_forward(&mut self) {
        if self.read_only || self.locked_here() || self.delete_selection() {
            return;
        }
        let at = self.sel.head;
        let block = &self.doc.blocks[at.block];
        if at.offset < block.text.len() {
            let to = grapheme_after(&block.text, at.offset);
            self.sel = Selection {
                anchor: at,
                head: Pos {
                    block: at.block,
                    offset: to,
                },
            };
            self.delete_selection();
        } else if at.block + 1 < self.doc.blocks.len()
            && self.doc.blocks[at.block + 1].sig == block.sig
        {
            let next = self.doc.blocks[at.block + 1].clone();
            if !next.is_text() || !block.is_text() {
                let after = Selection::caret(at);
                let gone = if block.is_text() {
                    at.block + 1
                } else {
                    at.block
                };
                self.replace_blocks(gone..gone + 1, Vec::new(), after, false);
                return;
            }
            let mut joined = block.clone();
            joined.append(&next);
            self.replace_blocks(
                at.block..at.block + 2,
                vec![joined],
                Selection::caret(at),
                false,
            );
        }
    }

    // Deleting a selection leaves one joined block. The following insertion
    // replaces that block, so keep the original blocks for a single Undo.
    fn replace_selection(&mut self, insert: impl FnOnce(&mut Self)) {
        if self.read_only {
            return;
        }
        self.keep_to_region();
        if self.locked_here() {
            return;
        }
        let deletion = if self.delete_selection() {
            self.undo.pop()
        } else {
            None
        };
        let revision = self.revision;
        insert(self);
        if let Some(deletion) = deletion {
            if self.revision == revision {
                self.undo.push(deletion);
            } else if let Some(step) = self.undo.last_mut() {
                debug_assert_eq!(step.at, deletion.at);
                step.before = deletion.before;
                step.removed = deletion.removed;
            }
        }
    }

    /// Enter: a new paragraph. At the end of a heading it is a paragraph, on an empty
    /// list item or quote it ends the list or quote.
    pub fn enter(&mut self) {
        self.replace_selection(Self::enter_at_caret);
    }

    fn enter_at_caret(&mut self) {
        let at = self.sel.head;
        let block = self.doc.blocks[at.block].clone();
        if !block.is_text() {
            let after = Selection::caret(Pos {
                block: at.block + 1,
                offset: 0,
            });
            // Under a picture of the signature it is the signature's.
            let line = Block {
                sig: block.sig,
                ..Block::default()
            };
            self.replace_blocks(at.block + 1..at.block + 1, vec![line], after, false);
            return;
        }
        if block.text.is_empty() {
            match block.kind {
                Kind::Item { depth, ordered } if depth > 0 => {
                    let mut out = block.clone();
                    out.kind = Kind::Item {
                        ordered,
                        depth: depth - 1,
                    };
                    self.replace_blocks(
                        at.block..at.block + 1,
                        vec![out],
                        Selection::caret(at),
                        false,
                    );
                    return;
                }
                Kind::Item { .. } | Kind::Quote(_) | Kind::Heading(_) | Kind::Pre => {
                    self.plain_start(at.block);
                    return;
                }
                _ => {}
            }
        }
        let mut head = block;
        let mut tail = head.split_off(at.offset);
        tail.kind = next_kind(&head.kind);
        if at.offset == 0 && !head.text.is_empty() {
            // Enter at the start keeps the text's block below, an empty one above.
            head = Block {
                text: String::new(),
                runs: Vec::new(),
                ..head
            };
        }
        let after = Selection::caret(Pos {
            block: at.block + 1,
            offset: 0,
        });
        self.replace_blocks(at.block..at.block + 1, vec![head, tail], after, false);
    }

    /// Changes the marks on the selection, or what typing takes if nothing is selected.
    pub fn mark(&mut self, change: &dyn Fn(&mut Marks)) {
        if self.sel.is_caret() {
            let mut marks = self.typing_marks();
            change(&mut marks);
            self.pending = Some(marks);
            return;
        }
        self.keep_to_region();
        let (start, end) = self.sel.ordered();
        let mut blocks: Vec<Block> = self.doc.blocks[start.block..=end.block].to_vec();
        let last = blocks.len() - 1;
        for (i, block) in blocks.iter_mut().enumerate() {
            // Of the marks a picture has only the link.
            if let Kind::Image(image) = &mut block.kind {
                let mut marks = Marks {
                    link: image.link.take(),
                    ..Marks::default()
                };
                change(&mut marks);
                image.link = marks.link;
                continue;
            }
            let from = if i == 0 { start.offset } else { 0 };
            let to = if i == last {
                end.offset
            } else {
                block.text.len()
            };
            block.mark(from..to, change);
        }
        self.replace_blocks(start.block..end.block + 1, blocks, self.sel, false);
    }

    /// Changes every block the selection touches.
    pub fn each_block(&mut self, change: &dyn Fn(&mut Block)) {
        self.keep_to_region();
        let (start, end) = self.sel.ordered();
        let mut blocks: Vec<Block> = self.doc.blocks[start.block..=end.block].to_vec();
        blocks.iter_mut().for_each(change);
        if blocks != self.doc.blocks[start.block..=end.block] {
            self.replace_blocks(start.block..end.block + 1, blocks, self.sel, false);
        }
    }

    /// Moves the picture in block `from` to `to` (a place as the document stands now), as
    /// one undoable change: in the middle of a line it splits the line, as a pasted picture
    /// does. It stays in its region (the message or the signature). Returns whether it moved.
    pub fn move_picture(&mut self, from: usize, to: Pos) -> bool {
        let Some(picture) = self.doc.blocks.get(from) else {
            return false;
        };
        let Some(target) = self.doc.blocks.get(to.block) else {
            return false;
        };
        if picture.is_text()
            || target.sig != picture.sig
            || self.read_only
            || (self.signature_locked && picture.sig)
        {
            return false;
        }
        let len = target.text.len();
        let offset = to.offset.min(len);
        // Where it lands, as an index among the blocks with the picture still in.
        let slot = if !target.is_text() {
            to.block + usize::from(offset > 0)
        } else if offset == 0 {
            to.block
        } else if offset >= len {
            to.block + 1
        } else {
            // Inside a line: the line is cut there.
            usize::MAX
        };
        // Its own place, or right beside it: nothing to do.
        if slot == from || slot == from + 1 {
            return false;
        }
        let lo = from.min(to.block);
        let hi = from.max(to.block);
        let mut blocks: Vec<Block> = self.doc.blocks[lo..=hi].to_vec();
        let picture = blocks.remove(from - lo);
        let mut target = to.block - lo;
        if from < to.block {
            target -= 1;
        }
        let at = if slot == usize::MAX {
            let tail = blocks[target].split_off(offset);
            blocks.insert(target + 1, tail);
            target + 1
        } else if slot <= to.block {
            target
        } else {
            target + 1
        };
        blocks.insert(at, picture);
        let caret = Selection::caret(Pos {
            block: lo + at,
            offset: 0,
        });
        self.replace_blocks(lo..hi + 1, blocks, caret, false);
        true
    }

    /// Gives the picture in block `index` a size (points), as one undoable change.
    pub fn set_image_size(&mut self, index: usize, width: u32, height: u32) {
        let Some(block) = self.doc.blocks.get(index) else {
            return;
        };
        let mut block = block.clone();
        let Kind::Image(image) = &mut block.kind else {
            return;
        };
        image.width = Some(width);
        image.height = Some(height);
        image.full = false;
        self.replace_blocks(index..index + 1, vec![block], self.sel, false);
    }

    /// Changes the picture at block `index` (its size, alt text or place) as one step Undo
    /// takes back.
    pub fn update_picture(&mut self, index: usize, change: impl FnOnce(&mut Block)) {
        let Some(block) = self.doc.blocks.get(index) else {
            return;
        };
        if !matches!(block.kind, Kind::Image(_)) {
            return;
        }
        let mut block = block.clone();
        change(&mut block);
        if block != self.doc.blocks[index] {
            self.replace_blocks(index..index + 1, vec![block], self.sel, false);
        }
    }

    /// Shift+Enter: a line break inside the block.
    pub fn insert_break(&mut self) {
        let marks = self.typing_marks();
        self.replace_selection(|ed| ed.break_at_caret(&marks));
    }

    fn break_at_caret(&mut self, marks: &Marks) {
        let at = self.sel.head;
        let mut block = self.doc.blocks[at.block].clone();
        if !block.is_text() {
            return;
        }
        block.insert(at.offset, "\n", marks);
        let caret = Selection::caret(Pos {
            block: at.block,
            offset: at.offset + 1,
        });
        self.replace_blocks(at.block..at.block + 1, vec![block], caret, false);
    }

    /// Moves the lines the selection touches in or out: list items a level, others a step.
    pub fn indent(&mut self, by: i8) {
        self.each_block(&|block| match &mut block.kind {
            Kind::Item { depth, .. } => {
                *depth = depth.saturating_add_signed(by).min(6);
            }
            Kind::Paragraph | Kind::Heading(_) | Kind::Pre => {
                block.indent = block.indent.saturating_add_signed(by).min(8);
            }
            _ => {}
        });
    }

    /// Bullets or numbers on the lines the selection touches; off if all have them already.
    /// In a list of the other kind, the whole list changes kind (as in WebKit's editor):
    /// its items at the selection's depth, and the lines selected deeper in it.
    pub fn toggle_list(&mut self, ordered: bool) {
        self.keep_to_region();
        let (start, end) = self.sel.ordered();
        let selected = &self.doc.blocks[start.block..=end.block];
        let all = selected
            .iter()
            .all(|b| matches!(b.kind, Kind::Item { ordered: o, .. } if o == ordered));
        let depth_of = |b: &Block| match b.kind {
            Kind::Item { depth, .. } => Some(depth),
            _ => None,
        };
        let in_list = selected
            .iter()
            .filter(|b| b.is_text())
            .all(|b| depth_of(b).is_some());
        if all || !in_list {
            self.each_block(&|block| {
                if !block.is_text() {
                    return;
                }
                block.kind = match block.kind {
                    _ if all => Kind::Paragraph,
                    Kind::Item { depth, .. } => Kind::Item { ordered, depth },
                    _ => Kind::Item { ordered, depth: 0 },
                };
            });
            return;
        }
        let Some(depth) = selected.iter().filter_map(depth_of).min() else {
            return;
        };
        // The list: the lines around the selection that are items at least that deep, in
        // the same region.
        let sig = self.doc.blocks[start.block].sig;
        let inside = |b: &Block| b.sig == sig && depth_of(b).is_some_and(|d| d >= depth);
        let mut first = start.block;
        while first > 0 && inside(&self.doc.blocks[first - 1]) {
            first -= 1;
        }
        let mut last = end.block;
        while last + 1 < self.doc.blocks.len() && inside(&self.doc.blocks[last + 1]) {
            last += 1;
        }
        let blocks: Vec<Block> = self.doc.blocks[first..=last]
            .iter()
            .enumerate()
            .map(|(i, block)| {
                let mut block = block.clone();
                let chosen = (start.block..=end.block).contains(&(first + i));
                if let Kind::Item { depth: d, .. } = block.kind
                    && (d == depth || chosen)
                {
                    block.kind = Kind::Item { ordered, depth: d };
                }
                block
            })
            .collect();
        if blocks != self.doc.blocks[first..=last] {
            self.replace_blocks(first..last + 1, blocks, self.sel, false);
        }
    }

    /// The link the caret is in (or at the edge of): where it runs in the block, and its
    /// address.
    pub fn link_at(&self, pos: Pos) -> Option<(Range<usize>, String)> {
        let block = self.doc.blocks.get(pos.block)?;
        let runs = &block.runs;
        // At a shared boundary prefer the preceding link, as for typing marks.
        let i = runs
            .iter()
            .position(|r| r.marks.link.is_some() && r.range.contains(&pos.offset.saturating_sub(1)))
            .or_else(|| {
                runs.iter()
                    .position(|r| r.marks.link.is_some() && r.range.start == pos.offset)
            })?;
        let mut range = runs[i].range.clone();
        let link = &runs[i].marks.link;
        for r in runs[..i].iter().rev() {
            if r.range.end != range.start || &r.marks.link != link {
                break;
            }
            range.start = r.range.start;
        }
        for r in &runs[i + 1..] {
            if r.range.start != range.end || &r.marks.link != link {
                break;
            }
            range.end = r.range.end;
        }
        Some((range, link.clone()?))
    }

    /// Makes the selection a link to `href`, or takes the link off. With a caret in a link,
    /// the whole link; on a picture, the picture; with a caret elsewhere, `text` (the
    /// address) is typed as the link.
    pub fn set_link(&mut self, href: Option<&str>) {
        if self.sel.is_caret() {
            let at = self.sel.head;
            if !self.doc.blocks[at.block].is_text() {
                self.update_picture(at.block, |b| {
                    if let Kind::Image(image) = &mut b.kind {
                        image.link = href.map(str::to_string);
                    }
                });
                return;
            }
            match (self.link_at(at), href) {
                (Some((range, _)), _) => {
                    self.sel = Selection {
                        anchor: Pos {
                            block: at.block,
                            offset: range.start,
                        },
                        head: Pos {
                            block: at.block,
                            offset: range.end,
                        },
                    };
                }
                (None, Some(href)) => {
                    let mut marks = self.typing_marks();
                    marks.link = Some(href.to_string());
                    self.pending = Some(marks);
                    // A mail address reads as one, without its scheme.
                    let shown = match href.get(..7) {
                        Some(scheme) if scheme.eq_ignore_ascii_case("mailto:") => &href[7..],
                        _ => href,
                    };
                    self.insert_text(shown);
                    // What is typed after it goes on outside the link.
                    if let Some(pending) = &mut self.pending {
                        pending.link = None;
                    }
                    return;
                }
                (None, None) => return,
            }
        }
        let href = href.map(str::to_string);
        self.mark(&|m| m.link = href.clone());
    }

    /// Clear formatting: marks (a link stays), and the look of the lines covered, lists,
    /// quotes and headings too; one step Undo takes back.
    pub fn clear_formatting(&mut self) {
        if self.sel.is_caret() {
            return;
        }
        self.keep_to_region();
        let (start, end) = self.sel.ordered();
        let mut blocks: Vec<Block> = self.doc.blocks[start.block..=end.block].to_vec();
        let last = blocks.len() - 1;
        for (i, block) in blocks.iter_mut().enumerate() {
            block.align = Align::Start;
            block.indent = 0;
            if !block.is_text() {
                continue;
            }
            let from = if i == 0 { start.offset } else { 0 };
            let to = if i == last {
                end.offset
            } else {
                block.text.len()
            };
            block.mark(from..to, &|m| {
                *m = Marks {
                    link: m.link.take(),
                    ..Marks::default()
                };
            });
            block.family = None;
            block.size = None;
            block.kind = Kind::Paragraph;
        }
        if blocks != self.doc.blocks[start.block..=end.block] {
            self.replace_blocks(start.block..end.block + 1, blocks, self.sel, false);
        }
    }

    /// Blockquote on the lines the selection touches, or off if all are quoted.
    pub fn toggle_quote(&mut self) {
        let (start, end) = self.sel.ordered();
        let all = self.doc.blocks[start.block..=end.block]
            .iter()
            .all(|b| matches!(b.kind, Kind::Quote(_)));
        self.each_block(&|b| {
            if !b.is_text() {
                return;
            }
            if all {
                b.kind = Kind::Paragraph;
            } else if matches!(b.kind, Kind::Paragraph | Kind::Heading(_)) {
                b.kind = Kind::Quote(1);
            }
        });
    }

    /// Whether every character of the selection has the mark `has` tests for.
    pub fn selection_has(&self, has: &mut dyn FnMut(&Marks) -> bool) -> bool {
        let (start, end) = self.sel.ordered();
        let mut any = false;
        for (index, block) in self
            .doc
            .blocks
            .iter()
            .enumerate()
            .take(end.block + 1)
            .skip(start.block)
        {
            let from = if index == start.block {
                start.offset
            } else {
                0
            };
            let to = if index == end.block {
                end.offset
            } else {
                block.text.len()
            };
            for (range, marks) in block.segments() {
                if range.end <= from || range.start >= to {
                    continue;
                }
                any = true;
                if !has(&marks) {
                    return false;
                }
            }
        }
        any
    }

    /// Puts `blocks` in at the caret, over the selection: the first block's text goes on
    /// at the caret's line and the last one's goes on into what followed it.
    pub fn insert_blocks(&mut self, blocks: Vec<Block>) {
        if !blocks.is_empty() {
            self.replace_selection(|ed| ed.paste_at_caret(blocks));
        }
    }

    fn paste_at_caret(&mut self, mut blocks: Vec<Block>) {
        let at = self.sel.head;
        let current = self.doc.blocks[at.block].clone();
        let in_signature = current.sig;
        // Pasted on an empty line, the first block keeps its own kind (a heading).
        let empty_line = current.text.is_empty() && matches!(current.kind, Kind::Paragraph);
        for block in &mut blocks {
            block.sig = in_signature;
        }
        let (mut head, tail) = if current.is_text() {
            let mut head = current;
            let tail = head.split_off(at.offset);
            (head, Some(tail))
        } else {
            (
                Block {
                    sig: in_signature,
                    ..Block::default()
                },
                None,
            )
        };
        let mut out = Vec::new();
        let first = blocks.remove(0);
        // So does the first of several lines put in before a line's text.
        let before_line = !blocks.is_empty()
            && tail.is_some()
            && matches!(head.kind, Kind::Paragraph)
            && head.text.is_empty();
        if first.is_text() && (empty_line || before_line) {
            out.push(Block {
                sig: in_signature,
                ..first
            });
        } else if first.is_text() {
            head.append(&first);
            out.push(head);
        } else {
            // An empty line the picture goes on is the picture's.
            if !head.text.is_empty() || !matches!(head.kind, Kind::Paragraph) {
                out.push(head);
            }
            out.push(first);
        }
        out.extend(blocks);
        let last = out.len() - 1;
        let caret = if out[last].is_text() {
            let offset = out[last].text.len();
            if let Some(tail) = tail {
                out[last].append(&tail);
            }
            Pos {
                block: at.block + last,
                offset,
            }
        } else {
            let mut rest = tail.unwrap_or_default();
            rest.kind = Kind::Paragraph;
            rest.sig = in_signature;
            out.push(rest);
            Pos {
                block: at.block + out.len() - 1,
                offset: 0,
            }
        };
        self.replace_blocks(at.block..at.block + 1, out, Selection::caret(caret), false);
    }

    /// The selection as blocks of their own: the first and last cut where it begins and
    /// ends.
    pub fn selected_blocks(&self) -> Vec<Block> {
        let (start, end) = self.sel.ordered();
        let mut out = Vec::new();
        for (index, block) in self
            .doc
            .blocks
            .iter()
            .enumerate()
            .take(end.block + 1)
            .skip(start.block)
        {
            let mut part = block.clone();
            if part.is_text() {
                if index == end.block {
                    drop(part.split_off(end.offset.min(part.text.len())));
                }
                if index == start.block {
                    part = part.split_off(start.offset.min(part.text.len()));
                }
            }
            out.push(part);
        }
        out
    }

    /// The text of the selection, blocks on lines of their own.
    pub fn selected_text(&self) -> String {
        let (start, end) = self.sel.ordered();
        self.text_between(start, end)
    }

    /// What is selected of the message's own text: none of the signature.
    pub fn selected_body_text(&self) -> String {
        let (start, mut end) = self.sel.ordered();
        let boundary = self.boundary();
        if start.block >= boundary {
            return String::new();
        }
        if end.block >= boundary {
            end = Pos {
                block: boundary - 1,
                offset: self.doc.blocks[boundary - 1].text.len(),
            };
        }
        self.text_between(start, end)
    }

    /// Puts `blocks` in place of the message's text, as one change to undo; the signature
    /// stays.
    pub fn replace_body(&mut self, mut blocks: Vec<Block>) {
        let boundary = self.boundary();
        if blocks.is_empty() {
            blocks.push(Block::default());
        }
        for block in &mut blocks {
            block.sig = false;
        }
        let end = Pos {
            block: blocks.len() - 1,
            offset: blocks.last().map_or(0, |b| b.text.len()),
        };
        self.replace_blocks(0..boundary, blocks, Selection::caret(end), false);
    }

    /// Where the text that was selected as `sel` is now: there, or where the message has it
    /// in one piece since (edits before it moved it). `None` when it is gone, or was empty.
    pub fn find_pinned(&self, sel: Selection, text: &str) -> Option<Selection> {
        if text.is_empty() {
            return None;
        }
        let end = self.body_end();
        let (from, to) = sel.ordered();
        if self.holds(sel) && to <= end && self.text_between(from, to) == text {
            return Some(sel);
        }
        let start = self.text_between(Pos::default(), end).find(text)?;
        let place = |mut at: usize| {
            for (block, b) in self.doc.blocks.iter().enumerate() {
                if at <= b.text.len() {
                    return Pos { block, offset: at };
                }
                at -= b.text.len() + 1;
            }
            end
        };
        Some(Selection {
            anchor: place(start),
            head: place(start + text.len()),
        })
    }

    /// Whether `sel` still lies inside the text.
    pub fn holds(&self, sel: Selection) -> bool {
        let ok = |p: Pos| {
            self.doc
                .blocks
                .get(p.block)
                .is_some_and(|b| p.offset <= b.text.len() && b.text.is_char_boundary(p.offset))
        };
        ok(sel.anchor) && ok(sel.head)
    }

    fn text_between(&self, start: Pos, end: Pos) -> String {
        let mut out = String::new();
        for (index, block) in self
            .doc
            .blocks
            .iter()
            .enumerate()
            .take(end.block + 1)
            .skip(start.block)
        {
            let from = if index == start.block {
                start.offset
            } else {
                0
            };
            let to = if index == end.block {
                end.offset
            } else {
                block.text.len()
            };
            if index > start.block {
                out.push('\n');
            }
            out.push_str(&block.text[from..to]);
        }
        out
    }
}

/// The kind of block Enter starts after one of `kind`.
fn next_kind(kind: &Kind) -> Kind {
    match kind {
        Kind::Heading(_) | Kind::Image(_) => Kind::Paragraph,
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(block: usize, offset: usize) -> Pos {
        Pos { block, offset }
    }

    fn texts(editor: &Editor) -> Vec<&str> {
        editor.doc.blocks.iter().map(|b| b.text.as_str()).collect()
    }

    fn type_in(editor: &mut Editor, text: &str) {
        for c in text.chars() {
            editor.insert_text(&c.to_string());
        }
    }

    #[test]
    fn a_picture_is_named_by_its_id_else_by_its_address() {
        let by_id = Image {
            id: Some("a".into()),
            src: Some("data:image/png;base64,AAAA".into()),
            ..Image::default()
        };
        assert_eq!(by_id.key(), Some("id:a"));
        let one = Image {
            src: Some("data:image/png;base64,AAAA".into()),
            ..Image::default()
        };
        let other = Image {
            src: Some("data:image/png;base64,AAAB".into()),
            ..Image::default()
        };
        assert_eq!(one.key(), one.clone().key());
        assert_ne!(one.key(), other.key());
        assert_eq!(Image::default().key(), None);
    }

    #[test]
    fn replacement_is_one_undo_step() {
        for op in [Editor::enter, Editor::insert_break, |ed: &mut Editor| {
            ed.insert_blocks(vec![Block::paragraph("X")])
        }] {
            let mut ed = Editor::new(Doc {
                blocks: vec![Block::paragraph("abc"), Block::paragraph("def")],
            });
            ed.select(Selection {
                anchor: at(0, 1),
                head: at(1, 2),
            });
            op(&mut ed);
            let result = ed.doc.blocks.clone();
            assert!(ed.undo());
            assert_eq!(texts(&ed), ["abc", "def"]);
            assert!(!ed.can_undo());
            assert!(ed.redo());
            assert_eq!(ed.doc.blocks, result);
        }
    }

    #[test]
    fn delete_whole_graphemes() {
        let mut ed = Editor::new(Doc::default());
        ed.insert_text("e\u{301}👩‍💻");
        ed.backspace();
        assert_eq!(texts(&ed), ["e\u{301}"]);
        ed.select(Selection::caret(at(0, 0)));
        ed.delete_forward();
        assert_eq!(texts(&ed), [""]);
    }

    #[test]
    fn typing_goes_at_the_caret_and_is_one_undo_step() {
        let mut editor = Editor::default();
        type_in(&mut editor, "Hello");
        assert_eq!(texts(&editor), ["Hello"]);
        assert_eq!(editor.sel.head, at(0, 5));
        assert!(editor.undo());
        assert_eq!(texts(&editor), [""]);
        assert!(editor.redo());
        assert_eq!(texts(&editor), ["Hello"]);
        assert_eq!(editor.sel.head, at(0, 5));
    }

    #[test]
    fn a_cursor_move_ends_the_typing_step() {
        let mut editor = Editor::default();
        type_in(&mut editor, "ab");
        editor.select(Selection::caret(at(0, 2)));
        type_in(&mut editor, "cd");
        assert!(editor.undo());
        assert_eq!(texts(&editor), ["ab"]);
        assert!(editor.undo());
        assert_eq!(texts(&editor), [""]);
        assert!(!editor.undo());
    }

    #[test]
    fn enter_splits_and_backspace_joins() {
        let mut editor = Editor::default();
        type_in(&mut editor, "onetwo");
        editor.select(Selection::caret(at(0, 3)));
        editor.enter();
        assert_eq!(texts(&editor), ["one", "two"]);
        assert_eq!(editor.sel.head, at(1, 0));
        editor.backspace();
        assert_eq!(texts(&editor), ["onetwo"]);
        assert_eq!(editor.sel.head, at(0, 3));
        assert!(editor.undo());
        assert_eq!(texts(&editor), ["one", "two"]);
        assert!(editor.undo());
        assert_eq!(texts(&editor), ["onetwo"]);
    }

    #[test]
    fn a_selection_across_blocks_is_replaced() {
        let mut editor = Editor::new(Doc {
            blocks: vec![
                Block::paragraph("alpha"),
                Block::paragraph("beta"),
                Block::paragraph("gamma"),
            ],
        });
        editor.select(Selection {
            anchor: at(0, 2),
            head: at(2, 2),
        });
        editor.insert_text("X");
        assert_eq!(texts(&editor), ["alXmma"]);
        assert!(editor.undo());
        assert_eq!(texts(&editor), ["alpha", "beta", "gamma"]);
        assert_eq!(editor.sel.anchor, at(0, 2));
        assert!(editor.redo());
        assert_eq!(texts(&editor), ["alXmma"]);
    }

    #[test]
    fn pasted_lines_become_paragraphs() {
        let mut editor = Editor::default();
        editor.insert_text("a\r\nb\nc");
        assert_eq!(texts(&editor), ["a", "b", "c"]);
        assert_eq!(editor.sel.head, at(2, 1));
    }

    #[test]
    fn backspace_and_delete_move_by_characters() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("aé€b")],
        });
        editor.select(Selection::caret(at(0, 6)));
        editor.backspace();
        assert_eq!(texts(&editor), ["aéb"]);
        editor.select(Selection::caret(at(0, 1)));
        editor.delete_forward();
        assert_eq!(texts(&editor), ["ab"]);
    }

    #[test]
    fn marks_follow_the_text() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("hello world")],
        });
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(0, 5),
        });
        editor.mark(&|m| m.bold = true);
        assert_eq!(editor.doc.blocks[0].runs.len(), 1);
        // Typing after the bold word goes on bold.
        editor.select(Selection::caret(at(0, 5)));
        editor.insert_text("!");
        assert_eq!(editor.doc.blocks[0].runs[0].range, 0..6);
        // Deleting inside shortens the run.
        editor.select(Selection {
            anchor: at(0, 1),
            head: at(0, 3),
        });
        editor.delete_selection();
        assert_eq!(editor.doc.blocks[0].text, "hlo! world");
        assert_eq!(editor.doc.blocks[0].runs[0].range, 0..4);
        // A caret toggle applies to the next typing only.
        editor.select(Selection::caret(at(0, 10)));
        editor.mark(&|m| m.italic = true);
        editor.insert_text("x");
        let last = editor.doc.blocks[0].runs.last().unwrap();
        assert_eq!(last.range, 10..11);
        assert!(last.marks.italic && !last.marks.bold);
    }

    #[test]
    fn splitting_keeps_marks_on_both_sides() {
        let mut block = Block::paragraph("abcdef");
        block.mark(1..5, &|m| m.underline = true);
        let tail = block.split_off(3);
        assert_eq!(block.text, "abc");
        assert_eq!(block.runs.len(), 1);
        assert_eq!(block.runs[0].range, 1..3);
        assert_eq!(tail.text, "def");
        assert_eq!(tail.runs[0].range, 0..2);
        let mut joined = block.clone();
        joined.append(&tail);
        assert_eq!(joined.runs.len(), 1);
        assert_eq!(joined.runs[0].range, 1..5);
    }

    #[test]
    fn enter_on_an_empty_item_ends_the_list() {
        let item = |text: &str| Block {
            kind: Kind::Item {
                ordered: false,
                depth: 0,
            },
            ..Block::paragraph(text)
        };
        let mut editor = Editor::new(Doc {
            blocks: vec![item("one")],
        });
        editor.select(Selection::caret(at(0, 3)));
        editor.enter();
        assert_eq!(editor.doc.blocks.len(), 2);
        assert!(matches!(editor.doc.blocks[1].kind, Kind::Item { .. }));
        editor.enter();
        assert_eq!(editor.doc.blocks[1].kind, Kind::Paragraph);
        // Backspace at the start of an item makes it a paragraph first.
        editor.select(Selection::caret(at(0, 0)));
        editor.backspace();
        assert_eq!(editor.doc.blocks[0].kind, Kind::Paragraph);
        assert_eq!(editor.doc.blocks.len(), 2);
    }

    #[test]
    fn a_heading_is_followed_by_a_paragraph() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block {
                kind: Kind::Heading(2),
                ..Block::paragraph("Title")
            }],
        });
        editor.select(Selection::caret(at(0, 5)));
        editor.enter();
        assert_eq!(editor.doc.blocks[0].kind, Kind::Heading(2));
        assert_eq!(editor.doc.blocks[1].kind, Kind::Paragraph);
    }

    #[test]
    fn a_picture_goes_with_backspace() {
        let mut editor = Editor::new(Doc {
            blocks: vec![
                Block::new(Kind::Image(Image::default())),
                Block::paragraph("after"),
            ],
        });
        editor.select(Selection::caret(at(1, 0)));
        editor.backspace();
        assert_eq!(editor.doc.blocks.len(), 1);
        assert_eq!(editor.doc.blocks[0].text, "after");
        assert!(editor.undo());
        assert_eq!(editor.doc.blocks.len(), 2);
    }

    #[test]
    fn the_selected_text_spans_blocks() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("one"), Block::paragraph("two")],
        });
        editor.select(Selection {
            anchor: at(1, 2),
            head: at(0, 1),
        });
        assert_eq!(editor.selected_text(), "ne\ntw");
    }

    /// Numbers chosen in a bullet list number the whole list, nested lists left as they are;
    /// a line that is not in a list becomes one.
    #[test]
    fn a_bullet_list_turns_numbered_as_a_whole() {
        let item = |text: &str, ordered, depth| Block {
            kind: Kind::Item { ordered, depth },
            ..Block::paragraph(text)
        };
        let mut editor = Editor::new(Doc {
            blocks: vec![
                Block::paragraph("before"),
                item("a", false, 0),
                item("b", false, 0),
                item("deep", false, 1),
                item("c", false, 0),
                Block::paragraph("after"),
                item("other", false, 0),
            ],
        });
        editor.select(Selection::caret(at(2, 0)));
        editor.toggle_list(true);
        let kinds: Vec<_> = editor.doc.blocks.iter().map(|b| b.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                Kind::Paragraph,
                item("", true, 0).kind,
                item("", true, 0).kind,
                item("", false, 1).kind,
                item("", true, 0).kind,
                Kind::Paragraph,
                item("", false, 0).kind,
            ]
        );
        // One step back.
        editor.undo();
        assert!(
            editor.doc.blocks[1..5]
                .iter()
                .all(|b| matches!(b.kind, Kind::Item { ordered: false, .. }))
        );
        // Chosen again with every line already numbered: they are lines again.
        editor.redo();
        editor.select(Selection {
            anchor: at(1, 0),
            head: at(2, 1),
        });
        editor.toggle_list(true);
        assert_eq!(editor.doc.blocks[1].kind, Kind::Paragraph);
        assert_eq!(editor.doc.blocks[2].kind, Kind::Paragraph);
        assert_eq!(editor.doc.blocks[4].kind, item("", true, 0).kind);
    }

    #[test]
    fn lists_toggle_and_nest() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("a"), Block::paragraph("b")],
        });
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(1, 1),
        });
        editor.toggle_list(false);
        assert!(editor.doc.blocks.iter().all(|b| b.kind
            == Kind::Item {
                ordered: false,
                depth: 0
            }));
        editor.select(Selection::caret(at(1, 0)));
        editor.indent(1);
        assert_eq!(
            editor.doc.blocks[1].kind,
            Kind::Item {
                ordered: false,
                depth: 1
            }
        );
        editor.indent(-1);
        editor.indent(-1);
        assert_eq!(
            editor.doc.blocks[1].kind,
            Kind::Item {
                ordered: false,
                depth: 0
            }
        );
        // The same command again takes the bullets off.
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(1, 0),
        });
        editor.toggle_list(false);
        assert!(editor.doc.blocks.iter().all(|b| b.kind == Kind::Paragraph));
        assert!(editor.undo());
        assert!(matches!(editor.doc.blocks[0].kind, Kind::Item { .. }));
    }

    #[test]
    fn pasted_blocks_join_the_text_around_them() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("headtail")],
        });
        editor.select(Selection::caret(at(0, 4)));
        let mut bold = Block::paragraph("one");
        bold.mark(0..3, &|m| m.bold = true);
        editor.insert_blocks(vec![bold, Block::paragraph("two")]);
        assert_eq!(texts(&editor), ["headone", "twotail"]);
        assert_eq!(editor.sel.head, at(1, 3));
        assert_eq!(editor.doc.blocks[0].runs[0].range, 4..7);
        assert!(editor.undo());
        assert_eq!(texts(&editor), ["headtail"]);
    }

    #[test]
    fn a_line_break_stays_in_its_block() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("ab")],
        });
        editor.select(Selection::caret(at(0, 1)));
        editor.insert_break();
        assert_eq!(texts(&editor), ["a\nb"]);
        assert_eq!(editor.sel.head, at(0, 2));
    }

    #[test]
    fn the_selection_reports_its_marks() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("abcdef")],
        });
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(0, 3),
        });
        editor.mark(&|m| m.bold = true);
        assert!(editor.selection_has(&mut |m| m.bold));
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(0, 5),
        });
        assert!(!editor.selection_has(&mut |m| m.bold));
        let parts = editor.selected_blocks();
        assert_eq!(parts[0].text, "abcde");
    }

    #[test]
    fn colour_and_highlight_chosen_before_typing_both_apply() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("ab")],
        });
        editor.select(Selection::caret(at(0, 2)));
        editor.mark(&|m| m.highlight = Some([255, 255, 0, 255]));
        editor.mark(&|m| m.color = Some([0, 0, 255, 255]));
        editor.insert_text("c");
        let marks = editor.doc.blocks[0].marks_at(3);
        assert_eq!(marks.highlight, Some([255, 255, 0, 255]));
        assert_eq!(marks.color, Some([0, 0, 255, 255]));
    }

    #[test]
    fn a_pictures_size_is_one_undoable_change() {
        let mut e = Editor::new(Doc {
            blocks: vec![
                Block::new(Kind::Image(Image::default())),
                Block::paragraph("x"),
            ],
        });
        e.set_image_size(0, 120, 80);
        let size = |e: &Editor| match &e.doc.blocks[0].kind {
            Kind::Image(i) => (i.width, i.height),
            _ => (None, None),
        };
        assert_eq!(size(&e), (Some(120), Some(80)));
        assert!(e.undo());
        assert_eq!(size(&e), (None, None));
    }

    #[test]
    fn a_picture_changes_in_one_undoable_step_and_only_if_it_changes() {
        let mut e = Editor::new(Doc {
            blocks: vec![
                Block::new(Kind::Image(Image::default())),
                Block::paragraph("x"),
            ],
        });
        let alt = |e: &Editor| match &e.doc.blocks[0].kind {
            Kind::Image(i) => i.alt.clone(),
            _ => String::new(),
        };
        let set = |b: &mut Block| {
            if let Kind::Image(i) = &mut b.kind {
                i.alt = "a cat".into();
            }
        };
        e.update_picture(0, set);
        assert_eq!(alt(&e), "a cat");
        // The same change again is no step; the text block is no picture.
        e.update_picture(0, set);
        e.update_picture(1, |b| b.beside = true);
        assert!(!e.doc.blocks[1].beside);
        assert!(e.undo());
        assert_eq!(alt(&e), "");
        assert!(!e.undo());
    }

    #[test]
    fn replacing_the_body_keeps_the_signature_and_can_be_undone() {
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("old")],
        });
        let mut sig = Block::paragraph("-- me");
        sig.sig = true;
        e.set_signature(vec![sig]);
        e.replace_body(vec![Block::paragraph("new one"), Block::paragraph("two")]);
        let texts = |e: &Editor| {
            e.doc
                .blocks
                .iter()
                .map(|b| b.text.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(&e), ["new one", "two", "-- me"]);
        assert_eq!(e.boundary(), 2);
        assert!(e.undo());
        assert_eq!(texts(&e), ["old", "-- me"]);
    }

    #[test]
    fn the_selection_for_writing_help_excludes_the_signature() {
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("hello")],
        });
        let mut sig = Block::paragraph("sig");
        sig.sig = true;
        e.set_signature(vec![sig]);
        e.sel = Selection {
            anchor: Pos {
                block: 0,
                offset: 2,
            },
            head: Pos {
                block: 1,
                offset: 2,
            },
        };
        assert_eq!(e.selected_body_text(), "llo");
    }

    #[test]
    fn the_signature_keeps_to_its_region() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("hello")],
        });
        editor.set_signature(vec![Block::paragraph("-- "), Block::paragraph("Luan")]);
        assert_eq!(editor.boundary(), 1);
        assert!(editor.doc.blocks[1].sig && editor.doc.blocks[2].sig);
        // Select everything and type: only the text goes.
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(2, 4),
        });
        editor.insert_text("new");
        let texts: Vec<_> = editor.doc.blocks.iter().map(|b| b.text.as_str()).collect();
        assert_eq!(texts, ["new", "-- ", "Luan"]);
        assert_eq!(editor.boundary(), 1);
        // Backspace at the signature's start, and Delete at the text's end, join nothing.
        editor.select(Selection::caret(at(1, 0)));
        editor.backspace();
        editor.select(Selection::caret(at(0, 3)));
        editor.delete_forward();
        assert_eq!(editor.doc.blocks.len(), 3);
        // Typing in the signature stays in it, and so does Enter.
        editor.select(Selection::caret(at(2, 4)));
        editor.enter();
        editor.insert_text("x");
        assert_eq!(editor.boundary(), 1);
        assert!(editor.doc.blocks[1..].iter().all(|b| b.sig));
    }

    #[test]
    fn everything_selected_keeps_to_its_region() {
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("one"), Block::paragraph("two")],
        });
        e.set_signature(vec![Block::paragraph("-- "), Block::paragraph("Luan")]);
        assert_eq!(e.region(at(1, 2)), (at(0, 0), at(1, 3)));
        assert_eq!(e.region(at(3, 0)), (at(2, 0), at(3, 4)));
        // All of the signature, and Delete: the message stays.
        let (anchor, head) = e.region(at(3, 1));
        e.select(Selection { anchor, head });
        e.delete_forward();
        assert_eq!(texts(&e), ["one", "two", ""]);
        assert!(e.doc.blocks[2].sig);
        // All of the message: the signature stays.
        e.undo();
        let (anchor, head) = e.region(at(0, 0));
        e.select(Selection { anchor, head });
        e.delete_forward();
        assert_eq!(texts(&e), ["", "-- ", "Luan"]);
        // A selection begun in the signature takes nothing of the message.
        e.undo();
        e.select(Selection {
            anchor: at(3, 2),
            head: at(0, 1),
        });
        e.delete_forward();
        assert_eq!(texts(&e), ["one", "two", "an"]);
        // Nothing to take out at the edge between the two: no step to undo.
        let steps = e.undo.len();
        e.select(Selection {
            anchor: at(2, 0),
            head: at(1, 3),
        });
        e.delete_selection();
        assert_eq!(texts(&e), ["one", "two", "an"]);
        assert_eq!(e.undo.len(), steps);
    }

    #[test]
    fn another_signature_keeps_the_messages_history() {
        let mut e = Editor::default();
        type_in(&mut e, "hi");
        e.set_signature(vec![Block::paragraph("Luan")]);
        e.select(Selection::caret(at(1, 4)));
        e.insert_text("!");
        e.select(Selection::caret(at(0, 2)));
        e.enter();
        type_in(&mut e, "there");
        // Its pictures arrive: it is put in again, with more lines.
        e.set_signature(vec![Block::paragraph("Luan"), picture_block()]);
        assert_eq!(shape_of(&e), ["hi", "there", "Luan", "[pic]"]);
        assert!(e.undo() && e.undo());
        assert_eq!(shape_of(&e), ["hi", "Luan", "[pic]"]);
        // What was typed in the old signature is forgotten.
        assert!(e.undo());
        assert_eq!(shape_of(&e), ["", "Luan", "[pic]"]);
        assert!(!e.can_undo());
        e.set_signature(Vec::new());
        assert!(e.redo() && e.redo() && e.redo());
        assert_eq!(shape_of(&e), ["hi", "there"]);
    }

    #[test]
    fn a_picture_alone_over_the_signature_leaves_a_line_when_it_goes() {
        let mut e = Editor::new(Doc {
            blocks: vec![picture_block()],
        });
        e.set_signature(vec![Block::paragraph("Luan")]);
        e.select(Selection::caret(at(0, 0)));
        e.backspace();
        assert_eq!(texts(&e), ["", "Luan"]);
        assert_eq!(e.boundary(), 1);
        e.undo();
        assert_eq!(shape_of(&e), ["[pic]", "Luan"]);
    }

    #[test]
    fn a_link_on_a_picture_is_the_pictures() {
        let mut e = Editor::new(Doc {
            blocks: vec![
                Block::paragraph("a"),
                picture_block(),
                Block::paragraph("b"),
            ],
        });
        let link = |e: &Editor| match &e.doc.blocks[1].kind {
            Kind::Image(image) => image.link.clone(),
            _ => panic!("the picture is gone"),
        };
        e.select(Selection::caret(at(1, 0)));
        e.set_link(Some("https://a.example/"));
        assert_eq!(link(&e).as_deref(), Some("https://a.example/"));
        e.set_link(None);
        assert_eq!(link(&e), None);
        e.undo();
        assert_eq!(link(&e).as_deref(), Some("https://a.example/"));
        // Selected with the text around it, it takes the same link.
        e.select(Selection {
            anchor: at(0, 0),
            head: at(2, 1),
        });
        e.set_link(Some("https://b.example/"));
        assert_eq!(link(&e).as_deref(), Some("https://b.example/"));
        assert_eq!(shape_of(&e), ["a", "[pic]", "b"]);
    }

    #[test]
    fn a_composition_is_one_undo_step() {
        let mut e = Editor::default();
        e.insert_text("a ");
        e.select(Selection::caret(at(0, 2)));
        for (n, stage) in ["k", "ka", "kan", "\u{6f22}"].iter().enumerate() {
            if n > 0 {
                e.sel.anchor = at(0, 2);
                e.composing = true;
            }
            e.insert_text(stage);
            e.composing = false;
        }
        assert_eq!(texts(&e), ["a \u{6f22}"]);
        assert!(e.undo());
        assert_eq!(texts(&e), ["a "]);
    }

    #[test]
    fn text_helped_with_is_found_where_it_moved() {
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("one"), Block::paragraph("two three")],
        });
        let sel = Selection {
            anchor: at(0, 1),
            head: at(1, 3),
        };
        assert_eq!(e.find_pinned(sel, "ne\ntwo"), Some(sel));
        e.select(Selection::caret(at(0, 0)));
        e.insert_text("x\ny");
        assert_eq!(
            e.find_pinned(sel, "ne\ntwo"),
            Some(Selection {
                anchor: at(1, 2),
                head: at(2, 3),
            })
        );
        assert_eq!(e.find_pinned(sel, "gone"), None);
        assert_eq!(e.find_pinned(Selection::default(), ""), None);
    }

    #[test]
    fn clearing_takes_off_lists_and_quotes_in_one_step() {
        let mut bold = Block::new(Kind::Quote(1));
        bold.insert(
            0,
            "quoted",
            &Marks {
                bold: true,
                ..Marks::default()
            },
        );
        let mut item = Block::new(Kind::Item {
            ordered: false,
            depth: 1,
        });
        item.insert(0, "item", &Marks::default());
        let mut e = Editor::new(Doc {
            blocks: vec![bold, item],
        });
        let before = e.doc.clone();
        e.select(Selection {
            anchor: at(0, 0),
            head: at(1, 4),
        });
        e.clear_formatting();
        assert_eq!(
            e.doc.blocks,
            [Block::paragraph("quoted"), Block::paragraph("item")]
        );
        assert!(e.undo());
        assert_eq!(e.doc, before);
        assert!(!e.can_undo());
    }

    #[test]
    fn links_are_set_read_and_removed() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("see here now")],
        });
        editor.select(Selection {
            anchor: at(0, 4),
            head: at(0, 8),
        });
        editor.set_link(Some("https://x.example/"));
        editor.select(Selection::caret(at(0, 6)));
        let (range, href) = editor.link_at(at(0, 6)).unwrap();
        assert_eq!((range, href.as_str()), (4..8, "https://x.example/"));
        assert!(editor.link_at(at(0, 2)).is_none());
        // With the caret in it, the whole link is taken off.
        editor.set_link(None);
        assert!(editor.doc.blocks[0].runs.is_empty());
        // A caret in plain text types the address as a link.
        editor.select(Selection::caret(at(0, 12)));
        editor.set_link(Some("mailto:a@b.c"));
        assert_eq!(editor.doc.blocks[0].text, "see here nowa@b.c");
        assert_eq!(
            editor.doc.blocks[0].runs[0].marks.link.as_deref(),
            Some("mailto:a@b.c")
        );
    }

    fn picture_block() -> Block {
        Block::new(Kind::Image(Image {
            src: Some("data:image/png;base64,AAAA".into()),
            ..Image::default()
        }))
    }

    fn shape_of(editor: &Editor) -> Vec<String> {
        editor
            .doc
            .blocks
            .iter()
            .map(|b| {
                if b.is_text() {
                    b.text.clone()
                } else {
                    "[pic]".into()
                }
            })
            .collect()
    }

    #[test]
    fn a_picture_moves_as_one_step() {
        let doc = || Doc {
            blocks: vec![
                Block::paragraph("one"),
                picture_block(),
                Block::paragraph("two"),
                Block::paragraph("three four"),
            ],
        };
        // Down, to the middle of a line: the line is cut.
        let mut editor = Editor::new(doc());
        assert!(editor.move_picture(1, at(3, 5)));
        assert_eq!(shape_of(&editor), ["one", "two", "three", "[pic]", " four"]);
        assert_eq!(editor.sel, Selection::caret(at(3, 0)));
        editor.undo();
        assert_eq!(shape_of(&editor), ["one", "[pic]", "two", "three four"]);
        // Up, to the start of the first line; then to the end of the last one.
        assert!(editor.move_picture(1, at(0, 0)));
        assert_eq!(shape_of(&editor), ["[pic]", "one", "two", "three four"]);
        assert!(editor.move_picture(0, at(3, 10)));
        assert_eq!(shape_of(&editor), ["one", "two", "three four", "[pic]"]);
        // Where it already is: the end of the line before it, the start of the one after.
        let mut editor = Editor::new(doc());
        assert!(!editor.move_picture(1, at(0, 3)));
        assert!(!editor.move_picture(1, at(2, 0)));
        assert!(!editor.can_undo());
    }

    #[test]
    fn a_picture_stays_in_its_region() {
        let mut sig = picture_block();
        sig.sig = true;
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("body"), sig],
        });
        assert!(!editor.move_picture(1, at(0, 0)));
        assert!(!editor.move_picture(0, at(1, 0)));
    }

    #[test]
    fn a_new_document_is_a_new_revision() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("old signature")],
        });
        let before = editor.revision;
        editor.set_doc(Doc::default());
        assert_ne!(editor.revision, before);
        assert_eq!(editor.doc.blocks.len(), 1);
        assert!(editor.doc.blocks[0].text.is_empty());
    }

    #[test]
    fn a_paste_on_an_empty_line_keeps_its_first_blocks_kind() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("")],
        });
        let heading = Block {
            kind: Kind::Heading(1),
            ..Block::paragraph("Title")
        };
        editor.insert_blocks(vec![heading, Block::paragraph("body")]);
        let kinds: Vec<_> = editor.doc.blocks.iter().map(|b| b.kind.clone()).collect();
        assert_eq!(kinds, [Kind::Heading(1), Kind::Paragraph]);
        // Into text, the first block's text joins the line it lands on.
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("ab")],
        });
        editor.select(Selection::caret(at(0, 1)));
        let heading = Block {
            kind: Kind::Heading(1),
            ..Block::paragraph("X")
        };
        editor.insert_blocks(vec![heading]);
        assert_eq!(editor.doc.blocks[0].text, "aXb");
        assert_eq!(editor.doc.blocks[0].kind, Kind::Paragraph);
    }

    #[test]
    fn typing_after_a_link_made_at_the_caret_goes_on_outside_it() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("Read ")],
        });
        editor.select(Selection::caret(at(0, 5)));
        editor.set_link(Some("https://example.com/docs"));
        editor.insert_text(" today.");
        let block = &editor.doc.blocks[0];
        assert_eq!(block.text, "Read https://example.com/docs today.");
        let linked: Vec<_> = block
            .runs
            .iter()
            .filter(|r| r.marks.link.is_some())
            .map(|r| &block.text[r.range.clone()])
            .collect();
        assert_eq!(linked, ["https://example.com/docs"]);
    }

    #[test]
    fn clearing_keeps_links_and_quotes_toggle() {
        let mut editor = Editor::new(Doc {
            blocks: vec![Block::paragraph("abc")],
        });
        editor.select(Selection {
            anchor: at(0, 0),
            head: at(0, 3),
        });
        editor.mark(&|m| {
            m.bold = true;
            m.link = Some("https://x.example/".into());
        });
        editor.each_block(&|b| b.size = Some(Size::Huge));
        editor.clear_formatting();
        let marks = &editor.doc.blocks[0].runs[0].marks;
        assert!(!marks.bold && marks.link.is_some());
        assert_eq!(editor.doc.blocks[0].size, None);
        editor.toggle_quote();
        assert_eq!(editor.doc.blocks[0].kind, Kind::Quote(1));
        editor.toggle_quote();
        assert_eq!(editor.doc.blocks[0].kind, Kind::Paragraph);
    }

    fn sig_block(text: &str) -> Block {
        let mut block = Block::paragraph(text);
        block.sig = true;
        block
    }

    #[test]
    fn a_loaded_page_with_the_signature_first_cannot_panic_or_lose_its_text() {
        // A signature mark on a block that text follows is no region.
        let mut e = Editor::new(Doc {
            blocks: vec![sig_block("-- "), Block::paragraph("body")],
        });
        assert_eq!(e.boundary(), 2);
        e.select(Selection {
            anchor: at(0, 0),
            head: at(1, 2),
        });
        e.mark(&|m| m.bold = true);
        e.set_signature(vec![sig_block("me")]);
        assert_eq!(e.doc.blocks.len(), 3);
        assert_eq!(e.doc.blocks[1].text, "body");
        // All of it the signature (a signature on its own): nothing to cut at.
        let mut only = Editor::new(Doc {
            blocks: vec![sig_block("a"), sig_block("b")],
        });
        only.select(Selection {
            anchor: at(0, 0),
            head: at(1, 1),
        });
        only.insert_text("x");
        assert_eq!(only.boundary(), 0);
    }

    #[test]
    fn a_picture_of_the_signature_keeps_its_line_in_the_signature() {
        let mut picture = Block::new(Kind::Image(Image::default()));
        picture.sig = true;
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("hi"), sig_block("-- "), picture],
        });
        e.select(Selection::caret(at(2, 0)));
        e.enter();
        assert_eq!(e.boundary(), 1);
        assert!(e.doc.blocks[3].sig);
        // Pasting where a picture is chosen, too.
        e.select(Selection::caret(at(2, 0)));
        e.insert_blocks(vec![Block::paragraph("x")]);
        assert_eq!(e.boundary(), 1);
    }

    #[test]
    fn formatting_a_selection_over_the_signature_leaves_the_signature_alone() {
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("hello")],
        });
        e.set_signature(vec![Block::paragraph("-- ")]);
        e.select(Selection {
            anchor: at(0, 0),
            head: at(1, 3),
        });
        e.mark(&|m| m.bold = true);
        e.each_block(&|b| b.align = Align::Center);
        assert_eq!(e.doc.blocks[1].align, Align::Start);
        assert!(e.doc.blocks[1].runs.iter().all(|r| !r.marks.bold));
        assert!(e.doc.blocks[0].runs.iter().any(|r| r.marks.bold));
    }

    #[test]
    fn a_line_break_keeps_the_formatting_and_the_link() {
        let mut e = Editor::new(Doc {
            blocks: vec![Block::paragraph("")],
        });
        e.mark(&|m| {
            m.bold = true;
            m.link = Some("https://example.com".into());
        });
        e.insert_text("ab");
        e.insert_break();
        e.insert_text("cd");
        let block = &e.doc.blocks[0];
        assert_eq!(block.text, "ab\ncd");
        assert!(block.runs.iter().all(|r| r.marks.bold));
        assert_eq!(
            block.marks_at(4).link.as_deref(),
            Some("https://example.com")
        );
    }
}

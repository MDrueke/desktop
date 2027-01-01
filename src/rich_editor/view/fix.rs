//! Writing help's Fix grammar in the message itself, as the editor page does it
//! (`editor.html`): a light passes over the text while the model reads it, then only the
//! words it corrected are changed (`ai::changes`), marked, to keep or put back.
//!
//! - The marks are drawn, never in the text: what is saved and sent has none.
//! - While the model reads, the text takes no change (`Editor::read_only`).
//! - Each step (all corrected, one put back, all rejected) is one to undo, and each state
//!   the message was left in keeps its marks, so Undo and Redo bring them back too.
//! - A place in the message is a byte of its text with a line end after each block
//!   (`joined`), which an edit before it moves by a length.

use super::*;
use crate::ai::changes::Change;
use crate::editor::ProofreadAsks;
use crate::rich_editor::popup::FixAct;

/// Room under the message while the bar is over its foot.
const ROOM: f32 = 84.;
/// How long what ends by itself stays: accepted, rejected, nothing found.
const STAYS: Duration = Duration::from_secs(6);
/// How long the marks take to come, and to go once accepted.
const COMES: f32 = 0.35;
const GOES: f32 = 0.8;
/// How long the light takes to pass.
const PASSES: f32 = 2.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    /// The model reads.
    Wait,
    Review,
    /// The review, with the text shown as it was.
    Original,
    Accepted,
    Rejected,
    /// Nothing found, or what went wrong.
    Say,
}

/// A correction: `old`, whole words wide, of which `cut` bytes from `skip` on are `put`
/// where it is `on`.
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    /// Where it starts now, whatever was put in before it.
    start: usize,
    old: String,
    new: String,
    skip: usize,
    cut: usize,
    put: String,
    on: bool,
    /// Whether it was on before all were turned off.
    kept: bool,
    /// What was cut, with its formatting, to put back.
    pieces: Vec<(String, Marks)>,
}

impl Mark {
    fn shown(&self) -> &str {
        if self.on { &self.new } else { &self.old }
    }

    fn end(&self) -> usize {
        self.start + self.shown().len()
    }
}

/// A state the message was left in.
struct Stage {
    blocks: Vec<Block>,
    marks: Vec<Mark>,
}

pub(super) struct Fix {
    at: At,
    since: Instant,
    /// The selection it is of, with its text; `None` for the whole message.
    part: Option<(Selection, String)>,
    /// What the model was given, and where it starts.
    text: String,
    start: usize,
    marks: Vec<Mark>,
    stages: Vec<Stage>,
    /// The message as the marks fit it.
    seen: Vec<Block>,
    /// The bar's words for each number of corrections, from none.
    counts: Vec<String>,
    say: String,
    asks: Vec<(FixAct, String)>,
    /// The correction whose word is shown.
    current: Option<usize>,
    /// The button the keys are on; `None` while they write.
    keys: Option<FixAct>,
    /// The keys go to the bar's main button at the next frame, if the editor has them.
    want_keys: bool,
    /// It goes by itself; whether the time is running.
    ends: bool,
    timed: bool,
}

/// The blocks' text with a line end between them.
fn joined(blocks: &[Block]) -> String {
    html::plain_text(blocks)
}

/// The block and the place in it of byte `at` of `joined`.
fn place(blocks: &[Block], mut at: usize) -> Option<Pos> {
    for (block, b) in blocks.iter().enumerate() {
        if at <= b.text.len() {
            return Some(Pos { block, offset: at });
        }
        at -= b.text.len() + 1;
    }
    None
}

/// Where `pos` is in `joined`.
fn global(blocks: &[Block], pos: Pos) -> usize {
    blocks[..pos.block]
        .iter()
        .map(|b| b.text.len() + 1)
        .sum::<usize>()
        + pos.offset
}

/// Puts correction `i` in (`on`), or what was there back. The marks after it, and the
/// selection's ends, move along.
fn flip(blocks: &mut [Block], marks: &mut [Mark], i: usize, on: bool, sel: &mut Selection) {
    let mark = &mut marks[i];
    if mark.on == on {
        return;
    }
    let Some(at) = place(blocks, mark.start + mark.skip) else {
        return;
    };
    let block = &mut blocks[at.block];
    let (before, after) = if on {
        let cut = at.offset..at.offset + mark.cut;
        mark.pieces = block
            .segments()
            .into_iter()
            .filter_map(|(r, look)| {
                let r = r.start.max(cut.start)..r.end.min(cut.end);
                (r.start < r.end).then(|| (block.text[r].to_string(), look))
            })
            .collect();
        // It looks as what it takes the place of; put between letters, as those before it.
        let look = mark
            .pieces
            .first()
            .map_or_else(|| block.marks_at(at.offset), |(_, look)| look.clone());
        block.delete(cut);
        block.insert(at.offset, &mark.put, &look);
        (mark.cut, mark.put.len())
    } else {
        block.delete(at.offset..at.offset + mark.put.len());
        let mut to = at.offset;
        for (text, look) in &mark.pieces {
            block.insert(to, text, look);
            to += text.len();
        }
        (mark.put.len(), mark.cut)
    };
    mark.on = on;
    for pos in [&mut sel.anchor, &mut sel.head] {
        if pos.block != at.block || pos.offset <= at.offset {
            continue;
        }
        pos.offset = if pos.offset >= at.offset + before {
            pos.offset - before + after
        } else {
            pos.offset.min(at.offset + after)
        };
    }
    for later in &mut marks[i + 1..] {
        later.start = later.start - before + after;
    }
}

/// The marks still true of `new`, where `old` was edited into it: those the edit left alone,
/// where they are now.
fn moved(marks: &[Mark], old: &str, new: &str) -> Vec<Option<Mark>> {
    let mut head = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !old.is_char_boundary(head) || !new.is_char_boundary(head) {
        head -= 1;
    }
    let most = old.len().min(new.len()) - head;
    let tail = old
        .bytes()
        .rev()
        .zip(new.bytes().rev())
        .take(most)
        .take_while(|(a, b)| a == b)
        .count();
    marks
        .iter()
        .map(|mark| {
            let start = if mark.end() <= head {
                mark.start
            } else if mark.start >= old.len() - tail {
                mark.start + new.len() - old.len()
            } else {
                return None;
            };
            Some(Mark {
                start,
                ..mark.clone()
            })
        })
        .collect()
}

impl Fix {
    fn go(&mut self, at: At, focus: bool) {
        self.at = at;
        self.since = Instant::now();
        self.want_keys = focus || self.keys.is_some();
        self.keys = None;
        self.ends =
            matches!(at, At::Accepted | At::Rejected) || at == At::Say && self.asks.is_empty();
        self.timed = false;
        self.current = None;
    }

    /// The keys write again.
    fn give_back(&mut self) {
        self.keys = None;
        self.want_keys = false;
    }

    fn buttons(&self) -> Vec<FixAct> {
        match self.at {
            At::Wait => vec![FixAct::Stop],
            At::Accepted | At::Rejected => vec![FixAct::Undo],
            At::Say => {
                let asks = self.asks.iter().map(|(act, _)| act.clone());
                asks.chain([FixAct::Close]).collect()
            }
            At::Review | At::Original => vec![
                FixAct::Previous,
                FixAct::Next,
                FixAct::Original,
                FixAct::Reject,
                FixAct::Accept,
            ],
        }
    }

    /// What Tab goes through: the correction's own button first.
    fn stops(&self) -> Vec<FixAct> {
        let word = self.current.is_some().then_some(FixAct::Swap);
        word.into_iter().chain(self.buttons()).collect()
    }

    fn main(&self) -> FixAct {
        match self.at {
            At::Review | At::Original => FixAct::Accept,
            _ => self.buttons().remove(0),
        }
    }

    /// The bar's words.
    fn says(&self) -> String {
        let word = |key| crate::i18n::lookup(key, None).to_string();
        match self.at {
            At::Wait => word("ai-fix-working"),
            At::Accepted => word("ai-fix-accepted"),
            At::Rejected => word("ai-fix-rejected"),
            At::Say => self.say.clone(),
            At::Review | At::Original => {
                let on = |m: &&Mark| {
                    if self.at == At::Original {
                        m.kept
                    } else {
                        m.on
                    }
                };
                let count = self.marks.iter().filter(on).count();
                self.counts.get(count).cloned().unwrap_or_default()
            }
        }
    }

    fn label(&self, act: &FixAct) -> String {
        let key = match act {
            FixAct::Stop => "ai-review-stop",
            FixAct::Close => "ai-card-close",
            FixAct::Previous => "ai-fix-previous",
            FixAct::Next => "ai-fix-next",
            FixAct::Original => "ai-fix-original",
            FixAct::Reject => "ai-fix-reject",
            FixAct::Accept => "ai-fix-accept",
            FixAct::Undo => "compose-format-undo",
            FixAct::Swap => match self.current.and_then(|i| self.marks.get(i)) {
                Some(mark) if !mark.on => "ai-fix-correct",
                _ => "ai-fix-put-back",
            },
            FixAct::Again | FixAct::Settings => {
                let ask = self.asks.iter().find(|(a, _)| a == act);
                return ask.map(|(_, label)| label.clone()).unwrap_or_default();
            }
        };
        crate::i18n::lookup(key, None).to_string()
    }

    /// What a screen reader is told of the bar: its words, and the button the keys are on.
    pub(super) fn spoken(&self) -> (String, Option<String>) {
        (self.says(), self.keys.as_ref().map(|act| self.label(act)))
    }

    /// Whether something of it moves.
    fn moves(&self) -> bool {
        let since = self.since.elapsed().as_secs_f32();
        match self.at {
            At::Wait => true,
            At::Review => since < COMES,
            At::Accepted => since < GOES,
            _ => false,
        }
    }
}

impl State {
    /// The room the bar needs under the message.
    pub(super) fn fix_room(&self) -> Pixels {
        px(if self.fix.is_some() { ROOM } else { 0. })
    }

    /// Whether the model reads the message now.
    pub(super) fn fix_waits(&self) -> bool {
        self.fix.as_ref().is_some_and(|fix| fix.at == At::Wait)
    }

    fn body(&self) -> &[Block] {
        &self.ed.doc.blocks[..self.ed.boundary()]
    }

    fn close_fix(&mut self) {
        if self.fix_waits() {
            self.ed.read_only = false;
        }
        self.fix = None;
    }

    /// Puts each correction in where `to` says, else what was there. `step`: one Undo takes
    /// back; otherwise only for a look, changed back before anything else is.
    fn turn(&mut self, step: bool, to: impl Fn(&Mark) -> bool) {
        let mut blocks = self.body().to_vec();
        let mut sel = self.ed.sel;
        let Some(fix) = &mut self.fix else {
            return;
        };
        for i in 0..fix.marks.len() {
            let on = to(&fix.marks[i]);
            flip(&mut blocks, &mut fix.marks, i, on, &mut sel);
        }
        let first = blocks.iter().zip(&fix.seen).position(|(a, b)| a != b);
        let last = blocks.iter().zip(&fix.seen).rposition(|(a, b)| a != b);
        if let (Some(first), Some(last)) = (first, last) {
            let changed = blocks[first..=last].to_vec();
            self.ed.put_blocks(first, changed, sel, step);
            fix.seen = blocks;
        }
        if step {
            self.keep_stage();
        }
    }

    fn keep_stage(&mut self) {
        if let Some(fix) = &mut self.fix {
            fix.stages.push(Stage {
                blocks: fix.seen.clone(),
                marks: fix.marks.clone(),
            });
        }
    }

    /// Shows the text as it was, or the corrections again.
    fn show_original(&mut self, on: bool) {
        if on && let Some(fix) = &mut self.fix {
            fix.marks.iter_mut().for_each(|m| m.kept = m.on);
        }
        self.turn(false, |mark| !on && mark.kept);
        if let Some(fix) = &mut self.fix {
            fix.go(if on { At::Original } else { At::Review }, false);
        }
    }

    /// The corrected text again, before the message is changed.
    pub(super) fn leave_original(&mut self) {
        if self.fix.as_ref().is_some_and(|fix| fix.at == At::Original) {
            self.show_original(false);
        }
    }

    /// The message changed: the marks as they were in this state of it (Undo, Redo), else
    /// those the edit left alone. A word written over is the user's own.
    pub(super) fn follow_fix(&mut self) {
        let boundary = self.ed.boundary();
        let blocks = &self.ed.doc.blocks[..boundary];
        let Some(fix) = &mut self.fix else {
            return;
        };
        if matches!(fix.at, At::Wait | At::Say) || fix.seen == blocks {
            return;
        }
        if let Some(stage) = fix.stages.iter().rev().find(|s| s.blocks == blocks) {
            fix.marks = stage.marks.clone();
            fix.seen = blocks.to_vec();
            let on = fix.marks.iter().any(|m| m.on);
            fix.go(if on { At::Review } else { At::Rejected }, false);
            return;
        }
        if matches!(fix.at, At::Accepted | At::Rejected) {
            self.fix = None;
            return;
        }
        let marks = moved(&fix.marks, &joined(&fix.seen), &joined(blocks));
        fix.current = fix
            .current
            .filter(|i| marks[*i].is_some())
            .map(|i| marks[..i].iter().flatten().count());
        fix.marks = marks.into_iter().flatten().collect();
        fix.seen = blocks.to_vec();
        if fix.marks.is_empty() {
            self.fix = None;
        }
    }

    /// The boxes (content coordinates) of the text from `start` to `end`.
    fn fix_boxes(&self, start: usize, end: usize) -> Vec<Bounds<Pixels>> {
        let blocks = self.body();
        let (Some(from), Some(to)) = (place(blocks, start), place(blocks, end)) else {
            return Vec::new();
        };
        (from.block..=to.block)
            .flat_map(|i| {
                let text = &blocks[i].text;
                let a = if i == from.block { from.offset } else { 0 };
                let b = if i == to.block { to.offset } else { text.len() };
                // Not the space after the word.
                let b = a + text[a..b].trim_end().len();
                self.layout.boxes(i, a..b)
            })
            .collect()
    }

    fn mark_boxes(&self, mark: &Mark) -> Vec<Bounds<Pixels>> {
        self.fix_boxes(mark.start, mark.end())
    }
}

impl Shared {
    /// Before the app or a button changes the message: the model stops reading it, and the
    /// original shown for a look goes back to the corrected text.
    pub(super) fn settle_fix(&self, s: &mut State) {
        if s.fix_waits() {
            self.stop_fix(s);
        }
        s.leave_original();
    }

    /// Ends it, the corrections as they are; one still being read stops.
    pub(super) fn keep_fix(&self, s: &mut State) {
        self.settle_fix(s);
        s.close_fix();
    }

    fn stop_fix(&self, s: &mut State) {
        s.close_fix();
        self.ask(s, ProofreadAsks::Stop);
    }

    fn ask(&self, s: &State, asks: ProofreadAsks) {
        self.send(EditorEvent::Proofread {
            session: s.session,
            asks,
        });
    }

    /// The corrections changed the message: told, without the view going to the caret.
    fn fixed(&self, s: &mut State) {
        let reveal = s.reveal;
        self.changed(s, true);
        s.reveal = reveal;
    }

    pub(super) fn start_fix(&self, s: &mut State, again: bool) {
        if s.source.is_some() || s.ed.read_only && !s.fix_waits() {
            return;
        }
        // What was selected as writing help's menu opened, or the last time.
        let of = if again && s.fix.is_some() {
            s.fix.as_ref().and_then(|fix| fix.part.clone())
        } else {
            s.pinned.clone()
        };
        s.leave_original();
        s.close_fix();
        s.popup = None;
        let part = of
            .filter(|(_, text)| !text.trim().is_empty())
            .and_then(|(sel, text)| Some((s.ed.find_pinned(sel, &text)?, text)));
        let body = s.body().to_vec();
        let (start, text) = match &part {
            Some((sel, text)) => (global(&body, sel.ordered().0), text.clone()),
            None => (0, joined(&body)),
        };
        if text.trim().is_empty() {
            return;
        }
        let mut fix = Fix {
            at: At::Wait,
            since: Instant::now(),
            part,
            text: text.clone(),
            start,
            marks: Vec::new(),
            stages: Vec::new(),
            seen: body,
            counts: Vec::new(),
            say: String::new(),
            asks: Vec::new(),
            current: None,
            keys: None,
            want_keys: false,
            ends: false,
            timed: false,
        };
        fix.go(At::Wait, false);
        s.fix = Some(fix);
        s.marked = None;
        s.ed.read_only = true;
        self.ask(s, ProofreadAsks::Read(text));
    }

    pub(super) fn finish_fix(&self, s: &mut State, changes: &[Change], counts: Vec<String>) {
        if !s.fix_waits() {
            return;
        }
        s.ed.read_only = false;
        let body = s.body().to_vec();
        let whole = joined(&body);
        let Some(fix) = &mut s.fix else {
            return;
        };
        fix.counts = counts;
        fix.seen = body;
        fix.marks = changes
            .iter()
            .filter_map(|change| {
                let start = fix.start + byte_of(&fix.text, change.at);
                let old = whole.get(start..start + change.old.len())?;
                if old != change.old || old.contains('\n') || change.put.contains('\n') {
                    return None;
                }
                let skip = byte_of(old, change.skip);
                let cut = byte_of(old, change.skip + change.cut) - skip;
                Some(Mark {
                    start,
                    old: old.to_string(),
                    new: format!("{}{}{}", &old[..skip], change.put, &old[skip + cut..]),
                    skip,
                    cut,
                    put: change.put.clone(),
                    on: false,
                    kept: true,
                    pieces: Vec::new(),
                })
            })
            .collect();
        if fix.marks.is_empty() {
            let none = crate::i18n::lookup("ai-fix-none", None);
            return self.say_fix(s, &none, Vec::new());
        }
        s.keep_stage();
        s.turn(true, |_| true);
        if let Some(fix) = &mut s.fix {
            // Return accepts at once, unless the keyboard has gone elsewhere meanwhile.
            fix.go(At::Review, true);
        }
        self.fixed(s);
    }

    /// Nothing to change, or what went wrong, with what can be done about it.
    pub(super) fn say_fix(&self, s: &mut State, text: &str, buttons: Vec<(&str, String)>) {
        if s.fix_waits() {
            s.ed.read_only = false;
        }
        let Some(fix) = &mut s.fix else {
            return;
        };
        fix.marks.clear();
        fix.say = text.to_string();
        fix.asks = buttons
            .into_iter()
            .filter_map(|(act, label)| {
                let act = match act {
                    "again" => FixAct::Again,
                    "settings" => FixAct::Settings,
                    _ => return None,
                };
                Some((act, label))
            })
            .collect();
        fix.go(At::Say, false);
    }

    pub(super) fn fix_act(&self, s: &mut State, act: &FixAct) {
        let Some(at) = s.fix.as_ref().map(|fix| fix.at) else {
            return;
        };
        match act {
            FixAct::Stop => self.stop_fix(s),
            FixAct::Close => s.close_fix(),
            FixAct::Again => self.ask(s, ProofreadAsks::Again),
            FixAct::Settings => self.ask(s, ProofreadAsks::Settings),
            FixAct::Original => {
                let keys = s.fix.as_ref().and_then(|fix| fix.keys.clone());
                s.show_original(at == At::Review);
                if let Some(fix) = &mut s.fix {
                    // The keys stay on the button that shows it and back.
                    fix.give_back();
                    fix.keys = keys;
                }
                self.fixed(s);
            }
            FixAct::Accept => {
                s.leave_original();
                if let Some(fix) = &mut s.fix {
                    fix.go(At::Accepted, false);
                    fix.give_back();
                }
                if at == At::Original {
                    self.fixed(s);
                }
            }
            FixAct::Reject => {
                s.leave_original();
                if let Some(fix) = &mut s.fix {
                    fix.marks.iter_mut().for_each(|m| m.kept = m.on);
                }
                self.turn_all(s, At::Rejected, |_| false);
            }
            // Accepted: the text as it was. Rejected: the corrections again, to look at.
            FixAct::Undo if at == At::Rejected => {
                self.turn_all(s, At::Review, |mark| mark.kept);
            }
            FixAct::Undo => {
                if let Some(fix) = &mut s.fix {
                    fix.marks.iter_mut().for_each(|m| m.kept = m.on);
                }
                self.turn_all(s, At::Rejected, |_| false);
            }
            FixAct::Previous | FixAct::Next => {
                s.leave_original();
                let Some(fix) = &mut s.fix else {
                    return;
                };
                if at == At::Original {
                    fix.give_back();
                }
                let count = fix.marks.len();
                let to = match (fix.current, act) {
                    (None, FixAct::Next) => 0,
                    (None, _) => count - 1,
                    (Some(i), FixAct::Next) => (i + 1) % count,
                    (Some(i), _) => (i + count - 1) % count,
                };
                self.pick_mark(s, Some(to));
                if at == At::Original {
                    self.fixed(s);
                }
            }
            FixAct::Swap => {
                let Some(fix) = &s.fix else {
                    return;
                };
                let Some(i) = fix.current.filter(|i| *i < fix.marks.len()) else {
                    return;
                };
                let (start, keys) = (fix.marks[i].start, fix.keys.is_some());
                s.turn(true, |mark| mark.on != (mark.start == start));
                if let Some(fix) = &mut s.fix {
                    fix.current = None;
                    if fix.marks.iter().any(|m| m.on) {
                        fix.keys = keys.then(|| fix.main());
                    } else {
                        // Nothing left corrected: the same as rejecting them all.
                        fix.go(At::Rejected, false);
                    }
                }
                self.fixed(s);
            }
        }
    }

    fn turn_all(&self, s: &mut State, at: At, to: impl Fn(&Mark) -> bool) {
        s.turn(true, to);
        if let Some(fix) = &mut s.fix {
            fix.go(at, at == At::Review);
            if at != At::Review {
                fix.give_back();
            }
        }
        self.fixed(s);
    }

    /// Shows correction `i`'s word, or none.
    fn pick_mark(&self, s: &mut State, i: Option<usize>) {
        let Some(fix) = &mut s.fix else {
            return;
        };
        fix.current = i;
        let mark = i.and_then(|i| fix.marks.get(i)).cloned();
        let height = s.placed.map(|placed| placed.size.height);
        if let (Some(mark), Some(height)) = (mark, height)
            && let Some(first) = s.mark_boxes(&mark).first()
        {
            // Clear of the bar over the message's foot.
            let (top, bottom) = (first.top() - s.scroll, first.bottom() - s.scroll);
            if top < px(24.) || bottom > height - px(130.) {
                s.scroll = (first.top() - height / 3.).max(px(0.));
            }
        }
    }

    /// A click in the text at `at` (content coordinates): on a correction it shows its word,
    /// or puts it away.
    pub(super) fn click_mark(&self, s: &mut State, at: Point<Pixels>) {
        let Some(fix) = s.fix.as_ref().filter(|fix| fix.at == At::Review) else {
            return;
        };
        let hit = fix.marks.iter().position(|mark| {
            let mut boxes = s.mark_boxes(mark).into_iter();
            boxes.any(|b| b.dilate(px(2.)).contains(&at))
        });
        let to = hit.filter(|i| Some(*i) != fix.current);
        self.pick_mark(s, to);
    }

    /// The keys write again: a press in the text.
    pub(super) fn text_pressed(&self, s: &mut State) {
        if let Some(fix) = &mut s.fix {
            fix.give_back();
        }
    }

    /// Escape: the word's box, then the proofread itself, as if rejected (Undo has it back).
    fn fix_escape(&self, s: &mut State) {
        let Some(fix) = &mut s.fix else {
            return;
        };
        match fix.at {
            At::Wait => self.stop_fix(s),
            At::Review if fix.current.is_some() => {
                if fix.keys == Some(FixAct::Swap) {
                    fix.keys = Some(FixAct::Accept);
                }
                fix.current = None;
            }
            At::Review | At::Original => self.fix_act(s, &FixAct::Reject),
            _ => s.close_fix(),
        }
    }

    /// A key while there is a proofread, before anything else of the editor's; whether it
    /// was the proofread's.
    pub(super) fn fix_key(&self, s: &mut State, k: &gpui::Keystroke, shift_held: bool) -> bool {
        let to_bar = any_chord(&s.chords.ai, k, shift_held);
        let paste_plain = any_chord(&s.chords.plain, k, shift_held);
        let Some(fix) = &mut s.fix else {
            return false;
        };
        let m = &k.modifiers;
        let bare = !(m.control || m.alt || m.platform);
        let shift = m.shift || shift_held;
        if bare && !shift && k.key == "escape" {
            self.fix_escape(s);
            return true;
        }
        // Writing help's key goes to the bar while it asks something.
        if to_bar {
            fix.keys = Some(fix.main());
            return true;
        }
        if let Some(on) = fix.keys.clone() {
            match k.key.as_str() {
                "tab" if bare => {
                    let stops = fix.stops();
                    let at = stops.iter().position(|act| *act == on).unwrap_or(0);
                    let to = if shift {
                        at.checked_sub(1)
                    } else {
                        Some(at + 1)
                    };
                    // Past either end they write again.
                    fix.keys = to.and_then(|to| stops.get(to)).cloned();
                    return true;
                }
                "enter" | "space" if bare => {
                    self.fix_act(s, &on);
                    return true;
                }
                // Anything else is for the message: a letter types there, Ctrl+Z undoes.
                _ => fix.give_back(),
            }
        }
        paste_plain && s.fix_waits()
    }

    /// A key that is none of the app's: while the model reads, one that would change the
    /// text does nothing; over the original, the corrected text comes back first. Whether it
    /// was held.
    pub(super) fn fix_holds(&self, s: &mut State, k: &gpui::Keystroke, shift_held: bool) -> bool {
        if s.fix.is_none() {
            return false;
        }
        let c = &s.chords;
        let format = [&c.link, &c.bold, &c.italic, &c.underline];
        let (ctrl, alt) = (k.modifiers.control, k.modifiers.alt);
        let shift = k.modifiers.shift || shift_held;
        let edits = format.iter().any(|chord| any_chord(chord, k, shift_held))
            || match (k.key.as_str(), ctrl, alt) {
                ("backspace" | "delete", _, false) | ("enter" | "tab", false, false) => true,
                ("x" | "v" | "z" | "y", true, false) => true,
                ("7" | "8" | "&" | "*", true, false) | ("insert", false, false) => shift,
                _ => false,
            };
        if edits && s.fix_waits() {
            return true;
        }
        if edits {
            s.leave_original();
        }
        false
    }

    /// Each frame: the keys go to the bar if the editor has them, and what ends by itself
    /// ends.
    pub(super) fn tend_fix(
        self: &Rc<Self>,
        s: &mut State,
        focused: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(fix) = &mut s.fix else {
            return;
        };
        if std::mem::take(&mut fix.want_keys) && focused {
            fix.keys = Some(fix.main());
        }
        if fix.moves() && !still() {
            window.request_animation_frame();
        }
        if fix.ends && !std::mem::replace(&mut fix.timed, true) {
            let since = fix.since;
            let me = Rc::downgrade(self);
            let timer = cx.background_executor().timer(STAYS);
            cx.spawn(async move |cx| {
                timer.await;
                let Some(me) = me.upgrade() else {
                    return;
                };
                let done = {
                    let mut s = me.state.borrow_mut();
                    let done = s.fix.as_ref().is_some_and(|fix| fix.since == since);
                    if done {
                        s.close_fix();
                    }
                    done
                };
                if done {
                    cx.update_window(me.window, |_, window, _| window.refresh())
                        .ok();
                }
            })
            .detach();
        }
    }

    /// The marks, under the text.
    pub(super) fn draw_marks(&self, s: &State, origin: Point<Pixels>, window: &mut Window) {
        let Some(fix) = &s.fix else {
            return;
        };
        let mint = s.theme.mint;
        let since = fix.since.elapsed().as_secs_f32();
        let mut paint = |b: Bounds<Pixels>, color: Hsla| {
            let b = Bounds::new(
                origin + b.origin - point(px(2.), px(0.)),
                size(b.size.width + px(4.), b.size.height),
            );
            window.paint_quad(fill(b, color).corner_radii(px(5.)));
        };
        match (fix.at, &fix.part) {
            // Of a selection, only that part waits.
            (At::Wait, Some(_)) => {
                let wave = (since * std::f32::consts::PI / 1.2).cos().abs();
                let strength = if still() { 1. } else { 0.35 + 0.65 * wave };
                for b in s.fix_boxes(fix.start, fix.start + fix.text.len()) {
                    paint(b, mint.opacity(0.24 * strength));
                }
            }
            (At::Review | At::Accepted, _) => {
                let strength = match fix.at {
                    _ if still() => f32::from(fix.at == At::Review),
                    At::Accepted => (1. - since / GOES).max(0.),
                    _ => (since / COMES).min(1.),
                };
                for (i, mark) in fix.marks.iter().enumerate() {
                    let current = fix.current == Some(i);
                    for b in s.mark_boxes(mark) {
                        if mark.on {
                            let look = if current { 0.44 } else { 0.24 };
                            paint(b, mint.opacity(look * strength));
                        } else if fix.at == At::Review {
                            // Put back: only a line under it.
                            let line = Bounds::new(
                                point(b.left(), b.bottom() - px(3.)),
                                size(b.size.width, px(2.)),
                            );
                            paint(line, s.theme.dim.opacity(if current { 1. } else { 0.5 }));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// The light over the whole message while the model reads: the text is dimmed but where
    /// the light passes.
    pub(super) fn draw_light(&self, s: &State, origin: Point<Pixels>, window: &mut Window) {
        let Some(fix) = &s.fix else {
            return;
        };
        if fix.at != At::Wait || fix.part.is_some() {
            return;
        }
        let dimmed = s.theme.bg.opacity(0.55);
        let width = s.layout.width;
        let phase = (fix.since.elapsed().as_secs_f32() / PASSES).fract();
        let half = width * 0.22;
        let middle = width * (1.5 * phase - 0.25);
        for (block, layout) in s.body().iter().zip(&s.layout.blocks) {
            if !block.is_text() {
                continue;
            }
            let top = origin.y + layout.top;
            let mut paint = |from: Pixels, to: Pixels, color: gpui::Background| {
                if from < to {
                    let b =
                        Bounds::new(point(origin.x + from, top), size(to - from, layout.height));
                    window.paint_quad(fill(b, color));
                }
            };
            if still() {
                paint(px(0.), width, dimmed.into());
                continue;
            }
            let clear = s.theme.bg.opacity(0.);
            let stop = gpui::linear_color_stop;
            paint(px(0.), middle - half, dimmed.into());
            paint(
                middle - half,
                middle,
                gpui::linear_gradient(90., stop(dimmed, 0.), stop(clear, 1.)),
            );
            paint(
                middle,
                middle + half,
                gpui::linear_gradient(90., stop(clear, 0.), stop(dimmed, 1.)),
            );
            paint(middle + half, width, dimmed.into());
        }
    }

    /// The bar at the message's foot, and the word of the correction shown.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_fix(
        &self,
        s: &State,
        placed: Bounds<Pixels>,
        focused: bool,
        base: &Font,
        hits: &mut Vec<(Bounds<Pixels>, Action)>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(fix) = &s.fix else {
            return;
        };
        let theme = &s.theme;
        let mouse = window.mouse_position();
        let bold = Font {
            weight: FontWeight::BOLD,
            ..base.clone()
        };
        let high = px(32.);
        let shadow = |window: &mut Window, b: Bounds<Pixels>, radius: f32| {
            window.paint_drop_shadows(
                b,
                gpui::Corners::all(px(radius)),
                &[gpui::BoxShadow {
                    color: theme.shadow,
                    offset: point(px(0.), px(8.)),
                    blur_radius: px(24.),
                    spread_radius: px(-6.),
                    inset: false,
                }],
            );
            window.paint_quad(
                fill(b, theme.bg)
                    .corner_radii(px(radius))
                    .border_widths(px(1.))
                    .border_color(theme.line),
            );
        };
        let button = |b: Bounds<Pixels>,
                      act: &FixAct,
                      line: &gpui::ShapedLine,
                      hits: &mut Vec<(Bounds<Pixels>, Action)>,
                      window: &mut Window,
                      cx: &mut App| {
            let held = s.pressed.as_ref().is_some_and(|(p, _)| *p == b);
            let hot = held || b.contains(&mouse);
            let pressed = *act == FixAct::Original && fix.at == At::Original;
            if *act == FixAct::Accept {
                let (from, to) = theme.primary;
                let look = gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(from, 0.),
                    gpui::linear_color_stop(to, 1.),
                );
                window.paint_quad(fill(b, look).corner_radii(px(9.)));
                if hot {
                    let shade = gpui::black().opacity(0.08);
                    window.paint_quad(fill(b, shade).corner_radii(px(9.)));
                }
            } else if hot || pressed {
                let shade = if held || pressed { 0.14 } else { 0.08 };
                window.paint_quad(fill(b, theme.text.opacity(shade)).corner_radii(px(9.)));
            }
            if matches!(act, FixAct::Swap | FixAct::Again | FixAct::Settings) {
                window.paint_quad(
                    gpui::outline(b, theme.line, gpui::BorderStyle::Solid).corner_radii(px(9.)),
                );
            }
            if focused && fix.keys.as_ref() == Some(act) {
                let ring = b.dilate(px(2.));
                window.paint_quad(
                    gpui::outline(ring, theme.accent, gpui::BorderStyle::Solid)
                        .border_widths(px(2.))
                        .corner_radii(px(11.)),
                );
            }
            let at = point(
                b.left() + (b.size.width - line.width) / 2.,
                b.top() + (high - px(20.)) / 2.,
            );
            let _ = line.paint(at, px(20.), TextAlign::Left, None, window, cx);
            hits.push((b, Action::Fix(act.clone())));
        };

        // What the bar holds, a row after another where one is too narrow.
        let arrow = |act: &FixAct| match act {
            FixAct::Previous => Some("‹"),
            FixAct::Next => Some("›"),
            _ => None,
        };
        let gap = px(4.);
        let room = placed.size.width - px(20. + 12.);
        let says = shape(window, &fix.says(), 14., theme.text, bold.clone());
        let mut items = vec![(None, says.width + px(16.), says)];
        for act in fix.buttons() {
            let color = if act == FixAct::Accept {
                theme.on_primary
            } else {
                theme.text
            };
            let item = match arrow(&act) {
                Some(arrow) => (high, shape(window, arrow, 18., color, bold.clone())),
                None => {
                    let line = shape(window, &fix.label(&act), 14., color, bold.clone());
                    (line.width + px(26.), line)
                }
            };
            items.push((Some(act), item.0, item.1));
        }
        let mut rows: Vec<(Pixels, Vec<_>)> = Vec::new();
        for item in items {
            match rows.last_mut() {
                Some((width, row)) if *width + gap + item.1 <= room => {
                    *width += gap + item.1;
                    row.push(item);
                }
                _ => rows.push((item.1, vec![item])),
            }
        }
        let widest = rows.iter().fold(px(0.), |w, (width, _)| w.max(*width));
        let tall = (high + gap) * rows.len() as f32 - gap + px(12.);
        let bar = Bounds::new(
            point(
                placed.left() + (placed.size.width - widest - px(12.)) / 2.,
                (placed.bottom() - px(14.) - tall).max(placed.top()),
            ),
            size(widest + px(12.), tall),
        );
        let origin = placed.origin - point(px(0.), s.scroll);

        // The word as it was (or would be), under its place in the text.
        let current = fix.current.filter(|_| fix.at == At::Review);
        if let Some(mark) = current.and_then(|i| fix.marks.get(i))
            && let Some(under) = s.mark_boxes(mark).last()
        {
            let under = Bounds::new(origin + under.origin, under.size);
            let word = if mark.on { &mark.old } else { &mark.new };
            let cut: String = word.chars().take(40).collect();
            let word = if cut.len() < word.len() {
                format!("{cut}…")
            } else {
                cut
            };
            let color = if mark.on { theme.rose } else { theme.text };
            let word = shape(window, &word, 14., color, base.clone());
            let label = fix.label(&FixAct::Swap);
            let label = shape(window, &label, 14., theme.text, bold.clone());
            let wide = label.width + px(26.);
            let b = size(word.width + wide + px(12. + 10. + 5.), high + px(10.));
            let at = beside(under, b, placed, bar.top());
            let b = Bounds::new(at, b);
            shadow(window, b, 11.);
            hits.push((b, Action::Keep));
            let at = point(b.left() + px(12.), b.top() + px(11.));
            let _ = word.paint(at, px(20.), TextAlign::Left, None, window, cx);
            if mark.on {
                let line = Bounds::new(at + point(px(0.), px(10.)), size(word.width, px(1.)));
                window.paint_quad(fill(line, theme.rose));
            }
            let b = Bounds::new(
                point(b.right() - wide - px(5.), b.top() + px(5.)),
                size(wide, high),
            );
            button(b, &FixAct::Swap, &label, hits, window, cx);
        }

        shadow(window, bar, 14.);
        hits.push((bar, Action::Keep));
        let mut top = bar.top() + px(6.);
        for (width, row) in rows {
            let mut left = bar.left() + (bar.size.width - width) / 2.;
            for (act, wide, line) in row {
                match act {
                    None => {
                        let at = point(left + px(8.), top + (high - px(20.)) / 2.);
                        let _ = line.paint(at, px(20.), TextAlign::Left, None, window, cx);
                    }
                    Some(act) => {
                        let b = Bounds::new(point(left, top), size(wide, high));
                        button(b, &act, &line, hits, window, cx);
                    }
                }
                left += wide + gap;
            }
            top += high + gap;
        }
    }
}

/// Where the box of the word at `under` goes, in `placed` over the bar at `bar`: under the
/// word, else over it, else next to it in a low editor, but not on it.
fn beside(
    under: Bounds<Pixels>,
    b: gpui::Size<Pixels>,
    placed: Bounds<Pixels>,
    bar: Pixels,
) -> Point<Pixels> {
    let most = placed.right() - b.width - px(8.);
    let least = placed.left() + px(8.);
    let left = (under.left() - px(4.)).min(most).max(least);
    let free = bar - under.bottom() - b.height;
    if free >= px(0.) {
        return point(left, under.bottom() + free.min(px(6.)));
    }
    let over = under.top() - b.height - px(6.);
    if over >= placed.top() {
        return point(left, over);
    }
    let top = (under.center().y - b.height / 2.).max(placed.top());
    let (right, before) = (under.right() + px(8.), under.left() - b.width - px(8.));
    if right <= most || before < least {
        point(right.min(most).max(least), top)
    } else {
        point(before, top)
    }
}

/// Whether the system asks for no motion.
fn still() -> bool {
    crate::integration::display_options().reduce_motion
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::changes::changes;
    use futures::channel::mpsc::{UnboundedReceiver, unbounded};

    const DRAFT: &str = "<div>Helo <b>wrld</b>, it <a href=\"https://a.example/\">work</a>.</div>\
        <div>Thx, Mira</div>";
    const RIGHT: &str = "Hello world, it works.\nThanks, Mira";

    struct Page {
        editor: NativeEditor,
        events: UnboundedReceiver<EditorEvent>,
        _app: gpui::TestAppContext,
    }

    impl Page {
        fn with(html: &str) -> Page {
            let mut app = gpui::TestAppContext::single();
            let (send, events) = unbounded();
            let editor = {
                let cx = app.add_empty_window();
                cx.update(|window, _| NativeEditor::new(window, send))
                    .unwrap()
            };
            editor.load(1, html, "", false);
            Page {
                editor,
                events,
                _app: app,
            }
        }

        fn state<R>(&self, work: impl FnOnce(&Shared, &mut State) -> R) -> R {
            work(
                &self.editor.shared,
                &mut self.editor.shared.state.borrow_mut(),
            )
        }

        fn text(&self) -> String {
            self.state(|_, s| joined(s.body()))
        }

        fn html(&self) -> String {
            self.state(|_, s| s.message_html())
        }

        fn at(&self) -> Option<At> {
            self.state(|_, s| s.fix.as_ref().map(|fix| fix.at))
        }

        fn marked(&self) -> Vec<String> {
            self.state(|_, s| {
                let text = joined(s.body());
                let fix = s.fix.as_ref().expect("a proofread");
                let on = |m: &Mark| text[m.start..m.end()].to_string();
                fix.marks.iter().map(on).collect()
            })
        }

        fn act(&self, act: FixAct) {
            self.state(|sh, s| sh.fix_act(s, &act));
        }

        /// What the app was asked during the proofread since the last look.
        fn asked(&mut self) -> Vec<ProofreadAsks> {
            let mut out = Vec::new();
            while let Ok(event) = self.events.try_recv() {
                if let EditorEvent::Proofread { asks, .. } = event {
                    out.push(asks);
                }
            }
            out
        }

        fn read(&mut self) -> String {
            self.editor.proofread(false);
            match self.asked().pop() {
                Some(ProofreadAsks::Read(text)) => text,
                other => panic!("not asked to read: {other:?}"),
            }
        }

        fn corrected(html: &str, right: &str) -> Page {
            let mut page = Page::with(html);
            let text = page.read();
            let changes = changes(&text, right).unwrap();
            let counts = (0..=changes.len()).map(|n| format!("{n} words")).collect();
            page.editor.proofread_done(&changes, counts);
            page
        }

        fn select(&self, from: (usize, usize), to: (usize, usize)) {
            let pos = |(block, offset)| Pos { block, offset };
            self.state(|sh, s| {
                let sel = Selection {
                    anchor: pos(from),
                    head: pos(to),
                };
                sh.set_selection(s, sel, false);
            });
        }

        fn type_in(&self, text: &str) {
            self.state(|sh, s| {
                s.leave_original();
                s.ed.insert_text(text);
                sh.changed(s, true);
            });
        }

        fn undo(&self) {
            self.editor.exec("undo");
        }
    }

    #[test]
    fn only_the_wrong_words_change_and_keep_their_look() {
        let page = Page::corrected(DRAFT, RIGHT);
        assert_eq!(page.text(), RIGHT);
        assert_eq!(page.marked(), ["Hello", "world", "works", "Thanks"]);
        let html = page.html();
        assert!(html.contains("<b>world</b>"), "{html}");
        assert!(html.contains(">works</a>"), "{html}");
        assert_eq!(page.at(), Some(At::Review));
        // One step to undo, and the message is the very one it was.
        page.undo();
        assert_eq!(page.html(), DRAFT);
        assert_eq!(page.at(), Some(At::Rejected));
        page.editor.exec("redo");
        assert_eq!(page.text(), RIGHT);
        assert_eq!(page.marked().len(), 4);
        assert_eq!(page.at(), Some(At::Review));
    }

    #[test]
    fn rejecting_puts_all_back_and_accepting_leaves_it() {
        let page = Page::corrected(DRAFT, RIGHT);
        page.act(FixAct::Reject);
        assert_eq!(page.html(), DRAFT);
        page.act(FixAct::Undo);
        assert_eq!((page.text().as_str(), page.at()), (RIGHT, Some(At::Review)));
        page.act(FixAct::Accept);
        assert_eq!(
            (page.text().as_str(), page.at()),
            (RIGHT, Some(At::Accepted))
        );
        // Writing on ends it.
        page.select((1, 12), (1, 12));
        page.type_in("!");
        assert_eq!(page.at(), None);
        assert!(page.text().ends_with("Mira!"));
    }

    #[test]
    fn one_word_is_put_back_and_corrected_again() {
        let page = Page::corrected(DRAFT, RIGHT);
        page.act(FixAct::Next);
        page.act(FixAct::Next);
        page.act(FixAct::Swap);
        assert_eq!(page.text(), RIGHT.replace("world", "wrld"));
        assert!(page.html().contains("<b>wrld</b>"));
        let says = page.state(|_, s| s.fix.as_ref().unwrap().says());
        assert_eq!(says, "3 words");
        // Rejecting and undoing that keeps it as it was put.
        page.act(FixAct::Reject);
        page.act(FixAct::Undo);
        assert_eq!(page.text(), RIGHT.replace("world", "wrld"));
        page.act(FixAct::Next);
        page.act(FixAct::Next);
        page.act(FixAct::Swap);
        assert_eq!(page.text(), RIGHT);
        // The last one put back is the same as rejecting them all.
        for _ in 0..4 {
            let i = page.state(|_, s| s.fix.as_ref().unwrap().marks.iter().position(|m| m.on));
            page.state(|sh, s| sh.pick_mark(s, i));
            page.act(FixAct::Swap);
        }
        assert_eq!(
            (page.html().as_str(), page.at()),
            (DRAFT, Some(At::Rejected))
        );
    }

    #[test]
    fn the_original_is_only_a_look() {
        let page = Page::corrected(DRAFT, RIGHT);
        page.act(FixAct::Original);
        assert_eq!(
            (page.html().as_str(), page.at()),
            (DRAFT, Some(At::Original))
        );
        page.act(FixAct::Original);
        assert_eq!((page.text().as_str(), page.at()), (RIGHT, Some(At::Review)));
        // Typed over the original, it goes in the corrected text; Undo then takes back the
        // typing, and next the corrections.
        page.act(FixAct::Original);
        page.select((1, 0), (1, 0));
        page.type_in("OK. ");
        assert_eq!(page.text(), RIGHT.replace("Thanks", "OK. Thanks"));
        page.undo();
        assert_eq!(page.text(), RIGHT);
        page.act(FixAct::Original);
        page.undo();
        assert_eq!(page.html(), DRAFT);
    }

    #[test]
    fn the_marks_follow_what_is_written_and_go_from_a_word_written_over() {
        let page = Page::corrected(DRAFT, RIGHT);
        page.select((0, 0), (0, 0));
        page.type_in("Oh. ");
        assert_eq!(page.marked(), ["Hello", "world", "works", "Thanks"]);
        // A line end in between, and a word of one of them.
        page.select((0, 16), (0, 16));
        page.type_in("\n");
        assert_eq!(page.marked().len(), 4);
        page.select((0, 6), (0, 6));
        page.type_in("u");
        assert_eq!(page.marked(), ["world", "works", "Thanks"]);
        // Putting one back finds its place.
        page.state(|sh, s| sh.pick_mark(s, Some(2)));
        page.act(FixAct::Swap);
        assert!(page.text().ends_with("\nThx, Mira"), "{}", page.text());
    }

    #[test]
    fn of_a_selection_only_that_part_is_read_and_changed() {
        let mut page = Page::with("<div>teh first é</div><div>teh second</div>");
        page.select((1, 10), (1, 0));
        page.editor.pin_selection();
        assert_eq!(page.read(), "teh second");
        page.editor
            .proofread_done(&changes("teh second", "the second").unwrap(), Vec::new());
        assert_eq!(page.text(), "teh first é\nthe second");
        // Asked again: of the same part.
        page.editor
            .proofread_says("Failed", vec![("again", "Again".into())]);
        page.act(FixAct::Again);
        assert_eq!(page.asked(), [ProofreadAsks::Again]);
    }

    #[test]
    fn nothing_changes_the_message_while_it_is_read() {
        let mut page = Page::with(DRAFT);
        page.read();
        let type_x = |page: &Page| {
            page.state(|sh, s| {
                assert!(s.refuses_text());
                s.ed.insert_text("x");
                s.ed.backspace();
                sh.changed(s, true);
            })
        };
        type_x(&page);
        assert_eq!((page.html().as_str(), page.at()), (DRAFT, Some(At::Wait)));
        // The app puts something in: the model is stopped, and an answer comes too late.
        page.editor.insert_plain("Hi. ");
        assert_eq!(page.asked(), [ProofreadAsks::Stop]);
        let text = page.text();
        assert!(text.contains("Hi. "));
        page.editor
            .proofread_done(&changes("Helo", "Hello").unwrap(), Vec::new());
        assert_eq!((page.text(), page.at()), (text, None));
        // Another message: nothing of it stays, and it can be written.
        page.read();
        page.editor.load(2, "<div>New</div>", "", false);
        assert_eq!(page.at(), None);
        page.type_in("er ");
        assert!(page.text().contains("er "));
    }

    #[test]
    fn nothing_found_or_an_error_leaves_the_message_free() {
        for says in [true, false] {
            let mut page = Page::with(DRAFT);
            page.read();
            if says {
                page.editor.proofread_says("Failed", Vec::new());
            } else {
                page.editor.proofread_done(&[], vec!["none".into()]);
            }
            assert_eq!((page.html().as_str(), page.at()), (DRAFT, Some(At::Say)));
            page.type_in("x");
            assert_ne!(page.html(), DRAFT);
        }
    }

    #[test]
    fn the_signature_is_never_read_nor_changed() {
        let mut page = Page::with("<div>teh end</div>");
        page.editor.signature("<div>teh boss</div>", "Work", false);
        assert_eq!(page.read(), "teh end");
        page.editor
            .proofread_done(&changes("teh end", "the end").unwrap(), Vec::new());
        page.state(|_, s| {
            let all: Vec<_> = s.ed.doc.blocks.iter().map(|b| b.text.as_str()).collect();
            assert_eq!(all, ["the end", "teh boss"]);
        });
    }

    #[test]
    fn the_words_box_never_covers_the_word() {
        let placed = Bounds::new(point(px(0.), px(0.)), size(px(600.), px(140.)));
        let b = size(px(140.), px(42.));
        for (x, y, bar) in [
            (100., 10., 80.),
            (100., 10., 77.),
            (100., 10., 60.),
            (500., 10., 60.),
            (100., 60., 90.),
        ] {
            let word = Bounds::new(point(px(x), px(y)), size(px(40.), px(24.)));
            let at = Bounds::new(beside(word, b, placed, px(bar)), b);
            assert!(!at.intersects(&word), "{x} {y} {bar}: {at:?}");
            assert!(placed.contains(&at.origin) && at.right() <= placed.right());
        }
    }

    #[test]
    fn the_keys_go_through_the_bar() {
        let page = Page::corrected(DRAFT, RIGHT);
        let key = |k: &'static str| {
            let k = gpui::Keystroke::parse(k).unwrap();
            page.state(|sh, s| {
                // As a frame does while the editor has the keyboard.
                if let Some(fix) = s.fix.as_mut().filter(|fix| fix.want_keys) {
                    fix.want_keys = false;
                    fix.keys = Some(fix.main());
                }
                sh.fix_key(s, &k, false)
            })
        };
        let on = || page.state(|_, s| s.fix.as_ref().and_then(|fix| fix.keys.clone()));
        assert!(key("shift-tab"));
        assert_eq!(on(), Some(FixAct::Reject));
        for _ in 0..3 {
            key("shift-tab");
        }
        assert_eq!(on(), Some(FixAct::Previous));
        key("tab");
        assert!(key("enter"));
        assert_eq!(page.state(|_, s| s.fix.as_ref().unwrap().current), Some(0));
        // Escape puts the word away, then all the corrections.
        assert!(key("escape"));
        assert_eq!(page.at(), Some(At::Review));
        // A letter is the message's.
        assert!(!key("a"));
        assert_eq!(on(), None);
        assert!(!key("enter"));
        assert!(key("escape"));
        assert_eq!(
            (page.html().as_str(), page.at()),
            (DRAFT, Some(At::Rejected))
        );
    }
}

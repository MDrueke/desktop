//! Selecting text in the reader: drag across one paragraph or many (and across the messages
//! of a thread), Shift-click to extend, ⌘C (or Edit › Copy) to copy. The reader's text is
//! GPUI's, which has no selection of its own; the original view's web page has its own.
//!
//! A point is a block (by the id the reading pane gives it) and a byte offset in its text.

use std::ops::Range;

use super::*;

/// The open email's subject, over all of its messages.
pub(super) const SUBJECT: usize = usize::MAX;

/// How far apart two messages' block ids are: ids of the latest message's blocks start at
/// 0, an earlier message's at (k + 1) * `BLOCK_IDS`. Room for any message's blocks (a long
/// plain-text one has one per paragraph).
pub(super) const BLOCK_IDS: usize = 1 << 32;

/// Room for a run of blocks drawn ahead of other text: a writing-help card's paragraphs.
const LEAD: usize = 1 << 16;

/// Blocks of the writing-help card about the whole conversation, from here up to
/// `SUBJECT`: under the subject, over the messages.
const THREAD_CARD: usize = SUBJECT - LEAD;

/// The last `LEAD` ids of each message's range: blocks drawn over its text, its sender's
/// name first, then the paragraphs of a writing-help card about it.
const MESSAGE_LEAD: usize = BLOCK_IDS - LEAD;

/// The block of the sender's name over the message whose blocks start at `base`.
pub(super) fn sender_block(base: usize) -> usize {
    base + MESSAGE_LEAD
}

/// The first block of a writing-help card's paragraphs: over the message whose blocks
/// start at `base`, or the whole conversation's (`None`).
pub(super) fn card_block(message: Option<usize>) -> usize {
    match message {
        Some(base) => base + MESSAGE_LEAD + 1,
        None => THREAD_CARD,
    }
}

/// Where block `block` is on screen: the subject (`SUBJECT`) first, then the
/// conversation's card, then the earlier messages, and the latest last; in a message, what
/// is over its text first.
fn order(block: usize) -> (usize, usize, usize) {
    if block == SUBJECT {
        return (0, 0, 0);
    }
    if block >= THREAD_CARD {
        return (1, 0, block - THREAD_CARD);
    }
    let (message, i) = (block / BLOCK_IDS, block % BLOCK_IDS);
    let rank = if message == 0 { usize::MAX } else { message };
    let at = if i >= MESSAGE_LEAD {
        i - MESSAGE_LEAD
    } else {
        LEAD + i
    };
    (2, rank, at)
}

/// The word around byte `offset` of `text` (letters, digits, and the marks inside a word
/// such as an apostrophe), as a right-click or a double-click picks it (in an email Blitz
/// draws too); empty on a space or punctuation.
pub(crate) fn word_at(text: &str, offset: usize) -> Range<usize> {
    let offset = offset.min(text.len());
    let in_word = |c: char| c.is_alphanumeric() || c == '_' || c == '\'' || c == '’';
    let start = text[..offset]
        .char_indices()
        .rev()
        .take_while(|(_, c)| in_word(*c))
        .last()
        .map_or(offset, |(i, _)| i);
    let end = text[offset..]
        .char_indices()
        .find(|(_, c)| !in_word(*c))
        .map_or(text.len(), |(i, _)| offset + i);
    start..end
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Point {
    pub(super) block: usize,
    pub(super) offset: usize,
}

impl Point {
    fn key(self) -> ((usize, usize, usize), usize) {
        (order(self.block), self.offset)
    }
}

/// Where text can be selected.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Place {
    /// The main window's reader, showing this thread.
    Main(ThreadKey),
    /// A message window, by the key it knows its thread by.
    Window(String),
}

/// Text that can be selected where it is drawn: the place, and the record of its blocks as
/// last drawn there (to find the one under the pointer).
#[derive(Clone)]
pub(super) struct Selectable {
    pub(super) place: Place,
    pub(super) layouts: Layouts,
}

pub(super) type Layouts = std::rc::Rc<std::cell::RefCell<Vec<(usize, gpui::TextLayout)>>>;

/// The selection in the reader.
pub(super) struct ReaderSelection {
    /// Where it is: the main window's reader (for the thread open there) or a message
    /// window. Another thread opening, or a press somewhere else, clears it.
    pub(super) place: Place,
    pub(super) anchor: Point,
    pub(super) head: Point,
    /// The mouse is down and dragging.
    pub(super) dragging: bool,
}

impl ReaderSelection {
    fn ordered(&self) -> (Point, Point) {
        if self.anchor.key() <= self.head.key() {
            (self.anchor, self.head)
        } else {
            (self.head, self.anchor)
        }
    }

    /// Only pressed, nothing picked.
    pub(super) fn is_empty(&self) -> bool {
        self.anchor.key() == self.head.key()
    }

    /// The part of a block's text that is selected, if any.
    pub(super) fn in_block(&self, block: usize, len: usize) -> Option<Range<usize>> {
        let (start, end) = self.ordered();
        let at = order(block);
        if at < order(start.block) || at > order(end.block) {
            return None;
        }
        let from = if start.block == block {
            start.offset
        } else {
            0
        };
        let to = if end.block == block { end.offset } else { len };
        let range = from.min(len)..to.min(len);
        (!range.is_empty()).then_some(range)
    }
}

/// A block's highlights with the selection laid over them: spans are cut at its edges, the
/// parts inside get its background, and text with no span inside it gets one of its own.
/// Highlights stay sorted and never overlap, as GPUI needs.
pub(super) fn with_selection(
    spans: Vec<(Range<usize>, HighlightStyle)>,
    selected: Option<Range<usize>>,
    background: Hsla,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let Some(selected) = selected else {
        return spans;
    };
    let lit = |mut style: HighlightStyle| {
        style.background_color = Some(background);
        style
    };
    let mut out = Vec::new();
    let mut covered = selected.start;
    for (range, style) in spans {
        // Gap before this span, inside the selection.
        if range.start > covered && covered < selected.end {
            let gap = covered..range.start.min(selected.end);
            if !gap.is_empty() {
                out.push((gap, lit(HighlightStyle::default())));
            }
        }
        let inside = range.start.max(selected.start)..range.end.min(selected.end);
        if inside.is_empty() {
            out.push((range.clone(), style));
        } else {
            if range.start < inside.start {
                out.push((range.start..inside.start, style));
            }
            out.push((inside.clone(), lit(style)));
            if inside.end < range.end {
                out.push((inside.end..range.end, style));
            }
        }
        covered = covered.max(range.end);
    }
    if covered < selected.end {
        out.push((
            covered.max(selected.start)..selected.end,
            lit(HighlightStyle::default()),
        ));
    }
    out.sort_by_key(|(range, _)| range.start);
    out
}

/// `spans` with each of `found` drawn as `lit` says, all in one pass: as `with_selection`
/// for one after the other, which copies every span for each. `found` is in order, none
/// over another.
pub(super) fn with_found(
    spans: Vec<(Range<usize>, HighlightStyle)>,
    found: &[Range<usize>],
    lit: impl Fn(&Range<usize>, HighlightStyle) -> HighlightStyle,
) -> Vec<(Range<usize>, HighlightStyle)> {
    // Those of `found` in `part`, each with the piece of it there.
    let within = |part: Range<usize>| {
        let first = found.partition_point(|f| f.end <= part.start);
        found[first..]
            .iter()
            .take_while(move |f| f.start < part.end)
            .map(move |f| (f, f.start.max(part.start)..f.end.min(part.end)))
            .filter(|(_, piece)| !piece.is_empty())
    };
    let plain = HighlightStyle::default();
    let mut out = Vec::with_capacity(spans.len() + 2 * found.len());
    let mut covered = 0;
    for (range, style) in spans {
        // Before this span, where there is none.
        out.extend(within(covered..range.start).map(|(f, piece)| (piece, lit(f, plain))));
        let mut at = range.start;
        for (f, piece) in within(range.clone()) {
            if at < piece.start {
                out.push((at..piece.start, style));
            }
            at = piece.end;
            out.push((piece, lit(f, style)));
        }
        if at < range.end || range.is_empty() {
            out.push((at..range.end, style));
        }
        covered = covered.max(range.end);
    }
    out.extend(within(covered..usize::MAX).map(|(f, piece)| (piece, lit(f, plain))));
    out.sort_by_key(|(range, _)| range.start);
    out
}

/// The selection behind one line of text laid out as `layout`, painted under it rather
/// than as a highlight: a highlight shapes the text in parts, and the lost kerning moves
/// what follows it (the address after a sender's name) as the selection grows.
pub(super) fn wash(
    layout: gpui::TextLayout,
    selected: Option<Range<usize>>,
    color: Hsla,
) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let Some(range) = selected.clone() else {
                return;
            };
            let bounds = layout.bounds();
            let x = |i| layout.position_for_index(i).map_or(bounds.right(), |p| p.x);
            let (left, right) = (x(range.start), x(range.end));
            window.paint_quad(gpui::fill(
                gpui::Bounds::from_corners(
                    gpui::point(left, bounds.top()),
                    gpui::point(right, bounds.top() + layout.line_height()),
                ),
                color,
            ));
        },
    )
    .absolute()
    .size_full()
}

/// A frame of a selection held at the top or bottom edge of its conversation, and those
/// after it while it is: the text the last one brought there is selected, and it scrolls on,
/// with the pointer moving or not. Over when the button is let go, the pointer leaves the
/// edge (its next move there starts it again), or the conversation ends.
fn scroll_at_edge(
    nimbra: Entity<Nimbra>,
    layouts: Layouts,
    scroll: gpui::ScrollHandle,
    window: &mut Window,
) {
    window.on_next_frame(move |window, cx| {
        let (at, zoom) = (window.mouse_position(), crate::ui::zoom());
        let goes_on = nimbra.update(cx, |this, cx| {
            let dragging = this.reader_selection.as_ref().is_some_and(|s| s.dragging);
            if dragging {
                this.select_at(&layouts, &scroll, at, cx);
            }
            let (drag, running) = &mut this.reader_drag;
            *running = dragging && drag.scrolls(&scroll, at.y, zoom);
            if *running {
                drag.step(&scroll, at.y, zoom);
            }
            *running
        });
        if goes_on {
            window.refresh();
            scroll_at_edge(nimbra, layouts, scroll, window);
        }
    });
}

/// The text position under the pointer: in the block it is over, else the end of the
/// nearest block above it (or the start of the first, above them all).
pub(super) fn point_at(
    layouts: &[(usize, gpui::TextLayout)],
    at: gpui::Point<gpui::Pixels>,
) -> Option<Point> {
    let mut above: Option<(usize, &gpui::TextLayout)> = None;
    let mut first: Option<(usize, &gpui::TextLayout)> = None;
    for (block, layout) in layouts {
        let bounds = layout.bounds();
        if first.is_none_or(|(_, f)| bounds.top() < f.bounds().top()) {
            first = Some((*block, layout));
        }
        if at.y >= bounds.top() && at.y <= bounds.bottom() {
            let offset = layout
                .index_for_position(at)
                .unwrap_or_else(|nearest| nearest);
            return Some(Point {
                block: *block,
                offset,
            });
        }
        if bounds.bottom() < at.y
            && above.is_none_or(|(_, a)| bounds.bottom() > a.bounds().bottom())
        {
            above = Some((*block, layout));
        }
    }
    match above {
        Some((block, layout)) => Some(Point {
            block,
            offset: layout.text().len(),
        }),
        None => first.map(|(block, _)| Point { block, offset: 0 }),
    }
}

impl Nimbra {
    /// Where the main window's reader is now.
    pub(super) fn main_place(&self) -> Option<Place> {
        let thread = self.mails.get(self.selected)?;
        Some(Place::Main(self.thread_key(thread)))
    }

    /// The selection, if it is in `place`.
    pub(super) fn selection_in(&self, place: &Place) -> Option<&ReaderSelection> {
        self.reader_selection.as_ref().filter(|s| s.place == *place)
    }

    /// The mouse went down on a block's text: start a selection there (or extend it).
    pub(super) fn select_from(
        &mut self,
        place: Place,
        point: Point,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        match &mut self.reader_selection {
            Some(selection) if extend && selection.place == place => {
                selection.head = point;
                selection.dragging = true;
            }
            _ => {
                self.reader_selection = Some(ReaderSelection {
                    place,
                    anchor: point,
                    head: point,
                    dragging: true,
                })
            }
        }
        cx.notify();
    }

    /// A right-click on a block's text, at `offset` of `text`: what was picked stays when
    /// the click is on it, else the word under the pointer is picked, as macOS does. Then
    /// the Copy menu opens there, when there is something to copy.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn copy_menu_at(
        &mut self,
        place: Place,
        block: usize,
        text: &str,
        offset: usize,
        at: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let on_picked = self
            .selection_in(&place)
            .and_then(|s| s.in_block(block, text.len()))
            .is_some_and(|range| !range.is_empty() && range.start <= offset && offset <= range.end);
        if !on_picked {
            let word = word_at(text, offset);
            if word.is_empty() {
                return;
            }
            self.select_range(place.clone(), block, word, cx);
        }
        self.menu_at = at;
        self.menu_dismissed = None;
        self.copy_from = Some((place, window.window_handle()));
        self.toggle_menu(Menu::Copy, window, cx);
        cx.notify();
    }

    /// Picks `range` of one block, as a double or triple click does (nothing on an empty
    /// range, such as a double-click on a space).
    pub(super) fn select_range(
        &mut self,
        place: Place,
        block: usize,
        range: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if range.is_empty() {
            return;
        }
        self.reader_selection = Some(ReaderSelection {
            place,
            anchor: Point {
                block,
                offset: range.start,
            },
            head: Point {
                block,
                offset: range.end,
            },
            dragging: false,
        });
        cx.notify();
    }

    /// Copy from the right-click menu: as ⌘C in the reader it was opened in.
    pub(super) fn copy_picked(
        &mut self,
        place: Place,
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        match place {
            Place::Main(_) => self.copy_reader_selection(cx),
            // That window reads the app for its mail: after this update.
            Place::Window(_) => cx.defer(move |cx| {
                if let Some(handle) = window.downcast::<MessageWindow>() {
                    handle.update(cx, |view, _, cx| view.copy(cx)).ok();
                }
            }),
        }
    }

    /// The mouse moved over a block's text while dragging.
    pub(super) fn select_to(&mut self, point: Point, cx: &mut Context<Self>) {
        if let Some(selection) = &mut self.reader_selection
            && selection.dragging
            && selection.head != point
        {
            selection.head = point;
            cx.notify();
        }
    }

    /// `select_to` the text under the pointer at `at`: the text in view, so never past the
    /// top or bottom of the conversation, as `scroll` shows it.
    fn select_at(
        &mut self,
        layouts: &Layouts,
        scroll: &gpui::ScrollHandle,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let view = scroll.bounds();
        let y = at.y.min(view.bottom()).max(view.top());
        let point = point_at(&layouts.borrow(), gpui::point(at.x, y));
        if let Some(point) = point {
            self.select_to(point, cx);
        }
    }

    /// A press off the reader's text (or in an email's page) lets go of what was picked.
    pub(super) fn clear_reader_selection(&mut self, cx: &mut Context<Self>) {
        if self.reader_selection.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn end_selecting(&mut self) {
        if let Some(selection) = &mut self.reader_selection {
            selection.dragging = false;
        }
    }

    /// While a selection is being dragged, follows the pointer over the whole window (GPUI
    /// gives an element moves only while the pointer is over it), to the text block under
    /// it, or the nearest one above or below. Near the top or bottom of the conversation
    /// (`scroll`) that scrolls it (`scroll_at_edge`). Lets go when the button is released. A
    /// press off the text, with no menu open (its Copy acts on the selection), clears it.
    pub(super) fn selection_watch(
        &self,
        layouts: Layouts,
        scroll: gpui::ScrollHandle,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let (pressed, cleared) = (layouts.clone(), entity.clone());
                window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, _, cx| {
                    let on_text = || {
                        pressed
                            .borrow()
                            .iter()
                            .any(|(_, layout)| layout.bounds().contains(&event.position))
                    };
                    if phase != gpui::DispatchPhase::Capture || event.button != MouseButton::Left {
                        return;
                    }
                    if on_text() {
                        cleared.update(cx, |this, _| {
                            this.reader_drag.0 =
                                crate::edge_scroll::TextDrag::from(event.position.y)
                        });
                        return;
                    }
                    cleared.update(cx, |this, cx| {
                        if !this.menu_open() {
                            this.clear_reader_selection(cx);
                        }
                    });
                });
                let (layouts, moved) = (layouts.clone(), entity.clone());
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Bubble {
                        return;
                    }
                    let dragging = moved
                        .read(cx)
                        .reader_selection
                        .as_ref()
                        .is_some_and(|s| s.dragging);
                    if !dragging {
                        return;
                    }
                    if event.pressed_button != Some(MouseButton::Left) {
                        moved.update(cx, |this, _| this.end_selecting());
                        return;
                    }
                    let at = event.position;
                    let starts = moved.update(cx, |this, cx| {
                        this.select_at(&layouts, &scroll, at, cx);
                        let (drag, running) = &mut this.reader_drag;
                        let scrolls = drag.scrolls(&scroll, at.y, crate::ui::zoom());
                        scrolls && !std::mem::replace(running, true)
                    });
                    if starts {
                        scroll_at_edge(moved.clone(), layouts.clone(), scroll.clone(), window);
                    }
                });
                let released = entity.clone();
                window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Bubble {
                        return;
                    }
                    let window = window.window_handle();
                    released.update(cx, |this, cx| {
                        // A double or triple click picks at once, with no drag.
                        let picked = this
                            .reader_selection
                            .as_ref()
                            .filter(|s| s.dragging || event.click_count >= 2)
                            .map(|s| s.place.clone());
                        this.end_selecting();
                        if let Some(place) = picked.filter(|_| event.button == MouseButton::Left) {
                            this.offer_picked(place, window, cx);
                        }
                    });
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// ⌘C in the main window's reader: the text picked in the reader, or else what is
    /// selected in the email shown in its original formatting.
    pub(super) fn copy_reader_selection(&mut self, cx: &mut Context<Self>) {
        if let (Some(place), Some(mail)) = (self.main_place(), self.open_mail())
            && self.selection_in(&place).is_some()
        {
            let mail = mail.into_owned();
            self.copy_selection(&place, &mail, cx);
            return;
        }
        self.mail_views.copy();
    }

    /// Offers the text just picked in `place` to the desktop (`crate::primary`).
    fn offer_picked(
        &mut self,
        place: Place,
        window: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        match place {
            Place::Main(_) => {
                if self.main_place().as_ref() == Some(&place)
                    && let Some(mail) = self.open_mail()
                    && let Some(text) = self.picked_text(&place, &mail)
                {
                    crate::primary::offer(text, cx);
                }
            }
            // As in `copy_picked`.
            Place::Window(_) => cx.defer(move |cx| {
                if let Some(handle) = window.downcast::<MessageWindow>() {
                    handle.update(cx, |view, _, cx| view.offer_picked(cx)).ok();
                }
            }),
        }
    }

    /// ⌘C where `place` shows `mail`: the selected text.
    pub(super) fn copy_selection(&self, place: &Place, mail: &Mail, cx: &mut App) {
        if let Some(text) = self.picked_text(place, mail) {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        }
    }

    /// The text picked where `place` shows `mail`, a blank line between blocks.
    pub(super) fn picked_text(&self, place: &Place, mail: &Mail) -> Option<String> {
        let selection = self.selection_in(place)?;
        // Every block with its id, in the order they are on screen: the subject first
        // (as written, without the breaks `balance_title` puts in it; same offsets), the
        // conversation's card, then each message's sender, card and text.
        let mut blocks: Vec<(usize, String)> = vec![(SUBJECT, mail.shown_subject().to_string())];
        let card = |blocks: &mut Vec<(usize, String)>, message: Option<usize>| {
            let first = card_block(message.map(|at| at * BLOCK_IDS));
            let paragraphs = self.ai_card_paragraphs(mail, place, message);
            blocks.extend(
                paragraphs
                    .into_iter()
                    .enumerate()
                    .map(|(n, p)| (first + n, p)),
            );
        };
        card(&mut blocks, None);
        for (k, earlier) in mail.earlier.iter().enumerate() {
            let base = (k + 1) * BLOCK_IDS;
            blocks.push((sender_block(base), earlier.sender.clone()));
            card(&mut blocks, Some(k + 1));
            for (i, block) in earlier.blocks.iter().enumerate() {
                blocks.push((base + i, block.text.clone()));
            }
        }
        blocks.push((sender_block(0), self.latest_from(mail).to_string()));
        card(&mut blocks, Some(0));
        for (i, block) in self.latest_blocks(mail).iter().enumerate() {
            blocks.push((i, block.text.clone()));
        }
        let parts: Vec<&str> = blocks
            .iter()
            .filter_map(|(id, text)| {
                let range = selection.in_block(*id, text.len())?;
                text.get(range)
            })
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bold() -> HighlightStyle {
        HighlightStyle {
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        }
    }

    /// All at once, what is found is drawn as when each was put in by itself.
    #[test]
    fn what_is_found_is_lit_as_one_after_the_other() {
        let link = HighlightStyle {
            color: Some(gpui::blue()),
            ..Default::default()
        };
        let (amber, strong) = (gpui::yellow(), gpui::red());
        let found = [0..3, 5..8, 8..10, 14..30, 40..44];
        let at = 5..8;
        let colour = |f: &Range<usize>| if *f == at { strong } else { amber };
        let spans = [
            vec![],
            // Before, over the edge of one, whole in one, one whole in it, and past the last.
            vec![
                (2..6, bold()),
                (9..12, link),
                (16..18, bold()),
                (39..50, link),
            ],
            // Side by side, two in the same one; and one with nothing in it.
            vec![(14..20, bold()), (20..25, link), (27..27, bold())],
            vec![(0..60, bold())],
            vec![(50..60, link)],
        ];
        for spans in spans {
            let one_by_one = found.iter().fold(spans.clone(), |lit, f| {
                with_selection(lit, Some(f.clone()), colour(f))
            });
            let at_once = with_found(spans, &found, |f, mut style| {
                style.background_color = Some(colour(f));
                style
            });
            assert_eq!(at_once, one_by_one);
        }
        assert_eq!(
            with_found(vec![(2..6, link)], &[], |_, s| s),
            [(2..6, link)]
        );
    }

    #[test]
    fn a_right_click_picks_the_word_under_it() {
        let text = "Q4 launch plan, it’s final";
        assert_eq!(&text[word_at(text, 5)], "launch");
        // At either edge of a word, and in one with an apostrophe.
        assert_eq!(&text[word_at(text, 3)], "launch");
        assert_eq!(&text[word_at(text, 9)], "launch");
        assert_eq!(&text[word_at(text, 17)], "it’s");
        // On punctuation between words: nothing.
        assert_eq!(word_at(text, 15), 15..15);
        assert_eq!(&text[word_at(text, 100)], "final");
    }

    #[test]
    fn a_selection_from_the_subject_runs_into_the_messages() {
        let selection = ReaderSelection {
            place: Place::Window("t".into()),
            // Dragged up from the latest message's first block into the subject.
            anchor: Point {
                block: 0,
                offset: 5,
            },
            head: Point {
                block: SUBJECT,
                offset: 2,
            },
            dragging: false,
        };
        assert_eq!(selection.in_block(SUBJECT, 10), Some(2..10));
        // An earlier message sits between them, whole.
        assert_eq!(selection.in_block(BLOCK_IDS, 8), Some(0..8));
        assert_eq!(selection.in_block(0, 20), Some(0..5));
    }

    #[test]
    fn a_selection_spans_blocks_in_screen_order() {
        let selection = ReaderSelection {
            place: Place::Window("t".into()),
            // From the latest message's second block back up into an earlier message.
            anchor: Point {
                block: 1,
                offset: 3,
            },
            head: Point {
                block: BLOCK_IDS + 2,
                offset: 4,
            },
            dragging: false,
        };
        assert_eq!(selection.in_block(BLOCK_IDS + 2, 10), Some(4..10));
        assert_eq!(selection.in_block(BLOCK_IDS + 3, 8), Some(0..8));
        assert_eq!(selection.in_block(0, 5), Some(0..5));
        assert_eq!(selection.in_block(1, 9), Some(0..3));
        assert_eq!(selection.in_block(2, 9), None);
        assert_eq!(selection.in_block(BLOCK_IDS + 1, 9), None);
    }

    #[test]
    fn names_and_cards_sit_where_they_show() {
        let selection = ReaderSelection {
            place: Place::Window("t".into()),
            // From the conversation's card down into the latest message's first block.
            anchor: Point {
                block: card_block(None) + 1,
                offset: 4,
            },
            head: Point {
                block: 0,
                offset: 3,
            },
            dragging: false,
        };
        assert_eq!(selection.in_block(SUBJECT, 10), None);
        assert_eq!(selection.in_block(card_block(None), 10), None);
        assert_eq!(selection.in_block(card_block(None) + 1, 10), Some(4..10));
        // An earlier message, its sender, card and text, then the latest's sender and card.
        assert_eq!(selection.in_block(sender_block(BLOCK_IDS), 5), Some(0..5));
        assert_eq!(
            selection.in_block(card_block(Some(BLOCK_IDS)), 5),
            Some(0..5)
        );
        assert_eq!(selection.in_block(BLOCK_IDS + 7, 5), Some(0..5));
        assert_eq!(selection.in_block(sender_block(0), 5), Some(0..5));
        assert_eq!(selection.in_block(card_block(Some(0)) + 2, 5), Some(0..5));
        assert_eq!(selection.in_block(0, 9), Some(0..3));
        assert_eq!(selection.in_block(1, 9), None);
    }

    #[test]
    fn the_selection_is_laid_over_spans_without_overlaps() {
        let bg = gpui::black();
        // "Hello bold world": bold on 6..10, selection 3..8.
        let out = with_selection(vec![(6..10, bold())], Some(3..8), bg);
        let ranges: Vec<_> = out.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(ranges, vec![3..6, 6..8, 8..10]);
        assert_eq!(out[0].1.background_color, Some(bg));
        assert_eq!(out[1].1.background_color, Some(bg));
        assert_eq!(out[1].1.font_weight, Some(FontWeight::BOLD));
        assert_eq!(out[2].1.background_color, None);
        // No spans at all.
        let out = with_selection(vec![], Some(2..5), bg);
        assert_eq!(
            out.iter().map(|(r, _)| r.clone()).collect::<Vec<_>>(),
            vec![2..5]
        );
        // Selection after every span.
        let out = with_selection(vec![(0..2, bold())], Some(4..6), bg);
        assert_eq!(
            out.iter().map(|(r, _)| r.clone()).collect::<Vec<_>>(),
            vec![0..2, 4..6]
        );
        // Nothing selected: the spans as they were.
        assert_eq!(with_selection(vec![(0..2, bold())], None, bg).len(), 1);
    }
}

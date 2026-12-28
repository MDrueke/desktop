//! A paragraph with small elements after its last word (the emails an answer's sentence
//! comes from): on the text's own last line while they fit, else on the next.

use std::ops::Range;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, FontWeight, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, SharedString, Size, Style, TextRun, TextStyle,
    Window, WrappedLine, point, px, relative, size,
};

/// Before each element of the tail, in design points.
const GAP: f32 = 6.;
/// Between a line of the tail alone and the next.
const LINE_GAP: f32 = 4.;

pub struct TextTail {
    text: SharedString,
    /// The parts of `text` in bold, in order.
    bold: Vec<Range<usize>>,
    tail: Vec<AnyElement>,
}

impl TextTail {
    pub fn new(text: SharedString, bold: Vec<Range<usize>>, tail: Vec<AnyElement>) -> Self {
        Self { text, bold, tail }
    }

    /// The text as the elements around it write, its bold parts apart.
    fn runs(&self, style: &TextStyle) -> Vec<TextRun> {
        let bold = TextStyle {
            font_weight: FontWeight::SEMIBOLD,
            ..style.clone()
        };
        let (mut runs, mut at) = (Vec::new(), 0);
        for part in &self.bold {
            runs.push(style.to_run(part.start - at));
            runs.push(bold.to_run(part.len()));
            at = part.end;
        }
        runs.push(style.to_run(self.text.len() - at));
        runs.retain(|run| run.len > 0);
        runs
    }
}

/// Where each of `sizes` goes after a text whose last line ends at `end` (its top), within
/// `width`, and the height of it all. `scale`: a design point, in pixels.
fn places(
    end: Point<Pixels>,
    sizes: &[Size<Pixels>],
    width: Pixels,
    line_h: Pixels,
    scale: f32,
) -> (Vec<Point<Pixels>>, Pixels) {
    let (mut x, mut y) = (end.x, end.y);
    let mut at = Vec::with_capacity(sizes.len());
    for size in sizes {
        let gap = if x > px(0.) { px(GAP * scale) } else { px(0.) };
        if x > px(0.) && x + gap + size.width > width {
            // Right under the text, as its next line; a little apart from another tail's.
            let apart = if y > end.y { LINE_GAP } else { 0. };
            y += line_h + px(apart * scale);
            x = px(0.);
        } else {
            x += gap;
        }
        at.push(point(x, y + (line_h - size.height) / 2.));
        x += size.width;
    }
    (at, y + line_h)
}

/// Where the text's last line ends (its top).
fn end_of(lines: &[WrappedLine], line_h: Pixels) -> Point<Pixels> {
    let mut top = px(0.);
    let mut end = point(px(0.), px(0.));
    for line in lines {
        let last = line.position_for_index(line.len(), line_h);
        end = last.unwrap_or_default() + point(px(0.), top);
        top += line.size(line_h).height;
    }
    end
}

impl Element for TextTail {
    /// The tail's sizes.
    type RequestLayoutState = Vec<Size<Pixels>>;
    type PrepaintState = Vec<WrappedLine>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let room = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let sizes: Vec<_> = self
            .tail
            .iter_mut()
            .map(|element| element.layout_as_root(room, window, cx))
            .collect();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let now = window.text_style();
        let (text, runs, tail) = (self.text.clone(), self.runs(&now), sizes.clone());
        let font_size = now.font_size.to_pixels(window.rem_size());
        let (line_h, scale) = (window.line_height(), window.rem_size() / px(16.));
        let layout = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let lines = window
                .text_system()
                .shape_text(text.clone(), font_size, &runs, width, None)
                .unwrap_or_default();
            let within = width.unwrap_or(Pixels::MAX);
            let (_, height) = places(end_of(&lines, line_h), &tail, within, line_h, scale);
            size(width.unwrap_or_default(), height)
        });
        (layout, sizes)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        sizes: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let width = bounds.size.width;
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let lines = window
            .text_system()
            .shape_text(
                self.text.clone(),
                font_size,
                &self.runs(&style),
                Some(width),
                None,
            )
            .unwrap_or_default()
            .into_vec();
        let (line_h, scale) = (window.line_height(), window.rem_size() / px(16.));
        let (at, _) = places(end_of(&lines, line_h), sizes, width, line_h, scale);
        for (element, at) in self.tail.iter_mut().zip(at) {
            element.prepaint_at(bounds.origin + at, window, cx);
        }
        lines
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _sizes: &mut Self::RequestLayoutState,
        lines: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line_h = window.line_height();
        let mut top = px(0.);
        for line in lines.iter() {
            let at = bounds.origin + point(px(0.), top);
            line.paint(at, line_h, gpui::TextAlign::Left, None, window, cx)
                .ok();
            top += line.size(line_h).height;
        }
        for element in &mut self.tail {
            element.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tail_follows_the_last_word_and_wraps_as_words_do() {
        let chip = size(px(100.), px(20.));
        let end = point(px(80.), px(20.));
        let (at, height) = places(end, &[chip; 4], px(300.), px(20.), 1.);
        let at: Vec<(f32, f32)> = at.iter().map(|p| (p.x.into(), p.y.into())).collect();
        assert_eq!(at, [(86., 20.), (192., 20.), (0., 40.), (106., 40.)]);
        assert_eq!(height, px(60.));
        // Alone on its line, one too wide stays there.
        let (at, _) = places(point(px(0.), px(0.)), &[chip], px(50.), px(20.), 1.);
        assert_eq!(at, [point(px(0.), px(0.))]);
        // A second line of the tail alone is a little apart from the first.
        let (at, height) = places(end, &[size(px(250.), px(20.)); 3], px(300.), px(20.), 1.);
        assert_eq!(at[1].y - at[0].y, px(24.));
        assert_eq!((at[2].y, height), (px(88.), px(108.)));
    }
}

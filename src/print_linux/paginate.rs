//! The paper and where its pages break: pure geometry, with no web view.
//!
//! The page is laid out as WebKit lays out a printed page: a quarter wider (in CSS pixels)
//! than the paper's printable width in points, then shrunk onto it, so 14px text prints
//! near 11pt as on the Mac (`print::STYLE`). An email wider than that is
//! laid out wider still, up to twice the paper, and shrunk more, as WebKit does.

use serde::Deserialize;

/// CSS pixels per point of paper at the usual shrink (WebKit's minimum, 1.25).
pub const PX_PER_PT: f64 = 1.25;
/// The most a page is shrunk to fit a wide email (WebKit's maximum, 2).
pub const MAX_PX_PER_PT: f64 = 2.0;
/// The pictures' resolution on paper.
pub const DPI: f64 = 300.0;

/// A sheet of paper and the part of it printed on, in points (1/72 in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

/// The page's own margins (`print::PAPER`): 40pt above and below, 44pt at the sides.
const MARGIN_Y: f64 = 40.0;
const MARGIN_X: f64 = 44.0;

impl Sheet {
    /// A paper of `width` × `height` points with the page's own margins, or the printer's
    /// where those are wider (what it cannot print on).
    pub fn new(width: f64, height: f64, printer: [f64; 4]) -> Sheet {
        let [top, right, bottom, left] = printer;
        Sheet {
            width,
            height,
            top: top.max(MARGIN_Y),
            right: right.max(MARGIN_X),
            bottom: bottom.max(MARGIN_Y),
            left: left.max(MARGIN_X),
        }
    }

    pub fn a4() -> Sheet {
        Sheet::new(mm(210.0), mm(297.0), [0.0; 4])
    }

    pub fn letter() -> Sheet {
        Sheet::new(612.0, 792.0, [0.0; 4])
    }

    /// The paper the print dialog chose (its page setup: sizes in millimetres, the
    /// orientation, and the printer's margins), on its side when landscape. Nothing usable
    /// (no size, or margins that leave no room) keeps `fallback`.
    #[cfg(any(target_os = "linux", test))]
    pub fn from_setup(
        width_mm: Option<f64>,
        height_mm: Option<f64>,
        landscape: bool,
        margins_mm: [Option<f64>; 4],
        fallback: Sheet,
    ) -> Sheet {
        let (Some(w), Some(h)) = (width_mm, height_mm) else {
            return fallback;
        };
        if !(w.is_finite() && h.is_finite() && w >= 50.0 && h >= 50.0 && w <= 2000.0 && h <= 2000.0)
        {
            return fallback;
        }
        let [t, r, b, l] =
            margins_mm.map(|m| mm(m.filter(|m| m.is_finite() && *m >= 0.0).unwrap_or(0.0)));
        // The printer's margins are the paper's, upright; on its side they turn with it.
        let (sheet, margins) = if landscape {
            ((mm(h), mm(w)), [l, t, r, b])
        } else {
            ((mm(w), mm(h)), [t, r, b, l])
        };
        let sheet = Sheet::new(sheet.0, sheet.1, margins);
        if sheet.content_width() < 72.0 || sheet.content_height() < 72.0 {
            return fallback;
        }
        sheet
    }

    /// Letter where it is the custom (the United States, Canada, Mexico, the Philippines
    /// and their neighbours), A4 everywhere else, from a locale like "en_US.UTF-8".
    pub fn for_locale(locale: &str) -> Sheet {
        let region = locale
            .split(['.', '@'])
            .next()
            .and_then(|l| l.split(['_', '-']).nth(1))
            .unwrap_or("");
        const LETTER: [&str; 12] = [
            "US", "CA", "MX", "PH", "CL", "CO", "VE", "GT", "PR", "CR", "SV", "PA",
        ];
        if LETTER.contains(&region.to_ascii_uppercase().as_str()) {
            Sheet::letter()
        } else {
            Sheet::a4()
        }
    }

    /// The paper of the user's locale (`LC_ALL`, else `LC_PAPER`, else `LANG`).
    pub fn local() -> Sheet {
        let locale = ["LC_ALL", "LC_PAPER", "LANG"]
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())
            .unwrap_or_default();
        Sheet::for_locale(&locale)
    }

    pub fn content_width(&self) -> f64 {
        self.width - self.left - self.right
    }

    pub fn content_height(&self) -> f64 {
        self.height - self.top - self.bottom
    }

    /// How wide the page is laid out (CSS pixels) for content `measured` wide: the usual
    /// width, or wider for a wide email, up to the most it may be shrunk.
    pub fn layout_width(&self, measured: f64) -> u32 {
        let usual = (self.content_width() * PX_PER_PT).floor();
        let most = (self.content_width() * MAX_PX_PER_PT).floor();
        measured.ceil().clamp(usual, most) as u32
    }

    /// Device pixels per CSS pixel for pictures at `DPI` on this paper, for a page laid
    /// out `layout_width` wide: what the web view is scaled by. A wider page is shrunk
    /// more, so it is drawn at a smaller scale, and keeps the same resolution on paper.
    pub fn scale(&self, layout_width: u32) -> f64 {
        DPI / 72.0 * self.content_width() / f64::from(layout_width.max(1))
    }

    /// How tall one page is (CSS pixels) at `layout_width`.
    pub fn page_height(&self, layout_width: u32) -> u32 {
        (self.content_height() * f64::from(layout_width) / self.content_width()).floor() as u32
    }
}

fn mm(mm: f64) -> f64 {
    mm * 72.0 / 25.4
}

/// What `measure.js` answers, in CSS pixels from the document's top left.
#[derive(Debug, Default, Deserialize)]
pub struct Measure {
    /// The content's width and height.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub w: f64,
    pub h: f64,
    /// Each line of text, top and bottom.
    pub lines: Vec<[f64; 2]>,
    /// Pictures and blocks to keep whole.
    pub keep: Vec<[f64; 2]>,
    /// Blocks to keep with what follows them.
    pub after: Vec<[f64; 2]>,
    /// Each visible word: left, top, width, height, font size, text.
    pub words: Vec<(f64, f64, f64, f64, f64, String)>,
    /// Each link's box: left, top, width, height, address.
    pub links: Vec<(f64, f64, f64, f64, String)>,
}

/// Where each page starts (CSS pixels from the top), the first at 0, for pages `page`
/// tall. A page ends where nothing is cut: between lines, above a picture or a block that
/// stays whole, and never right after one that stays with what follows. When no such place
/// is in the page's lower part (a picture taller than a page, one long unbroken block), it
/// ends where the paper does.
pub fn breaks(m: &Measure, page: u32) -> Vec<u32> {
    let page_h = f64::from(page.max(1));
    let height = m.h.max(0.0);
    // What a cut must not fall inside, and the place above it a page may end. Lines may
    // touch or overlap a little where the line height is tight: only their middle counts,
    // so a cut in between still falls between their letters.
    let mut avoid: Vec<[f64; 3]> = m
        .lines
        .iter()
        .map(|&[top, bottom]| {
            let inset = (bottom - top) * 0.12;
            [top + inset, bottom - inset, top]
        })
        .chain(m.keep.iter().map(|&[top, bottom]| [top, bottom, top]))
        .chain(m.after.iter().map(|&[top, bottom]| {
            // With the first line or picture under it.
            let next = m
                .lines
                .iter()
                .chain(&m.keep)
                .filter(|other| other[0] >= bottom - 0.5)
                .map(|other| other[1])
                .fold(f64::INFINITY, f64::min);
            [top, if next.is_finite() { next } else { bottom }, top]
        }))
        .filter(|&[top, bottom, _]| bottom > top && bottom - top < page_h)
        .collect();
    avoid.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut starts = vec![0u32];
    let mut start = 0.0;
    while start + page_h < height {
        let end = (start + page_h).floor();
        let lowest = start + page_h * 0.2;
        let near: Vec<[f64; 3]> = avoid
            .iter()
            .filter(|a| a[1] > lowest && a[0] < end)
            .copied()
            .collect();
        let cuts = |y: f64| {
            !near
                .iter()
                .any(|&[top, bottom, _]| top < y - 0.5 && y + 0.5 < bottom)
        };
        // The lowest place nothing is cut: the paper's end, or above something there.
        let mut candidates: Vec<f64> = near
            .iter()
            .map(|a| a[2].floor())
            .chain([end])
            .filter(|&y| y > lowest && y <= end)
            .collect();
        candidates.sort_by(|a, b| b.total_cmp(a));
        let cut = candidates
            .into_iter()
            .find(|&y| cuts(y))
            .unwrap_or(end)
            .max(start + 1.0);
        starts.push(cut as u32);
        start = cut;
    }
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(h: f64, lines: &[[f64; 2]]) -> Measure {
        Measure {
            h,
            lines: lines.to_vec(),
            ..Measure::default()
        }
    }

    #[test]
    fn a_short_page_is_one_page() {
        assert_eq!(breaks(&measure(500.0, &[[0.0, 20.0]]), 1000), vec![0]);
        assert_eq!(breaks(&measure(0.0, &[]), 1000), vec![0]);
    }

    #[test]
    fn pages_break_between_lines() {
        // Lines 30px apart, 20px tall: the paper's end at 100 falls inside the line at
        // 90-110, so the page ends above it.
        let lines: Vec<[f64; 2]> = (0..10)
            .map(|i| [i as f64 * 30.0, i as f64 * 30.0 + 20.0])
            .collect();
        let starts = breaks(&measure(300.0, &lines), 100);
        assert_eq!(starts[1], 90);
        for pair in starts.windows(2) {
            assert!(pair[1] > pair[0] && pair[1] - pair[0] <= 100);
        }
        // No line is cut.
        for &s in &starts {
            assert!(
                !lines
                    .iter()
                    .any(|&[t, b]| t + 3.0 < s as f64 && (s as f64) < b - 3.0)
            );
        }
    }

    #[test]
    fn a_picture_moves_to_the_next_page_whole() {
        let mut m = measure(1500.0, &[[0.0, 20.0]]);
        m.keep = vec![[700.0, 1300.0]];
        assert_eq!(breaks(&m, 1000), vec![0, 700]);
    }

    #[test]
    fn what_cannot_fit_a_page_is_cut_where_the_paper_ends() {
        let mut m = measure(2500.0, &[]);
        m.keep = vec![[100.0, 2400.0]];
        assert_eq!(breaks(&m, 1000), vec![0, 1000, 2000]);
        // And a block high on the page is not moved, leaving the page almost empty.
        let mut m = measure(1500.0, &[]);
        m.keep = vec![[50.0, 1040.0]];
        assert_eq!(breaks(&m, 1000), vec![0, 1000]);
    }

    #[test]
    fn a_heading_stays_with_its_first_line() {
        // A message's header at 950-990, its first line at 1000-1020: the page ends above
        // the header, not between it and the text.
        let mut m = measure(
            1500.0,
            &[[100.0, 120.0], [1000.0, 1020.0], [1030.0, 1050.0]],
        );
        m.after = vec![[950.0, 990.0]];
        assert_eq!(breaks(&m, 1010)[1], 950);
    }

    #[test]
    fn the_paper_follows_the_dialog() {
        // A4 upright, the printer's margins narrower than the page's own.
        let a4 = Sheet::from_setup(
            Some(210.0),
            Some(297.0),
            false,
            [Some(6.35); 4],
            Sheet::letter(),
        );
        assert!((a4.width - 595.28).abs() < 0.01 && (a4.height - 841.89).abs() < 0.01);
        assert_eq!((a4.top, a4.left), (40.0, 44.0));
        // On its side, and a printer margin wider than the page's.
        let side = Sheet::from_setup(
            Some(210.0),
            Some(297.0),
            true,
            [Some(20.0), Some(0.0), Some(0.0), Some(0.0)],
            Sheet::letter(),
        );
        assert!(side.width > side.height);
        assert!(
            (side.right - mm(20.0)).abs() < 0.01,
            "top turns to the right"
        );
        // Nothing usable.
        assert_eq!(
            Sheet::from_setup(None, Some(297.0), false, [None; 4], Sheet::letter()),
            Sheet::letter()
        );
        assert_eq!(
            Sheet::from_setup(Some(60.0), Some(60.0), false, [Some(25.0); 4], Sheet::a4()),
            Sheet::a4()
        );
    }

    #[test]
    fn the_locale_picks_letter_or_a4() {
        assert_eq!(Sheet::for_locale("en_US.UTF-8"), Sheet::letter());
        assert_eq!(Sheet::for_locale("fr_CA"), Sheet::letter());
        assert_eq!(Sheet::for_locale("de_DE.UTF-8@euro"), Sheet::a4());
        assert_eq!(Sheet::for_locale("C"), Sheet::a4());
        assert_eq!(Sheet::for_locale(""), Sheet::a4());
    }

    #[test]
    fn wide_mail_is_laid_out_wider_and_shrunk() {
        let a4 = Sheet::a4();
        // 507pt of A4 printed on: 634px usual, 1014px at most.
        assert_eq!(a4.layout_width(300.0), 634);
        assert_eq!(a4.layout_width(800.0), 800);
        assert_eq!(a4.layout_width(5000.0), 1014);
        // A page keeps the paper's proportions.
        assert_eq!(a4.page_height(634), 952);
        // 300 dpi: 10/3 device pixels per CSS pixel usually, less on a wider page.
        assert!((a4.scale(634) - 10.0 / 3.0).abs() < 0.01);
        assert!((a4.scale(1014) - 2.08).abs() < 0.01);
    }
}

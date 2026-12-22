//! A PDF of the printed pages: each page a picture of the page as Blitz or WebKit drew it, under an
//! invisible layer of its words (so its text can be selected, searched and copied, as in a
//! scanned page made searchable) and over its links.
//!
//! Written by hand: the format needs only a few objects here, and no PDF library is
//! already in the build. The words use a font with no glyphs at all, never drawn (text
//! render mode 3): each character is one code mapped back to its text (`ToUnicode`), and
//! each word is stretched to the width it has on the page.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;

/// One page's picture, compressed (`picture`).
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// RGB rows, each led by PNG's "up" filter, deflated.
    pub data: Vec<u8>,
}

/// A box on the page, in points from its top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub struct Page {
    pub picture: Picture,
    /// Where the picture goes.
    pub at: Rect,
    pub words: Vec<(Rect, String)>,
    pub links: Vec<(Rect, String)>,
}

/// Compresses the top `rows` rows of a snapshot (premultiplied BGRA, `stride` bytes per
/// row) to RGB on white.
pub fn picture(bgra: &[u8], width: u32, stride: usize, rows: u32) -> Picture {
    let w = width as usize;
    let rows = rows as usize;
    let mut raw = Vec::with_capacity((w * 3 + 1) * rows);
    let mut above = vec![0u8; w * 3];
    let mut line = vec![0u8; w * 3];
    for y in 0..rows {
        let Some(src) = bgra.get(y * stride..y * stride + w * 4) else {
            break;
        };
        for (px, out) in src
            .as_chunks::<4>()
            .0
            .iter()
            .zip(line.as_chunks_mut::<3>().0)
        {
            // Premultiplied: on white, each channel gains what the alpha leaves.
            let clear = 255 - px[3];
            out[0] = px[2].saturating_add(clear);
            out[1] = px[1].saturating_add(clear);
            out[2] = px[0].saturating_add(clear);
        }
        raw.push(2); // PNG "up": each byte less the one above, mostly zeros on paper.
        raw.extend(line.iter().zip(&above).map(|(a, b)| a.wrapping_sub(*b)));
        std::mem::swap(&mut line, &mut above);
    }
    let height = (raw.len() / (w * 3 + 1)) as u32;
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    let _ = z.write_all(&raw);
    Picture {
        width,
        height,
        data: z.finish().unwrap_or_default(),
    }
}

/// Place a page image, its selectable text and its links in paper coordinates.
pub fn page(
    measure: &super::paginate::Measure,
    sheet: super::paginate::Sheet,
    width: u32,
    top: u32,
    bottom: u32,
    picture: Picture,
) -> Page {
    let k = sheet.content_width() / f64::from(width);
    let (top_px, bottom_px) = (f64::from(top), f64::from(bottom));
    let place = |x: f64, y: f64, w: f64, h: f64| Rect {
        x: sheet.left + x * k,
        y: sheet.top + (y - top_px) * k,
        w: w * k,
        h: h * k,
    };
    let words = measure
        .words
        .iter()
        .filter(|(x, y, _, h, _, _)| {
            let middle = y + h / 2.0;
            middle >= top_px && middle < bottom_px && *x < f64::from(width)
        })
        .map(|(x, y, w, h, _, text)| (place(*x, *y, *w, *h), text.clone()))
        .collect();
    let links = measure
        .links
        .iter()
        .filter(|(_, y, _, h, _)| {
            let middle = y + h / 2.0;
            middle >= top_px && middle < bottom_px
        })
        .map(|(x, y, w, h, uri)| (place(*x, *y, *w, *h), uri.clone()))
        .collect();
    Page {
        at: Rect {
            x: sheet.left,
            y: sheet.top,
            w: f64::from(width) * k,
            h: f64::from(bottom - top) * k,
        },
        picture,
        words,
        links,
    }
}

/// The whole document: pages `size` points wide and tall, titled `title`.
pub fn document(title: &str, size: (f64, f64), pages: &[Page]) -> Vec<u8> {
    // Every character of the words, numbered from 1: the codes the text layer is written in.
    let mut codes: HashMap<char, u16> = HashMap::new();
    let mut chars: Vec<char> = Vec::new();
    for page in pages {
        for (_, word) in &page.words {
            for c in word.chars() {
                if chars.len() < 0xfffe && !codes.contains_key(&c) {
                    chars.push(c);
                    codes.insert(c, chars.len() as u16);
                }
            }
        }
    }

    let mut pdf = Writer::default();
    pdf.out.extend_from_slice(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n");
    // Fixed numbers: 1 catalog, 2 page tree, 3 info, 4-7 the font; pages from 8, three
    // objects each (page, picture, contents).
    let first = 8;
    let kids: String = (0..pages.len())
        .map(|i| format!("{} 0 R ", first + i * 3))
        .collect();
    pdf.object(1, b"<< /Type /Catalog /Pages 2 0 R >>");
    pdf.object(
        2,
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()).as_bytes(),
    );
    pdf.object(
        3,
        format!(
            "<< /Title {} /Producer (Nimbra) /Creator (Nimbra) >>",
            text_string(title)
        )
        .as_bytes(),
    );
    pdf.object(
        4,
        b"<< /Type /Font /Subtype /Type0 /BaseFont /NimbraText /Encoding /Identity-H \
          /DescendantFonts [5 0 R] /ToUnicode 7 0 R >>",
    );
    pdf.object(
        5,
        b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /NimbraText \
          /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
          /FontDescriptor 6 0 R /DW 500 /CIDToGIDMap /Identity >>",
    );
    pdf.object(
        6,
        b"<< /Type /FontDescriptor /FontName /NimbraText /Flags 4 /FontBBox [0 -200 500 800] \
          /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 >>",
    );
    pdf.stream(7, "", to_unicode(&chars).as_bytes());

    let (width, height) = size;
    for (i, page) in pages.iter().enumerate() {
        let (number, picture, contents) = (first + i * 3, first + i * 3 + 1, first + i * 3 + 2);
        let annots: String = page
            .links
            .iter()
            .filter_map(|(rect, uri)| link(rect, uri, height))
            .collect();
        pdf.object(
            number,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] \
                 /Resources << /XObject << /P {picture} 0 R >> /Font << /T 4 0 R >> >> \
                 /Contents {contents} 0 R{} >>",
                num(width),
                num(height),
                if annots.is_empty() {
                    String::new()
                } else {
                    format!(" /Annots [{annots}]")
                }
            )
            .as_bytes(),
        );
        let p = &page.picture;
        pdf.stream(
            picture,
            &format!(
                "/Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB \
                 /BitsPerComponent 8 /Filter /FlateDecode \
                 /DecodeParms << /Predictor 12 /Colors 3 /BitsPerComponent 8 /Columns {} >>",
                p.width, p.height, p.width
            ),
            &p.data,
        );
        let mut ops = format!(
            "q {} 0 0 {} {} {} cm /P Do Q\n",
            num(page.at.w),
            num(page.at.h),
            num(page.at.x),
            num(height - page.at.y - page.at.h)
        );
        if !page.words.is_empty() {
            ops.push_str("BT 3 Tr\n");
            for (rect, word) in &page.words {
                let glyphs: Vec<u16> = word
                    .chars()
                    .filter_map(|c| codes.get(&c).copied())
                    .collect();
                if glyphs.is_empty() || rect.h <= 0.0 || rect.w <= 0.0 {
                    continue;
                }
                // The font's em is the word's box; each glyph half an em, stretched to fit.
                let size = rect.h;
                let stretch = 100.0 * rect.w / (glyphs.len() as f64 * 0.5 * size);
                let baseline = height - rect.y - rect.h * 0.8;
                let _ = write!(
                    ops,
                    "/T {} Tf {} Tz 1 0 0 1 {} {} Tm <",
                    num(size),
                    num(stretch),
                    num(rect.x),
                    num(baseline)
                );
                for g in glyphs {
                    let _ = write!(ops, "{g:04X}");
                }
                ops.push_str("> Tj\n");
            }
            ops.push_str("ET\n");
        }
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        let _ = z.write_all(ops.as_bytes());
        pdf.stream(
            contents,
            "/Filter /FlateDecode",
            &z.finish().unwrap_or_default(),
        );
    }
    pdf.finish(first + pages.len() * 3)
}

/// A link's annotation, for web and mail addresses only.
fn link(rect: &Rect, uri: &str, height: f64) -> Option<String> {
    let lower = uri.to_ascii_lowercase();
    if !(lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("mailto:"))
        || !uri.is_ascii()
        || uri.len() > 4096
    {
        return None;
    }
    let bytes: String = uri.bytes().map(|b| format!("{b:02X}")).collect();
    Some(format!(
        "<< /Type /Annot /Subtype /Link /Rect [{} {} {} {}] /Border [0 0 0] \
         /A << /S /URI /URI <{bytes}> >> >> ",
        num(rect.x),
        num(height - rect.y - rect.h),
        num(rect.x + rect.w),
        num(height - rect.y)
    ))
}

/// Maps each code back to its character (UTF-16, so beyond the BMP too).
fn to_unicode(chars: &[char]) -> String {
    let mut out = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
         /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
         1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    for (block, group) in chars.chunks(100).enumerate() {
        let _ = writeln!(out, "{} beginbfchar", group.len());
        for (i, c) in group.iter().enumerate() {
            let code = block * 100 + i + 1;
            let mut units = [0u16; 2];
            let utf16: String = c
                .encode_utf16(&mut units)
                .iter()
                .map(|u| format!("{u:04X}"))
                .collect();
            let _ = writeln!(out, "<{code:04X}> <{utf16}>");
        }
        out.push_str("endbfchar\n");
    }
    out.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    out
}

/// A text string in UTF-16 with its byte order mark, written in hex.
fn text_string(text: &str) -> String {
    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out.push('>');
    out
}

/// A number as PDF writes it: two decimals at most, no exponent.
fn num(n: f64) -> String {
    let n = if n.is_finite() { n } else { 0.0 };
    let s = format!("{n:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() {
        "0".into()
    } else {
        s.into()
    }
}

#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    /// Each object's byte offset, by number.
    offsets: Vec<(usize, usize)>,
}

impl Writer {
    fn object(&mut self, number: usize, body: &[u8]) {
        self.offsets.push((number, self.out.len()));
        self.out
            .extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        self.out.extend_from_slice(body);
        self.out.extend_from_slice(b"\nendobj\n");
    }

    fn stream(&mut self, number: usize, dict: &str, data: &[u8]) {
        self.offsets.push((number, self.out.len()));
        self.out.extend_from_slice(
            format!(
                "{number} 0 obj\n<< {dict} /Length {} >>\nstream\n",
                data.len()
            )
            .as_bytes(),
        );
        self.out.extend_from_slice(data);
        self.out.extend_from_slice(b"\nendstream\nendobj\n");
    }

    fn finish(mut self, count: usize) -> Vec<u8> {
        let xref = self.out.len();
        let mut offsets = vec![0usize; count];
        for (number, at) in &self.offsets {
            offsets[*number] = *at;
        }
        let mut table = format!("xref\n0 {count}\n0000000000 65535 f \n");
        for at in &offsets[1..] {
            let _ = writeln!(table, "{at:010} 00000 n ");
        }
        let _ = write!(
            table,
            "trailer\n<< /Size {count} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{xref}\n%%EOF\n"
        );
        self.out.extend_from_slice(table.as_bytes());
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn white(width: u32, height: u32) -> Vec<u8> {
        vec![255; (width * height * 4) as usize]
    }

    fn sample() -> Vec<u8> {
        let mut bgra = white(4, 3);
        // One blue pixel, half transparent (premultiplied).
        bgra[0..4].copy_from_slice(&[128, 0, 0, 128]);
        let page = |words: Vec<(Rect, String)>| Page {
            picture: picture(&bgra, 4, 16, 3),
            at: Rect {
                x: 44.0,
                y: 40.0,
                w: 100.0,
                h: 75.0,
            },
            words,
            links: vec![
                (
                    Rect {
                        x: 50.0,
                        y: 60.0,
                        w: 30.0,
                        h: 10.0,
                    },
                    "https://example.com/?a=1&b=(2)".into(),
                ),
                (
                    Rect {
                        x: 0.0,
                        y: 0.0,
                        w: 1.0,
                        h: 1.0,
                    },
                    "javascript:alert(1)".into(),
                ),
            ],
        };
        let word = |text: &str| {
            (
                Rect {
                    x: 50.0,
                    y: 60.0,
                    w: 40.0,
                    h: 12.0,
                },
                text.to_string(),
            )
        };
        document(
            "Q4 (roadmap) ✓",
            (595.28, 841.89),
            &[page(vec![word("Hello"), word("wörld😀")]), page(vec![])],
        )
    }

    #[test]
    fn the_document_is_well_formed() {
        let pdf = sample();
        let text = String::from_utf8_lossy(&pdf);
        assert!(pdf.starts_with(b"%PDF-1.7\n"));
        assert!(text.ends_with("%%EOF\n"));
        assert!(text.contains("/Count 2 >>"));
        assert!(text.contains("/MediaBox [0 0 595.28 841.89]"));
        // Each offset in the table points at its object (in bytes: the pictures are binary).
        let rfind = |needle: &[u8]| pdf.windows(needle.len()).rposition(|w| w == needle);
        let xref = rfind(b"\nxref\n").unwrap() + 1;
        let table = std::str::from_utf8(&pdf[xref..]).unwrap();
        let rows: Vec<&str> = table
            .lines()
            .skip(3)
            .take_while(|l| l.ends_with(" n "))
            .collect();
        assert_eq!(rows.len(), 7 + 2 * 3);
        for (i, row) in rows.iter().enumerate() {
            let at: usize = row[..10].parse().unwrap();
            let object = format!("{} 0 obj", i + 1);
            assert!(pdf[at..].starts_with(object.as_bytes()), "{object}");
        }
        let start: usize = table[table.rfind("startxref\n").unwrap() + 10..]
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(start, xref);
    }

    #[test]
    fn titles_and_links_are_escaped() {
        let text = String::from_utf8_lossy(&sample()).into_owned();
        // UTF-16 with its mark: "Q4 (" …, never a raw parenthesis that would end a string.
        assert!(text.contains("/Title <FEFF00510034002000280072"));
        assert!(text.contains("/URI <68747470733A2F2F"));
        assert_eq!(text.matches("/Subtype /Link").count(), 2, "one per page");
        assert!(
            !text.contains("6A617661736372697074"),
            "no javascript: link"
        );
    }

    #[test]
    fn every_character_maps_back_to_its_text() {
        let cmap = to_unicode(&['H', 'ö', '😀']);
        assert!(cmap.contains("<0001> <0048>"));
        assert!(cmap.contains("<0002> <00F6>"));
        assert!(cmap.contains("<0003> <D83DDE00>"));
        assert!(cmap.contains("3 beginbfchar"));
        let many: Vec<char> = ('a'..='z').cycle().take(250).collect();
        assert_eq!(to_unicode(&many).matches("beginbfchar").count(), 3);
    }

    #[test]
    fn pictures_go_onto_white() {
        let mut bgra = white(2, 2);
        bgra[0..4].copy_from_slice(&[128, 0, 0, 128]);
        // A stride wider than the row, and only one row of two taken.
        let mut padded = Vec::new();
        for row in bgra.chunks(8) {
            padded.extend_from_slice(row);
            padded.extend_from_slice(&[9; 8]);
        }
        let p = picture(&padded, 2, 16, 1);
        assert_eq!((p.width, p.height), (2, 1));
        let mut raw = Vec::new();
        std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(&p.data[..]), &mut raw)
            .unwrap();
        // Filter byte, then half-blue on white and white.
        assert_eq!(raw, vec![2, 127, 127, 255, 255, 255, 255]);
    }

    #[test]
    fn numbers_are_plain() {
        assert_eq!(num(1.0), "1");
        assert_eq!(num(0.126), "0.13");
        assert_eq!(num(-0.001), "0");
        assert_eq!(num(f64::NAN), "0");
        assert_eq!(num(841.89), "841.89");
    }
}

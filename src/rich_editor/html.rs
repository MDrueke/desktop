//! HTML into the editor's blocks and back, with the rules the editor page (`editor.html`)
//! applies in `clean()` and `sendable()`: only plain formatting survives, links keep
//! http, https and mailto targets, pictures are the ones the app knows or small `data:`
//! images, and nothing that could load or run is kept.

use std::collections::HashMap;

use ego_tree::NodeRef;
use scraper::{Html, Node};

use super::model::{Align, Block, Family, Image, Kind, Marks, Rgba, Size};

/// What loaded or pasted HTML may bring in.
pub struct Options<'a> {
    /// Pictures stay (a message, a signature) or are dropped (a pasted web page).
    pub allow_images: bool,
    /// A signature's pictures: one may stand beside the text.
    pub signature_pictures: bool,
    /// Whether the app holds the bytes of the picture named by this id.
    pub known_image: &'a dyn Fn(&str) -> bool,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options {
            allow_images: false,
            signature_pictures: false,
            known_image: &|_| false,
        }
    }
}

/// Elements that are taken out with everything in them.
const DROP: &[&str] = &[
    "script", "style", "head", "title", "meta", "link", "template", "iframe", "object", "embed",
    "svg", "math", "noscript", "img", "video", "audio", "canvas", "form", "input", "button",
    "select", "textarea",
];

/// A link target the editor keeps: http, https or mailto.
pub fn safe_href(href: &str) -> Option<String> {
    let value = href.trim();
    let lower = value.to_ascii_lowercase();
    ["http:", "https:", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
        // And one that reads as an address.
        .then_some(())
        .filter(|()| url::Url::parse(value).is_ok())
        .map(|()| value.to_string())
}

/// The most a picture pasted in as a `data:` link may be (as base64): a bigger one is
/// dropped, not copied into every step of the history.
const MAX_DATA_IMAGE: usize = 12 * 1024 * 1024;

/// A `data:` picture the editor keeps, with the line breaks a mail client may have folded
/// its base64 into taken out.
fn data_image(src: &str) -> Option<String> {
    // Room for the line breaks folded base64 carries (2 in every 78), checked exactly below.
    if src.len() > MAX_DATA_IMAGE + MAX_DATA_IMAGE / 32 + 64 {
        return None;
    }
    let lower = src.to_ascii_lowercase();
    ["png", "jpeg", "jpg", "gif", "webp"]
        .iter()
        .find_map(|kind| {
            let head = format!("data:image/{kind};base64,");
            let data = lower.strip_prefix(&head)?;
            let clean: String = src[head.len()..]
                .chars()
                .filter(|c| !c.is_ascii_whitespace())
                .collect();
            (!data.trim().is_empty()
                && clean.len() <= MAX_DATA_IMAGE
                && clean
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')))
            .then(|| format!("{}{clean}", &src[..head.len()]))
        })
}

fn image_id(text: &str) -> Option<&str> {
    let id = text.trim();
    (!id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
    .then_some(id)
}

/// The declarations of an inline `style`, names lower-cased. Anything that could load
/// (`url(`, `expression`, `image-set`, a backslash escape) is left out.
fn declarations(style: &str) -> Vec<(String, String)> {
    style
        .split(';')
        .filter_map(|part| {
            let (name, value) = part.split_once(':')?;
            let (name, value) = (name.trim().to_ascii_lowercase(), value.trim());
            let lower = value.to_ascii_lowercase();
            let unsafe_value = lower.contains("url(")
                || lower.contains("expression")
                || lower.contains("image-set")
                || value.contains('\\');
            (!name.is_empty() && !value.is_empty() && !unsafe_value)
                .then(|| (name, value.to_string()))
        })
        .collect()
}

const NAMED: &[(&str, Rgba)] = &[
    ("black", [0, 0, 0, 255]),
    ("white", [255, 255, 255, 255]),
    ("red", [255, 0, 0, 255]),
    ("green", [0, 128, 0, 255]),
    ("blue", [0, 0, 255, 255]),
    ("yellow", [255, 255, 0, 255]),
    ("orange", [255, 165, 0, 255]),
    ("purple", [128, 0, 128, 255]),
    ("gray", [128, 128, 128, 255]),
    ("grey", [128, 128, 128, 255]),
    ("silver", [192, 192, 192, 255]),
    ("maroon", [128, 0, 0, 255]),
    ("navy", [0, 0, 128, 255]),
    ("teal", [0, 128, 128, 255]),
    ("lime", [0, 255, 0, 255]),
    ("aqua", [0, 255, 255, 255]),
    ("cyan", [0, 255, 255, 255]),
    ("fuchsia", [255, 0, 255, 255]),
    ("magenta", [255, 0, 255, 255]),
    ("pink", [255, 192, 203, 255]),
    ("brown", [165, 42, 42, 255]),
    ("transparent", [0, 0, 0, 0]),
];

/// A CSS colour: `#rgb`, `#rrggbb`, `rgb()`, `rgba()` or a basic name.
pub fn parse_color(css: &str) -> Option<Rgba> {
    let css = css.trim().to_ascii_lowercase();
    if let Some(hex) = css.strip_prefix('#') {
        let digit = |c: char| c.to_digit(16).map(|d| d as u8);
        let digits: Option<Vec<u8>> = hex.chars().map(digit).collect();
        let digits = digits?;
        return match digits.len() {
            3 => Some([digits[0] * 17, digits[1] * 17, digits[2] * 17, 255]),
            6 => Some([
                digits[0] * 16 + digits[1],
                digits[2] * 16 + digits[3],
                digits[4] * 16 + digits[5],
                255,
            ]),
            _ => None,
        };
    }
    if let Some(inner) = css
        .strip_prefix("rgba(")
        .or_else(|| css.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        // Each part is a number or a percentage: of 255 for a colour, of 1 for the alpha.
        let parts: Vec<(f32, bool)> = inner
            .split([',', ' ', '/'])
            .filter(|p| !p.is_empty())
            .map(|p| {
                let percent = p.ends_with('%');
                p.trim_end_matches('%')
                    .parse::<f32>()
                    .ok()
                    .map(|v| (v, percent))
            })
            .collect::<Option<_>>()?;
        if parts.len() != 3 && parts.len() != 4 {
            return None;
        }
        let byte = |v: f32| v.round().clamp(0., 255.) as u8;
        let channel = |(v, percent): (f32, bool)| byte(if percent { v * 2.55 } else { v });
        let alpha = parts.get(3).map_or(255, |&(a, percent)| {
            byte(if percent { a / 100. } else { a } * 255.)
        });
        return Some([
            channel(parts[0]),
            channel(parts[1]),
            channel(parts[2]),
            alpha,
        ]);
    }
    NAMED.iter().find(|(n, _)| *n == css).map(|(_, c)| *c)
}

/// The toolbar's font nearest to a CSS `font-family` list.
pub fn family_of(css: &str) -> Option<Family> {
    let lower = css.to_ascii_lowercase();
    let has = |word: &str| lower.contains(word);
    if has("geist") {
        // The editor's own font: the message's default.
        None
    } else if has("mono") || has("courier") || has("consolas") {
        Some(Family::Fixed)
    } else if has("narrow") {
        Some(Family::Narrow)
    } else if has("arial black") || has("impact") {
        Some(Family::Wide)
    } else if (has("serif") && !has("sans")) || has("times") || has("georgia") || has("garamond") {
        Some(Family::Serif)
    } else if has("arial") || has("helvetica") || has("sans") || has("verdana") || has("tahoma") {
        Some(Family::Sans)
    } else {
        None
    }
}

/// The toolbar's size nearest to a CSS `font-size`; the message's own size is `None`.
pub fn size_of(css: &str) -> Option<Size> {
    let value = css.trim().to_ascii_lowercase();
    let px = |v: &str, unit: f32| v.parse::<f32>().ok().map(|n| n * unit);
    let pixels = if let Some(n) = value.strip_suffix("px") {
        px(n, 1.)
    } else if let Some(n) = value.strip_suffix("pt") {
        px(n, 4. / 3.)
    } else if let Some(n) = value
        .strip_suffix("em")
        .or_else(|| value.strip_suffix("rem"))
    {
        px(n, 16.)
    } else if let Some(n) = value.strip_suffix('%') {
        px(n, 0.16)
    } else {
        match value.as_str() {
            "xx-small" | "x-small" => Some(10.),
            // Gmail's text: the message's own size.
            "small" => Some(13.),
            "medium" => Some(16.),
            "large" | "x-large" => Some(20.),
            "xx-large" | "xxx-large" => Some(28.),
            _ => None,
        }
    }?;
    Some(if pixels < 13. {
        Size::Small
    } else if pixels >= 24. {
        Size::Huge
    } else if pixels >= 18. {
        Size::Large
    } else {
        return None;
    })
}

fn font_attr_size(value: &str) -> Option<Size> {
    match value.trim() {
        "1" => Some(Size::Small),
        "4" | "5" => Some(Size::Large),
        "6" | "7" => Some(Size::Huge),
        _ => None,
    }
}

/// The border styles that draw a line.
const BORDERS: [&str; 8] = [
    "solid", "dashed", "dotted", "double", "groove", "ridge", "inset", "outset",
];

/// The value of a box shorthand (`margin`, `border-style`) for the left side.
fn left_of(value: &str) -> Option<&str> {
    let words: Vec<&str> = value.split_whitespace().collect();
    match words.len() {
        1 => Some(words[0]),
        2 | 3 => Some(words[1]),
        4 => Some(words[3]),
        _ => None,
    }
}

/// A blockquote that only moves its text in (Gmail's indent, and WebKit's: a left margin
/// and no border) rather than quoting it: how many indent steps. One without a style is
/// a quote (Apple Mail's and Thunderbird's `type="cite"`), as is one with a bar.
fn indent_quote(style: &str) -> Option<u8> {
    let mut bar = false;
    let mut margin = None;
    for (property, value) in declarations(style) {
        let value = value.to_ascii_lowercase();
        let drawn = |word: &str| BORDERS.contains(&word);
        match property.as_str() {
            "border" | "border-left" => bar = value.split_whitespace().any(drawn),
            "border-style" => bar = left_of(&value).is_some_and(drawn),
            "border-left-style" => bar = drawn(value.trim()),
            "margin" => margin = left_of(&value).map(str::to_string),
            "margin-left" => margin = Some(value),
            _ => {}
        }
    }
    let steps = indent_of(&margin?);
    (!bar && steps > 0).then_some(steps)
}

/// Whether `color` is a grey (black and white included): no colour anyone picked.
fn grey(color: Rgba) -> bool {
    let (max, min) = (
        color[0].max(color[1]).max(color[2]),
        color[0].min(color[1]).min(color[2]),
    );
    max - min <= 26
}

/// What a paste keeps of a page's look: the colours someone picked (red text, a yellow
/// highlight), not the page's own greys (its text colour, a code background), which would
/// stay black on the dark editor, or show a box round the text, in the message. A page's
/// plain sans font is the message's own, and a heading is as large as its level makes it.
pub fn pasted_look(blocks: &mut [Block]) {
    for block in blocks.iter_mut().filter(|b| b.is_text()) {
        if block.family == Some(Family::Sans) {
            block.family = None;
        }
        if matches!(block.kind, Kind::Heading(_)) {
            block.size = None;
        }
        let len = block.text.len();
        block.mark(0..len, &|marks| {
            marks.highlight = marks.highlight.filter(|c| !grey(*c));
            // White or grey text on a coloured highlight (a badge) keeps its colour, or it
            // would be hard to read on it.
            if marks.highlight.is_none() {
                marks.color = marks.color.filter(|c| !grey(*c));
            }
        });
    }
}

/// How far in `margin-left` moves a line, in the editor's steps of 40 pixels.
fn indent_of(css: &str) -> u8 {
    css.trim()
        .strip_suffix("px")
        .and_then(|n| n.parse::<f32>().ok())
        .map_or(0, |px| (px / 40.).round().clamp(0., 8.) as u8)
}

/// Whether the block keeps this `font-family` as it is: one of the toolbar's, or the
/// message's own.
fn family_fits(css: &str) -> bool {
    let first = |css: &str| {
        let name = css.split(',').next().unwrap_or("");
        name.trim()
            .trim_matches(['"', '\''])
            .trim()
            .to_ascii_lowercase()
    };
    let name = first(css);
    name == "inherit"
        || name == "initial"
        || name.contains("geist")
        || family_of(css).is_some_and(|family| first(css_family(family)) == name)
}

/// Whether the block keeps this `font-size` as it is: one of the toolbar's, or about the
/// message's own.
fn size_fits(css: &str) -> bool {
    let value = css.trim().to_ascii_lowercase();
    if let Some(size) = size_of(&value) {
        return css_size(size) == value;
    }
    match value.strip_suffix("px") {
        Some(px) => px.parse::<f32>().is_ok_and(|px| px <= 16.),
        None => matches!(
            value.as_str(),
            "small" | "medium" | "inherit" | "initial" | "1em" | "1rem" | "100%"
        ),
    }
}

/// Whether a CSS length (or each one of a shorthand) is nothing: `0`, `0px`.
fn no_length(value: &str) -> bool {
    value.split_whitespace().all(|word| {
        let number = word.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
        number.parse::<f32>() == Ok(0.)
    })
}

/// Whether this element's style has something the page's editor keeps and the blocks can't
/// hold: a border, a padding, a line height, a size of its own (`fits`).
fn style_lost(name: &str, style: &str, block_level: bool) -> bool {
    let quote = name == "blockquote";
    let moved_in = quote && indent_quote(style).is_some();
    // The bar a quote is sent with (`QUOTE_STYLE`), as written here or by a browser.
    let quotes_own = |value: &str| {
        quote && left_of(value).is_some_and(|left| no_length(left) || left.ends_with("ex"))
    };
    let steps = |value: &str| {
        value
            .strip_suffix("px")
            .and_then(|n| n.parse::<f32>().ok())
            .is_some_and(|px| (0. ..=320.).contains(&px) && px % 40. == 0.)
    };
    declarations(style).into_iter().any(|(property, value)| {
        let value = value.to_ascii_lowercase();
        let value = value.trim_end_matches("!important").trim();
        if matches!(value, "inherit" | "initial" | "unset") {
            return false;
        }
        match property.as_str() {
            "color" => parse_color(value).is_none(),
            "background" | "background-color" => {
                let drawn = parse_color(value).map_or(value != "none", |c| c[3] > 0);
                drawn && (block_level || property == "background" || parse_color(value).is_none())
            }
            "font" => true,
            "font-family" => !family_fits(value),
            "font-size" => !size_fits(value),
            "text-decoration" | "text-decoration-line" => name == "a" && value.contains("none"),
            "line-height" => value != "normal",
            "margin" if moved_in => !left_of(value).is_some_and(steps),
            "margin-left" if moved_in => !steps(value),
            "margin-left" if block_level && !quote && !matches!(name, "li" | "ul" | "ol") => {
                !no_length(value) && !steps(value)
            }
            _ if property.starts_with("margin") || property.starts_with("padding") => {
                block_level && !no_length(value) && !quotes_own(value)
            }
            "border-left" if quote => {
                let bar: Vec<&str> = value.splitn(3, ' ').collect();
                value.contains("solid")
                    && !matches!(
                        bar.as_slice(),
                        [
                            "1px",
                            "solid",
                            "#ccc" | "#cccccc" | "rgb(204, 204, 204)" | "rgb(204,204,204)"
                        ]
                    )
            }
            _ if property.starts_with("border") && !property.contains("radius") => {
                value.split_whitespace().any(|word| BORDERS.contains(&word))
            }
            "width" | "height" | "min-width" | "min-height" | "max-width" | "max-height" => {
                block_level && !matches!(value, "auto" | "none" | "100%") && !no_length(value)
            }
            _ => false,
        }
    })
}

/// Whether a paragraph's own space above and below it is taken off: the blocks have none.
fn no_space_around(style: &str) -> bool {
    let (mut above, mut below) = (false, false);
    for (property, value) in declarations(style) {
        match property.as_str() {
            "margin" => {
                let words: Vec<&str> = value.split_whitespace().collect();
                above = words.first().is_some_and(|v| no_length(v));
                below = words.get(2).or(words.first()).is_some_and(|v| no_length(v));
            }
            "margin-top" => above = no_length(&value),
            "margin-bottom" => below = no_length(&value),
            _ => {}
        }
    }
    above && below
}

/// What is true around the text being read.
#[derive(Clone, Default)]
struct Ctx {
    marks: Marks,
    kind: Kind,
    align: Align,
    family: Option<Family>,
    size: Option<Size>,
    indent: u8,
    sig: bool,
    beside: bool,
    quote: u8,
    /// Lists around: whether each is numbered.
    lists: Vec<bool>,
    pre: bool,
    /// Spaces, tabs and line breaks stay as written (`white-space: pre`): not a block of
    /// code, just this stretch.
    spaces: bool,
    /// The family and size of this stretch, when it differs from the block's own.
    inline_family: Option<Family>,
    inline_size: Option<Size>,
}

/// The block being read, and what its stretches say about size and font.
struct Open {
    block: Block,
    sizes: HashMap<Size, usize>,
    families: HashMap<u8, (Family, usize)>,
    chars: usize,
    /// The size and the font came from the block, not from its text.
    sized: bool,
    fonted: bool,
}

struct Reader<'a> {
    options: &'a Options<'a>,
    blocks: Vec<Block>,
    open: Option<Open>,
    /// The lists and list items around, innermost last: an item with the block that holds
    /// its text once there is one, `None` for a list itself.
    items: Vec<Option<Option<usize>>>,
    /// A picture was the last thing on this line.
    after_picture: bool,
    /// Something the page's editor would keep did not fit the blocks (`fits`).
    lossy: bool,
}

fn family_key(family: Family) -> u8 {
    family as u8
}

impl Reader<'_> {
    fn start(&mut self, ctx: &Ctx) -> &mut Open {
        // A block is one thing: a heading in a quote or a list in an indent is not kept.
        let kinds = [
            ctx.pre,
            !ctx.lists.is_empty(),
            ctx.quote > 0,
            matches!(ctx.kind, Kind::Heading(_)),
        ];
        let kinds = kinds.into_iter().filter(|on| *on).count();
        self.lossy |= kinds > 1 || (ctx.indent > 0 && (ctx.quote > 0 || !ctx.lists.is_empty()));
        self.open.get_or_insert_with(|| {
            let kind = if ctx.pre {
                Kind::Pre
            } else if let Some(&ordered) = ctx.lists.last() {
                Kind::Item {
                    ordered,
                    depth: ctx.lists.len() as u8 - 1,
                }
            } else if ctx.quote > 0 {
                Kind::Quote(ctx.quote)
            } else {
                ctx.kind.clone()
            };
            Open {
                block: Block {
                    kind,
                    indent: ctx.indent,
                    align: ctx.align,
                    family: ctx.family,
                    size: ctx.size,
                    sig: ctx.sig,
                    beside: ctx.beside,
                    ..Block::default()
                },
                sizes: HashMap::new(),
                families: HashMap::new(),
                chars: 0,
                sized: ctx.size.is_some(),
                fonted: ctx.family.is_some(),
            }
        })
    }

    fn text(&mut self, text: &str, ctx: &Ctx) {
        let mut out = String::new();
        if ctx.pre || ctx.spaces {
            // What only lays out the source between two blocks is no line.
            if !ctx.pre && self.open.is_none() && text.contains('\n') && text.trim().is_empty() {
                return;
            }
            out.push_str(&text.replace("\r\n", "\n").replace('\r', "\n"));
        } else {
            let mut space = self
                .open
                .as_ref()
                .is_none_or(|o| o.block.text.is_empty() || o.block.text.ends_with([' ', '\n']));
            for c in text.chars() {
                if matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
                    if !space {
                        out.push(' ');
                        space = true;
                    }
                } else {
                    out.push(c);
                    space = false;
                }
            }
        }
        if out.is_empty() {
            return;
        }
        // Text right after a picture goes on a line of its own.
        self.lossy |= std::mem::take(&mut self.after_picture);
        let (size, family) = (ctx.inline_size, ctx.inline_family);
        let open = self.start(ctx);
        let at = open.block.text.len();
        open.block.insert(at, &out, &ctx.marks);
        open.chars += out.chars().count();
        if let Some(size) = size {
            *open.sizes.entry(size).or_default() += out.chars().count();
        }
        if let Some(family) = family {
            open.families
                .entry(family_key(family))
                .or_insert((family, 0))
                .1 += out.chars().count();
        }
    }

    /// Ends the block being read, if there is one.
    fn flush(&mut self) {
        self.after_picture = false;
        let Some(mut open) = self.open.take() else {
            return;
        };
        // A trailing space is not text (the page's lines end where the text does).
        if open.block.text.ends_with(' ') && !matches!(open.block.kind, Kind::Pre) {
            let len = open.block.text.len();
            open.block.delete(len - 1..len);
        }
        // The size or font most of the paragraph is in becomes the paragraph's own.
        let total = open.chars.max(1);
        if open.block.size.is_none()
            && let Some((&size, &n)) = open.sizes.iter().max_by_key(|(_, n)| **n)
            && n * 2 >= total
        {
            open.block.size = Some(size);
        }
        if open.block.family.is_none()
            && let Some(&(family, n)) = open.families.values().max_by_key(|(_, n)| *n)
            && n * 2 >= total
        {
            open.block.family = Some(family);
        }
        // A size or font of a part of it goes.
        let block = open.block;
        self.lossy |= open
            .sizes
            .iter()
            .any(|(size, n)| Some(*size) != block.size || (*n < open.chars && !open.sized))
            || open.families.values().any(|(family, n)| {
                Some(*family) != block.family || (*n < open.chars && !open.fonted)
            });
        // Another paragraph of the same list item is a line of it, not an item.
        if let Some(Some(item)) = self.items.last_mut()
            && matches!(block.kind, Kind::Item { .. })
        {
            let last = self.blocks.len().wrapping_sub(1);
            match *item {
                Some(at) if at == last && self.blocks[at].kind == block.kind => {
                    let whole = &mut self.blocks[at];
                    self.lossy |= (whole.align, whole.family, whole.size)
                        != (block.align, block.family, block.size);
                    whole.insert(whole.text.len(), "\n", &Marks::default());
                    whole.append(&block);
                    return;
                }
                // After a list inside the item: the blocks have no place for it.
                Some(_) => self.lossy = true,
                None => *item = Some(self.blocks.len()),
            }
        }
        self.blocks.push(block);
    }

    fn picture(&mut self, node: NodeRef<Node>, ctx: &Ctx) {
        let Node::Element(el) = node.value() else {
            return;
        };
        let src = el.attr("src").unwrap_or("").trim();
        let reference = el
            .attr("data-nimbra-img")
            .map(str::to_string)
            .or_else(|| {
                src.strip_prefix("nimbra-img:")
                    .or_else(|| src.strip_prefix("NIMBRA-IMG:"))
                    .map(str::to_string)
            })
            .and_then(|id| image_id(&id).map(str::to_string))
            .filter(|id| (self.options.known_image)(id));
        let data = data_image(src);
        if reference.is_none() && data.is_none() {
            // Too large to keep; one from the web no editor keeps.
            self.lossy |= src
                .get(..11)
                .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:image/"));
            return;
        }
        // A picture is a line of its own: in a line of text, a list or a quote it is not kept
        // as it was.
        let mut beside_text = self.after_picture;
        if let Some(open) = &mut self.open
            && !open.block.text.is_empty()
        {
            let len = open.block.text.len();
            if open.block.text.ends_with('\n') {
                open.block.delete(len - 1..len);
            } else {
                beside_text = true;
            }
        }
        self.lossy |= beside_text
            || ctx.pre
            || ctx.quote > 0
            || ctx.indent > 0
            || !ctx.lists.is_empty()
            || ctx.kind != Kind::Paragraph
            || ["width", "height"].iter().any(|side| {
                el.attr(side).map(str::trim).is_some_and(|v| {
                    v.parse::<u32>().is_err()
                        && !(v.is_empty() || (*side == "width" && v == "100%"))
                })
            });
        self.flush();
        let number = |name: &str| el.attr(name).and_then(|v| v.trim().parse::<u32>().ok());
        let full = el.attr("width").is_some_and(|v| v.trim() == "100%");
        self.blocks.push(Block {
            kind: Kind::Image(Image {
                id: reference,
                src: data,
                alt: el.attr("alt").unwrap_or("").to_string(),
                width: number("width"),
                height: number("height"),
                full,
                link: ctx.marks.link.clone(),
                ..Image::default()
            }),
            align: ctx.align,
            sig: ctx.sig,
            beside: ctx.beside,
            ..Block::default()
        });
        self.after_picture = true;
    }

    fn children(&mut self, node: NodeRef<Node>, ctx: &Ctx) {
        for child in node.children() {
            self.node(child, ctx);
        }
    }

    fn node(&mut self, node: NodeRef<Node>, ctx: &Ctx) {
        let element = match node.value() {
            Node::Text(text) => {
                self.text(text, ctx);
                return;
            }
            Node::Element(element) => element,
            _ => return,
        };
        let name = element.name();
        if name == "img" {
            if self.options.allow_images {
                self.picture(node, ctx);
            }
            return;
        }
        if DROP.contains(&name) {
            return;
        }
        let mut ctx = ctx.clone();
        // Inline formatting, from the tag and from its style.
        match name {
            "b" | "strong" => ctx.marks.bold = true,
            "i" | "em" => ctx.marks.italic = true,
            "u" => ctx.marks.underline = true,
            "s" | "strike" | "del" => ctx.marks.strike = true,
            "code" => ctx.marks.code = true,
            // A link to anywhere else keeps its text but stops being a link.
            "a" => {
                if let Some(href) = element.attr("href").and_then(safe_href) {
                    ctx.marks.link = Some(href);
                    // A link has its own colour, not the text's around it: only one set on
                    // it or in it is kept.
                    ctx.marks.color = None;
                }
            }
            "font" => {
                if let Some(face) = element.attr("face")
                    && face
                        .chars()
                        .all(|c| c.is_alphanumeric() || " ,'\"-_".contains(c))
                {
                    ctx.inline_family = family_of(face).or(ctx.inline_family);
                }
                if let Some(size) = element.attr("size").and_then(font_attr_size) {
                    ctx.inline_size = Some(size);
                }
                if let Some(color) = element.attr("color").and_then(|c| {
                    parse_color(c)
                        .or_else(|| parse_color(&format!("#{}", c.trim_start_matches('#'))))
                }) {
                    ctx.marks.color = Some(color);
                }
            }
            _ => {}
        }
        let block_level = matches!(
            name,
            "p" | "div"
                | "h1"
                | "h2"
                | "h3"
                | "li"
                | "ul"
                | "ol"
                | "blockquote"
                | "pre"
                | "table"
                | "tbody"
                | "thead"
                | "tfoot"
                | "tr"
                | "td"
                | "th"
                | "hr"
        );
        let style = element.attr("style").unwrap_or("");
        let table = matches!(
            name,
            "table" | "tbody" | "thead" | "tfoot" | "tr" | "td" | "th" | "caption"
        );
        self.lossy |= if table {
            // Taken apart, but for a picture beside the text.
            !(name == "table" && self.options.signature_pictures && beside_cells(node).is_some())
        } else {
            style_lost(name, style, block_level)
                || (name == "p" && !no_space_around(style))
                || (name == "font" && !font_fits(element))
                // A signature's picture that is not here yet shows as its description.
                || element.classes().any(|c| c == "nimbra-image")
        };
        for (property, value) in declarations(style) {
            match property.as_str() {
                "color" => ctx.marks.color = parse_color(&value).or(ctx.marks.color),
                // A paragraph's or a cell's background (a pasted page) is no highlight
                // of its text.
                "background-color" if !block_level => {
                    ctx.marks.highlight = parse_color(&value).filter(|c| c[3] > 0);
                }
                "font-weight" => {
                    let bold = value == "bold"
                        || value == "bolder"
                        || value.parse::<u32>().is_ok_and(|w| w >= 600);
                    ctx.marks.bold = bold
                        || (ctx.marks.bold && value != "normal" && value.parse::<u32>().is_err());
                }
                "font-style" => ctx.marks.italic = value == "italic" || value == "oblique",
                "text-decoration" | "text-decoration-line" => {
                    if value.trim() == "none" {
                        ctx.marks.underline = false;
                        ctx.marks.strike = false;
                    } else {
                        ctx.marks.underline |= value.contains("underline");
                        ctx.marks.strike |= value.contains("line-through");
                    }
                }
                "font-family" => {
                    if block_level {
                        ctx.family = family_of(&value).or(ctx.family);
                    } else {
                        ctx.inline_family = family_of(&value).or(ctx.inline_family);
                    }
                }
                "font-size" => {
                    // Back to the message's own size inside larger text: read as that text.
                    self.lossy |= size_of(&value).is_none()
                        && value != "inherit"
                        && ctx.size.or(ctx.inline_size).is_some();
                    if block_level {
                        ctx.size = size_of(&value).or(ctx.size);
                    } else {
                        ctx.inline_size = size_of(&value).or(ctx.inline_size);
                    }
                }
                "text-align" if block_level => {
                    ctx.align = match value.as_str() {
                        "center" => Align::Center,
                        "right" | "end" => Align::End,
                        "justify" => Align::Justify,
                        _ => Align::Start,
                    };
                }
                "white-space" => {
                    ctx.spaces = matches!(value.as_str(), "pre" | "pre-wrap" | "break-spaces");
                }
                "margin-left" if block_level && name != "blockquote" => {
                    ctx.indent = indent_of(&value);
                }
                _ => {}
            }
        }

        match name {
            // It ends the picture's line, which is over.
            "br" if self.after_picture => self.after_picture = false,
            "br" => {
                let last = node
                    .next_siblings()
                    .all(|s| matches!(s.value(), Node::Text(t) if t.trim().is_empty()));
                let block_end = node.parent().is_some_and(|p| {
                    matches!(p.value(), Node::Element(e) if matches!(
                        e.name(), "html" | "div" | "p" | "li" | "h1" | "h2" | "h3" | "blockquote" | "td" | "th"
                    ))
                });
                if last && block_end {
                    // The placeholder that holds an empty line open.
                    self.start(&ctx);
                } else {
                    let open = self.start(&ctx);
                    let at = open.block.text.len();
                    open.block.insert(at, "\n", &Marks::default());
                }
            }
            "hr" => self.flush(),
            "ul" | "ol" => {
                self.flush();
                ctx.lists.push(name == "ol");
                self.items.push(None);
                self.children(node, &ctx);
                self.flush();
                self.items.pop();
            }
            "li" => {
                self.flush();
                self.items.push(Some(None));
                self.children(node, &ctx);
                self.flush();
                self.items.pop();
            }
            "blockquote" => {
                self.flush();
                match element.attr("style").and_then(indent_quote) {
                    Some(steps) => ctx.indent = ctx.indent.saturating_add(steps).min(8),
                    None => ctx.quote = (ctx.quote + 1).min(8),
                }
                self.children(node, &ctx);
                self.flush();
            }
            "pre" => {
                self.flush();
                ctx.pre = true;
                self.children(node, &ctx);
                self.flush();
            }
            "h1" | "h2" | "h3" => {
                self.flush();
                ctx.kind = Kind::Heading(name.as_bytes()[1] - b'0');
                self.children(node, &ctx);
                self.flush();
            }
            "table" if self.options.signature_pictures && beside_cells(node).is_some() => {
                let (picture, text) = beside_cells(node).unwrap();
                self.lossy |= !beside_plain(node, picture, text);
                self.flush();
                let before = self.blocks.len();
                let mut side = ctx.clone();
                side.beside = true;
                self.children(picture, &side);
                self.flush();
                if self.blocks[before..]
                    .iter()
                    .any(|b| matches!(b.kind, Kind::Image(_)))
                {
                    self.children(text, &side);
                    self.flush();
                } else {
                    // No picture in its cell: the cells are plain blocks.
                    self.lossy = true;
                    for block in &mut self.blocks[before..] {
                        block.beside = false;
                    }
                    self.children(text, &ctx);
                    self.flush();
                }
            }
            _ if block_level => {
                self.flush();
                if element.classes().any(|c| c == "sig") && name == "div" {
                    ctx.sig = true;
                }
                self.children(node, &ctx);
                self.flush();
            }
            _ => self.children(node, &ctx),
        }
    }
}

/// The picture's cell and the text's, when `table` is one row of two cells.
fn beside_cells(table: NodeRef<Node>) -> Option<(NodeRef<Node>, NodeRef<Node>)> {
    let is = |node: &NodeRef<Node>, names: &[&str]| matches!(node.value(), Node::Element(e) if names.contains(&e.name()));
    let mut rows = Vec::new();
    for child in table.children() {
        if is(&child, &["tbody", "thead", "tfoot"]) {
            rows.extend(child.children().filter(|c| is(c, &["tr"])));
        } else if is(&child, &["tr"]) {
            rows.push(child);
        }
    }
    let [row] = rows.as_slice() else {
        return None;
    };
    let cells: Vec<_> = row.children().filter(|c| is(c, &["td", "th"])).collect();
    match cells.as_slice() {
        [picture, text] => Some((*picture, *text)),
        _ => None,
    }
}

/// Whether a picture beside the text is laid out as `emit` lays it out, with no look of
/// its own: no width, colour, line or other space on the table or its cells.
fn beside_plain(table: NodeRef<Node>, picture: NodeRef<Node>, text: NodeRef<Node>) -> bool {
    let plain = |node: NodeRef<Node>, own: &str| {
        let Node::Element(element) = node.value() else {
            return true;
        };
        ["width", "height", "bgcolor", "align"]
            .iter()
            .all(|name| element.attr(name).is_none())
            && ["border", "cellpadding", "cellspacing"]
                .iter()
                .all(|name| element.attr(name).is_none_or(no_length))
            && declarations(element.attr("style").unwrap_or(""))
                .iter()
                .all(|(property, value)| {
                    property == "vertical-align" || (property == own && value == "16px")
                })
    };
    plain(table, "") && plain(picture, "padding-right") && plain(text, "")
}

/// Whether the blocks hold what a `<font>` says.
fn font_fits(font: &scraper::node::Element) -> bool {
    font.attr("face").is_none_or(family_fits)
        && font
            .attr("size")
            .is_none_or(|size| matches!(size.trim(), "1" | "2" | "3" | "4" | "6"))
}

/// Whether the blocks hold all the page's editor would keep of `html` (a message, or with
/// `signature` a signature as it is shown): no table, picture in a line of text, or look
/// the toolbar has no word for. What this editor writes always fits.
pub fn fits(html: &str, signature: bool) -> bool {
    let options = Options {
        allow_images: true,
        signature_pictures: signature,
        known_image: &|_| true,
    };
    !read_blocks(html, &options).1
}

/// The blocks of `html`, as the editor keeps them. An empty result is one empty paragraph.
pub fn parse(html: &str, options: &Options) -> Vec<Block> {
    read_blocks(html, options).0
}

/// The blocks of `html`, and whether something of it did not fit them.
fn read_blocks(html: &str, options: &Options) -> (Vec<Block>, bool) {
    let document = Html::parse_fragment(html);
    let mut reader = Reader {
        options,
        blocks: Vec::new(),
        open: None,
        items: Vec::new(),
        after_picture: false,
        lossy: false,
    };
    reader.children(*document.root_element(), &Ctx::default());
    reader.flush();
    let mut blocks = reader.blocks;
    if blocks.is_empty() {
        blocks.push(Block::default());
    }
    (blocks, reader.lossy)
}

// --- Out ---------------------------------------------------------------------------

/// Gmail's quote bar, which a mail client draws only when told.
const QUOTE_STYLE: &str = "margin:0 0 0 .8ex;border-left:1px solid #ccc;padding-left:1ex";

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\u{a0}' => out.push_str("&nbsp;"),
            c => out.push(c),
        }
    }
}

fn css_color(color: Rgba) -> String {
    if color[3] == 255 {
        format!("rgb({}, {}, {})", color[0], color[1], color[2])
    } else {
        format!(
            "rgba({}, {}, {}, {:.3})",
            color[0],
            color[1],
            color[2],
            f32::from(color[3]) / 255.
        )
    }
}

pub fn css_family(family: Family) -> &'static str {
    match family {
        Family::Sans => "Arial, Helvetica, sans-serif",
        Family::Serif => "'Times New Roman', Times, serif",
        Family::Fixed => "'Courier New', Courier, monospace",
        Family::Wide => "'Arial Black', Arial, sans-serif",
        Family::Narrow => "'Arial Narrow', Arial, sans-serif",
    }
}

pub fn css_size(size: Size) -> &'static str {
    match size {
        Size::Small => "x-small",
        Size::Large => "large",
        Size::Huge => "xx-large",
    }
}

fn block_style(block: &Block) -> String {
    let mut style = String::new();
    let mut add = |declaration: String| {
        if !style.is_empty() {
            style.push_str("; ");
        }
        style.push_str(&declaration);
    };
    match block.align {
        Align::Start => {}
        Align::Center => add("text-align: center".into()),
        Align::End => add("text-align: right".into()),
        Align::Justify => add("text-align: justify".into()),
    }
    if let Some(family) = block.family {
        add(format!("font-family: {}", css_family(family)));
    }
    if let Some(size) = block.size {
        add(format!("font-size: {}", css_size(size)));
    }
    if block.indent > 0 && matches!(block.kind, Kind::Paragraph | Kind::Heading(_) | Kind::Pre) {
        add(format!("margin-left: {}px", u32::from(block.indent) * 40));
    }
    style
}

fn open_tag(tag: &str, style: &str, out: &mut String) {
    out.push('<');
    out.push_str(tag);
    if !style.is_empty() {
        out.push_str(" style=\"");
        escape(style, out);
        out.push('"');
    }
    out.push('>');
}

/// Where `text` has spaces a mail reader would collapse or drop (a second one in a row, one
/// at the start or end of a line), by byte offset: they are written `&nbsp;`, as the page
/// writes them, so the message keeps them.
fn hard_spaces(text: &str) -> Vec<usize> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut hard = Vec::new();
    // A line's start drops a space as one before it would.
    let mut after_space = true;
    for (i, &(at, c)) in chars.iter().enumerate() {
        match c {
            ' ' => {
                let at_end = matches!(chars.get(i + 1), None | Some((_, '\n')));
                if after_space || at_end {
                    hard.push(at);
                    after_space = false;
                } else {
                    after_space = true;
                }
            }
            '\n' => after_space = true,
            _ => after_space = false,
        }
    }
    hard
}

/// `text` (from byte `start` of its block) escaped, the spaces in `hard` as `&nbsp;` and,
/// with `tabs`, the tabs in a span that keeps them.
fn escape_spaces(text: &str, start: usize, hard: &[usize], tabs: bool, out: &mut String) {
    let mut in_tabs = false;
    for (i, c) in text.char_indices() {
        if tabs && in_tabs != (c == '\t') {
            in_tabs = !in_tabs;
            out.push_str(if in_tabs {
                "<span style=\"white-space:pre\">"
            } else {
                "</span>"
            });
        }
        if c == ' ' && hard.binary_search(&(start + i)).is_ok() {
            out.push_str("&nbsp;");
        } else {
            escape(c.encode_utf8(&mut [0; 4]), out);
        }
    }
    if in_tabs {
        out.push_str("</span>");
    }
}

fn inline(block: &Block, out: &mut String) {
    let mut at = 0;
    // A <pre> keeps its spaces itself.
    let pre = matches!(block.kind, Kind::Pre);
    let hard = if pre {
        Vec::new()
    } else {
        hard_spaces(&block.text)
    };
    let piece = |start: usize, text: &str, marks: &Marks, out: &mut String| {
        if text.is_empty() {
            return;
        }
        let mut closing: Vec<&str> = Vec::new();
        if let Some(link) = &marks.link {
            out.push_str("<a href=\"");
            escape(link, out);
            out.push_str("\">");
            closing.push("a");
        }
        let mut style = String::new();
        if let Some(color) = marks.color {
            style.push_str(&format!("color: {}", css_color(color)));
        }
        if let Some(color) = marks.highlight {
            if !style.is_empty() {
                style.push_str("; ");
            }
            style.push_str(&format!("background-color: {}", css_color(color)));
        }
        if !style.is_empty() {
            open_tag("span", &style, out);
            closing.push("span");
        }
        for (on, tag) in [
            (marks.bold, "b"),
            (marks.italic, "i"),
            (marks.underline, "u"),
            (marks.strike, "s"),
            (marks.code, "code"),
        ] {
            if on {
                out.push('<');
                out.push_str(tag);
                out.push('>');
                closing.push(tag);
            }
        }
        let mut from = start;
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                out.push_str("<br>");
            }
            escape_spaces(line, from, &hard, !pre, out);
            from += line.len() + 1;
        }
        for tag in closing.into_iter().rev() {
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
    };
    for run in &block.runs {
        piece(at, &block.text[at..run.range.start], &Marks::default(), out);
        piece(
            run.range.start,
            &block.text[run.range.clone()],
            &run.marks,
            out,
        );
        at = run.range.end;
    }
    piece(at, &block.text[at..], &Marks::default(), out);
    // A final bare br is the editor placeholder. Keep it separate from
    // an intentional soft break (pre and inline wrappers keep their br).
    if block.text.ends_with('\n')
        && !matches!(block.kind, Kind::Pre)
        && block
            .runs
            .last()
            .is_none_or(|r| r.range.end < block.text.len())
    {
        out.push_str("<br>");
    }
}

/// The HTML for `blocks` as a message sends it. With `refs`, pictures the app holds are
/// written as `nimbra-img:<id>`, as the page does for the text it sends back.
/// Which blocks are laid out beside a picture: a run of them that has no picture (it was
/// deleted) is no table, its text goes on as it is.
fn effective_beside(blocks: &[Block]) -> Vec<bool> {
    let mut out = vec![false; blocks.len()];
    let mut start = 0;
    while start < blocks.len() {
        if !blocks[start].beside {
            start += 1;
            continue;
        }
        let end = blocks[start..]
            .iter()
            .position(|b| !b.beside)
            .map_or(blocks.len(), |n| start + n);
        if blocks[start..end]
            .iter()
            .any(|b| matches!(b.kind, Kind::Image(_)))
        {
            out[start..end].fill(true);
        }
        start = end;
    }
    out
}

pub fn emit(blocks: &[Block], refs: bool) -> String {
    let mut out = String::new();
    // Open lists (whether numbered), each with its item open; quotes open.
    let mut lists: Vec<bool> = Vec::new();
    let mut quotes = 0u8;
    let close_lists = |lists: &mut Vec<bool>, to: usize, out: &mut String| {
        while lists.len() > to {
            let ordered = lists.pop().unwrap_or(false);
            out.push_str(if ordered { "</li></ol>" } else { "</li></ul>" });
        }
    };
    // A picture beside text: false while in the picture's cell, true in the text's.
    let mut side: Option<bool> = None;
    let beside = effective_beside(blocks);
    for (index, block) in blocks.iter().enumerate() {
        let here = beside[index];
        let switch = (here && side.is_none())
            || (here && block.is_text() && side == Some(false))
            || (!here && side.is_some());
        if switch {
            close_lists(&mut lists, 0, &mut out);
            close_quotes(&mut quotes, 0, &mut out);
            match (here, side) {
                (true, None) => {
                    out.push_str(
                        "<table border=\"0\" cellpadding=\"0\" cellspacing=\"0\"><tbody><tr>\
                         <td valign=\"middle\" style=\"padding-right: 16px\">",
                    );
                    side = Some(false);
                    if block.is_text() {
                        // No picture first: its cell stays empty.
                        out.push_str("</td><td valign=\"middle\">");
                        side = Some(true);
                    }
                }
                (true, Some(false)) => {
                    out.push_str("</td><td valign=\"middle\">");
                    side = Some(true);
                }
                _ => {
                    out.push_str("</td></tr></tbody></table>");
                    side = None;
                }
            }
        }
        match &block.kind {
            Kind::Item { ordered, depth } => {
                close_quotes(&mut quotes, 0, &mut out);
                let target = usize::from(*depth) + 1;
                close_lists(&mut lists, target, &mut out);
                if lists.len() == target {
                    if lists[target - 1] == *ordered {
                        out.push_str("</li>");
                    } else {
                        close_lists(&mut lists, target - 1, &mut out);
                    }
                }
                while lists.len() < target {
                    out.push_str(if *ordered { "<ol>" } else { "<ul>" });
                    lists.push(*ordered);
                    if lists.len() < target {
                        out.push_str("<li>");
                    }
                }
                open_tag("li", &block_style(block), &mut out);
                inline(block, &mut out);
            }
            kind => {
                close_lists(&mut lists, 0, &mut out);
                let quote = if let Kind::Quote(depth) = kind {
                    *depth
                } else {
                    0
                };
                close_quotes(&mut quotes, quote, &mut out);
                while quotes < quote {
                    open_tag("blockquote", QUOTE_STYLE, &mut out);
                    quotes += 1;
                }
                match kind {
                    Kind::Image(image) => {
                        let style = block_style(block);
                        open_tag("div", &style, &mut out);
                        if let Some(link) = &image.link {
                            out.push_str("<a href=\"");
                            escape(link, &mut out);
                            out.push_str("\">");
                        }
                        out.push_str("<img src=\"");
                        match (&image.id, &image.src) {
                            (Some(id), _) if refs => {
                                out.push_str("nimbra-img:");
                                escape(id, &mut out);
                            }
                            (_, Some(src)) => escape(src, &mut out),
                            (Some(id), None) => {
                                out.push_str("nimbra-img:");
                                escape(id, &mut out);
                            }
                            _ => {}
                        }
                        out.push('"');
                        if let Some(id) = &image.id {
                            out.push_str(" data-nimbra-img=\"");
                            escape(id, &mut out);
                            out.push('"');
                        }
                        if !image.alt.is_empty() {
                            out.push_str(" alt=\"");
                            escape(&image.alt, &mut out);
                            out.push('"');
                        }
                        if image.full {
                            out.push_str(" width=\"100%\"");
                        } else {
                            for (name, value) in [("width", image.width), ("height", image.height)]
                            {
                                if let Some(value) = value {
                                    out.push_str(&format!(" {name}=\"{value}\""));
                                }
                            }
                        }
                        out.push('>');
                        if image.link.is_some() {
                            out.push_str("</a>");
                        }
                        out.push_str("</div>");
                    }
                    Kind::Pre => {
                        open_tag("pre", &block_style(block), &mut out);
                        inline(block, &mut out);
                        out.push_str("</pre>");
                    }
                    Kind::Heading(level) => {
                        let tag = format!("h{}", (*level).clamp(1, 3));
                        open_tag(&tag, &block_style(block), &mut out);
                        inline(block, &mut out);
                        out.push_str(&format!("</{tag}>"));
                    }
                    _ => {
                        open_tag("div", &block_style(block), &mut out);
                        if block.text.is_empty() {
                            out.push_str("<br>");
                        } else {
                            inline(block, &mut out);
                        }
                        out.push_str("</div>");
                    }
                }
            }
        }
    }
    close_lists(&mut lists, 0, &mut out);
    close_quotes(&mut quotes, 0, &mut out);
    if side.is_some() {
        out.push_str("</td></tr></tbody></table>");
    }
    out
}

fn close_quotes(open: &mut u8, to: u8, out: &mut String) {
    while *open > to {
        out.push_str("</blockquote>");
        *open -= 1;
    }
}

/// The plain text of `blocks`, one line per block, as the page's `innerText` gives it.
pub fn plain_text(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(html: &str) -> Vec<Block> {
        parse(html, &Options::default())
    }

    fn texts(blocks: &[Block]) -> Vec<&str> {
        blocks.iter().map(|b| b.text.as_str()).collect()
    }

    fn round(html: &str) -> String {
        emit(&read(html), true)
    }

    #[test]
    fn paragraphs_and_lines() {
        let blocks = read("<div>one</div><div><br></div><div>three<br>four</div><p>five</p>");
        assert_eq!(texts(&blocks), ["one", "", "three\nfour", "five"]);
        // Loose text is a block too, and a trailing <br> is no line.
        assert_eq!(texts(&read("hello <b>world</b><br>")), ["hello world"]);
        assert_eq!(texts(&read("")), [""]);
    }

    #[test]
    fn whitespace_collapses_as_in_a_page() {
        assert_eq!(texts(&read("<div>  a \n  b\t c  </div>")), ["a b c"]);
        assert_eq!(texts(&read("<pre>a\n  b</pre>")), ["a\n  b"]);
    }

    #[test]
    fn nothing_that_runs_or_loads_stays() {
        let html = "<div onclick=\"x()\">a<script>alert(1)</script><style>p{}</style>\
            <iframe src=\"https://x\">in</iframe><form>f<input></form>b</div>\
            <object>o</object><img src=\"https://x/y.png\">";
        assert_eq!(texts(&read(html)), ["ab"]);
        assert_eq!(round(html), "<div>ab</div>");
    }

    #[test]
    fn links_keep_only_safe_targets() {
        let blocks = read(
            "<a href=\"https://a.example/x?y=1&amp;z=2\">web</a> \
             <a href=\"javascript:alert(1)\">js</a> <a href=\"mailto:a@b.c\">mail</a> \
             <a href=\" HTTP://UP.example \">up</a> <a href=\"data:text/html,x\">data</a>",
        );
        let links: Vec<_> = blocks[0]
            .runs
            .iter()
            .map(|r| {
                (
                    &blocks[0].text[r.range.clone()],
                    r.marks.link.clone().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            links,
            [
                ("web", "https://a.example/x?y=1&z=2".to_string()),
                ("mail", "mailto:a@b.c".to_string()),
                ("up", "HTTP://UP.example".to_string()),
            ]
        );
        assert_eq!(blocks[0].text, "web js mail up data");
        assert_eq!(
            round("<a href=\"https://a.example/?a=1&amp;b=2\">x</a>"),
            "<div><a href=\"https://a.example/?a=1&amp;b=2\">x</a></div>"
        );
    }

    #[test]
    fn inline_marks_come_from_tags_and_styles() {
        let blocks = read(
            "<div><b>b</b><i>i</i><u>u</u><s>s</s><code>c</code>\
             <span style=\"color: #ff0000; background-color: rgb(1, 2, 3)\">r</span>\
             <span style=\"font-weight: 700; font-style: italic; text-decoration: underline line-through\">m</span>\
             <font color=\"#00f\">f</font></div>",
        );
        let marks: Vec<&Marks> = blocks[0].runs.iter().map(|r| &r.marks).collect();
        assert!(marks[0].bold && marks[1].italic && marks[2].underline && marks[3].strike);
        assert!(marks[4].code);
        assert_eq!(marks[5].color, Some([255, 0, 0, 255]));
        assert_eq!(marks[5].highlight, Some([1, 2, 3, 255]));
        assert!(marks[6].bold && marks[6].italic && marks[6].underline && marks[6].strike);
        assert_eq!(marks[7].color, Some([0, 0, 255, 255]));
        assert_eq!(
            round("<b>a</b><b>b</b><i>c</i>"),
            "<div><b>ab</b><i>c</i></div>"
        );
    }

    #[test]
    fn styles_that_could_load_are_dropped() {
        let blocks = read(
            "<div style=\"background-color: url(https://x/y); color: red\">a</div>\
             <span style=\"color: expression(alert(1))\">b</span>\
             <span style=\"color:\\72 ed\">c</span>",
        );
        assert_eq!(blocks[0].runs[0].marks.highlight, None);
        assert!(
            blocks
                .iter()
                .all(|b| b.runs.iter().all(|r| r.marks.highlight.is_none()))
        );
        assert_eq!(blocks[0].runs[0].marks.color, Some([255, 0, 0, 255]));
        let rest: Vec<_> = blocks[1..].iter().flat_map(|b| &b.runs).collect();
        assert!(rest.is_empty());
    }

    #[test]
    fn lists_nest_and_come_back_out() {
        let html = "<ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d</li></ul>\
                    <ol><li>one</li></ol>";
        let blocks = read(html);
        assert_eq!(texts(&blocks), ["a", "b", "c", "d", "one"]);
        let depths: Vec<_> = blocks
            .iter()
            .map(|b| match b.kind {
                Kind::Item { ordered, depth } => (ordered, depth),
                _ => panic!("not an item"),
            })
            .collect();
        assert_eq!(
            depths,
            [(false, 0), (false, 1), (false, 1), (false, 0), (true, 0)]
        );
        assert_eq!(
            emit(&blocks, true),
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d</li></ul><ol><li>one</li></ol>"
        );
    }

    #[test]
    fn quotes_get_the_bar_they_are_sent_with() {
        let html = "<div>text</div><blockquote>quoted<blockquote><div>deeper</div></blockquote></blockquote>";
        let blocks = read(html);
        assert_eq!(texts(&blocks), ["text", "quoted", "deeper"]);
        assert_eq!(blocks[1].kind, Kind::Quote(1));
        assert_eq!(blocks[2].kind, Kind::Quote(2));
        let q =
            "<blockquote style=\"margin:0 0 0 .8ex;border-left:1px solid #ccc;padding-left:1ex\">";
        assert_eq!(
            emit(&blocks, true),
            format!(
                "<div>text</div>{q}<div>quoted</div>{q}<div>deeper</div></blockquote></blockquote>"
            )
        );
    }

    #[test]
    fn headings_alignment_font_and_size_belong_to_the_paragraph() {
        let blocks = read(
            "<h2>Title</h2>\
             <div style=\"text-align: center; font-size: large\">mid</div>\
             <div>a <span style=\"font-size: xx-large\">big words here</span> b</div>\
             <div><font face=\"Courier New\" size=\"1\">tiny code</font></div>\
             <div>normal <span style=\"font-size: x-small\">s</span></div>",
        );
        assert_eq!(blocks[0].kind, Kind::Heading(2));
        assert_eq!(blocks[1].align, Align::Center);
        assert_eq!(blocks[1].size, Some(Size::Large));
        // The most common size in a paragraph wins.
        assert_eq!(blocks[2].size, Some(Size::Huge));
        assert_eq!(blocks[3].size, Some(Size::Small));
        assert_eq!(blocks[3].family, Some(Family::Fixed));
        assert_eq!(blocks[4].size, None);
        assert_eq!(
            emit(&blocks[1..2], true),
            "<div style=\"text-align: center; font-size: large\">mid</div>"
        );
        assert_eq!(emit(&blocks[..1], true), "<h2>Title</h2>");
    }

    #[test]
    fn fonts_and_sizes_fold_to_the_toolbar() {
        assert_eq!(family_of("Helvetica Neue, sans-serif"), Some(Family::Sans));
        assert_eq!(family_of("Georgia, serif"), Some(Family::Serif));
        assert_eq!(family_of("'SF Mono', monospace"), Some(Family::Fixed));
        assert_eq!(family_of("Geist, system-ui"), None);
        assert_eq!(family_of("Comic Whatever"), None);
        assert_eq!(size_of("11px"), Some(Size::Small));
        assert_eq!(size_of("16px"), None);
        assert_eq!(size_of("1.5em"), Some(Size::Huge));
        assert_eq!(size_of("14pt"), Some(Size::Large));
        assert_eq!(size_of("calc(1px)"), None);
    }

    #[test]
    fn indents_are_steps_of_forty_pixels() {
        let blocks = read("<div style=\"margin-left: 80px\">x</div>");
        assert_eq!(blocks[0].indent, 2);
        assert_eq!(
            emit(&blocks, true),
            "<div style=\"margin-left: 80px\">x</div>"
        );
    }

    #[test]
    fn pictures_need_a_known_id_or_a_data_address() {
        let known = |id: &str| id == "p1";
        let options = Options {
            allow_images: true,
            known_image: &known,
            ..Options::default()
        };
        let html = "<img src=\"nimbra-img:p1\" alt=\"me\" width=\"120\">\
                    <img src=\"nimbra-img:nope\">\
                    <img src=\"https://x/track.png\">\
                    <img src=\"data:image/png;base64,iVBOR=\">\
                    <img src=\"data:image/svg+xml;base64,AAAA\">";
        let blocks = parse(html, &options);
        assert_eq!(blocks.len(), 2);
        let Kind::Image(first) = &blocks[0].kind else {
            panic!("not a picture");
        };
        assert_eq!(first.id.as_deref(), Some("p1"));
        assert_eq!((first.alt.as_str(), first.width), ("me", Some(120)));
        assert!(matches!(&blocks[1].kind, Kind::Image(i) if i.src.is_some() && i.id.is_none()));
        assert_eq!(
            emit(&blocks[..1], true),
            "<div><img src=\"nimbra-img:p1\" data-nimbra-img=\"p1\" alt=\"me\" width=\"120\"></div>"
        );
        // Without permission no picture comes in.
        assert_eq!(parse(html, &Options::default()).len(), 1);
    }

    #[test]
    fn a_full_width_picture_keeps_its_hundred_percent() {
        let known = |_: &str| true;
        let options = Options {
            allow_images: true,
            signature_pictures: false,
            known_image: &known,
        };
        let blocks = parse(
            "<div><img src=\"nimbra-img:p1\" width=\"100%\" height=\"50\"></div>",
            &options,
        );
        match &blocks[0].kind {
            Kind::Image(image) => assert!(image.full && image.width.is_none()),
            other => panic!("{other:?}"),
        }
        let html = emit(&blocks, false);
        assert!(html.contains("width=\"100%\""), "{html}");
        assert!(!html.contains("height"), "{html}");
    }

    #[test]
    fn a_picture_beside_the_text_is_the_only_table_kept() {
        let known = |_: &str| true;
        let options = Options {
            allow_images: true,
            signature_pictures: true,
            known_image: &known,
        };
        let html = "<table><tr><td><img src=\"nimbra-img:logo\"></td>\
                    <td><div>Luan</div><div>Berlin</div></td></tr></table>";
        let blocks = parse(html, &options);
        assert_eq!(blocks.len(), 3);
        assert!(blocks.iter().all(|b| b.beside));
        assert!(matches!(blocks[0].kind, Kind::Image(_)));
        let out = emit(&blocks, true);
        assert!(out.starts_with("<table border=\"0\""));
        assert!(out.contains(
            "</td><td valign=\"middle\"><div>Luan</div><div>Berlin</div></td></tr></tbody></table>"
        ));
        // Any other table is taken apart and its contents kept.
        let other = parse(
            "<table><tr><td>a</td><td>b</td><td>c</td></tr></table>",
            &options,
        );
        assert_eq!(texts(&other), ["a", "b", "c"]);
        assert!(other.iter().all(|b| !b.beside));
        // Without signature pictures a beside layout is taken apart too.
        let plain = parse(
            html,
            &Options {
                signature_pictures: false,
                ..options
            },
        );
        assert!(plain.iter().all(|b| !b.beside));
    }

    #[test]
    fn the_signature_region_is_marked() {
        let blocks = read("<div>hi</div><div class=\"sig\"><div>-- </div><div>Luan</div></div>");
        assert_eq!(texts(&blocks), ["hi", "--", "Luan"]);
        assert_eq!(
            blocks.iter().map(|b| b.sig).collect::<Vec<_>>(),
            [false, true, true]
        );
    }

    #[test]
    fn text_is_escaped_on_the_way_out() {
        let blocks = read("<div>a &lt;b&gt; &amp; \"c\"</div>");
        assert_eq!(blocks[0].text, "a <b> & \"c\"");
        assert_eq!(
            emit(&blocks, true),
            "<div>a &lt;b&gt; &amp; &quot;c&quot;</div>"
        );
        assert_eq!(emit(&[Block::default()], true), "<div><br></div>");
    }

    #[test]
    fn spaces_a_reader_would_collapse_are_written_hard() {
        let mut block = Block::paragraph(" two  spaces   three ");
        block.insert(block.text.len(), "\n end", &Marks::default());
        assert_eq!(
            emit(&[block], true),
            "<div>&nbsp;two &nbsp;spaces &nbsp; three&nbsp;<br>&nbsp;end</div>"
        );
        // They read back as they were typed.
        let blocks = read("<div>&nbsp;two &nbsp;spaces &nbsp; three&nbsp;</div>");
        let typed: String = blocks[0].text.replace('\u{a0}', " ");
        assert_eq!(typed, " two  spaces   three ");
        // A <pre> keeps its own.
        assert_eq!(round("<pre>a  b</pre>"), "<pre>a  b</pre>");
    }

    #[test]
    fn a_blockquote_that_only_moves_text_in_is_an_indent() {
        // WebKit's indent, as it writes it back, and Gmail's.
        let blocks = read(
            "<blockquote style=\"margin: 0px 0px 0px 40px; border-width: medium; \
             border-style: none; border-color: currentcolor; padding: 0px;\">in</blockquote>\
             <blockquote style=\"margin:0 0 0 40px;border:none;padding:0px\">gmail</blockquote>\
             <blockquote type=\"cite\">cited</blockquote>\
             <blockquote style=\"margin:0 0 0 .8ex;border-left:1px solid #ccc;padding-left:1ex\">bar</blockquote>\
             <blockquote style=\"margin-left: 30px; border-left: 2px solid blue\">own bar</blockquote>",
        );
        assert_eq!(texts(&blocks), ["in", "gmail", "cited", "bar", "own bar"]);
        assert_eq!(
            (blocks[0].kind.clone(), blocks[0].indent),
            (Kind::Paragraph, 1)
        );
        assert_eq!(
            (blocks[1].kind.clone(), blocks[1].indent),
            (Kind::Paragraph, 1)
        );
        for quoted in &blocks[2..] {
            assert_eq!(quoted.kind, Kind::Quote(1));
        }
    }

    #[test]
    fn a_link_keeps_its_own_colour() {
        let blocks = read(
            "<div style=\"color: rgb(34, 34, 34)\">see <a href=\"https://x.example/\">this</a> and \
             <a href=\"https://y.example/\"><span style=\"color: red\">that</span></a></div>",
        );
        let colour = |text: &str| {
            let block = &blocks[0];
            let at = block.text.find(text).unwrap();
            block.marks_at(at + 1).color
        };
        assert_eq!(colour("see"), Some([34, 34, 34, 255]));
        assert_eq!(colour("this"), None);
        assert_eq!(colour("that"), Some([255, 0, 0, 255]));
    }

    #[test]
    fn a_paste_keeps_picked_colours_and_drops_the_pages_greys() {
        let mut blocks = read(
            "<div><span style=\"color: rgb(31, 35, 40)\">text</span> \
             <span style=\"color: #000\">black</span> \
             <span style=\"color: rgb(31, 35, 40); background-color: rgba(129, 139, 152, 0.12)\"><code>code</code></span> \
             <span style=\"color: red\">red</span> \
             <span style=\"background-color: yellow\">marked</span> \
             <a href=\"https://x.example/\"><span style=\"color: rgb(9, 105, 218)\">link</span></a></div>",
        );
        pasted_look(&mut blocks);
        let block = &blocks[0];
        let marks = |word: &str| block.marks_at(block.text.find(word).unwrap() + 1);
        assert_eq!(marks("text").color, None);
        assert_eq!(marks("black").color, None);
        assert_eq!((marks("code").color, marks("code").highlight), (None, None));
        assert!(marks("code").code);
        assert_eq!(marks("red").color, Some([255, 0, 0, 255]));
        assert_eq!(marks("marked").highlight, Some([255, 255, 0, 255]));
        assert_eq!(marks("link").color, Some([9, 105, 218, 255]));
        assert!(marks("link").link.is_some());
    }

    #[test]
    fn white_text_on_a_coloured_highlight_keeps_its_colour_when_pasted() {
        let mut blocks = read(
            "<div><span style=\"background-color: red; color: white\">badge</span> \
             <span style=\"background-color: #eee; color: #333\">grey</span></div>",
        );
        pasted_look(&mut blocks);
        let block = &blocks[0];
        let marks = |word: &str| block.marks_at(block.text.find(word).unwrap() + 1);
        assert_eq!(
            (marks("badge").color, marks("badge").highlight),
            (Some([255, 255, 255, 255]), Some([255, 0, 0, 255]))
        );
        assert_eq!((marks("grey").color, marks("grey").highlight), (None, None));
    }

    #[test]
    fn a_paste_takes_the_messages_font_and_heading_sizes() {
        let mut blocks = read(
            "<h2 style=\"font-size: 1.5em; font-family: -apple-system, 'Segoe UI', sans-serif\">Title</h2>\
             <div style=\"font-family: Arial\">sans</div>\
             <div style=\"font-family: Georgia; font-size: 20px\">serif</div>",
        );
        pasted_look(&mut blocks);
        assert_eq!((blocks[0].family, blocks[0].size), (None, None));
        assert_eq!(blocks[1].family, None);
        assert_eq!(
            (blocks[2].family, blocks[2].size),
            (Some(Family::Serif), Some(Size::Large))
        );
    }

    #[test]
    fn gmails_small_text_is_the_messages_own_size() {
        assert_eq!(size_of("small"), None);
        assert_eq!(size_of("x-small"), Some(Size::Small));
        assert_eq!(
            read("<div style=\"font-size: small\">x</div>")[0].size,
            None
        );
        assert_eq!(read("<font size=\"2\">x</font>")[0].size, None);
        assert_eq!(read("<font size=\"1\">x</font>")[0].size, Some(Size::Small));
    }

    #[test]
    fn what_is_written_reads_back_the_same() {
        let html = "<div>Hello <b>big <i>wide</i></b> world</div><ul><li>one</li><li>two<ol><li>deep</li></ol></li></ul>\
                    <div style=\"text-align: right\"><a href=\"https://x.example/\">link</a></div>\
                    <h1>Head</h1><pre>a\n b</pre>";
        let once = round(html);
        assert_eq!(round(&once), once);
        assert_eq!(texts(&read(&once)), texts(&read(html)));
    }

    #[test]
    fn a_message_fits_only_when_nothing_of_it_is_lost() {
        let quote = "<blockquote style=\"margin: 0px 0px 0px 0.8ex; border-left: 1px solid \
                     rgb(204, 204, 204); padding-left: 1ex;\">said</blockquote>";
        for html in [
            "",
            "<div><br></div>",
            "<div>Hi <b>there</b>, <a href=\"https://a.example/\">look</a></div><div><br></div>",
            "<p style=\"margin:0\">flat</p>",
            "<ul><li>a<ol><li>b</li></ol></li><li><div>c</div><div>d</div></li></ul>",
            "<h2>Title</h2><pre>code\n  more</pre>",
            "<div style=\"text-align: center; font-size: large\">all of it</div>",
            "<div><span style=\"font-family: Arial, Helvetica, sans-serif\">all of it</span></div>",
            "<blockquote style=\"margin: 0 0 0 40px; border: none; padding: 0px;\">in</blockquote>",
            "<div>a<span style=\"white-space:pre\">\t</span>b</div>",
            "<div>text<br><img src=\"nimbra-img:one\" width=\"40\"></div>",
            "<div><a href=\"https://a.example/\"><img src=\"nimbra-img:one\"></a></div>",
            // No editor keeps these.
            "<div>a<script>x()</script><img src=\"https://a.example/x.png\"></div>",
            quote,
        ] {
            assert!(fits(html, false), "{html}");
        }
        for html in [
            "<table><tr><td>a</td><td>b</td></tr></table>",
            "<p>spaced</p><p>apart</p>",
            "<div style=\"border: 1px solid red\">boxed</div>",
            "<div style=\"padding: 10px\">boxed</div>",
            "<div style=\"background-color: #ffeeee\">boxed</div>",
            "<div style=\"line-height: 2\">airy</div>",
            "<div style=\"font-size: 11px\">exact</div>",
            "<div style=\"font-family: Georgia, serif\">exact</div>",
            "<div>some <span style=\"font-size: large\">larger</span></div>",
            "<div>a picture <img src=\"nimbra-img:one\"> in a line</div>",
            "<div><img src=\"nimbra-img:one\"> and text</div>",
            "<blockquote><ul><li>quoted list</li></ul></blockquote>",
            "<ul><li><h2>heading</h2></li></ul>",
            "<ul><li>a<ul><li>b</li></ul>after</li></ul>",
            "<blockquote style=\"margin-left: 30px; border-left: 2px solid blue\">own</blockquote>",
        ] {
            assert!(!fits(html, false), "{html}");
        }
        // A picture beside the text is a signature's; one not here yet is only its words.
        let beside = "<table border=\"0\" cellpadding=\"0\" cellspacing=\"0\"><tbody><tr>\
            <td valign=\"middle\" style=\"padding-right: 16px\">\
            <img src=\"data:image/png;base64,AAAA\"></td><td valign=\"middle\">Luan</td></tr></tbody></table>";
        assert!(fits(beside, true) && !fits(beside, false));
        let lined = beside.replace("padding-right: 16px", "border-right: 1px solid red");
        assert!(!fits(&lined, true));
        assert!(!fits("<table><tr><td>a</td><td>b</td></tr></table>", true));
        assert!(!fits(
            "<div><span class=\"nimbra-image\" data-src=\"https://a.example/x.png\">logo</span></div>",
            true
        ));
    }

    #[test]
    fn what_is_written_always_fits() {
        let mut blocks = read(
            "<div style=\"text-align:center;font-size:x-small\">a\u{a0} b</div>\
             <h1 style=\"margin-left:40px\">b</h1><ul><li>c<ol><li>d<br>e</li></ol></li></ul>\
             <blockquote>f<blockquote>g</blockquote></blockquote><pre>h\ti</pre>\
             <div><font face=\"Courier New\" color=\"red\">j</font></div>",
        );
        blocks.push(Block::paragraph("one\ttwo\t\tthree\n"));
        blocks.push(Block::new(Kind::Image(Image {
            id: Some("one".into()),
            link: Some("https://a.example/".into()),
            full: true,
            ..Image::default()
        })));
        blocks.push(Block::default());
        let html = emit(&blocks, true);
        assert!(fits(&html, false), "{html}");
    }

    #[test]
    fn tabs_come_back_as_they_were_written() {
        let blocks = [Block::paragraph("a\tb\t\tc d\t")];
        let html = emit(&blocks, true);
        assert_eq!(
            html,
            "<div>a<span style=\"white-space:pre\">\t</span>b<span style=\"white-space:pre\">\t\t\
             </span>c d<span style=\"white-space:pre\">\t</span></div>"
        );
        assert_eq!(texts(&read(&html)), ["a\tb\t\tc d\t"]);
        assert_eq!(round(&html), html);
        // The source's own layout between two blocks is still no line.
        assert_eq!(
            texts(&read(
                "<div style=\"white-space:pre-wrap\"><div>a  b</div>\n<div>c</div></div>"
            )),
            ["a  b", "c"]
        );
        // Code keeps its tabs itself.
        assert_eq!(round("<pre>a\tb</pre>"), "<pre>a\tb</pre>");
    }

    #[test]
    fn a_pictures_link_comes_back() {
        let options = Options {
            allow_images: true,
            known_image: &|_| true,
            ..Options::default()
        };
        let html = "<div><a href=\"https://a.example/?a=1&amp;b=2\">\
                    <img src=\"nimbra-img:one\" data-nimbra-img=\"one\"></a></div>";
        let blocks = parse(html, &options);
        assert!(matches!(&blocks[0].kind,
            Kind::Image(i) if i.link.as_deref() == Some("https://a.example/?a=1&b=2")));
        assert_eq!(emit(&blocks, true), html);
        let unsafe_link = "<a href=\"javascript:x()\"><img src=\"nimbra-img:one\"></a>";
        assert!(matches!(&parse(unsafe_link, &options)[0].kind,
            Kind::Image(i) if i.link.is_none()));
    }

    #[test]
    fn a_list_items_paragraphs_stay_one_item() {
        let blocks = read(
            "<ul><li><p>a</p><p><b>b</b></p><ul><li><p>c</p><p>d</p></li></ul></li><li>e</li></ul>",
        );
        assert_eq!(texts(&blocks), ["a\nb", "c\nd", "e"]);
        assert!(blocks[0].runs[0].marks.bold && blocks[0].runs[0].range == (2..3));
    }

    #[test]
    fn a_line_break_by_a_picture_makes_no_empty_line() {
        let options = Options {
            allow_images: true,
            known_image: &|_| true,
            ..Options::default()
        };
        let blocks = parse(
            "<div>a<br><img src=\"nimbra-img:one\"><br>b</div>",
            &options,
        );
        assert_eq!(texts(&blocks), ["a", "", "b"]);
        assert!(!blocks[1].is_text());
    }

    #[test]
    fn colours_are_read_in_every_spelling() {
        assert_eq!(parse_color("#f00"), Some([255, 0, 0, 255]));
        assert_eq!(parse_color("#00ff7f"), Some([0, 255, 127, 255]));
        assert_eq!(parse_color("rgb(1,2,3)"), Some([1, 2, 3, 255]));
        assert_eq!(parse_color("rgba(1, 2, 3, 0.5)"), Some([1, 2, 3, 128]));
        assert_eq!(parse_color("Navy"), Some([0, 0, 128, 255]));
        assert_eq!(parse_color("#12"), None);
        assert_eq!(parse_color("var(--x)"), None);
    }

    #[test]
    fn percentages_in_colours_are_scaled() {
        assert_eq!(parse_color("rgb(100%, 0%, 50%)"), Some([255, 0, 128, 255]));
        assert_eq!(parse_color("rgba(1, 2, 3, 50%)"), Some([1, 2, 3, 128]));
        assert_eq!(parse_color("rgba(1, 2, 3, 0.5)"), Some([1, 2, 3, 128]));
    }

    #[test]
    fn a_pasted_blocks_background_is_no_highlight() {
        let blocks = read("<div style=\"background-color:#fff\">white</div>");
        assert!(blocks[0].runs.iter().all(|r| r.marks.highlight.is_none()));
        let inline = read("<div><span style=\"background-color:#ff0\">mark</span></div>");
        assert!(inline[0].runs.iter().any(|r| r.marks.highlight.is_some()));
    }

    #[test]
    fn no_text_decoration_takes_the_underline_off() {
        let blocks = read("<u>a<span style=\"text-decoration:none\">b</span></u>");
        let at = |i: usize| blocks[0].marks_at(i);
        assert!(at(1).underline);
        assert!(!at(2).underline);
    }

    #[test]
    fn fonts_with_black_in_their_name_are_not_the_wide_one() {
        assert_eq!(
            family_of("'Source Sans Black', sans-serif"),
            Some(Family::Sans)
        );
        assert_eq!(family_of("'Arial Black'"), Some(Family::Wide));
    }

    #[test]
    fn a_data_picture_is_kept_unfolded_and_not_when_huge() {
        let folded = "data:image/png;base64,iVBOR\nw0KGgo=";
        assert_eq!(
            data_image(folded).as_deref(),
            Some("data:image/png;base64,iVBORw0KGgo=")
        );
        let huge = format!("data:image/png;base64,{}", "A".repeat(MAX_DATA_IMAGE + 4));
        assert_eq!(data_image(&huge), None);
        assert_eq!(data_image("data:image/svg+xml;base64,AAAA"), None);
        // Just under the limit, folded into lines of 76 as mail does: kept.
        let line = "A".repeat(76);
        let lines = (MAX_DATA_IMAGE - 1024) / 76;
        let folded = format!("data:image/png;base64,{}", vec![line; lines].join("\r\n"));
        assert!(folded.len() > MAX_DATA_IMAGE + 64);
        assert!(data_image(&folded).is_some());
    }

    #[test]
    fn trailing_breaks_survive_reload() {
        for html in [
            "<div>X<br><br></div>",
            "<ul><li>X<br><br><br></li></ul>",
            "<div><b>X<br></b></div>",
            "<pre>X<br></pre>",
        ] {
            let blocks = read(html);
            assert_eq!(plain_text(&read(&emit(&blocks, true))), plain_text(&blocks));
        }
    }

    #[test]
    fn link_edits_span_formatting_changes() {
        use super::super::model::{Doc, Editor, Pos, Selection};
        let mut ed = Editor::new(Doc {
            blocks: read(r#"<a href="https://old.example">one <b>two</b> three</a>"#),
        });
        let at = Pos {
            block: 0,
            offset: 5,
        };
        ed.select(Selection::caret(at));
        ed.set_link(Some("https://new.example"));
        assert!(!emit(&ed.doc.blocks, true).contains("old.example"));
        ed.select(Selection::caret(at));
        ed.set_link(None);
        assert_eq!(
            emit(&ed.doc.blocks, true),
            "<div>one <b>two</b> three</div>"
        );
    }

    #[test]
    fn two_line_breaks_at_the_end_of_a_block_make_an_empty_line() {
        let blocks = read("<div>one<br><br></div>");
        assert_eq!(texts(&blocks), ["one\n"]);
    }

    #[test]
    fn text_left_beside_a_deleted_picture_is_no_table() {
        let mut blocks = read("<div>a</div>");
        blocks[0].beside = true;
        assert_eq!(emit(&blocks, true), "<div>a</div>");
    }
}

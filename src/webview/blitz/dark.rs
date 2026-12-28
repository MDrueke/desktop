//! A light email given a dark page, in Rust: the rules of Nimbra's `dark_mail.js` (the web
//! views'), read from the styles Blitz computed and written as inline `!important` styles
//! before the email's first paint, so it never shows light.
//!
//! Colours keep their hue and have their lightness flipped (in OKLab). A light backdrop
//! goes dark, and text changes only where its backdrop did. Form fields and whatever sits
//! on a background image stay as sent, and so does a light box (a button, a card) on a dark
//! background the mail painted itself: it was designed for the dark. Unless its text is
//! light as well: then the mail's dark styles missed the box, and it takes the dark around
//! it. A box in a strong colour was not missed: white on a bright button is how it was designed.
//!
//! One rule more than the script's: a picture with see-through parts on a backdrop this
//! turned dark (a dark logo on what was white) keeps the backdrop it was sent on, once it is
//! in and only when most of what it shows would be lost on the dark one (`Darkened::pictures`).
//!
//! Blitz paints no dark canvas of its own for mail that declares it can be dark (WebKit
//! does), and its default text stays black: so every page starts from white here, and text
//! such mail left to the canvas' light colour is made light on a dark box of its own, too
//! (`Backdrop::dark`).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use blitz_dom::{BaseDocument, CopyStyleGetters as _, LocalName, NodeId, QualName, local_name, ns};
use style::color::{AbsoluteColor, ColorSpace};
use style::properties::ComputedValues;
use style::values::computed::Image;

/// A colour as `[r, g, b]`, each 0–255 (as the script's).
pub(super) type Rgb = [f32; 3];

const WHITE: Rgb = [255., 255., 255.];
const MAX_ELEMENTS: usize = 15_000;
const MAX_TIME: Duration = Duration::from_millis(250);

/// How dark a backdrop has to be (OKLab lightness) to count as dark.
const DARK: f32 = 0.62;

fn to_linear(v: f32) -> f32 {
    let x = v / 255.;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

fn to_gamma(v: f32) -> f32 {
    let x = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    };
    255. * x.clamp(0., 1.)
}

fn to_lab(rgb: Rgb) -> [f32; 3] {
    let [r, g, b] = rgb.map(to_linear);
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn from_lab([l, a, b]: [f32; 3]) -> Rgb {
    let long = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let medium = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let short = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short,
        -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_38 * short,
        -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short,
    ]
    .map(to_gamma)
}

fn luminance(rgb: Rgb) -> f32 {
    let [r, g, b] = rgb.map(to_linear);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The WCAG contrast of two colours (1 to 21).
fn contrast(one: Rgb, two: Rgb) -> f32 {
    let (x, y) = (luminance(one), luminance(two));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn over(top: Rgb, alpha: f32, under: Rgb) -> Rgb {
    [0, 1, 2].map(|i| top[i] * alpha + under[i] * (1. - alpha))
}

fn css(rgb: Rgb, alpha: f32) -> String {
    let [r, g, b] = rgb.map(|v| v.round() as u8);
    format!("rgba({r},{g},{b},{alpha})")
}

/// A strong colour (a brand's button or header), not white, a grey or a pale tint.
fn vivid([_, a, b]: [f32; 3]) -> bool {
    a.hypot(b) > 0.12
}

/// A light background made dark, around `surface`; one dark already, or a brand colour,
/// stays.
fn dark_background(rgb: Rgb, surface: [f32; 3]) -> Rgb {
    let lab = to_lab(rgb);
    let [l, a, b] = lab;
    if l < DARK || vivid(lab) {
        return rgb;
    }
    from_lab([
        surface[0] + (1. - l) * 0.5,
        surface[1] + a * 0.8,
        surface[2] + b * 0.8,
    ])
}

/// Dark text made light, keeping its hue (less of a strong one).
fn light_text(rgb: Rgb) -> Rgb {
    let [l, a, b] = to_lab(rgb);
    let chroma = a.hypot(b);
    if chroma < 0.02 {
        return from_lab([1. - 0.585 * l, a, b]);
    }
    let keep = (0.157 / chroma).min(1.);
    from_lab([l.max(1. - 0.73 * l), a * keep, b * keep])
}

/// A line (a border, a divider) is flipped like text, so a light grey one stays in sight;
/// one that did not show on its backdrop as sent still does not.
fn line(rgb: Rgb, alpha: f32, was: Rgb, now: Rgb) -> Rgb {
    if contrast(over(rgb, alpha, was), was) < 1.15 {
        now
    } else {
        light_text(rgb)
    }
}

/// A computed colour as sRGB 0–255 and its alpha.
fn rgba(color: &AbsoluteColor) -> (Rgb, f32) {
    let [r, g, b, alpha] = *color.to_color_space(ColorSpace::Srgb).raw_components();
    (
        [r, g, b].map(|v| (v * 255.).clamp(0., 255.)),
        alpha.clamp(0., 1.),
    )
}

pub(super) fn background(style: &ComputedValues) -> (Rgb, f32) {
    let current = style.clone_color();
    rgba(
        &style
            .get_background()
            .background_color
            .resolve_to_absolute(&current),
    )
}

fn has_background_image(style: &ComputedValues) -> bool {
    style
        .get_background()
        .background_image
        .0
        .iter()
        .any(|image| !matches!(image, Image::None))
}

fn is_picture(tag: &LocalName) -> bool {
    matches!(
        tag,
        &local_name!("img")
            | &local_name!("picture")
            | &local_name!("video")
            | &local_name!("canvas")
    )
}

fn is_control(tag: &LocalName) -> bool {
    matches!(
        tag,
        &local_name!("input")
            | &local_name!("textarea")
            | &local_name!("select")
            | &local_name!("button")
            | &local_name!("meter")
            | &local_name!("progress")
    )
}

/// What an element sits on: the backdrop as sent and as it is now, whether it is left as
/// sent, and whether the backdrop as sent is a dark colour the mail painted.
#[derive(Clone, Copy)]
struct Backdrop {
    was: Rgb,
    now: Rgb,
    kept: bool,
    dark: bool,
}

/// A darkened email: its page's colour, and its pictures still to check.
pub(super) struct Darkened {
    /// What the page is painted on now (the canvas under it).
    pub page: Rgb,
    /// Pictures on a backdrop that was turned dark: the backdrop as sent and now.
    pictures: Vec<Picture>,
}

/// A picture on a backdrop that was turned dark, with what its style was made of, to be
/// made again if it is to have the backdrop it was sent on.
struct Picture {
    id: NodeId,
    was: Rgb,
    now: Rgb,
    own: String,
    set: Vec<(&'static str, String)>,
}

/// Darkens the laid-out `doc` around the app's dark `surface`: the inline styles are set,
/// to be resolved before it is painted. `asks_dark`: the email declares it can be dark, so
/// it counts on light default text. `None`: shown as sent, on white.
pub(super) fn darken(doc: &mut BaseDocument, surface: Rgb, asks_dark: bool) -> Option<Darkened> {
    let (changes, darkened) = plan(doc, surface, asks_dark)?;
    let style = QualName::new(None, ns!(), local_name!("style"));
    let mut mutator = doc.mutate();
    for (id, set, own) in changes {
        mutator.set_attribute(id, style.clone(), &with(&own, &set));
    }
    drop(mutator);
    Some(darkened)
}

/// An element's own inline style with `set` in it, as `style.setProperty(.., 'important')`
/// sets them: after its own, so they win over its own `!important` ones.
fn with(own: &str, set: &[(&str, String)]) -> String {
    let ours = set
        .iter()
        .map(|(name, value)| format!("{name}:{value}!important"))
        .collect::<Vec<_>>()
        .join(";");
    if own.is_empty() {
        ours
    } else {
        format!("{own};{ours}")
    }
}

/// An element's inline style as Stylo parsed it, written out again: only what holds, and
/// whole, so what follows it is read (an unclosed comment, quote or `url(` in the attribute
/// would swallow it).
fn own_style(doc: &BaseDocument, node: &blitz_dom::Node) -> String {
    let mut own = String::new();
    if let Some(block) = node.element_data().and_then(|e| e.style_attribute.as_ref()) {
        let _ = block.read_with(&doc.guard().read()).to_css(&mut own);
    }
    own
}

/// One element's changes: its id, the properties to set, and its own inline style.
type Change = (NodeId, Vec<(&'static str, String)>, String);

/// Every change to make, worked out before any is made.
fn plan(doc: &BaseDocument, surface: Rgb, asks_dark: bool) -> Option<(Vec<Change>, Darkened)> {
    let started = Instant::now();
    let surface_lab = to_lab(surface);
    let root = doc.try_root_element()?;
    let body = root
        .children
        .iter()
        .filter_map(|&id| doc.get_node(id))
        .find(|node| node.data.is_element_with_tag_name(&local_name!("body")));

    // The page's background is html's, or body's when html has none.
    let root_style = root.primary_styles()?;
    if has_background_image(&root_style) {
        return None;
    }
    // What text has where the email gives it no colour.
    let (default_text, _) = rgba(&root_style.clone_color());
    let (mut fill, mut alpha) = background(&root_style);
    drop(root_style);
    let mut source = root.id;
    if alpha == 0.
        && let Some(body) = body
    {
        let style = body.primary_styles()?;
        if has_background_image(&style) {
            return None;
        }
        (fill, alpha) = background(&style);
        source = body.id;
    }
    let page_was = over(fill, alpha, WHITE);
    // With nothing of its own, the page is Nimbra's surface.
    let page_now = if alpha == 0. {
        surface
    } else {
        dark_background(page_was, surface_lab)
    };
    let page = Backdrop {
        was: page_was,
        now: page_now,
        kept: false,
        // A dark colour the mail painted (not the canvas).
        dark: alpha > 0. && to_lab(page_was)[0] < DARK,
    };

    let mut changes = Vec::new();
    let mut pictures = Vec::new();
    let mut backdrops: HashMap<NodeId, Backdrop> = HashMap::new();
    let mut count = 0usize;
    let mut stack = vec![root.id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        let Some(element) = node.element_data() else {
            continue;
        };
        count += 1;
        if count > MAX_ELEMENTS || (count.is_multiple_of(128) && started.elapsed() > MAX_TIME) {
            return None;
        }
        // Not styled: not shown (in something `display: none`).
        let Some(style) = node.primary_styles() else {
            continue;
        };
        // SVG and MathML keep their own colours.
        if element.name.ns != ns!(html) {
            continue;
        }
        stack.extend(node.children.iter().rev().copied());

        let up = node
            .parent
            .and_then(|parent| backdrops.get(&parent).copied())
            .unwrap_or(page);
        let tag = &element.name.local;
        let (back, back_alpha) = background(&style);
        let (text, text_alpha) = rgba(&style.clone_color());
        let image = has_background_image(&style);
        // Pinned, so that a media query, :hover or transition cannot undo half of it.
        let mut set: Vec<(&'static str, String)> = vec![("transition", "none".into())];
        let Backdrop {
            mut was,
            mut now,
            mut kept,
            mut dark,
        } = up;

        if id == root.id {
            set.push(("background-color", css(page_now, 1.)));
        } else if id == source {
            // It is the page's now.
            set.push(("background-color", "transparent".into()));
        } else if back_alpha == 0. && !is_control(tag) && image && !is_picture(tag) {
            // A picture with no colour of its own under it (a trophy, an icon drawn as a
            // background): it shows over the dark backdrop, as an <img> would, and what is
            // on it stays as sent.
            kept = true;
        } else if is_control(tag) || (image && !is_picture(tag)) {
            // An island left as sent, on the backdrop it was designed for.
            was = over(back, back_alpha, up.was);
            now = was;
            set.push(("background-color", css(was, 1.)));
            kept = true;
        } else if back_alpha > 0. {
            was = over(back, back_alpha, up.was);
            dark = to_lab(was)[0] < DARK;
            if !kept && up.dark && !dark && !is_picture(tag) {
                let words = first_text(doc, id);
                if !vivid(to_lab(was))
                    && words.is_some_and(|(rgb, alpha)| contrast(over(rgb, alpha, was), was) < 3.)
                {
                    // Light text on light: the mail's dark styles missed this box.
                    (was, now, dark) = (up.was, up.now, up.dark);
                    set.push(("background-color", "transparent".into()));
                } else {
                    // Light on the mail's own dark: designed for the dark, so left as sent.
                    now = was;
                    set.push(("background-color", css(was, 1.)));
                    kept = true;
                }
            } else if kept || is_picture(tag) {
                now = over(back, back_alpha, up.now);
            } else {
                // A box at most 3px thin is a divider drawn with a background.
                let size = node.final_layout().size;
                let thinnest = size.width.min(size.height);
                let colour = if thinnest > 0. && thinnest <= 3. {
                    line(back, back_alpha, up.was, up.now)
                } else {
                    dark_background(back, surface_lab)
                };
                now = over(colour, back_alpha, up.now);
                set.push(("background-color", css(colour, back_alpha)));
            }
        } else if !kept {
            set.push(("background-color", "transparent".into()));
        }
        backdrops.insert(
            id,
            Backdrop {
                was,
                now,
                kept,
                dark,
            },
        );

        let now_l = to_lab(now)[0];
        let was_l = to_lab(was)[0];
        let turned = !kept && now_l < DARK && was_l - now_l > 0.2;

        let (mut colour, mut alpha) = (text, text_alpha);
        if turned && alpha > 0. {
            // Invisible as sent (preheaders, phishing filler): it stays invisible.
            if contrast(over(colour, alpha, was), was) < 1.15 {
                (colour, alpha) = (now, 1.);
            } else if to_lab(colour)[0] < was_l {
                colour = light_text(colour);
            }
        } else if asks_dark && dark && !kept && alpha > 0. && to_lab(colour)[0] < DARK {
            // Text hard to read on a dark box of the mail's own: it left the colour to the
            // dark canvas, whose text is light, or its dark styles missed this text. Any
            // other colour that does not show at all was meant to be hidden.
            let seen = contrast(over(colour, alpha, was), was);
            if seen < 3. && (seen >= 1.15 || colour == default_text) {
                colour = light_text(colour);
            }
        }
        set.push(("color", css(colour, alpha)));

        let border = style.get_border();
        let current = style.clone_color();
        for (name, width, edge) in [
            (
                "border-top-color",
                &border.border_top_width,
                &border.border_top_color,
            ),
            (
                "border-right-color",
                &border.border_right_width,
                &border.border_right_color,
            ),
            (
                "border-bottom-color",
                &border.border_bottom_width,
                &border.border_bottom_color,
            ),
            (
                "border-left-color",
                &border.border_left_width,
                &border.border_left_color,
            ),
        ] {
            if width.0.0 <= 0 {
                continue;
            }
            let (mut edge, edge_alpha) = rgba(&edge.resolve_to_absolute(&current));
            if turned && edge_alpha > 0. {
                edge = line(edge, edge_alpha, was, now);
            }
            // Always written: left alone it would follow the new text colour.
            set.push((name, css(edge, edge_alpha)));
        }

        let own = own_style(doc, node);
        if *tag == local_name!("img") && !kept && contrast(was, now) > 1.5 {
            pictures.push(Picture {
                id,
                was,
                now,
                own: own.clone(),
                set: set.clone(),
            });
        }
        changes.push((id, set, own));
    }
    Some((
        changes,
        Darkened {
            page: page_now,
            pictures,
        },
    ))
}

/// The colour of the first text that shows in `id`'s box.
fn first_text(doc: &BaseDocument, id: NodeId) -> Option<(Rgb, f32)> {
    let mut stack = vec![id];
    while let Some(id) = stack.pop() {
        let node = doc.get_node(id)?;
        if let Some(text) = node.text_data() {
            if !text.content.trim().is_empty()
                && let Some(style) = node
                    .parent
                    .and_then(|parent| doc.get_node(parent))
                    .and_then(|holder| holder.primary_styles())
            {
                return Some(rgba(&style.clone_color()));
            }
            continue;
        }
        // Not styled, or `display: none`: not shown, nor anything in it.
        let shown = node.primary_styles().is_some_and(|style| {
            style.get_box().display != style::values::specified::Display::None
        });
        if node.is_element() && !shown {
            continue;
        }
        stack.extend(node.children.iter().rev().copied());
    }
    None
}

impl Darkened {
    /// Pictures come in after the email is darkened: one that would mostly be lost on the
    /// dark backdrop is given the one it was sent on. True when one was. `settled`: no
    /// fetch was waiting before this layout, so a picture still without pixels never gets
    /// any (it failed, or is not one Blitz draws), and is no longer looked at.
    pub(super) fn pictures(&mut self, doc: &mut BaseDocument, settled: bool) -> bool {
        let mut lost = Vec::new();
        self.pictures.retain(|picture| {
            let &Picture { id, was, now, .. } = picture;
            let Some(node) = doc.get_node(id) else {
                return false;
            };
            let Some(image) = node.element_data().and_then(|e| e.raster_image_data()) else {
                // Not in yet (or not a picture Blitz draws).
                return !settled
                    && node
                        .element_data()
                        .is_some_and(|e| e.image_data().is_none());
            };
            if hidden_on(image.data.as_ref(), was, now) {
                // Its style made again, with the backdrop it was sent on for the clear one
                // darkening gave it.
                let mut set = picture.set.clone();
                set.retain(|(name, _)| *name != "background-color");
                set.push(("background-color", css(was, 1.)));
                lost.push((id, with(&picture.own, &set)));
            }
            false
        });
        let style = QualName::new(None, ns!(), local_name!("style"));
        let changed = !lost.is_empty();
        let mut mutator = doc.mutate();
        for (id, value) in lost {
            mutator.set_attribute(id, style.clone(), &value);
        }
        drop(mutator);
        changed
    }
}

/// Whether a picture (RGBA, not premultiplied) has see-through parts and most of what it
/// shows stood out on `was` but would not on `now`.
fn hidden_on(pixels: &[u8], was: Rgb, now: Rgb) -> bool {
    let pixels = pixels.as_chunks::<4>().0;
    if pixels.is_empty() {
        return false;
    }
    // About 16 000 pixels looked at, whatever its size.
    let step = (pixels.len() / 16_384).max(1);
    let (mut seen, mut clear, mut shows, mut lost) = (0usize, 0usize, 0usize, 0usize);
    for pixel in pixels.iter().step_by(step) {
        seen += 1;
        if pixel[3] < 128 {
            clear += 1;
            continue;
        }
        let rgb = [pixel[0], pixel[1], pixel[2]].map(f32::from);
        if contrast(rgb, was) >= 1.6 {
            shows += 1;
            if contrast(rgb, now) < 1.6 {
                lost += 1;
            }
        }
    }
    // Opaque all over: it brings its own backdrop.
    clear * 20 >= seen && shows > 0 && lost * 2 > shows
}

#[cfg(test)]
mod tests {
    use super::*;

    const SURFACE: Rgb = [14., 14., 20.];

    #[test]
    fn colours_go_to_oklab_and_back() {
        for rgb in [
            [0., 0., 0.],
            [255., 255., 255.],
            [18., 52., 86.],
            [200., 30., 90.],
        ] {
            let back = from_lab(to_lab(rgb));
            for i in 0..3 {
                assert!(
                    (back[i] - rgb[i]).abs() < 0.5,
                    "{rgb:?} came back as {back:?}"
                );
            }
        }
    }

    #[test]
    fn white_goes_dark_and_dark_text_light() {
        let page = dark_background(WHITE, to_lab(SURFACE));
        assert!(to_lab(page)[0] < 0.35, "{page:?}");
        let text = light_text([34., 34., 34.]);
        assert!(contrast(text, page) > 7., "{text:?} on {page:?}");
        // A brand colour stays.
        assert_eq!(
            dark_background([0., 102., 204.], to_lab(SURFACE)),
            [0., 102., 204.]
        );
    }

    /// `body` laid out and darkened, and the inline style each element was given.
    fn darkened(html: &str) -> (Option<Darkened>, blitz_html::HtmlDocument) {
        darkened_as(html, false)
    }

    /// As `darkened`, for an email that declares it can be dark when `asks_dark`.
    fn darkened_as(html: &str, asks_dark: bool) -> (Option<Darkened>, blitz_html::HtmlDocument) {
        let mut doc = blitz_html::HtmlDocument::from_html(html, Default::default());
        doc.resolve_frame(blitz_traits::time::Timestamp::ZERO);
        let dark = darken(&mut doc, SURFACE, asks_dark);
        doc.resolve_frame(blitz_traits::time::Timestamp::ZERO);
        (dark, doc)
    }

    fn colour_of(doc: &BaseDocument, id: &str) -> (Rgb, Rgb) {
        let node = doc.get_node(doc.get_element_by_id(id).unwrap()).unwrap();
        let style = node.primary_styles().unwrap();
        (rgba(&style.clone_color()).0, background(&style).0)
    }

    #[test]
    fn a_light_email_gets_a_dark_page_and_light_text() {
        let (dark, doc) = darkened(
            "<body style=\"background:#fff\"><p id=\"p\" style=\"color:#333\">Words</p>\
             <div id=\"box\" style=\"background:#f4f4f4;color:#222\">In a box</div></body>",
        );
        let page = dark.expect("darkened").page;
        assert!(to_lab(page)[0] < 0.35);
        let (text, _) = colour_of(&doc, "p");
        assert!(contrast(text, page) > 7., "{text:?} on {page:?}");
        let (text, back) = colour_of(&doc, "box");
        assert!(to_lab(back)[0] < 0.4, "the box went dark: {back:?}");
        assert!(contrast(text, back) > 7.);
    }

    #[test]
    fn a_button_and_a_dark_email_stay_as_sent() {
        // A brand-coloured button keeps its colours.
        let (_, doc) = darkened(
            "<body><a id=\"b\" style=\"display:block;background:#0066cc;color:#fff\">Go</a></body>",
        );
        assert_eq!(colour_of(&doc, "b"), ([255., 255., 255.], [0., 102., 204.]));
        // A mail dark already: its light card, designed for it, too.
        let (_, doc) = darkened(
            "<body style=\"background:#111;color:#eee\">\
             <div id=\"card\" style=\"background:#fff;color:#111\">Card</div></body>",
        );
        assert_eq!(
            colour_of(&doc, "card"),
            ([17., 17., 17.], [255., 255., 255.])
        );
    }

    #[test]
    fn a_bright_button_stays_in_an_email_with_its_own_dark_design() {
        let (_, doc) = darkened(
            "<body style=\"background:#111;color:#eee\">\
             <a id=\"go\" style=\"display:block;background:#ff8800;color:#fff\">Go</a>\
             <div id=\"missed\" style=\"background:#f4f4f4;color:#fff\">Missed</div></body>",
        );
        assert_eq!(
            colour_of(&doc, "go"),
            ([255., 255., 255.], [255., 136., 0.])
        );
        // A pale box with light text is still one the mail's dark styles missed.
        let node = doc
            .get_node(doc.get_element_by_id("missed").unwrap())
            .unwrap();
        assert_eq!(background(&node.primary_styles().unwrap()).1, 0.);
    }

    #[test]
    fn text_is_darkened_whatever_its_own_inline_style_holds() {
        // Its own style unfinished (a comment, a quote): what follows it is swallowed.
        for own in [
            "color:#222 /*",
            "color:#222;font-family:'Arial",
            "color:#222\\",
        ] {
            let html = format!(
                "<body style=\"background:#fff\"><p id=\"p\" style=\"{own}\">Words</p></body>"
            );
            let (dark, doc) = darkened(&html);
            let page = dark.expect("darkened").page;
            let (text, _) = colour_of(&doc, "p");
            assert!(contrast(text, page) > 7., "{own}: {text:?} on {page:?}");
        }
        // Its own `!important` colour gives way too.
        let (dark, doc) = darkened(
            "<body style=\"background:#fff\"><p id=\"p\" style=\"color:#222!important\">Words</p></body>",
        );
        let page = dark.expect("darkened").page;
        let (text, _) = colour_of(&doc, "p");
        assert!(contrast(text, page) > 7., "{text:?} on {page:?}");
    }

    #[test]
    fn text_left_to_the_dark_canvas_is_light_on_the_emails_own_dark_box() {
        let html = "<body><div id=\"note\" style=\"background:#3a2f1f\">Note</div>\
             <div id=\"black\" style=\"background:#000\">Black</div>\
             <div id=\"dim\" style=\"background:#3a2f1f;color:#555\">Dim</div>\
             <div id=\"own\" style=\"background:#3a2f1f;color:#ffb86b\">Own</div>\
             <div style=\"background:#3a2f1f\">\
             <div id=\"card\" style=\"background:#fff\">Card</div></div>\
             <div id=\"filler\" style=\"background:#111;color:#121212\">Filler</div></body>";
        let (_, doc) = darkened_as(html, true);
        for id in ["note", "black", "dim", "card"] {
            let (text, back) = colour_of(&doc, id);
            assert!(contrast(text, back) > 4.5, "{id}: {text:?} on {back:?}");
        }
        assert_eq!(colour_of(&doc, "own").0, [255., 184., 107.]);
        let (text, back) = colour_of(&doc, "filler");
        assert!(contrast(text, back) < 1.15, "hidden text stays hidden");
        // One that does not declare it is shown as every reader shows it.
        let (_, doc) = darkened(html);
        assert_eq!(colour_of(&doc, "note").0, [0., 0., 0.]);
    }

    #[test]
    fn hidden_text_stays_hidden() {
        let (dark, doc) = darkened(
            "<body style=\"background:#fff\"><div id=\"pre\" style=\"color:#fff\">preheader</div></body>",
        );
        let page = dark.unwrap().page;
        let (text, _) = colour_of(&doc, "pre");
        assert!(contrast(text, page) < 1.15, "{text:?} on {page:?}");
    }

    #[test]
    fn a_page_with_a_background_picture_is_left_as_sent() {
        let (dark, _) = darkened(
            "<body style=\"background-image:url(data:image/png;base64,AA==)\"><p>x</p></body>",
        );
        assert!(dark.is_none());
    }

    #[test]
    fn a_dark_logo_on_a_clear_ground_is_lost_on_the_dark() {
        let page = dark_background(WHITE, to_lab(SURFACE));
        // Half clear, half near-black ink: lost on the dark page.
        let mut logo = Vec::new();
        for i in 0..1000 {
            logo.extend_from_slice(if i % 2 == 0 {
                &[20, 20, 20, 255]
            } else {
                &[0, 0, 0, 0]
            });
        }
        assert!(hidden_on(&logo, WHITE, page));
        // An orange one still shows.
        let orange: Vec<u8> = (0..1000)
            .flat_map(|i| {
                if i % 2 == 0 {
                    [240, 120, 0, 255]
                } else {
                    [0, 0, 0, 0]
                }
            })
            .collect();
        assert!(!hidden_on(&orange, WHITE, page));
        // A photo (opaque) brings its own backdrop.
        assert!(!hidden_on(&[20, 20, 20, 255].repeat(1000), WHITE, page));
    }
}

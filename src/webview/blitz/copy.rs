//! What is copied from a Blitz email: its selected text with its lines as they show, and the
//! same as simple HTML (links, bold, italic, underline), as a web view puts on the clipboard.
//! The HTML is made from the text here, escaped, never from the mail's own markup.

use blitz_dom::{BaseDocument, NodeId, local_name};

/// How a stretch of text looks and where it links.
#[derive(Clone, Default, PartialEq)]
struct Look {
    link: Option<String>,
    bold: bool,
    italic: bool,
    underline: bool,
}

/// What stands between two runs of text.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Between {
    /// Cells of one row.
    Cell,
    Line,
    /// Paragraphs, headings: a line left empty.
    Paragraph,
}

/// The selection as text and as HTML; `None` with nothing selected.
pub(super) fn selected(doc: &BaseDocument) -> Option<(String, String)> {
    let (mut text, mut html) = (String::new(), String::new());
    let mut last = None;
    // Blitz gives a table's cells twice (as its own, and as its rows').
    let mut taken = std::collections::HashSet::new();
    for (root, start, end) in doc.get_text_selection_ranges() {
        if !taken.insert(root) {
            continue;
        }
        let pieces = pieces(doc, root, start, end);
        if pieces.iter().all(|(piece, _)| piece.trim().is_empty()) {
            continue;
        }
        if let Some(last) = last {
            let (plain, tag) = match between(doc, last, root) {
                Between::Cell => ("\t", " "),
                Between::Line => ("\n", "<br>"),
                Between::Paragraph => ("\n\n", "<br><br>"),
            };
            text.push_str(plain);
            html.push_str(tag);
        }
        last = Some(root);
        for (piece, look) in pieces {
            text.push_str(&piece);
            html.push_str(&marked(&piece, &look));
        }
    }
    (!text.is_empty()).then(|| (text, format!("<div>{html}</div>")))
}

/// The text of a run from `start` to `end`, cut where its look changes, without the places
/// its pictures take.
fn pieces(doc: &BaseDocument, root: NodeId, start: usize, end: usize) -> Vec<(String, Look)> {
    let Some(inline) = doc
        .get_node(root)
        .and_then(|node| node.element_data())
        .and_then(|element| element.inline_layout_data.as_ref())
    else {
        return Vec::new();
    };
    // Which element each stretch is in, by where it starts.
    let mut owners: Vec<(usize, NodeId)> = Vec::new();
    for line in inline.layout.lines() {
        for run in line.runs() {
            for cluster in run.clusters() {
                owners.push((cluster.text_range().start, cluster.style().brush.id));
            }
        }
    }
    owners.sort_by_key(|&(at, _)| at);
    let Some(selected) = inline.text.get(start..end) else {
        return Vec::new();
    };
    let mut pieces: Vec<(String, Look)> = Vec::new();
    let mut known: Option<(NodeId, Look)> = None;
    for (i, c) in selected.char_indices() {
        let at = start + i;
        if inline.is_inline_box_char(at) {
            continue;
        }
        let owner = owners.partition_point(|&(from, _)| from <= at);
        let owner = owner.checked_sub(1).map_or(root, |i| owners[i].1);
        if known.as_ref().is_none_or(|(id, _)| *id != owner) {
            known = Some((owner, look_of(doc, owner)));
        }
        let look = known
            .as_ref()
            .map(|(_, look)| look.clone())
            .unwrap_or_default();
        match pieces.last_mut() {
            Some((text, last)) if *last == look => text.push(c),
            _ => pieces.push((c.to_string(), look)),
        }
    }
    pieces
}

fn look_of(doc: &BaseDocument, id: NodeId) -> Look {
    let mut look = Look::default();
    let mut styled = false;
    let mut next = Some(id);
    while let Some(node) = next.and_then(|id| doc.get_node(id)) {
        if !styled && let Some(style) = node.primary_styles() {
            styled = true;
            let font = style.get_font();
            look.bold = font.font_weight.value() >= 600.;
            look.italic = font.font_style != style::values::computed::FontStyle::NORMAL;
        }
        look.underline |= node.data.is_element_with_tag_name(&local_name!("u"));
        if look.link.is_none() && node.data.is_element_with_tag_name(&local_name!("a")) {
            look.link = node
                .attr(local_name!("href"))
                .and_then(|href| url::Url::parse(href.trim()).ok())
                .map(String::from)
                .filter(|href| crate::webview::is_external_link(href));
        }
        next = node.parent;
    }
    look
}

/// A piece as HTML: its text escaped, its line breaks and runs of spaces kept.
fn marked(text: &str, look: &Look) -> String {
    let mut html = escaped(text).replace('\n', "<br>").replace("  ", " &nbsp;");
    for (on, tag) in [(look.underline, "u"), (look.italic, "i"), (look.bold, "b")] {
        if on {
            html = format!("<{tag}>{html}</{tag}>");
        }
    }
    match &look.link {
        Some(link) => format!("<a href=\"{}\">{html}</a>", escaped(link)),
        None => html,
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// What stands between the runs `a` and `b`, one after the other.
fn between(doc: &BaseDocument, a: NodeId, b: NodeId) -> Between {
    let around = |id: NodeId| {
        let mut ids = Vec::new();
        let mut next = Some(id);
        while let Some(node) = next.and_then(|id| doc.get_node(id)) {
            ids.push(node.id);
            next = node.parent;
        }
        ids
    };
    let (a, b) = (around(a), around(b));
    let is = |id: NodeId, names: &[&str]| {
        doc.get_node(id)
            .and_then(|node| node.element_data())
            .is_some_and(|element| names.contains(&&*element.name.local))
    };
    let shared = a.iter().copied().find(|id| b.contains(id));
    if shared.is_some_and(|id| is(id, &["tr"])) {
        return Between::Cell;
    }
    let paragraph = |ids: &[NodeId]| {
        ids.iter()
            .take_while(|&&id| Some(id) != shared)
            .any(|&id| is(id, &["p", "h1", "h2", "h3", "h4", "h5", "h6"]))
    };
    if paragraph(&a) || paragraph(&b) {
        Between::Paragraph
    } else {
        Between::Line
    }
}

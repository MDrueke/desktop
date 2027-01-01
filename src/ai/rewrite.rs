//! Writing help in the message itself, past Fix grammar (`changes.rs`): the message goes to the
//! model as light markup that says what is a heading, a list, bold or a link, and comes back
//! the same way. What it answers is read here into plain lines and styles, never kept as HTML,
//! and set against the lines it was given, so the page changes only what differs
//! (`editor.html`'s `rewriteDone`).
//!
//! A message is lines, each with a kind. Pictures are placeholders the answer has to carry;
//! one it loses is put back. A line in a table keeps its place: only its words change. Models
//! forget some of both, so a picture or a table goes only when the user asked for a change in
//! their own words and the answer says so, with `<remove>`.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::changes::{self, Change};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    P,
    H1,
    H2,
    H3,
    Quote,
    Ul,
    Ol,
    /// In a table, or text kept as it is laid out: its words can change, nothing else.
    Cell,
}

impl Kind {
    fn is_list(self) -> bool {
        matches!(self, Kind::Ul | Kind::Ol)
    }

    fn is_heading(self) -> bool {
        matches!(self, Kind::H1 | Kind::H2 | Kind::H3)
    }

    /// The tag around one line of it.
    fn tag(self) -> &'static str {
        match self {
            Kind::P => "p",
            Kind::H1 => "h1",
            Kind::H2 => "h2",
            Kind::H3 => "h3",
            Kind::Quote => "blockquote",
            Kind::Ul | Kind::Ol => "li",
            Kind::Cell => "cell",
        }
    }
}

const BOLD: u8 = 1;
const ITALIC: u8 = 2;
const UNDERLINE: u8 = 4;
const STRUCK: u8 = 8;
const STYLES: [(u8, &str); 4] = [(BOLD, "b"), (ITALIC, "i"), (UNDERLINE, "u"), (STRUCK, "s")];

/// Where a picture is in a line's text, as the page writes it.
const HOLD: char = '\u{fffc}';

/// A line of the message, as the page reads it. Places are in UTF-16 units.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Line {
    pub kind: Kind,
    /// How many lists it is in.
    pub depth: u8,
    /// Another line of the list item above it.
    pub cont: bool,
    /// The outermost list, quote or table it is in.
    pub within: Option<u32>,
    /// Every line of that is here.
    pub whole: bool,
    /// The only line in its element.
    pub solo: bool,
    /// Laid out in a way only its words can change.
    pub fixed: bool,
    /// The part of it that was selected, when not all of it.
    pub sel: Option<(usize, usize)>,
    pub runs: Vec<Run>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Run {
    pub t: String,
    /// `BOLD`, `ITALIC`, …
    pub f: u8,
    /// A link's address.
    pub a: Option<String>,
    /// A picture's number.
    pub hold: Option<u32>,
    /// What the picture shows, when it says.
    pub alt: Option<String>,
}

impl Line {
    /// Neither its kind nor its place can change.
    fn pinned(&self) -> bool {
        self.fixed || self.kind == Kind::Cell || self.sel.is_some()
    }
}

/// A piece of a line to make: words of the message (`line`, `at`, `n`), which keep the look
/// they have there, or new ones (`t`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Seg {
    pub t: String,
    pub line: Option<usize>,
    pub at: usize,
    pub n: usize,
    pub f: u8,
    pub a: Option<String>,
    pub hold: Option<u32>,
    /// Not as it was: what is marked.
    pub new: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NewLine {
    pub kind: Kind,
    pub depth: u8,
    pub cont: bool,
    pub segs: Vec<Seg>,
}

/// Where lines are added: beside `line`, or beside all of the list, quote or table it is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Place {
    pub line: usize,
    pub after: bool,
    pub outside: bool,
}

/// One change to keep or put back (several, for `Words`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Edit {
    /// Words of a line, each its own change, as Fix grammar makes them.
    Words { line: usize, changes: Vec<Change> },
    /// All that is in a line, which stays the line it is.
    Content { line: usize, segs: Vec<Seg> },
    /// Lines `from` to `to` (not included) become `news`; with none, `news` go to `place`.
    Lines {
        from: usize,
        to: usize,
        place: Option<Place>,
        news: Vec<NewLine>,
    },
    /// The picture with this number goes, and nothing else in its line changes.
    Picture { hold: u32 },
}

/// Why an answer can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unusable {
    Nothing,
    TooLong,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Style {
    f: u8,
    a: Option<String>,
    hold: Option<u32>,
}

/// A line's letters, each with its style.
#[derive(Clone, Debug, Default)]
struct Text {
    kind: Kind,
    depth: u8,
    cont: bool,
    /// The number of the table an answer says it is in.
    table: Option<u32>,
    chars: Vec<(char, Style)>,
}

impl Text {
    fn text(&self) -> String {
        self.chars.iter().map(|(c, _)| c).collect()
    }

    fn holds(&self) -> impl Iterator<Item = u32> + '_ {
        self.chars.iter().filter_map(|(_, style)| style.hold)
    }

    /// A heading all in bold is a heading: it is bold already.
    fn settled(mut self) -> Self {
        let bold = |(c, style): &(char, Style)| c.is_whitespace() || style.f & BOLD != 0;
        if self.kind.is_heading() && self.chars.iter().all(bold) {
            self.chars
                .iter_mut()
                .for_each(|(_, style)| style.f &= !BOLD);
        }
        self
    }

    fn same_place(&self, other: &Text) -> bool {
        (self.kind, self.depth, self.cont) == (other.kind, other.depth, other.cont)
    }
}

/// The part of `line` that goes to the model, and where it starts.
fn given(line: &Line) -> (Text, usize) {
    let (from, to) = line.sel.unwrap_or((0, usize::MAX));
    let mut at = 0;
    let mut chars = Vec::new();
    for run in &line.runs {
        let style = Style {
            f: run.f,
            a: run.a.clone(),
            hold: run.hold,
        };
        for c in run.t.chars() {
            if at >= from && at < to {
                chars.push((c, style.clone()));
            }
            at += c.len_utf16();
        }
    }
    let text = Text {
        kind: line.kind,
        depth: line.depth,
        cont: line.cont,
        table: None,
        chars,
    };
    (text.settled(), from)
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The table line `i` is in, when all of it is in `lines`.
fn whole_table(lines: &[Line], i: usize) -> Option<u32> {
    let table = lines[i].within.filter(|_| lines[i].kind == Kind::Cell)?;
    let mut inside = lines.iter().filter(|line| line.within == Some(table));
    inside
        .all(|line| line.whole && line.sel.is_none())
        .then_some(table)
}

/// Each link's address as the model reads it: its site, and a number in place of the rest,
/// which may hold a key (a shared document's, say). Whole when that is all there is of it, or
/// when the message's own words have it.
fn sent_links(lines: &[Line]) -> HashMap<String, String> {
    let message = text(lines);
    let mut sent = HashMap::new();
    let given = lines.iter().flat_map(|line| given(line).0.chars);
    for address in given.filter_map(|(_, style)| style.a) {
        let next = sent.len() + 1;
        sent.entry(address).or_insert_with_key(|address| {
            site(address)
                .filter(|_| !written(&message, address))
                .map_or_else(
                    || address.clone(),
                    |site| format!("{site}/nimbra-link-{next}"),
                )
        });
    }
    sent
}

/// The site of a web address that has more to it: "https://example.com".
fn site(address: &str) -> Option<String> {
    let (scheme, rest) = address.trim().split_once("://")?;
    let end = rest.find(['/', '?', '#', '\\']).unwrap_or(rest.len());
    let (host, more) = rest.split_at(end);
    let name = host.rsplit('@').next().unwrap_or(host);
    let web = scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http");
    (web && !name.is_empty() && (name != host || !matches!(more, "" | "/")))
        .then(|| format!("{}://{name}", scheme.to_ascii_lowercase()))
}

/// The message as the model reads it. `removable`: with the number of each table, and what
/// pictures show, so that it can say which goes.
pub fn markup(lines: &[Line], removable: bool) -> String {
    marked(lines, removable, &sent_links(lines))
}

/// `links`: what to write for an address, where that isn't the address itself.
fn marked(lines: &[Line], removable: bool, links: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut lists: Vec<Kind> = Vec::new();
    let mut within = None;
    let mut item = false;
    let close = |out: &mut String, lists: &mut Vec<Kind>, item: &mut bool, depth: usize| {
        while lists.len() > depth {
            if *item {
                out.push_str("</li>\n");
            }
            let kind = lists.pop().unwrap_or_default();
            out.push_str(if kind == Kind::Ol { "</ol>" } else { "</ul>" });
            // The item the list was in.
            *item = !lists.is_empty();
            if lists.is_empty() {
                out.push('\n');
            }
        }
    };
    for (i, line) in lines.iter().enumerate() {
        let (text, _) = given(line);
        let body = inline(&text, if removable { &line.runs } else { &[] }, links);
        if !line.kind.is_list() {
            close(&mut out, &mut lists, &mut item, 0);
            let tag = line.kind.tag();
            let table = whole_table(lines, i).filter(|_| removable);
            let table = table.map_or(String::new(), |id| format!(" table=\"{id}\""));
            out.push_str(&format!("<{tag}{table}>{body}</{tag}>\n"));
            within = None;
            continue;
        }
        if within != line.within {
            close(&mut out, &mut lists, &mut item, 0);
            within = line.within;
        }
        let depth = usize::from(line.depth.max(1));
        if line.cont && item && lists.len() == depth {
            out.push_str("<br>");
            out.push_str(&body);
            continue;
        }
        close(&mut out, &mut lists, &mut item, depth);
        if lists.len() == depth && lists.last() != Some(&line.kind) {
            close(&mut out, &mut lists, &mut item, depth - 1);
        }
        if lists.len() == depth && item {
            out.push_str("</li>\n");
        }
        while lists.len() < depth {
            if !lists.is_empty() && !item {
                out.push_str("<li>");
            }
            lists.push(line.kind);
            out.push_str(if line.kind == Kind::Ol {
                "<ol>\n"
            } else {
                "<ul>\n"
            });
            item = false;
        }
        out.push_str("<li>");
        out.push_str(&body);
        item = true;
    }
    close(&mut out, &mut lists, &mut item, 0);
    out.trim_end().to_string()
}

/// The most letters of what a picture shows that are sent.
const LONGEST_ALT: usize = 120;

/// `described`: the runs that say what its pictures show.
fn inline(text: &Text, described: &[Run], links: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let whole: String = text.text();
    let skip = whole.chars().take_while(|c| c.is_whitespace()).count();
    let end = whole.trim_end().chars().count();
    let tags = |style: &Style| -> Vec<(&str, String)> {
        let link = style.a.as_ref();
        let link = link.map(|a| links.get(a).unwrap_or(a));
        let link = link.map(|a| ("a", format!("<a href=\"{}\">", escaped(a))));
        let styles = STYLES.iter().filter(|(bit, _)| style.f & bit != 0);
        link.into_iter()
            .chain(styles.map(|(_, tag)| (*tag, format!("<{tag}>"))))
            .collect()
    };
    let mut open: Vec<(&str, String)> = Vec::new();
    let turn = |out: &mut String, open: &mut Vec<(&str, String)>, to: &Style| {
        let to = tags(to);
        let keep = open.iter().zip(&to).take_while(|(a, b)| a == b).count();
        for (tag, _) in open.drain(keep..).rev() {
            out.push_str(&format!("</{tag}>"));
        }
        for (_, opens) in &to[keep..] {
            out.push_str(opens);
        }
        open.extend_from_slice(&to[keep..]);
    };
    for (c, style) in text.chars.iter().take(end).skip(skip) {
        turn(&mut out, &mut open, style);
        match style.hold {
            Some(hold) => {
                let run = described.iter().find(|run| run.hold == Some(hold));
                let alt = run.and_then(|run| run.alt.as_deref()).unwrap_or_default();
                let alt: String = alt.trim().chars().take(LONGEST_ALT).collect();
                let alt = if alt.is_empty() {
                    alt
                } else {
                    format!(" alt=\"{}\"", escaped(&alt))
                };
                out.push_str(&format!("<keep id=\"{hold}\"{alt}/>"));
            }
            None if c.is_whitespace() => out.push(' '),
            None => out.push_str(&escaped(&c.to_string())),
        }
    }
    turn(&mut out, &mut open, &Style::default());
    out
}

/// The words alone, a line for each line.
pub fn text(lines: &[Line]) -> String {
    let lines: Vec<String> = lines.iter().map(|line| given(line).0.text()).collect();
    lines.join("\n").replace(HOLD, "")
}

/// An answer, read.
struct Answer {
    lines: Vec<Text>,
    /// Plain text, from a model that left the markup out: it says nothing of the styles.
    loose: bool,
    gone: Gone,
}

/// The pictures and tables an answer takes out.
#[derive(Debug, Default)]
struct Gone {
    holds: HashSet<u32>,
    tables: HashSet<u32>,
}

/// Reads an answer: the tags `markup` writes, and none else. `own` is the user's text and
/// words: a tag that is part of it is text.
fn read(answer: &str, own: &str) -> Answer {
    let mut reader = Reader::default();
    let lower_own = own.to_lowercase();
    let mut rest = answer;
    while let Some(c) = rest.chars().next() {
        if c == '<' {
            match tag(rest) {
                Some((name, _, _)) if !KNOWN.contains(&name.trim_start_matches('/')) => {
                    // Its own text, or a tag that has no place here.
                    if lower_own.contains(&format!("<{name}")) {
                        reader.letter('<');
                        rest = &rest[1..];
                    } else if DROPPED.contains(&name.as_str()) {
                        let close = format!("</{name}");
                        let lower = rest.to_ascii_lowercase();
                        rest = lower.find(&close).map_or("", |at| &rest[at..]);
                        rest = rest.split_once('>').map_or("", |(_, r)| r);
                    } else {
                        rest = rest.split_once('>').map_or("", |(_, r)| r);
                    }
                    continue;
                }
                Some((name, inside, len)) => {
                    reader.tag(&name, inside);
                    rest = &rest[len..];
                    continue;
                }
                None => {}
            }
        }
        if c == '&'
            && let Some((letter, len)) = entity(rest)
        {
            reader.letter(letter);
            rest = &rest[len..];
            continue;
        }
        reader.letter(c);
        rest = &rest[c.len_utf8()..];
    }
    reader.end_line();
    let loose = !reader.tagged;
    let gone = reader.gone;
    let lines = if loose { plain(answer) } else { reader.lines };
    let lines = lines
        .into_iter()
        .map(|line| {
            if own.contains("**") {
                line
            } else {
                starred(line)
            }
            .settled()
        })
        .collect();
    Answer { lines, loose, gone }
}

const KNOWN: [&str; 23] = [
    "p",
    "div",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "ul",
    "ol",
    "li",
    "blockquote",
    "cell",
    "b",
    "strong",
    "i",
    "em",
    "u",
    "s",
    "a",
    "br",
    "keep",
    "remove",
];
/// What is in these is no text.
const DROPPED: [&str; 6] = ["script", "style", "title", "template", "svg", "iframe"];

/// The longest tag that is read as one, in letters.
const LONGEST_TAG: usize = 8192;

/// The tag `rest` starts with: its name in small letters ("/b" closes), what is inside it, and
/// its length. `None` for a "<" that starts none.
fn tag(rest: &str) -> Option<(String, &str, usize)> {
    let body = rest.strip_prefix('<')?;
    let slash = body.starts_with('/');
    let body = body.strip_prefix('/').unwrap_or(body);
    let name: String = body
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut quote = None;
    let end = rest.char_indices().take(LONGEST_TAG).find(|(_, c)| {
        match quote {
            Some(q) if q == *c => quote = None,
            None if *c == '"' || *c == '\'' => quote = Some(*c),
            None if *c == '>' => return true,
            _ => {}
        }
        false
    });
    // Without its end it is text, or what a cut answer left.
    let end = end.map(|(at, _)| at)?;
    let name = name.to_ascii_lowercase();
    let known = KNOWN.contains(&name.as_str());
    let inside = &rest[1..end];
    let name = if slash && known {
        format!("/{name}")
    } else {
        name
    };
    Some((name, inside, end + 1))
}

/// The letter an entity stands for, and its length.
fn entity(rest: &str) -> Option<(char, usize)> {
    let end = rest.char_indices().take(10).find(|(_, c)| *c == ';')?.0;
    let name = &rest[1..end];
    let letter = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        _ => {
            let number = name.strip_prefix('#')?;
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code).filter(|c| !c.is_control() && *c != HOLD)?
        }
    };
    Some((letter, end + 1))
}

/// The value of `name` inside a tag.
fn attribute(inside: &str, name: &str) -> Option<String> {
    let lower = inside.to_ascii_lowercase();
    let at = lower.find(&format!(" {name}="))? + name.len() + 2;
    let value = &inside[at..];
    let value = match value.chars().next()? {
        q @ ('"' | '\'') => value[1..].split(q).next()?,
        _ => value
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()?,
    };
    let mut out = String::new();
    let mut rest = value;
    while let Some(c) = rest.chars().next() {
        let (letter, len) = (c == '&')
            .then(|| entity(rest))
            .flatten()
            .unwrap_or((c, c.len_utf8()));
        out.push(letter);
        rest = &rest[len..];
    }
    Some(out.trim().to_string())
}

#[derive(Default)]
struct Reader {
    lines: Vec<Text>,
    line: Option<Text>,
    tagged: bool,
    /// How many of each style are open.
    open: [usize; 4],
    links: Vec<Option<String>>,
    lists: Vec<Kind>,
    heading: Option<Kind>,
    quote: usize,
    cell: bool,
    /// The number of the table the cell is in.
    table: Option<u32>,
    gone: Gone,
    block: bool,
    /// Whether the list item it is in has a line already.
    begun: Vec<bool>,
    space: bool,
}

impl Reader {
    fn style(&self) -> Style {
        let mut f = 0;
        for (open, (bit, _)) in self.open.iter().zip(&STYLES) {
            if *open > 0 {
                f |= bit;
            }
        }
        Style {
            f,
            a: self.links.last().cloned().flatten(),
            hold: None,
        }
    }

    fn start(&mut self) -> &mut Text {
        if self.line.is_none() {
            let list = self
                .lists
                .last()
                .copied()
                .filter(|_| !self.begun.is_empty());
            let cont = list.is_some() && self.begun.last() == Some(&true);
            if let Some(begun) = self.begun.last_mut() {
                *begun = true;
            }
            self.line = Some(Text {
                kind: if self.cell {
                    Kind::Cell
                } else if let Some(list) = list {
                    list
                } else if let Some(heading) = self.heading {
                    heading
                } else if self.quote > 0 {
                    Kind::Quote
                } else {
                    Kind::P
                },
                depth: if list.is_some() && !self.cell {
                    self.lists.len().min(9) as u8
                } else {
                    0
                },
                cont: cont && !self.cell,
                table: self.table,
                chars: Vec::new(),
            });
        }
        self.line.get_or_insert_default()
    }

    fn letter(&mut self, c: char) {
        if c == '\n' && !self.block && self.begun.is_empty() {
            return self.end_line();
        }
        if c.is_whitespace() {
            self.space = true;
            return;
        }
        // The page's sign for a picture is never the model's to write.
        if c.is_control() || c == HOLD {
            return;
        }
        self.put(c, None);
    }

    fn put(&mut self, c: char, hold: Option<u32>) {
        let style = self.style();
        let space = std::mem::take(&mut self.space) && self.line.is_some();
        let line = self.start();
        if space {
            // Between two styles, a space takes none that is not on both sides of it.
            let before = line
                .chars
                .last()
                .map(|(_, s)| s.clone())
                .unwrap_or_default();
            let both = Style {
                f: before.f & style.f,
                a: before.a.filter(|a| style.a.as_ref() == Some(a)),
                hold: None,
            };
            line.chars.push((' ', both));
        }
        line.chars.push((c, Style { hold, ..style }));
    }

    fn end_line(&mut self) {
        self.space = false;
        self.lines.extend(self.line.take());
    }

    fn tag(&mut self, name: &str, inside: &str) {
        self.tagged = true;
        let number = |name: &str| attribute(inside, name).and_then(|id| id.parse().ok());
        let (closes, name) = match name.strip_prefix('/') {
            Some(name) => (true, name),
            None => (false, name),
        };
        let mut style = |i: usize| {
            self.open[i] = if closes {
                self.open[i].saturating_sub(1)
            } else {
                self.open[i] + 1
            };
        };
        match name {
            "b" | "strong" => style(0),
            "i" | "em" => style(1),
            "u" => style(2),
            "s" => style(3),
            "a" if closes => {
                self.links.pop();
            }
            "a" => self.links.push(attribute(inside, "href")),
            "keep" => {
                if let Some(id) = number("id") {
                    self.put(HOLD, Some(id));
                }
            }
            "remove" => {
                // Its place says which words are beside it: it goes once the edits are made.
                if let Some(id) = number("id") {
                    self.gone.holds.insert(id);
                    self.put(HOLD, Some(id));
                }
                self.gone.tables.extend(number("table"));
            }
            "br" => self.end_line(),
            "ul" | "ol" => {
                self.end_line();
                if closes {
                    self.lists.pop();
                    self.begun.truncate(self.lists.len());
                } else {
                    let kind = if name == "ol" { Kind::Ol } else { Kind::Ul };
                    self.lists.push(kind);
                }
            }
            "li" => {
                self.end_line();
                self.begun.truncate(self.lists.len().saturating_sub(1));
                if !closes {
                    if self.lists.is_empty() {
                        self.lists.push(Kind::Ul);
                    }
                    self.begun.resize(self.lists.len() - 1, true);
                    self.begun.push(false);
                }
            }
            _ => {
                self.end_line();
                self.block = !closes;
                match name {
                    "blockquote" if closes => self.quote = self.quote.saturating_sub(1),
                    "blockquote" => self.quote += 1,
                    "cell" => {
                        self.cell = !closes;
                        self.table = number("table").filter(|_| !closes);
                    }
                    "p" | "div" => {}
                    heading => {
                        self.heading = (!closes).then_some(match heading {
                            "h1" => Kind::H1,
                            "h2" => Kind::H2,
                            _ => Kind::H3,
                        });
                    }
                }
            }
        }
    }
}

/// An answer without markup: its lines, as they are.
fn plain(answer: &str) -> Vec<Text> {
    answer
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut chars = Vec::new();
            let mut rest = line;
            while let Some(c) = rest.chars().next() {
                let (c, len) = (c == '&')
                    .then(|| entity(rest))
                    .flatten()
                    .unwrap_or((c, c.len_utf8()));
                if c != HOLD && !c.is_control() {
                    chars.push((c, Style::default()));
                }
                rest = &rest[len..];
            }
            Text {
                chars,
                ..Default::default()
            }
        })
        .collect()
}

/// How many letters a bullet or a number typed before a list's item takes: "- ", "1. ".
fn bullet(chars: &[(char, Style)]) -> usize {
    let at = |i: usize| chars.get(i).map(|(c, _)| *c);
    let digits = (0..3)
        .take_while(|i| at(*i).is_some_and(|c| c.is_ascii_digit()))
        .count();
    let sign = match at(digits) {
        Some('.' | ')') if digits > 0 => digits + 1,
        Some('-' | '*' | '•' | '–') if digits == 0 => 1,
        _ => return 0,
    };
    if at(sign) == Some(' ') { sign + 1 } else { 0 }
}

/// `**bold**`, as models write it whatever they are asked.
fn starred(mut line: Text) -> Text {
    let stars = |chars: &[(char, Style)], from: usize| {
        (from..chars.len().saturating_sub(1)).find(|i| chars[*i].0 == '*' && chars[i + 1].0 == '*')
    };
    while let Some(open) = stars(&line.chars, 0) {
        let Some(close) = stars(&line.chars, open + 2).filter(|close| *close > open + 2) else {
            break;
        };
        line.chars.drain(close..close + 2);
        line.chars.drain(open..open + 2);
        for (_, style) in &mut line.chars[open..close - 2] {
            style.f |= BOLD;
        }
    }
    line
}

/// An address without what people leave out when they type it.
fn bare(address: &str) -> Option<String> {
    let lower = address.trim().to_ascii_lowercase();
    let rest = ["https://", "http://", "mailto:"]
        .iter()
        .find_map(|scheme| lower.strip_prefix(scheme))?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let rest = rest.trim_end_matches('/');
    (rest.contains(['.', '@', ':']) || rest.starts_with("localhost")).then(|| rest.to_string())
}

/// Whether `address` is written in `text`, whole.
fn written(text: &str, address: &str) -> bool {
    let Some(address) = bare(address) else {
        return false;
    };
    let text = text.to_ascii_lowercase();
    text.match_indices(&address).any(|(at, _)| {
        let before = text[..at].trim_end_matches("www.").chars().next_back();
        let mut after = text[at + address.len()..].chars();
        let next = after.next();
        let more = next == Some('.') && after.next().is_some_and(char::is_alphanumeric);
        !before.is_some_and(|c| c.is_alphanumeric() || "-_.@".contains(c))
            && !more
            && !next.is_some_and(|c| c.is_alphanumeric() || "-_@".contains(c))
    })
}

/// Takes the links out of `lines` that go anywhere the message or the user's own words don't:
/// an address in the message's text has to be what the link says, too. `links` are the
/// message's, with what the model read for each (`sent_links`).
fn only_known_links(
    lines: &mut [Text],
    links: &HashMap<String, String>,
    message: &str,
    asked: &str,
) {
    for line in lines {
        let mut at = 0;
        while at < line.chars.len() {
            let Some(address) = line.chars[at].1.a.clone() else {
                at += 1;
                continue;
            };
            let run = line.chars[at..]
                .iter()
                .take_while(|(_, style)| style.a.as_ref() == Some(&address))
                .count();
            let says: String = line.chars[at..at + run].iter().map(|(c, _)| c).collect();
            let is = |link: &String| {
                *link == address || bare(link).is_some() && bare(link) == bare(&address)
            };
            let near = links.iter().find(|(link, sent)| is(link) || is(sent));
            let kept = match near {
                Some((link, _)) => Some(link.clone()),
                None => (written(asked, &address)
                    || written(message, &address) && written(&says, &address))
                .then_some(address),
            };
            for (_, style) in &mut line.chars[at..at + run] {
                style.a = kept.clone();
            }
            at += run;
        }
    }
}

/// A word, a space or a sign of a line: its text and where its letters are.
struct Token {
    text: String,
    line: usize,
    at: usize,
    len: usize,
}

fn is_word(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

fn tokens(text: &Text, line: usize) -> Vec<Token> {
    let whole = text.text();
    let mut at = 0;
    changes::words(&whole)
        .into_iter()
        .map(|word| {
            let len = word.chars().count();
            let token = Token {
                text: word.to_string(),
                line,
                at,
                len,
            };
            at += len;
            token
        })
        .collect()
}

/// The pairs of tokens both have, in order: as many words as can be, then spaces and signs.
fn common(a: &[Token], b: &[Token]) -> Result<Vec<(usize, usize)>, Unusable> {
    let same = |a: &Token, b: &Token| changes::same(&a.text, &b.text);
    let head = a.iter().zip(b).take_while(|(a, b)| same(a, b)).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(a, b)| same(a, b))
        .count();
    let (olds, news) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    if olds.len().saturating_mul(news.len()) > changes::LARGEST {
        return Err(Unusable::TooLong);
    }
    let wide = news.len() + 1;
    let mut best = vec![0u32; (olds.len() + 1) * wide];
    for i in (0..olds.len()).rev() {
        let weight = if is_word(&olds[i].text) { 4 } else { 1 };
        for j in (0..news.len()).rev() {
            let skip = best[(i + 1) * wide + j].max(best[i * wide + j + 1]);
            best[i * wide + j] = if same(&olds[i], &news[j]) {
                skip.max(best[(i + 1) * wide + j + 1] + weight)
            } else {
                skip
            };
        }
    }
    let mut pairs: Vec<(usize, usize)> = (0..head).map(|i| (i, i)).collect();
    let (mut i, mut j) = (0, 0);
    while i < olds.len() && j < news.len() {
        let here = best[i * wide + j];
        if same(&olds[i], &news[j]) && here > best[(i + 1) * wide + j].max(best[i * wide + j + 1]) {
            pairs.push((head + i, head + j));
            i += 1;
            j += 1;
        } else if here == best[(i + 1) * wide + j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    pairs.extend((0..tail).map(|i| (a.len() - tail + i, b.len() - tail + i)));
    Ok(pairs)
}

/// How many times each word is in `texts`.
fn bag<'a>(texts: impl IntoIterator<Item = &'a Text>) -> HashMap<String, usize> {
    let mut bag = HashMap::new();
    for text in texts {
        for word in changes::words(&text.text()) {
            if is_word(word) {
                *bag.entry(word.to_lowercase()).or_default() += 1;
            }
        }
    }
    bag
}

fn size(bag: &HashMap<String, usize>) -> usize {
    bag.values().sum()
}

fn shared(a: &HashMap<String, usize>, b: &HashMap<String, usize>) -> usize {
    a.iter()
        .map(|(word, n)| (*n).min(b.get(word).copied().unwrap_or(0)))
        .sum()
}

/// `a` without the words of `b`.
fn less(a: &HashMap<String, usize>, b: &HashMap<String, usize>) -> HashMap<String, usize> {
    a.iter()
        .map(|(word, n)| {
            (
                word.clone(),
                n.saturating_sub(b.get(word).copied().unwrap_or(0)),
            )
        })
        .collect()
}

/// Old lines and the new ones in their place, as ranges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Block {
    a: usize,
    b: usize,
    c: usize,
    d: usize,
}

impl Block {
    fn adds(&self) -> bool {
        self.a == self.b
    }
    fn removes(&self) -> bool {
        self.c == self.d
    }
    fn pair(&self) -> bool {
        self.b - self.a == 1 && self.d - self.c == 1
    }
    fn with(self, next: Block) -> Block {
        Block {
            a: self.a,
            b: next.b,
            c: self.c,
            d: next.d,
        }
    }
}

/// The most pairs of lines compared with each other.
const MOST_PAIRS: usize = 1_500_000;

struct Work<'a> {
    lines: &'a [Line],
    /// What the model was given of each, and where it starts in it.
    olds: Vec<Text>,
    starts: Vec<usize>,
    news: Vec<Text>,
    loose: bool,
    gone: Gone,
    /// The message's own links, which stay in the lines they are in: without the user's words
    /// for it, none goes onto others.
    settled_links: HashSet<String>,
}

/// The answer without the markers the text was sent between, which a model may copy.
fn unfenced(answer: &str) -> String {
    let marker = |line: &&str| {
        let line = line.trim();
        line.ends_with(">>>")
            && (line.starts_with("<<<NIMBRA-") || line.starts_with("<<<END NIMBRA-"))
    };
    let lines: Vec<&str> = answer.lines().filter(|line| !marker(line)).collect();
    lines.join("\n")
}

/// What turns `lines` into the model's `answer`, first to last. `asked` is what the user typed
/// to ask for it (without it, no picture or table goes), and `in_order` says that lines answer lines (a translation).
pub fn edits(
    lines: &[Line],
    answer: &str,
    asked: &str,
    in_order: bool,
) -> Result<Vec<Edit>, Unusable> {
    let answer = &unfenced(answer);
    let (olds, starts): (Vec<Text>, Vec<usize>) = lines.iter().map(given).unzip();
    let message: Vec<String> = olds.iter().map(Text::text).collect();
    let message = message.join("\n");
    let Answer {
        lines: mut news,
        loose,
        mut gone,
    } = read(answer, &format!("{message}\n{asked}"));
    if asked.trim().is_empty() {
        gone = Gone::default();
    }
    // Only what is there, and a table only when all of it is.
    let holds: HashSet<u32> = olds.iter().flat_map(Text::holds).collect();
    gone.holds.retain(|hold| holds.contains(hold));
    let tables: HashSet<u32> = (0..lines.len())
        .filter_map(|i| whole_table(lines, i))
        .collect();
    gone.tables.retain(|table| tables.contains(table));
    // A line with nothing in it but what goes, or was never there, is none.
    news.retain(|line| {
        !line.table.is_some_and(|table| gone.tables.contains(&table))
            && line.chars.iter().any(|(c, style)| match style.hold {
                Some(hold) => holds.contains(&hold) && !gone.holds.contains(&hold),
                None => !c.is_whitespace(),
            })
    });
    // An answer may take out all there was, when it says so.
    let nothing = gone.holds.is_empty() && gone.tables.is_empty();
    if nothing && !news.iter().any(|line| !line.text().trim().is_empty()) || olds.is_empty() {
        return Err(Unusable::Nothing);
    }
    let links = sent_links(lines);
    only_known_links(&mut news, &links, &message, asked);
    // Part of one line stays one line.
    if let [line] = lines
        && line.pinned()
        && news.len() > 1
    {
        let mut one = news.remove(0);
        for line in news.drain(..) {
            one.chars.push((' ', Style::default()));
            one.chars.extend(line.chars);
        }
        news.push(one);
    }
    let mut work = Work {
        lines,
        olds,
        starts,
        news,
        loose,
        gone,
        settled_links: if asked.trim().is_empty() {
            links.into_keys().collect()
        } else {
            HashSet::new()
        },
    };
    let blocks = work.aligned(in_order)?;
    work.settle_kinds(&blocks);
    work.settle_holds(&blocks)?;
    let blocks = work.grouped(blocks)?;
    // A line that went into another one takes its picture there.
    work.settle_holds(&blocks)?;
    work.made(&blocks)
}

impl Work<'_> {
    fn pinned(&self, a: usize, b: usize) -> bool {
        self.lines[a..b].iter().any(Line::pinned)
    }

    /// Whether line `i` is in a table that goes.
    fn in_gone_table(&self, i: usize) -> bool {
        let line = &self.lines[i];
        line.kind == Kind::Cell
            && line
                .within
                .is_some_and(|table| self.gone.tables.contains(&table))
    }

    /// Whether nothing of line `i` is left: it answers to no new line.
    fn goes(&self, i: usize) -> bool {
        let old = &self.olds[i];
        let mut seen = old.chars.iter().filter(|(c, _)| !c.is_whitespace());
        self.in_gone_table(i)
            || old.holds().count() > 0
                && seen.all(|(_, s)| s.hold.is_some_and(|hold| self.gone.holds.contains(&hold)))
    }

    /// The pictures of line `i` that go, each its own change.
    fn pictures(&self, i: usize) -> impl Iterator<Item = Edit> + '_ {
        let holds = self.olds[i].holds();
        holds
            .filter(|hold| self.gone.holds.contains(hold))
            .map(|hold| Edit::Picture { hold })
    }

    /// Which lines answer which.
    fn aligned(&self, in_order: bool) -> Result<Vec<Block>, Unusable> {
        let (n, m) = (self.olds.len(), self.news.len());
        let cell = |kind: Kind| kind == Kind::Cell;
        let mut out = Vec::new();
        if in_order && n == m {
            return Ok((0..n)
                .map(|i| Block {
                    a: i,
                    b: i + 1,
                    c: i,
                    d: i + 1,
                })
                .collect());
        }
        let alike = |i: usize, j: usize| {
            !self.goes(i)
                && self.olds[i].same_place(&self.news[j])
                && self.olds[i].text() == self.news[j].text()
        };
        let head = (0..n.min(m)).take_while(|i| alike(*i, *i)).count();
        let tail = (0..n.min(m) - head)
            .take_while(|i| alike(n - 1 - i, m - 1 - i))
            .count();
        let (w, h) = (m - head - tail, n - head - tail);
        if w.saturating_mul(h) > MOST_PAIRS {
            return Err(Unusable::TooLong);
        }
        let bags = |lines: &[Text]| -> Vec<HashMap<String, usize>> {
            lines.iter().map(|line| bag([line])).collect()
        };
        let old_bags = bags(&self.olds[head..n - tail]);
        let new_bags = bags(&self.news[head..m - tail]);
        let gone: Vec<bool> = (head..n - tail).map(|i| self.goes(i)).collect();
        let close = |i: usize, j: usize| -> f32 {
            let (old, new) = (&self.olds[head + i], &self.news[head + j]);
            if gone[i] {
                return 0.;
            }
            if cell(old.kind) != cell(new.kind) && !self.loose {
                return 0.;
            }
            let words = size(&old_bags[i]) + size(&new_bags[j]);
            let score = if words == 0 {
                f32::from(u8::from(old.text().trim() == new.text().trim()))
            } else {
                2. * shared(&old_bags[i], &new_bags[j]) as f32 / words as f32
            };
            if score < 0.34 {
                return 0.;
            }
            score + if old.same_place(new) { 0.05 } else { 0. }
        };
        let mut best = vec![0f32; (h + 1) * (w + 1)];
        let mut scores = vec![0f32; h * w];
        for i in (0..h).rev() {
            for j in (0..w).rev() {
                let score = close(i, j);
                scores[i * w + j] = score;
                let skip = best[(i + 1) * (w + 1) + j].max(best[i * (w + 1) + j + 1]);
                best[i * (w + 1) + j] = if score > 0. {
                    skip.max(best[(i + 1) * (w + 1) + j + 1] + score)
                } else {
                    skip
                };
            }
        }
        let mut pairs: Vec<(usize, usize)> = (0..head).map(|i| (i, i)).collect();
        let (mut i, mut j) = (0, 0);
        while i < h && j < w {
            let here = best[i * (w + 1) + j];
            let score = scores[i * w + j];
            if score > 0. && here == best[(i + 1) * (w + 1) + j + 1] + score {
                pairs.push((head + i, head + j));
                i += 1;
                j += 1;
            } else if here == best[(i + 1) * (w + 1) + j] {
                i += 1;
            } else {
                j += 1;
            }
        }
        pairs.extend((0..tail).map(|i| (n - tail + i, m - tail + i)));
        pairs.push((n, m));
        let (mut a, mut c) = (0, 0);
        for (i, j) in pairs {
            self.gap(a, i, c, j, &mut out);
            if i < n {
                out.push(Block {
                    a: i,
                    b: i + 1,
                    c: j,
                    d: j + 1,
                });
            }
            (a, c) = (i + 1, j + 1);
        }
        Ok(out)
    }

    /// Lines with nothing alike: one for one when there are as many, or else all together.
    fn gap(&self, mut a: usize, b: usize, mut c: usize, d: usize, out: &mut Vec<Block>) {
        let together = b - a != d - c && a < b && c < d && !(a..b).any(|i| self.goes(i));
        if together && !self.pinned(a, b) {
            return out.push(Block { a, b, c, d });
        }
        let cell = |i: usize, j: usize| {
            (self.olds[i].kind == Kind::Cell) == (self.news[j].kind == Kind::Cell) || self.loose
        };
        while a < b || c < d {
            let goes = a < b && self.goes(a);
            let both = a < b && c < d && !goes && cell(a, c);
            let old = both || (a < b && (goes || c == d || self.olds[a].kind == Kind::Cell));
            let new = both || !old;
            out.push(Block {
                a,
                b: a + usize::from(old),
                c,
                d: c + usize::from(new),
            });
            a += usize::from(old);
            c += usize::from(new);
        }
    }

    /// Lines that can't change what they are stay it, and so do those of a plain answer.
    fn settle_kinds(&mut self, blocks: &[Block]) {
        for block in blocks.iter().filter(|block| block.pair()) {
            if self.loose || self.pinned(block.a, block.b) {
                self.keep_place(block.a, block.c);
            }
            if self.loose && self.olds[block.a].kind.is_list() {
                let typed = bullet(&self.news[block.c].chars);
                if bullet(&self.olds[block.a].chars) == 0 {
                    self.news[block.c].chars.drain(..typed);
                }
            }
        }
    }

    fn keep_place(&mut self, old: usize, new: usize) {
        let old = &self.olds[old];
        let new = &mut self.news[new];
        (new.kind, new.depth, new.cont) = (old.kind, old.depth, old.cont);
    }

    /// Every picture stays in the lines it was in, once: put back after the word it followed.
    /// So do those that go, until the edits are made: they leave the words around them alone.
    fn settle_holds(&mut self, blocks: &[Block]) -> Result<(), Unusable> {
        for block in blocks {
            let olds = &self.olds[block.a..block.b];
            let mut missing: Vec<u32> = olds.iter().flat_map(Text::holds).collect();
            for new in &mut self.news[block.c..block.d] {
                new.chars.retain(|(_, style)| {
                    let Some(hold) = style.hold else {
                        return true;
                    };
                    let at = missing.iter().position(|id| *id == hold);
                    at.map(|at| missing.remove(at)).is_some()
                });
            }
            if missing.is_empty() || block.removes() {
                continue;
            }
            let old: Vec<Token> = (block.a..block.b)
                .flat_map(|i| tokens(&self.olds[i], i))
                .collect();
            let new: Vec<Token> = (block.c..block.d)
                .flat_map(|i| tokens(&self.news[i], i))
                .collect();
            let pairs = common(&old, &new)?;
            // Last first, so the places before stay true.
            for (at, token) in old.iter().enumerate().rev() {
                let style = &self.olds[token.line].chars[token.at].1;
                if !style.hold.is_some_and(|id| missing.contains(&id)) {
                    continue;
                }
                let style = style.clone();
                let before = pairs.iter().rev().find(|(i, _)| *i < at);
                let (line, to) = before.map_or((block.c, 0), |(_, j)| {
                    (new[*j].line, new[*j].at + new[*j].len)
                });
                let chars = &mut self.news[line].chars;
                let blank = |chars: &[(char, Style)], at: Option<usize>| {
                    at.and_then(|at| chars.get(at))
                        .is_some_and(|(c, _)| c.is_whitespace())
                };
                let old = &self.olds[token.line].chars;
                let (before, after) = (blank(chars, to.checked_sub(1)), blank(chars, Some(to)));
                let between = blank(old, token.at.checked_sub(1)) && blank(old, Some(token.at + 1));
                chars.insert(to, (HOLD, style));
                // The two spaces around it became one with it left out.
                if between && before != after {
                    chars.insert(to + usize::from(before), (' ', Style::default()));
                }
            }
        }
        // Added lines have none of their own.
        Ok(())
    }

    /// Whether what lines are, or how many, changes.
    fn structural(&self, block: &Block) -> bool {
        !block.pair() || !self.olds[block.a].same_place(&self.news[block.c])
    }

    /// The lines of what line `i` is in.
    fn around(&self, i: usize) -> Option<(usize, usize)> {
        let within = self.lines[i].within?;
        let inside = |line: &Line| line.within == Some(within);
        let from = i - self.lines[..i]
            .iter()
            .rev()
            .take_while(|l| inside(l))
            .count();
        let to = i + self.lines[i..].iter().take_while(|l| inside(l)).count();
        Some((from, to))
    }

    /// Whether `block` changes only whole items beside each other, of one list or quote.
    fn local(&self, block: &Block) -> bool {
        let olds = &self.lines[block.a..block.b];
        let Some(first) = olds.first() else {
            return true;
        };
        let like =
            |kind: Kind, depth: u8, cont: bool| (kind, depth) == (first.kind, first.depth) && !cont;
        olds.iter().all(|line| {
            line.within == first.within && line.solo && like(line.kind, line.depth, line.cont)
        }) && self.news[block.c..block.d]
            .iter()
            .all(|new| like(new.kind, new.depth, new.cont))
    }

    /// The lists and quotes `block` would leave half changed: how far it has to go for none.
    fn reach(&self, block: &Block) -> Block {
        let mut wide = *block;
        if self.structural(block) && !block.adds() && !self.local(block) {
            for i in [block.a, block.b - 1] {
                if let Some((from, to)) = self.around(i) {
                    wide.a = wide.a.min(from);
                    wide.b = wide.b.max(to);
                }
            }
        }
        if block.adds()
            && block.a > 0
            && block.a < self.lines.len()
            && self.lines[block.a].within.is_some()
            && self.lines[block.a - 1].within == self.lines[block.a].within
            && self.beside(block).is_none()
            && let Some((from, to)) = self.around(block.a)
        {
            wide.a = from;
            wide.b = to;
        }
        wide
    }

    /// Whether `block` can be made as it is: no list left half changed.
    fn fits(&self, block: &Block) -> bool {
        let whole = |line: &Line| line.within.is_none() || line.whole;
        block.adds()
            || !self.structural(block)
            || self.local(block)
            || self.reach(block) == *block && self.lines[block.a..block.b].iter().all(whole)
    }

    /// The item added ones go beside, in its own list.
    fn beside(&self, block: &Block) -> Option<Place> {
        let news = &self.news[block.c..block.d];
        let like = |i: usize| {
            let line = &self.lines[i];
            line.solo
                && line.within.is_some()
                && line.kind != Kind::Cell
                && news
                    .iter()
                    .all(|new| (new.kind, new.depth, new.cont) == (line.kind, line.depth, false))
        };
        let place = |line: usize, after: bool| Place {
            line,
            after,
            outside: false,
        };
        if block.a > 0 && like(block.a - 1) {
            return Some(place(block.a - 1, true));
        }
        (block.a < self.lines.len() && like(block.a)).then(|| place(block.a, false))
    }

    /// Puts together what is one change: a line taken apart, the items of a new list.
    fn grouped(&self, blocks: Vec<Block>) -> Result<Vec<Block>, Unusable> {
        let mut blocks = blocks;
        loop {
            let mut next: Vec<Block> = Vec::with_capacity(blocks.len());
            for block in &blocks {
                match next.last_mut() {
                    Some(last) if self.one(last, block) => *last = last.with(*block),
                    _ => next.push(*block),
                }
            }
            // A list half changed goes whole, when all of it can.
            let wide = next.iter().map(|block| (block, self.reach(block)));
            let reach = wide
                .filter(|(block, wide)| *block != wide)
                .map(|(_, wide)| wide)
                .find(|wide| {
                    self.lines[wide.a..wide.b].iter().all(|line| line.whole)
                        && !self.pinned(wide.a, wide.b)
                });
            if let Some(wide) = reach {
                let touched = |block: &Block| {
                    if block.adds() {
                        block.a > wide.a && block.a < wide.b
                    } else {
                        block.a < wide.b && block.b > wide.a
                    }
                };
                let from = next.iter().position(touched);
                let to = next.iter().rposition(touched);
                if let (Some(from), Some(to)) = (from, to)
                    && from < to
                {
                    let one = next[from].with(next[to]);
                    next.splice(from..=to, [one]);
                }
            }
            if next == blocks {
                return Ok(blocks);
            }
            blocks = next;
        }
    }

    /// Whether `x` and the block after it are one change.
    fn one(&self, x: &Block, y: &Block) -> bool {
        let table = |b: &Block| b.removes() && self.in_gone_table(b.a);
        if table(x) && table(y) {
            return self.lines[x.a].within == self.lines[y.a].within;
        }
        if self.pinned(x.a, x.b) || self.pinned(y.a, y.b) {
            return false;
        }
        let list = |i: usize| self.news[i].kind.is_list();
        if x.adds() && y.adds() {
            return list(x.d - 1) == list(y.c);
        }
        if x.removes() && y.removes() {
            return self.lines[x.a].within == self.lines[y.a].within;
        }
        if self.structural(x)
            && self.structural(y)
            && !x.removes()
            && !y.removes()
            && list(x.d - 1)
            && list(y.c)
        {
            return true;
        }
        // Words that went from one to the other.
        let olds = |b: &Block| bag(&self.olds[b.a..b.b]);
        let news = |b: &Block| bag(&self.news[b.c..b.d]);
        let went = |some: &Block, other: &Block| {
            let (words, left) = if some.adds() && !other.adds() {
                (news(some), less(&olds(other), &news(other)))
            } else if some.removes() && !other.removes() {
                (olds(some), less(&news(other), &olds(other)))
            } else {
                return false;
            };
            size(&words) > 0 && 2 * shared(&words, &left) >= size(&words)
        };
        went(x, y) || went(y, x)
    }

    /// The edits that make `blocks`.
    fn made(&mut self, blocks: &[Block]) -> Result<Vec<Edit>, Unusable> {
        let mut out = Vec::new();
        let mut split = Vec::new();
        for block in blocks {
            // What a list of which only part was selected can't take: line by line, then.
            if !self.fits(block) {
                let (mut a, mut c) = (block.a, block.c);
                while a < block.b || c < block.d {
                    let (old, new) = (a < block.b, c < block.d);
                    if old && new {
                        self.keep_place(a, c);
                    }
                    split.push(Block {
                        a,
                        b: a + usize::from(old),
                        c,
                        d: c + usize::from(new),
                    });
                    a += usize::from(old);
                    c += usize::from(new);
                }
            } else {
                split.push(*block);
            }
        }
        let removed: Vec<Block> = split.iter().filter(|b| b.removes()).copied().collect();
        for block in split {
            if block.adds() {
                out.extend(self.added(&block, &removed)?);
            } else if block.removes() {
                out.extend(self.removed(&block));
            } else if !self.structural(&block) {
                let changed = self.changed(block.a, block.c)?;
                // One made again is made without them.
                if !matches!(changed, Some(Edit::Content { .. })) {
                    out.extend(self.pictures(block.a));
                }
                out.extend(changed);
            } else {
                out.push(Edit::Lines {
                    from: block.a,
                    to: block.b,
                    place: None,
                    news: self.news_of(&block)?,
                });
            }
        }
        Ok(out)
    }

    fn removed(&self, block: &Block) -> Vec<Edit> {
        let lines = block.a..block.b;
        let all = Edit::Lines {
            from: block.a,
            to: block.b,
            place: None,
            news: Vec::new(),
        };
        if lines.clone().all(|i| self.in_gone_table(i)) {
            return vec![all];
        }
        let stays = |hold: u32| !self.gone.holds.contains(&hold);
        let kept = self.olds[lines.clone()]
            .iter()
            .any(|old| old.holds().any(stays));
        let line = &self.lines[block.a];
        // Only the selected part of a line goes.
        let part = lines.len() == 1 && line.sel.is_some();
        if part && !kept && !line.fixed && line.kind != Kind::Cell {
            return vec![Edit::Content {
                line: block.a,
                segs: self.whole_line(block.a, Vec::new()),
            }];
        }
        if part || kept || self.pinned(block.a, block.b) || !self.fits(block) {
            return lines.flat_map(|i| self.pictures(i)).collect();
        }
        vec![all]
    }

    fn added(&self, block: &Block, removed: &[Block]) -> Result<Option<Edit>, Unusable> {
        let (at, last) = (block.a, self.lines.len() - 1);
        let within = |i: usize| self.lines[i].within;
        let inside = at > 0 && at <= last && within(at).is_some() && within(at - 1) == within(at);
        // Nothing goes between two cells of a table, nor is a cell added.
        let cells = inside && self.lines[at].kind == Kind::Cell;
        if cells
            || self.news[block.c..block.d]
                .iter()
                .any(|n| n.kind == Kind::Cell)
        {
            return Ok(None);
        }
        let place = self.beside(block).unwrap_or(Place {
            line: at.saturating_sub(1),
            after: at > 0,
            outside: true,
        });
        // One with only a picture that is somewhere else already.
        let empty = |new: &Text| new.text().trim().is_empty();
        if self.news[block.c..block.d].iter().all(empty) {
            return Ok(None);
        }
        // Lines moved from elsewhere keep their look.
        let words = bag(&self.news[block.c..block.d]);
        let from = removed.iter().find(|gone| {
            let old = bag(&self.olds[gone.a..gone.b]);
            size(&old) > 0 && 10 * shared(&old, &words) >= 3 * (size(&old) + size(&words))
        });
        let (a, b) = from.map_or((0, 0), |gone| (gone.a, gone.b));
        Ok(Some(Edit::Lines {
            from: at,
            to: at,
            place: Some(place),
            news: self.news_of(&Block { a, b, ..*block })?,
        }))
    }

    /// `segs` without the pictures that go.
    fn left(&self, mut segs: Vec<Seg>) -> Vec<Seg> {
        let goes = |seg: &Seg| seg.hold.is_some_and(|hold| self.gone.holds.contains(&hold));
        segs.retain(|seg| !goes(seg));
        segs
    }

    /// What `block` becomes.
    fn news_of(&self, block: &Block) -> Result<Vec<NewLine>, Unusable> {
        let lines = self.lines_of(block)?.into_iter();
        let left = lines.map(|line| NewLine {
            segs: self.left(line.segs),
            ..line
        });
        Ok(left.collect())
    }

    /// The new lines of `block`, their words taken from its old ones where they are the same.
    fn lines_of(&self, block: &Block) -> Result<Vec<NewLine>, Unusable> {
        let old: Vec<Token> = (block.a..block.b)
            .flat_map(|i| tokens(&self.olds[i], i))
            .collect();
        let new: Vec<Token> = (block.c..block.d)
            .flat_map(|i| tokens(&self.news[i], i))
            .collect();
        let mut from = vec![None; new.len()];
        for (i, j) in common(&old, &new)? {
            from[j] = Some(&old[i]);
        }
        let mut lines: Vec<NewLine> = self.news[block.c..block.d]
            .iter()
            .map(|new| NewLine {
                kind: new.kind,
                depth: new.depth,
                cont: new.cont,
                segs: Vec::new(),
            })
            .collect();
        for (token, from) in new.iter().zip(from) {
            let segs = &mut lines[token.line - block.c].segs;
            self.segs(token, from, block, segs);
        }
        Ok(lines)
    }

    /// Whether `address` is a link of the message from somewhere else than `block`.
    fn stray(&self, address: &String, block: &Block) -> bool {
        let here = |old: &Text| old.chars.iter().any(|(_, s)| s.a.as_ref() == Some(address));
        self.settled_links.contains(address) && !self.olds[block.a..block.b].iter().any(here)
    }

    /// Adds the pieces of a new token of `block`, which is `from` the message or not.
    fn segs(&self, token: &Token, from: Option<&Token>, block: &Block, out: &mut Vec<Seg>) {
        let new = &self.news[token.line].chars[token.at..token.at + token.len];
        let Some(from) = from else {
            for (c, style) in new {
                let seg = Seg {
                    t: c.to_string(),
                    f: style.f,
                    a: style.a.clone().filter(|a| !self.stray(a, block)),
                    hold: style.hold,
                    new: style.hold.is_none(),
                    ..Default::default()
                };
                match out.last_mut() {
                    Some(last)
                        if last.line.is_none()
                            && last.hold.is_none()
                            && seg.hold.is_none()
                            && (last.f, &last.a) == (seg.f, &seg.a) =>
                    {
                        last.t.push(*c)
                    }
                    _ => out.push(seg),
                }
            }
            return;
        };
        let old = &self.olds[from.line].chars;
        let before: usize = old[..from.at].iter().map(|(c, _)| c.len_utf16()).sum();
        let mut at = self.starts[from.line] + before;
        for (i, (c, was)) in old[from.at..from.at + from.len].iter().enumerate() {
            let now = &new[i.min(new.len() - 1)].1;
            let mut style = self.style(was, now, c.is_whitespace());
            if was.a.is_none() && style.a.as_ref().is_some_and(|a| self.stray(a, block)) {
                style.a = None;
            }
            let n = c.len_utf16();
            let seg = Seg {
                line: Some(from.line),
                at,
                n,
                f: style.f,
                a: style.a.clone(),
                hold: style.hold,
                new: !c.is_whitespace() && (style.f, &style.a) != (was.f, &was.a),
                ..Default::default()
            };
            match out.last_mut() {
                Some(last)
                    if last.line == seg.line
                        && last.at + last.n == at
                        && last.hold.is_none()
                        && seg.hold.is_none()
                        && last.new == seg.new
                        && (last.f, &last.a) == (seg.f, &seg.a) =>
                {
                    last.n += n
                }
                _ => out.push(seg),
            }
            at += n;
        }
    }

    /// The style a word of the message has in the answer. Its link can go, but not elsewhere,
    /// except to an address the user gave.
    fn style(&self, was: &Style, now: &Style, space: bool) -> Style {
        let mut style = now.clone();
        style.hold = was.hold;
        if self.loose {
            style.f |= was.f;
            style.a = was.a.clone();
        }
        let elsewhere = |a: &String| {
            let ours = |link: &String| {
                self.lines
                    .iter()
                    .any(|line| line.runs.iter().any(|run| run.a.as_ref() == Some(link)))
            };
            was.a.as_ref().is_some_and(|was| was != a) && ours(a)
        };
        if style.a.as_ref().is_some_and(elsewhere) {
            style.a = was.a.clone();
        }
        // A picture's own link and bold are not the answer's to say, nor is what a space is in.
        if was.hold.is_some() || (space && style.a.is_some() == was.a.is_some()) {
            (style.f, style.a) = (was.f, was.a.clone());
        }
        style
    }

    /// What `segs` is, of a whole line of which only a part was selected.
    fn whole_line(&self, line: usize, segs: Vec<Seg>) -> Vec<Seg> {
        let Some((from, to)) = self.lines[line].sel else {
            return segs;
        };
        let mut out = Vec::new();
        let mut rest = Vec::new();
        let mut at = 0;
        for run in &self.lines[line].runs {
            let end = at + run.t.encode_utf16().count();
            for (list, start, stop) in [(&mut out, at, end.min(from)), (&mut rest, at.max(to), end)]
            {
                if start < stop {
                    list.push(Seg {
                        line: Some(line),
                        at: start,
                        n: stop - start,
                        f: run.f,
                        a: run.a.clone(),
                        hold: run.hold,
                        ..Default::default()
                    });
                }
            }
            at = end;
        }
        out.extend(segs);
        out.extend(rest);
        out
    }

    /// A line that stays the one it is: its words, each on its own, unless most of them are
    /// not the same, or are to look different.
    fn changed(&self, i: usize, j: usize) -> Result<Option<Edit>, Unusable> {
        let (old, new) = (tokens(&self.olds[i], i), tokens(&self.news[j], j));
        let pairs = common(&old, &new)?;
        let count = |tokens: &[Token]| tokens.iter().filter(|t| is_word(&t.text)).count();
        let both = pairs.iter().filter(|(i, _)| is_word(&old[*i].text)).count();
        let (most, least) = (count(&old).max(count(&new)), count(&old).min(count(&new)));
        let few =
            most == 1 || (both > 0 && (most < 4 || 2 * both >= most || 10 * both >= 9 * least));
        let made = self.lines_of(&Block {
            a: i,
            b: i + 1,
            c: j,
            d: j + 1,
        })?;
        let segs: Vec<Seg> = made.into_iter().flat_map(|line| line.segs).collect();
        let fixed = self.lines[i].fixed || self.lines[i].kind == Kind::Cell;
        let changes = changes::changes(&self.olds[i].text(), &self.news[j].text())
            .ok_or(Unusable::TooLong)?;
        let right = self.gives(i, &changes, &segs, !fixed);
        // A picture on its own has no words to count.
        if right && (few || fixed || changes.is_empty()) {
            let changes: Vec<Change> = changes
                .into_iter()
                .map(|change| Change {
                    at: change.at + self.starts[i],
                    ..change
                })
                .collect();
            return Ok((!changes.is_empty()).then_some(Edit::Words { line: i, changes }));
        }
        Ok((!fixed).then(|| Edit::Content {
            line: i,
            segs: self.whole_line(i, self.left(segs)),
        }))
    }

    /// Whether `changes` alone make line `i` what `segs` say, its styles too: what a change
    /// puts in looks like the first letter it takes out, or the one before it.
    fn gives(&self, i: usize, changes: &[Change], segs: &[Seg], styles: bool) -> bool {
        let mut chars: Vec<(char, Style)> = Vec::new();
        let mut at = 0;
        let old = &self.olds[i].chars;
        for change in changes {
            let from = change.at + change.skip;
            let mut look = None;
            let mut place = 0;
            // What is only added goes into the words before it, or else those after: not into
            // a picture.
            let end = |c: &char| c.len_utf16();
            let (mut before, mut next) = (None, None);
            for (c, style) in old {
                if place + end(c) == from {
                    before = Some(style);
                } else if place == from {
                    next = Some(style);
                }
                if place >= at && place < from {
                    chars.push((*c, style.clone()));
                }
                if place < from || (change.cut > 0 && place == from) || look.is_none() {
                    look = Some(style.clone());
                }
                if place >= from && place < from + change.cut && style.hold.is_some() {
                    return false;
                }
                place += c.len_utf16();
            }
            if change.cut == 0 {
                let words = |style: &&Style| style.hold.is_none();
                match before.filter(words).or(next.filter(words)) {
                    Some(style) => look = Some(style.clone()),
                    None => return false,
                }
            }
            let look = Style {
                hold: None,
                ..look.unwrap_or_default()
            };
            chars.extend(change.put.chars().map(|c| (c, look.clone())));
            at = from + change.cut;
        }
        let mut place = 0;
        for (c, style) in old {
            if place >= at {
                chars.push((*c, style.clone()));
            }
            place += c.len_utf16();
        }
        let wanted = segs.iter().flat_map(|seg| {
            let text = match seg.line {
                Some(_) => {
                    let mut place = self.starts[i];
                    old.iter()
                        .map(|(c, _)| {
                            let here = place;
                            place += c.len_utf16();
                            (here, *c)
                        })
                        .filter(|(here, _)| (seg.at..seg.at + seg.n).contains(here))
                        .map(|(_, c)| c)
                        .collect()
                }
                None => seg.t.clone(),
            };
            text.chars().map(move |c| (c, seg)).collect::<Vec<_>>()
        });
        let mut wanted = wanted.filter(|(c, _)| !c.is_whitespace());
        let shown = chars.iter().filter(|(c, _)| !c.is_whitespace());
        for (c, style) in shown {
            let Some((want, seg)) = wanted.next() else {
                return false;
            };
            // A plain answer says nothing of how its new words look.
            let any = !styles || (self.loose && seg.line.is_none() && seg.f == 0);
            if want != *c
                || seg.hold != style.hold
                || !(any || (seg.f, &seg.a) == (style.f, &style.a))
            {
                return false;
            }
        }
        wanted.next().is_none()
    }
}

#[cfg(test)]
#[path = "rewrite_tests.rs"]
mod tests;

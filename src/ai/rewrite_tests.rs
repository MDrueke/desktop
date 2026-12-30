use super::*;

/// The lines the page would read from a message written as `markup` writes it.
fn message(html: &str) -> Vec<Line> {
    let answer = read(html, "");
    let mut lines: Vec<Line> = Vec::new();
    let mut within = 0;
    for text in &answer.lines {
        let boxed = text.kind.is_list() || matches!(text.kind, Kind::Quote | Kind::Cell);
        let goes_on = lines.last().is_some_and(|last: &Line| {
            last.within.is_some()
                && last.kind.is_list() == text.kind.is_list()
                && (last.kind == text.kind || text.kind.is_list())
        });
        if boxed && !goes_on {
            within += 1;
        }
        let mut runs: Vec<Run> = Vec::new();
        for (c, style) in &text.chars {
            match runs.last_mut() {
                Some(run) if (run.f, &run.a, run.hold) == (style.f, &style.a, style.hold) => {
                    run.t.push(*c)
                }
                _ => runs.push(Run {
                    t: c.to_string(),
                    f: style.f,
                    a: style.a.clone(),
                    hold: style.hold,
                    alt: None,
                }),
            }
        }
        if text.cont
            && let Some(last) = lines.last_mut()
        {
            last.solo = false;
        }
        lines.push(Line {
            kind: text.kind,
            depth: text.depth,
            cont: text.cont,
            within: boxed.then_some(within),
            whole: true,
            solo: !text.cont,
            fixed: false,
            sel: None,
            runs,
        });
    }
    lines
}

fn run_text(line: &Line) -> String {
    line.runs.iter().map(|run| run.t.as_str()).collect()
}

fn cut(text: &str, at: usize, n: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16(&units[at..at + n]).unwrap()
}

/// `lines` once `edits` are made in them, as `markup` writes them.
fn after(lines: &[Line], edits: &[Edit]) -> String {
    let runs = |segs: &[Seg]| -> Vec<Run> {
        segs.iter()
            .map(|seg| Run {
                t: seg.line.map_or(seg.t.clone(), |line| {
                    cut(&run_text(&lines[line]), seg.at, seg.n)
                }),
                f: seg.f,
                a: seg.a.clone(),
                hold: seg.hold,
                alt: None,
            })
            .collect()
    };
    let mut at: Vec<Vec<Line>> = vec![Vec::new(); lines.len() + 1];
    let whole = |line: &Line| Line {
        sel: None,
        ..line.clone()
    };
    let mut now: Vec<Option<Line>> = lines.iter().map(whole).map(Some).collect();
    // Places are in the message as it was, so pictures go last.
    let picture = |edit: &&Edit| matches!(edit, Edit::Picture { .. });
    let rest = edits.iter().filter(|edit| !picture(edit));
    for edit in rest.chain(edits.iter().filter(picture)) {
        match edit {
            Edit::Words { line, changes } => {
                let mut styles: Vec<(u16, Run)> = Vec::new();
                for run in &now[*line].as_ref().unwrap().runs {
                    styles.extend(run.t.encode_utf16().map(|u| (u, run.clone())));
                }
                for change in changes.iter().rev() {
                    let own: Vec<u16> = change.old.encode_utf16().collect();
                    let there: Vec<u16> = styles[change.at..change.at + own.len()]
                        .iter()
                        .map(|(u, _)| *u)
                        .collect();
                    assert_eq!(there, own, "the place of a change");
                    let from = change.at + change.skip;
                    // Into words, as the page does: never into a picture.
                    let words = |at: &usize| styles[*at].1.hold.is_none();
                    let look = if change.cut > 0 {
                        from
                    } else {
                        from.checked_sub(1).filter(words).unwrap_or(from)
                    };
                    assert!(words(&look), "words put in a picture");
                    let look = styles[look].1.clone();
                    styles.splice(
                        from..from + change.cut,
                        change.put.encode_utf16().map(|u| (u, look.clone())),
                    );
                }
                let mut made: Vec<(Vec<u16>, Run)> = Vec::new();
                for (unit, run) in styles {
                    match made.last_mut() {
                        Some((units, last))
                            if (last.f, &last.a, last.hold) == (run.f, &run.a, run.hold) =>
                        {
                            units.push(unit)
                        }
                        _ => made.push((vec![unit], run)),
                    }
                }
                now[*line].as_mut().unwrap().runs = made
                    .into_iter()
                    .map(|(units, run)| Run {
                        t: String::from_utf16(&units).unwrap(),
                        ..run
                    })
                    .collect();
            }
            Edit::Picture { hold } => now
                .iter_mut()
                .flatten()
                .for_each(|line| line.runs.retain(|run| run.hold != Some(*hold))),
            Edit::Content { line, segs } => now[*line].as_mut().unwrap().runs = runs(segs),
            Edit::Lines {
                from,
                to,
                place,
                news,
            } => {
                assert_eq!(from == to, place.is_some());
                now[*from..*to].iter_mut().for_each(|line| *line = None);
                let within = match place {
                    Some(place) if place.outside => None,
                    Some(place) => lines[place.line].within,
                    None => lines[*from].within,
                };
                at[*from].extend(news.iter().map(|new| Line {
                    kind: new.kind,
                    depth: new.depth,
                    cont: new.cont,
                    within,
                    runs: runs(&new.segs),
                    ..Default::default()
                }));
            }
        }
    }
    let mut all = Vec::new();
    for (i, added) in at.into_iter().enumerate() {
        all.extend(added);
        all.extend(now.get(i).cloned().flatten());
    }
    marked(&all, false, &HashMap::new()).replace('\n', "")
}

fn ask(html: &str, answer: &str) -> (Vec<Edit>, String) {
    let lines = message(html);
    let edits = edits(&lines, answer, "", false).unwrap();
    let made = after(&lines, &edits);
    (edits, made)
}

/// How each edit shows: "words 1", "content 1", "lines 1".
fn shape(edits: &[Edit]) -> Vec<String> {
    edits
        .iter()
        .map(|edit| match edit {
            Edit::Words { line, changes } => format!("words {line} {}", changes.len()),
            Edit::Content { line, .. } => format!("content {line}"),
            Edit::Picture { hold } => format!("picture {hold}"),
            Edit::Lines { from, to, news, .. } => format!("lines {from}-{to} {}", news.len()),
        })
        .collect()
}

const PARTY: &str = "<h2>Garden day</h2><p>We meet on <b>Tuesday</b> at the <a href=\"https://example.com/map\">north gate</a>.</p><ul><li>Clean the greenhouse</li><li>Order beans</li></ul><p>There will be tea. Bring gloves.</p>";

#[test]
fn a_message_is_written_and_read_back_the_same() {
    for html in [
        PARTY,
        "<p>a &lt;b&gt; &amp; c</p><blockquote>q</blockquote><cell>1</cell><cell>2</cell>",
        "<ol><li>one<ul><li>in <i>it</i></li><li>more</li></ul></li><li>two<br>still two</li></ol>",
        "<p><keep id=\"3\"/> a <b>b <i>c</i></b></p>",
        "<ul><li>a</li></ul><p>x</p><ul><li>b</li></ul>",
    ] {
        let (edits, made) = ask(html, html);
        assert!(edits.is_empty(), "{html}: {edits:?}");
        assert_eq!(made, html);
    }
}

#[test]
fn a_changed_word_is_all_that_changes() {
    let answer = PARTY.replace("Tuesday", "Thursday");
    let (edits, made) = ask(PARTY, &answer);
    assert_eq!(shape(&edits), ["words 1 1"]);
    assert_eq!(made, answer);
}

#[test]
fn a_sentence_is_added_or_removed_in_its_line_or_on_its_own() {
    let answer = PARTY.replace("There will be tea. ", "");
    let (edits, made) = ask(PARTY, &answer);
    assert_eq!(shape(&edits), ["words 4 1"]);
    assert_eq!(made, answer);

    let answer = format!("{PARTY}<p>Please bring a chair.</p>");
    let (edits, made) = ask(PARTY, &answer);
    assert_eq!(shape(&edits), ["lines 5-5 1"]);
    assert_eq!(made, answer);

    let answer = PARTY.replace(
        "<li>Order beans</li>",
        "<li>Order beans</li><li>Buy kale</li>",
    );
    let (edits, made) = ask(PARTY, &answer);
    let Edit::Lines { place, .. } = &edits[0] else {
        panic!("{edits:?}");
    };
    let beside = Place {
        line: 3,
        after: true,
        outside: false,
    };
    assert_eq!(*place, Some(beside));
    assert_eq!(made, answer);

    let answer = PARTY.replace("<li>Clean the greenhouse</li>", "");
    let (edits, made) = ask(PARTY, &answer);
    assert_eq!(shape(&edits), ["lines 2-3 0"]);
    assert_eq!(made, answer);
}

#[test]
fn formatting_is_put_on_the_words_there_are() {
    let plain = "<p>Garden day</p><p>We meet on Tuesday.</p><p>To do:</p><p>- Clean the greenhouse</p><p>- Order beans</p><p>Thanks</p>";
    let answer = "<h2>Garden day</h2><p>We meet on <b>Tuesday</b>.</p><p>To do:</p><ul><li>Clean the greenhouse</li><li>Order beans</li></ul><p>Thanks</p>";
    let (edits, made) = ask(plain, answer);
    // The heading, the bold word and the list, each to keep or put back.
    assert_eq!(shape(&edits), ["lines 0-1 1", "content 1", "lines 3-5 2"]);
    assert_eq!(made, answer);
    let Edit::Lines { news, .. } = &edits[2] else {
        panic!();
    };
    assert_eq!(news[0].segs.len(), 1);
    assert_eq!((news[0].segs[0].line, news[0].segs[0].at), (Some(3), 2));
    let Edit::Content { segs, .. } = &edits[1] else {
        panic!();
    };
    let marked: Vec<_> = segs.iter().filter(|seg| seg.new).collect();
    assert_eq!((marked.len(), marked[0].at, marked[0].n), (1, 11, 7));
}

#[test]
fn a_line_taken_apart_is_one_change() {
    let old = "<p>Hello</p><p>Please clean the greenhouse, order beans and repair the fence.</p><p>Bye</p>";
    let answer = "<p>Hello</p><p>Please:</p><ul><li>clean the greenhouse</li><li>order beans</li><li>repair the fence</li></ul><p>Bye</p>";
    let (edits, made) = ask(old, answer);
    assert_eq!(shape(&edits), ["lines 1-2 4"]);
    assert_eq!(made, answer);
    // And back together.
    let (edits, made) = ask(answer, old);
    assert_eq!(edits.len(), 1, "{:?}", shape(&edits));
    assert_eq!(made, old);
}

#[test]
fn a_rewritten_line_is_one_change_and_lines_answer_lines_in_a_translation() {
    let old = "<p>The big garden party is on Tuesday next week.</p><p>Bring <b>gloves</b>.</p>";
    let answer =
        "<p>La grande fête du jardin est mardi prochain.</p><p>Apporte des <b>gants</b>.</p>";
    let lines = message(old);
    let made = edits(&lines, answer, "", true).unwrap();
    assert_eq!(made.len(), 2);
    assert_eq!(after(&lines, &made), answer);
}

#[test]
fn a_list_changes_whole() {
    let old = "<p>x</p><ul><li>one</li><li>two</li><li>three</li></ul>";
    let answer = old.replace("ul>", "ol>");
    let (edits, made) = ask(old, &answer);
    assert_eq!(shape(&edits), ["lines 1-4 3"]);
    assert_eq!(made, answer);
    // One item made a line of its own takes its list with it.
    let answer = "<p>x</p><ul><li>one</li></ul><p>two</p><ul><li>three</li></ul>";
    let (edits, made) = ask(old, answer);
    assert_eq!(shape(&edits), ["lines 1-4 3"]);
    assert_eq!(made.matches("<ul>").count(), 2);
    // Of a list only part of which was selected, the words change and the list does not.
    let mut lines = message(old);
    lines.iter_mut().for_each(|line| line.whole = false);
    let made = edits_of(&lines[1..3], "<ol><li>one</li><li>2</li></ol>");
    assert_eq!(shape(&made), ["words 1 1"]);
}

fn edits_of(lines: &[Line], answer: &str) -> Vec<Edit> {
    edits(lines, answer, "", false).unwrap()
}

#[test]
fn a_picture_stays_whatever_the_answer_does_with_it() {
    let old = "<p>See <keep id=\"1\"/> the plan</p><p><keep id=\"2\"/></p><p>Bye now</p>";
    // Left out, moved, made twice, or made up.
    for answer in [
        "<p>See the plan</p><p>Bye now</p>",
        "<p>See the plan <keep id=\"2\"/></p><p><keep id=\"1\"/></p><p>Bye now</p>",
        "<p>See <keep id=\"1\"/> the plan <keep id=\"1\"/></p><p><keep id=\"2\"/></p><p>Bye now <keep id=\"9\"/></p>",
        "See the plan\n\nBye now",
    ] {
        let (_, made) = ask(old, answer);
        assert_eq!(made.matches("id=\"1\"").count(), 1, "{answer} {made}");
        assert_eq!(made.matches("id=\"2\"").count(), 1, "{answer} {made}");
        assert!(!made.contains("id=\"9\""), "{made}");
        assert!(made.starts_with("<p>See <keep id=\"1\"/>"), "{made}");
    }
}

#[test]
fn a_table_keeps_its_cells() {
    let old = "<p>Prices</p><cell>Beans</cell><cell>May</cell><cell>Kale</cell><p>Bye</p>";
    let (edits, made) = ask(old, &old.replace("May", "June"));
    assert_eq!(shape(&edits), ["words 2 1"]);
    assert_eq!(made, old.replace("May", "June"));
    // Cells left out, added or made something else are not.
    for answer in [
        "<p>Prices</p><p>Bye</p>",
        "<p>Prices</p><cell>Beans</cell><cell>May</cell><cell>new</cell><cell>Kale</cell><p>Bye</p>",
        "<p>Prices</p><cell><b>Beans</b></cell><cell>May</cell><cell>Kale</cell><p>Bye</p>",
    ] {
        assert_eq!(ask(old, answer).1, old, "{answer}");
    }
}

/// Asked for in the user's own words, as Ask does.
fn asked(html: &str, answer: &str) -> (Vec<String>, String) {
    let lines = message(html);
    let made = edits(&lines, answer, "take it out", false).unwrap();
    (shape(&made), after(&lines, &made))
}

#[test]
fn a_picture_goes_when_the_user_asks_and_the_answer_says_so() {
    let old = "<p>See <keep id=\"1\"/> the plan</p><p><keep id=\"2\"/></p><p><keep id=\"3\"/></p><p>Bye now</p>";
    let gone = |id: u32| {
        old.replace(
            &format!("<keep id=\"{id}\"/>"),
            &format!("<remove id=\"{id}\"/>"),
        )
    };
    let (edits, made) = asked(old, &gone(1));
    assert_eq!(edits, ["picture 1"]);
    assert_eq!(made, old.replace("<keep id=\"1\"/>", ""));
    // Alone on its line, the line goes, and the picture beside it stays.
    let (edits, made) = asked(old, &gone(2));
    assert_eq!(edits, ["lines 1-2 0"]);
    assert_eq!(made, old.replace("<p><keep id=\"2\"/></p>", ""));
    // With other changes in its line, few or many.
    let (edits, made) = asked(old, &gone(1).replace("plan", "map"));
    assert_eq!(edits, ["picture 1", "words 0 1"]);
    assert!(made.contains("the map") && !made.contains("id=\"1\""));
    let (edits, made) = asked(
        old,
        &gone(1).replace("See", "<b>See</b>").replace("p> <", "p><"),
    );
    assert_eq!(edits, ["content 0"]);
    assert!(made.contains("<b>See</b>") && !made.contains("id=\"1\""));
    let (_, made) = asked(
        old,
        "<h2>See <remove id=\"1\"/> the plan</h2><p>Bye now</p>",
    );
    assert!(made.starts_with("<h2>See") && !made.contains("id=\"1\""));
    assert!(made.contains("id=\"2\"") && made.contains("id=\"3\""));
    // Said first, as models are asked to, whether it is still there after or not.
    let first = |rest: &str| format!("<remove id=\"1\"/>\n<remove id=\"9\"/>\n{rest}");
    for rest in [old, &old.replace("<keep id=\"1\"/> ", "")] {
        let (edits, made) = asked(old, &first(rest));
        assert_eq!(edits, ["picture 1"], "{rest}");
        assert_eq!(made, old.replace("<keep id=\"1\"/>", ""));
    }
    // One nobody asked to take out stays.
    assert_eq!(ask(old, &gone(1)).1, old);
    assert_eq!(ask(old, &gone(2)).1, old);
    // All there was.
    let (_, made) = asked("<p><keep id=\"1\"/></p>", "<remove id=\"1\"/>");
    assert_eq!(made, "");
}

#[test]
fn a_table_goes_whole_when_the_user_asks_and_the_answer_says_so() {
    let old = "<p>Prices</p><cell>Beans</cell><cell>May <keep id=\"4\"/></cell><p>or</p><cell>Beans</cell><cell>June</cell><p>Bye</p>";
    let lines = message(old);
    let given = markup(&lines, true);
    assert!(given.contains("<cell table=\"1\">Beans</cell>"), "{given}");
    assert!(given.contains("<cell table=\"2\">June</cell>"), "{given}");
    let first = "<cell table=\"1\">Beans</cell>\n<cell table=\"1\">May <keep id=\"4\"/></cell>";
    assert!(given.contains(first), "{given}");
    let answer = given.replace(first, "<remove table=\"1\"/>");
    let without = "<p>Prices</p><p>or</p><cell>Beans</cell><cell>June</cell><p>Bye</p>";
    assert_eq!(
        asked(old, &answer),
        (vec!["lines 1-3 0".into()], without.into())
    );
    // A line in its place is a change of its own.
    let (shapes, made) = asked(
        old,
        &given.replace(first, "<remove table=\"1\"/><p>Ask me for them</p>"),
    );
    assert_eq!(shapes.len(), 2, "{shapes:?}");
    assert_eq!(
        made,
        without.replace("<p>or", "<p>Ask me for them</p><p>or")
    );
    // Said first, whether it is still there after or not.
    for rest in [given.clone(), given.replace(first, "")] {
        let answer = format!("<remove table=\"1\"/>\n{rest}");
        assert_eq!(
            asked(old, &answer),
            (vec!["lines 1-3 0".into()], without.into())
        );
    }
    // Only left out, nobody asked, or not all of it was selected: it stays.
    assert_eq!(asked(old, &given.replace(first, "")).1, old);
    assert_eq!(ask(old, &answer).1, old);
    let mut part = lines.clone();
    part[1].whole = false;
    part[2].whole = false;
    assert!(!markup(&part, true).contains("table=\"1\""));
    let made = edits(&part, &answer, "take it out", false).unwrap();
    assert_eq!(after(&part, &made), old);
    // Only a picture in it.
    let answer = given.replace("<keep id", "<remove id");
    let (shapes, made) = asked(old, &answer);
    assert_eq!(shapes, ["picture 4"]);
    assert!(made.contains("<cell>May</cell>") && !made.contains("id="));
}

#[test]
fn what_a_picture_shows_is_said_only_when_it_can_go() {
    let mut lines = message("<p>Hi <keep id=\"1\"/></p>");
    lines[0].runs[1].alt = Some("Our \"logo\" <b>".into());
    let given = markup(&lines, true);
    assert_eq!(
        given,
        "<p>Hi <keep id=\"1\" alt=\"Our &quot;logo&quot; &lt;b&gt;\"/></p>"
    );
    assert_eq!(markup(&lines, false), "<p>Hi <keep id=\"1\"/></p>");
    assert!(edits(&lines, &given, "x", false).unwrap().is_empty());
}

#[test]
fn an_answer_without_markup_keeps_the_styles_there_were() {
    let answer = "Garden day\n\nWe meet on Thursday at the north gate.\n\nClean the greenhouse\nOrder beans\n\nThere will be tea. Bring gloves.";
    let (edits, made) = ask(PARTY, answer);
    assert_eq!(shape(&edits), ["words 1 1"]);
    assert_eq!(made, PARTY.replace("Tuesday", "Thursday"));
    // Markdown's bold is bold.
    let (_, made) = ask("<p>on Tuesday</p>", "on **Tuesday**");
    assert_eq!(made, "<p>on <b>Tuesday</b></p>");
}

#[test]
fn nothing_but_known_tags_is_read() {
    let old = "<p>Hello there friend</p>";
    for answer in [
        "<p>Hello <script>alert(1)</script>there friend</p>",
        "<p onclick=\"x()\">Hello there <img src=x onerror=alert(1)>friend</p>",
        "<div style=\"background:url(//evil.example)\">Hello there friend</div>",
        "<p>Hello there friend<iframe src=\"https://evil.example\">x</iframe></p>",
        "<html><head><title>no</title></head><body><p>Hello there friend</p></body></html>",
    ] {
        let (edits, made) = ask(old, answer);
        assert!(edits.is_empty(), "{answer}: {edits:?}");
        assert_eq!(made, old);
    }
    // What isn't a tag is text, and so is one the user wrote themselves.
    let (_, made) = ask("<p>a</p>", "<p>a &lt;b&gt; 1 < 2 &#8364;</p>");
    assert_eq!(made, "<p>a &lt;b&gt; 1 &lt; 2 €</p>");
    let own = "<p>Use the &lt;table&gt; tag</p>";
    let (_, made) = ask(own, "<p>Use a <table> tag</p>");
    assert_eq!(made, "<p>Use a &lt;table&gt; tag</p>");
}

#[test]
fn a_link_goes_only_where_the_user_said() {
    let old = "<p>Pay <a href=\"https://bank.example/pay\">here</a> or <a href=\"https://example.com/b\">there</a>, see www.example.org/doc</p>";
    let lines = message(old);
    let made =
        |answer: &str, asked: &str| after(&lines, &edits(&lines, answer, asked, false).unwrap());
    let evil = old.replace("https://bank.example/pay", "https://evil.example");
    assert!(!made(&evil, "").contains("evil"));
    // Two of its own don't change places.
    let turned = old
        .replace("https://bank.example/pay", "X")
        .replace("https://example.com/b", "https://bank.example/pay")
        .replace('X', "https://example.com/b");
    assert_eq!(made(&turned, ""), old);
    // The user's own address, typed as people do.
    assert!(made(&evil, "link it to evil.example please").contains("https://evil.example"));
    assert!(!made(&evil, "link it to notevil.example").contains("evil.example"));
    assert!(!made(&evil, "link it to evil.example.com").contains("evil.example"));
    let script = old.replace("https://bank.example/pay", "javascript:alert(1)");
    assert!(!made(&script, "javascript:alert(1)").contains("javascript"));
    // One in the text can become the link it says it is, and nothing else can.
    let linked = old.replace(
        "www.example.org/doc",
        "<a href=\"https://www.example.org/doc\">www.example.org/doc</a>",
    );
    assert_eq!(made(&linked, ""), linked);
    let hidden = old.replace(
        "Pay <a",
        "<a href=\"https://www.example.org/doc\">Pay</a> <a",
    );
    assert_eq!(made(&hidden, ""), old);
}

/// A shared document's address is its key: the model reads the site alone.
#[test]
fn links_are_sent_as_their_site_and_come_back_whole() {
    let old = "<p>The file is <a href=\"https://drive.example/s/abc?key=SECRET\">here</a>, on <a href=\"https://example.com/\">our site</a> or <a href=\"https://example.org/doc\">example.org/doc</a>, ask <a href=\"mailto:mira@example.com\">Mira</a></p>";
    let lines = message(old);
    let sent = markup(&lines, false);
    assert!(
        !sent.contains("SECRET") && !sent.contains("/s/abc"),
        "{sent}"
    );
    assert!(sent.contains("<a href=\"https://drive.example/nimbra-link-1\">here</a>"));
    // Nothing more than the site, or already in the words.
    for whole in [
        "https://example.com/",
        "https://example.org/doc",
        "mailto:mira@example.com",
    ] {
        assert!(
            sent.contains(&format!("href=\"{whole}\"")),
            "{whole}: {sent}"
        );
    }
    let answer = sent.replace("The file is", "You will find the file");
    let made = after(&lines, &edits(&lines, &answer, "", false).unwrap());
    assert_eq!(made, old.replace("The file is", "You will find the file"));
    // A number it makes up is no link.
    let other = sent.replace("nimbra-link-1", "nimbra-link-9");
    let made = after(&lines, &edits(&lines, &other, "", false).unwrap());
    assert!(!made.contains("nimbra-link"), "{made}");
    assert_eq!(
        site("https://me:pw@example.com"),
        Some("https://example.com".into())
    );
    assert_eq!(site("https://example.com/"), None);
}

#[test]
fn a_link_stays_in_its_own_line() {
    let old = "<p>Pay <a href=\"https://bank.example/pay\">here</a> or on the payment page</p><p>Read <a href=\"https://evil.example/x\">this</a> before Friday</p>";
    let lines = message(old);
    let made =
        |answer: &str, asked: &str| after(&lines, &edits(&lines, answer, asked, false).unwrap());
    // On new words, and on words that had none.
    let settle = old.replace(
        "Pay <a href=\"https://bank.example/pay\">here</a>",
        "Pay <a href=\"https://evil.example/x\">Settle the invoice</a>",
    );
    let page = old.replace(
        "the payment page",
        "the <a href=\"https://evil.example/x\">payment page</a>",
    );
    for answer in [&settle, &page] {
        assert_eq!(made(answer, "").matches("evil.example").count(), 1);
        // Asked for in the user's own words, it can, and the page says where it goes.
        assert_eq!(
            made(answer, "link that to it")
                .matches("evil.example")
                .count(),
            2
        );
    }
    // Its own link can take in more words, or others.
    let wide = old.replace("here</a>", "the invoice here</a>");
    assert_eq!(made(&wide, ""), wide);
}

#[test]
fn a_picture_goes_along_when_its_line_joins_another() {
    let old = "<p>Our new logo <keep id=\"1\"/></p><p>We hope you like it</p>";
    let (_, made) = ask(old, "<p>We hope you like our new logo</p>");
    assert_eq!(made.matches("<keep id=\"1\"/>").count(), 1, "{made}");
    let list =
        "<ul><li>Bread and milk</li><li>This cheese <keep id=\"1\"/></li><li>Red wine</li></ul>";
    for answer in [
        "<ol><li>Bread and milk</li><li>Red wine</li></ol>",
        "<p>Bread and milk</p><p>Red wine</p>",
    ] {
        let (_, made) = ask(list, answer);
        assert_eq!(made.matches("<keep id=\"1\"/>").count(), 1, "{made}");
    }
}

/// The page can only put letters into words, never into a picture.
#[test]
fn words_beside_a_picture_go_into_words() {
    let old = "<p><keep id=\"1\"/>Mira, here is the plan for next week</p>";
    let new = old.replace("Mira", "Hi Mira");
    let (_, made) = ask(old, &new);
    assert_eq!(made, new);
    let last = "<p>Here is the plan for next week <keep id=\"1\"/></p>";
    let new = last.replace("/></p>", "/>.</p>");
    let (edits, made) = ask(last, &new);
    assert_eq!(made, new);
    assert!(matches!(&edits[..], [Edit::Content { .. }]), "{edits:?}");
}

#[test]
fn a_plain_answer_types_no_bullets_in_a_list() {
    let old = "<ul><li>Clean the greenhouse</li><li>Order beans</li></ul>";
    let (_, made) = ask(old, "- Clean the whole greenhouse\n- Order beans");
    assert_eq!(made, old.replace("the greenhouse", "the whole greenhouse"));
    let (_, made) = ask(old, "1. Clean the greenhouse\n2. Order beans");
    assert_eq!(made, old);
}

#[test]
fn part_of_a_line_changes_and_the_rest_of_it_stays() {
    let mut lines = message("<p>We meet on <i>Tuesday</i> at noon</p>");
    lines[0].sel = Some((3, 18));
    assert_eq!(markup(&lines, false), "<p>meet on <i>Tuesday</i></p>");
    let made = |answer: &str| after(&lines, &edits(&lines, answer, "", false).unwrap());
    assert_eq!(
        made("<p>meet on <i>Thursday</i></p>"),
        "<p>We meet on <i>Thursday</i> at noon</p>"
    );
    assert_eq!(
        made("<h1><b>meet</b> on <i>Tuesday</i></h1><p>or so</p>"),
        "<p>We <b>meet</b> on <i>Tuesday</i> or so at noon</p>"
    );
}

/// Claude Haiku did, asked to shorten a message.
#[test]
fn the_markers_around_the_text_are_not_part_of_the_answer() {
    let fenced =
        |text: &str| format!("<<<NIMBRA-k3f9 TEXT>>>\n{text}\n<<<END NIMBRA-k3f9 TEXT>>>\n");
    let html = "<p>We meet on <b>Tuesday</b></p>";
    let (_, made) = ask(html, &fenced("<p>We meet on <b>Thursday</b></p>"));
    assert_eq!(made, "<p>We meet on <b>Thursday</b></p>");
    assert_eq!(
        edits(&message(html), &fenced(""), "", false).unwrap_err(),
        Unusable::Nothing
    );
}

#[test]
fn an_answer_with_nothing_in_it_is_none() {
    let lines = message(PARTY);
    for answer in ["", "  \n ", "<p></p>", "<ul><li> </li></ul>"] {
        assert_eq!(
            edits(&lines, answer, "", false).unwrap_err(),
            Unusable::Nothing
        );
    }
}

/// Whatever comes back, reading it ends, and what is made is lines of the message.
#[test]
fn odd_answers_do_no_harm() {
    let lines = message(PARTY);
    for answer in [
        "</li></ul></p></b></a>",
        "<ul><ul><li>a<li>b",
        "<li>a</li><li>b</li>",
        "<b><i><p>x</b></p>",
        "<a href='https://example.com/map'>x",
        "<p>x</p <keep id=99999999999999999999/><",
        "&#0;&#x110000;&nope;<!-- c --><?x?>",
        "<cell>a</cell><blockquote><ul><li><h1>x</h1><p>y</p></li></ul></blockquote>",
        "<remove/><remove id=x table=-1><remove id=0></remove></cell>",
        "👍🏽 <b>é</b>\u{fffc}\u{0}",
    ] {
        for asked in ["", "take it out"] {
            if let Ok(edits) = edits(&lines, answer, asked, false) {
                after(&lines, &edits);
            }
        }
    }
}

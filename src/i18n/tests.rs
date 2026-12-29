//! Every language against English: the same messages, the same things filled in, each
//! one drawn without an error on every system, and every key the code draws in English.

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast;

use super::*;

/// A locale's messages and terms for `os`, each with the variables it fills in.
pub(crate) fn entries(language: Language, os: Os) -> BTreeMap<String, BTreeSet<String>> {
    let mut found = BTreeMap::new();
    for (name, text) in files(language, os) {
        let resource = fluent_syntax::parser::parse(text)
            .unwrap_or_else(|(_, errors)| panic!("{}/{name}.ftl: {errors:?}", language.id()));
        for entry in resource.body {
            let (id, value, attributes) = match entry {
                ast::Entry::Message(m) => (m.id.name.to_string(), m.value, m.attributes),
                ast::Entry::Term(t) => (format!("-{}", t.id.name), Some(t.value), t.attributes),
                _ => continue,
            };
            let mut variables = BTreeSet::new();
            if let Some(value) = &value {
                pattern_variables(value, &mut variables);
            }
            for attribute in &attributes {
                pattern_variables(&attribute.value, &mut variables);
            }
            assert!(
                found.insert(id.clone(), variables).is_none(),
                "{} defines {id} twice",
                language.id()
            );
        }
    }
    found
}

fn pattern_variables(pattern: &ast::Pattern<&str>, into: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_variables(expression, into);
        }
    }
}

fn expression_variables(expression: &ast::Expression<&str>, into: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Select { selector, variants } => {
            inline_variables(selector, into);
            for variant in variants {
                pattern_variables(&variant.value, into);
            }
        }
        ast::Expression::Inline(inline) => inline_variables(inline, into),
    }
}

fn inline_variables(inline: &ast::InlineExpression<&str>, into: &mut BTreeSet<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            into.insert(id.name.to_string());
        }
        ast::InlineExpression::Placeable { expression } => expression_variables(expression, into),
        _ => {}
    }
}

#[test]
fn english_has_every_message_on_every_system() {
    let keys: Vec<_> = Os::ALL
        .iter()
        .map(|os| entries(Language::English, *os))
        .collect();
    assert!(!keys[0].is_empty());
    for (os, these) in Os::ALL.iter().zip(&keys) {
        let names: BTreeSet<_> = these.keys().collect();
        let first: BTreeSet<_> = keys[0].keys().collect();
        assert_eq!(
            names, first,
            "platform/{os:?} defines other messages than macOS"
        );
    }
}

#[test]
fn no_language_has_a_message_english_lacks_or_fills_in_other_things() {
    for os in Os::ALL {
        let english = entries(Language::English, os);
        for language in Language::ALL {
            for (id, variables) in entries(language, os) {
                let Some(theirs) = english.get(&id) else {
                    panic!(
                        "{} has {id}, which English does not ({os:?})",
                        language.id()
                    );
                };
                // `$os` is given to every message, so any language may choose by it (a
                // term that can't fit each system's sentence) whether English does or not.
                let given = |all: &BTreeSet<String>| {
                    all.iter()
                        .filter(|v| *v != "os")
                        .cloned()
                        .collect::<BTreeSet<_>>()
                };
                assert_eq!(
                    given(&variables),
                    given(theirs),
                    "{} fills in other things in {id} than English",
                    language.id()
                );
            }
        }
    }
}

#[test]
fn every_message_draws_without_an_error_in_every_language_on_every_system() {
    for os in Os::ALL {
        let english = entries(Language::English, os);
        for language in Language::ALL {
            let bundle = bundle(language, os);
            for (id, variables) in &english {
                if id.starts_with('-') {
                    continue;
                }
                let Some(message) = bundle.get_message(id) else {
                    continue; // drawn in English
                };
                let Some(pattern) = message.value() else {
                    continue;
                };
                // Every count both singular and plural, every text something.
                for count in [0, 1, 2, 5, 21] {
                    let mut args = FluentArgs::new();
                    for variable in variables {
                        args.set(variable.as_str(), FluentValue::from(count));
                    }
                    // What `lookup` gives every message.
                    let name = match os {
                        Os::Mac => "macos",
                        Os::Windows => "windows",
                        Os::Linux => "linux",
                    };
                    args.set("os", FluentValue::from(name));
                    let mut errors = Vec::new();
                    let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
                    assert!(
                        errors.is_empty(),
                        "{} {id} ({os:?}): {errors:?}",
                        language.id()
                    );
                    assert!(!text.trim().is_empty(), "{} {id} is empty", language.id());
                }
            }
        }
    }
}

#[test]
fn no_message_has_a_dash_the_copy_never_uses() {
    for language in Language::ALL {
        for (name, text) in generated::sources(language.id()) {
            assert!(
                !text.contains('—'),
                "{}/{name}.ftl has an em dash",
                language.id()
            );
        }
    }
}

#[test]
fn every_key_the_code_draws_is_in_english() {
    let english = entries(Language::English, Os::CURRENT);
    let mut missing = BTreeSet::new();
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let mut from = 0;
        while let Some(at) = text[from..].find("t!(\"").map(|at| from + at) {
            from = at + 4;
            // `t!` itself, not the end of `format!` or `print!`.
            let before = text[..at].chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let key = &text[from..from + text[from..].find('"').unwrap()];
            if !english.contains_key(key) && key != "key" {
                missing.insert(format!("{key} ({})", file.display()));
            }
        }
    }
    assert!(missing.is_empty(), "not in en-US: {missing:#?}");
}

fn rust_files(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_language_has_each_systems_words() {
    for language in Language::ALL {
        let names: Vec<_> = generated::sources(language.id())
            .iter()
            .map(|(n, _)| *n)
            .collect();
        for os in Os::ALL {
            assert!(
                names.contains(&os.file()),
                "{} lacks {}.ftl",
                language.id(),
                os.file()
            );
        }
    }
}

#[test]
fn a_system_locale_finds_the_closest_language() {
    assert_eq!(closest("de_AT.UTF-8"), Some(Language::German));
    assert_eq!(closest("pt-PT"), Some(Language::PortuguesePortugal));
    assert_eq!(closest("pt_BR"), Some(Language::PortugueseBrazil));
    assert_eq!(closest("pt"), Some(Language::PortugueseBrazil));
    assert_eq!(closest("en-GB"), Some(Language::English));
    assert_eq!(closest("sq-AL"), Some(Language::Albanian));
    assert_eq!(closest("it_CH"), Some(Language::Italian));
    assert_eq!(closest("ja-JP"), Some(Language::Japanese));
    assert_eq!(closest("nb-NO"), Some(Language::Norwegian));
    assert_eq!(closest("nn_NO"), Some(Language::Norwegian));
    assert_eq!(closest("zh-Hans-CN"), Some(Language::ChineseSimplified));
    assert_eq!(closest("zh-Hant-HK"), Some(Language::ChineseTraditional));
    assert_eq!(closest("zh_TW.UTF-8"), Some(Language::ChineseTraditional));
    assert_eq!(closest("zh-SG"), Some(Language::ChineseSimplified));
    assert_eq!(closest("zh"), Some(Language::ChineseSimplified));
    assert_eq!(closest("el-GR"), Some(Language::Greek));
    assert_eq!(closest("hu_HU"), Some(Language::Hungarian));
    assert_eq!(closest("ar-EG"), None);
    assert_eq!(closest("C"), None);
    assert_eq!(resolve(Some("fr")), Language::French);
}

#[test]
fn a_count_is_grouped_as_each_language_writes_it() {
    let grouped = number_in;
    assert_eq!(grouped(Language::English, 999), "999");
    assert_eq!(grouped(Language::English, 1_234_567), "1,234,567");
    assert_eq!(grouped(Language::German, 4120), "4.120");
    assert_eq!(grouped(Language::PortugueseBrazil, 4120), "4.120");
    assert_eq!(grouped(Language::French, 4120), "4\u{202f}120");
    assert_eq!(grouped(Language::Albanian, 4120), "4\u{a0}120");
    assert_eq!(grouped(Language::Italian, 4120), "4.120");
    // Four digits stay whole in Spanish and European Portuguese.
    assert_eq!(grouped(Language::Spanish, 4120), "4120");
    assert_eq!(grouped(Language::Spanish, 41_200), "41.200");
    assert_eq!(grouped(Language::PortuguesePortugal, 41_200), "41\u{a0}200");
    assert_eq!(grouped(Language::Polish, 4120), "4120");
    assert_eq!(grouped(Language::Polish, 41_200), "41\u{a0}200");
    assert_eq!(grouped(Language::Dutch, 4120), "4.120");
    assert_eq!(grouped(Language::Russian, 4120), "4\u{a0}120");
    assert_eq!(grouped(Language::Japanese, 4120), "4,120");
    assert_eq!(grouped(Language::Finnish, 4120), "4\u{a0}120");
    assert_eq!(grouped(Language::Romanian, 4120), "4.120");
}

#[test]
fn capitals_drop_greek_accents_and_keep_the_rest() {
    assert_eq!(upper("Σήμερα"), "ΣΗΜΕΡΑ");
    assert_eq!(upper("Αυτή την εβδομάδα"), "ΑΥΤΗ ΤΗΝ ΕΒΔΟΜΑΔΑ");
    assert_eq!(upper("διϊστάμενος ΐ ΰ"), "ΔΙΪΣΤΑΜΕΝΟΣ Ϊ Ϋ");
    assert_eq!(upper("Aujourd’hui à Málaga"), "AUJOURD’HUI À MÁLAGA");
    assert_eq!(upper("Сегодня"), "СЕГОДНЯ");
}

#[test]
fn a_decimal_takes_each_languages_mark() {
    assert_eq!(tenths_in(Language::English, 353.94), "353.9");
    assert_eq!(tenths_in(Language::Japanese, 353.94), "353.9");
    assert_eq!(tenths_in(Language::French, 353.94), "353,9");
    assert_eq!(tenths_in(Language::Danish, 4.), "4,0");
}

#[test]
fn a_dotted_i_keeps_its_dot_in_turkish_capitals_only() {
    let turkish = |text| upper_in(Language::Turkish, text);
    assert_eq!(turkish("Bir ileti taşı"), "BİR İLETİ TAŞI");
    assert_eq!(turkish("ılık"), "ILIK");
    // Names that aren't Turkish keep their letters, with what follows them in Turkish.
    assert_eq!(turkish("Gmail’inkini kullan"), "GMAIL’İNKİNİ KULLAN");
    for language in Language::ALL {
        if language != Language::Turkish {
            assert_eq!(upper_in(language, "ileti"), "ILETI", "{}", language.id());
        }
    }
}

#[test]
fn a_count_picks_the_right_words() {
    set(Language::English);
    let one = lookup("count-conversations", Some(&args(1)));
    let many = lookup("count-conversations", Some(&args(3)));
    assert_eq!(
        (one.as_ref(), many.as_ref()),
        ("1 conversation", "3 conversations")
    );
}

fn args(n: i32) -> FluentArgs<'static> {
    let mut args = FluentArgs::new();
    args.set("n", FluentValue::from(n));
    args
}

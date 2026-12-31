//! What Nimbra says, in the language picked in Settings › General › Language, or the
//! system's. Every user-visible text is a Fluent message in `locales/<id>/<area>.ftl`
//! (English, `en-US`, has them all), drawn with `t!("key")` or `t!("key", n = count)`. A
//! message a language lacks is drawn in English; a key English lacks, as the key itself.
//!
//! `locales/<id>/platform/{macos,windows,linux}.ftl` hold the words that name the computer
//! ("this Mac", the Keychain, ⌘) as terms (`-device`, `-secrets`, `-mod`), and the few
//! messages that read differently on each system: only this system's are loaded.
//!
//! Translate when drawing, never into a stored field: a language picked in Settings then
//! redraws every window in it (`set`, then a refresh).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use gpui::SharedString;
use unic_langid::{LanguageIdentifier, langid};

pub use fluent_bundle::FluentArgs;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

/// The message `key` in the language shown, with `name = value` filled in.
macro_rules! t {
    ($key:literal) => {
        $crate::i18n::lookup($key, None)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $(args.set(stringify!($name), $crate::i18n::Value::value($value));)+
        $crate::i18n::lookup($key, Some(&args))
    }};
}

/// The languages Nimbra speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Language {
    English,
    German,
    French,
    Spanish,
    Italian,
    PortugueseBrazil,
    PortuguesePortugal,
    Albanian,
    Dutch,
    Danish,
    Swedish,
    Norwegian,
    Polish,
    Czech,
    Turkish,
    Russian,
    Ukrainian,
    Japanese,
    Korean,
    ChineseSimplified,
    ChineseTraditional,
    Finnish,
    Hungarian,
    Romanian,
    Greek,
}

impl Language {
    pub const ALL: [Language; 25] = [
        Language::English,
        Language::German,
        Language::French,
        Language::Spanish,
        Language::Italian,
        Language::PortugueseBrazil,
        Language::PortuguesePortugal,
        Language::Albanian,
        Language::Dutch,
        Language::Danish,
        Language::Swedish,
        Language::Norwegian,
        Language::Polish,
        Language::Czech,
        Language::Turkish,
        Language::Russian,
        Language::Ukrainian,
        Language::Japanese,
        Language::Korean,
        Language::ChineseSimplified,
        Language::ChineseTraditional,
        Language::Finnish,
        Language::Hungarian,
        Language::Romanian,
        Language::Greek,
    ];

    /// Its folder under `locales/`, and what `Settings::language` keeps.
    pub fn id(self) -> &'static str {
        match self {
            Language::English => "en-US",
            Language::German => "de",
            Language::French => "fr",
            Language::Spanish => "es",
            Language::PortugueseBrazil => "pt-BR",
            Language::PortuguesePortugal => "pt-PT",
            Language::Albanian => "sq",
            Language::Italian => "it",
            Language::Dutch => "nl",
            Language::Danish => "da",
            Language::Swedish => "sv",
            Language::Norwegian => "nb",
            Language::Polish => "pl",
            Language::Czech => "cs",
            Language::Turkish => "tr",
            Language::Russian => "ru",
            Language::Ukrainian => "uk",
            Language::Japanese => "ja",
            Language::Korean => "ko",
            Language::ChineseSimplified => "zh-Hans",
            Language::ChineseTraditional => "zh-Hant",
            Language::Finnish => "fi",
            Language::Hungarian => "hu",
            Language::Romanian => "ro",
            Language::Greek => "el",
        }
    }

    /// Its name in itself, as the Language setting lists it.
    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "Deutsch",
            Language::French => "Français",
            Language::Spanish => "Español",
            Language::PortugueseBrazil => "Português (Brasil)",
            Language::PortuguesePortugal => "Português (Portugal)",
            Language::Albanian => "Shqip",
            Language::Italian => "Italiano",
            Language::Dutch => "Nederlands",
            Language::Danish => "Dansk",
            Language::Swedish => "Svenska",
            Language::Norwegian => "Norsk bokmål",
            Language::Polish => "Polski",
            Language::Czech => "Čeština",
            Language::Turkish => "Türkçe",
            Language::Russian => "Русский",
            Language::Ukrainian => "Українська",
            Language::Japanese => "日本語",
            Language::Korean => "한국어",
            Language::ChineseSimplified => "简体中文",
            Language::ChineseTraditional => "繁體中文",
            Language::Finnish => "Suomi",
            Language::Hungarian => "Magyar",
            Language::Romanian => "Română",
            Language::Greek => "Ελληνικά",
        }
    }

    /// Its name in English, which writing help's list of languages is also searched by.
    pub fn english(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "German",
            Language::French => "French",
            Language::Spanish => "Spanish",
            Language::PortugueseBrazil => "Portuguese (Brazil)",
            Language::PortuguesePortugal => "Portuguese (Portugal)",
            Language::Albanian => "Albanian",
            Language::Italian => "Italian",
            Language::Dutch => "Dutch",
            Language::Danish => "Danish",
            Language::Swedish => "Swedish",
            Language::Norwegian => "Norwegian Bokmål",
            Language::Polish => "Polish",
            Language::Czech => "Czech",
            Language::Turkish => "Turkish",
            Language::Russian => "Russian",
            Language::Ukrainian => "Ukrainian",
            Language::Japanese => "Japanese",
            Language::Korean => "Korean",
            Language::ChineseSimplified => "Chinese (Simplified)",
            Language::ChineseTraditional => "Chinese (Traditional)",
            Language::Finnish => "Finnish",
            Language::Hungarian => "Hungarian",
            Language::Romanian => "Romanian",
            Language::Greek => "Greek",
        }
    }

    /// Its locale, for plurals and for dates (`when.rs`).
    pub fn tag(self) -> LanguageIdentifier {
        match self {
            Language::English => langid!("en-US"),
            Language::German => langid!("de"),
            Language::French => langid!("fr"),
            Language::Spanish => langid!("es"),
            Language::PortugueseBrazil => langid!("pt-BR"),
            Language::PortuguesePortugal => langid!("pt-PT"),
            Language::Albanian => langid!("sq"),
            Language::Italian => langid!("it"),
            Language::Dutch => langid!("nl"),
            Language::Danish => langid!("da"),
            Language::Swedish => langid!("sv"),
            Language::Norwegian => langid!("nb"),
            Language::Polish => langid!("pl"),
            Language::Czech => langid!("cs"),
            Language::Turkish => langid!("tr"),
            Language::Russian => langid!("ru"),
            Language::Ukrainian => langid!("uk"),
            Language::Japanese => langid!("ja"),
            Language::Korean => langid!("ko"),
            Language::ChineseSimplified => langid!("zh-Hans"),
            Language::ChineseTraditional => langid!("zh-Hant"),
            Language::Finnish => langid!("fi"),
            Language::Hungarian => langid!("hu"),
            Language::Romanian => langid!("ro"),
            Language::Greek => langid!("el"),
        }
    }

    pub fn from_id(id: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|language| language.id() == id)
    }

    /// The first of the system's preferred languages Nimbra speaks, else English.
    pub fn detect() -> Language {
        sys_locale::get_locales()
            .find_map(|locale| closest(&locale))
            .unwrap_or(Language::English)
    }
}

/// The language a system locale ("pt_PT.UTF-8", "de-AT", "en") is closest to, if any.
fn closest(locale: &str) -> Option<Language> {
    let locale = locale.split(['.', '@']).next()?.replace('_', "-");
    let parsed: LanguageIdentifier = locale.parse().ok()?;
    let language = parsed.language.as_str();
    let region = parsed.region.map(|region| region.as_str().to_string());
    match language {
        "en" => Some(Language::English),
        "de" => Some(Language::German),
        "fr" => Some(Language::French),
        "es" => Some(Language::Spanish),
        // Portugal's own; anywhere else (Brazil, a bare "pt") Brazil's, the most spoken.
        "pt" if region.as_deref() == Some("PT") => Some(Language::PortuguesePortugal),
        "pt" => Some(Language::PortugueseBrazil),
        "sq" => Some(Language::Albanian),
        "it" => Some(Language::Italian),
        "nl" => Some(Language::Dutch),
        "da" => Some(Language::Danish),
        "sv" => Some(Language::Swedish),
        // Bokmål, and Nynorsk and a bare "no", whose readers read Bokmål.
        "nb" | "nn" | "no" => Some(Language::Norwegian),
        "pl" => Some(Language::Polish),
        "cs" => Some(Language::Czech),
        "tr" => Some(Language::Turkish),
        "ru" => Some(Language::Russian),
        "uk" => Some(Language::Ukrainian),
        "ja" => Some(Language::Japanese),
        "ko" => Some(Language::Korean),
        "fi" => Some(Language::Finnish),
        "hu" => Some(Language::Hungarian),
        "ro" => Some(Language::Romanian),
        "el" => Some(Language::Greek),
        // By its script when the locale names one ("zh-Hant-TW"), else by where: Taiwan,
        // Hong Kong and Macau write Traditional, everywhere else Simplified.
        "zh" => Some(
            match parsed.script.map(|script| script.as_str().to_string()) {
                Some(script) if script == "Hant" => Language::ChineseTraditional,
                Some(script) if script == "Hans" => Language::ChineseSimplified,
                _ if matches!(region.as_deref(), Some("TW" | "HK" | "MO")) => {
                    Language::ChineseTraditional
                }
                _ => Language::ChineseSimplified,
            },
        ),
        _ => None,
    }
}

/// The language for `Settings::language`: the one kept, or the system's when none is (or
/// it is one this version does not speak).
pub fn resolve(id: Option<&str>) -> Language {
    id.and_then(Language::from_id)
        .unwrap_or_else(Language::detect)
}

static ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// The language shown now.
pub fn language() -> Language {
    Language::ALL[ACTIVE.load(Ordering::Relaxed)]
}

/// Shows `language` from the next drawing on.
pub fn set(language: Language) {
    ACTIVE.store(language as usize, Ordering::Relaxed);
}

/// `text` in capitals, for the headings drawn in them: as `to_uppercase`, except that Greek
/// drops its accents in capitals ("Σήμερα" is "ΣΗΜΕΡΑ", never "ΣΉΜΕΡΑ"), as Greek
/// typography and every Greek interface do, and that in Turkish i is İ, not the I that is
/// ı's capital ("İLETİ").
pub fn upper(text: &str) -> String {
    upper_in(language(), text)
}

/// `text` in capitals as `language` writes them (`upper`): English's for a person's name,
/// which keeps its own letters in Turkish.
pub fn upper_in(language: Language, text: &str) -> String {
    // The names a Turkish text has that aren't Turkish words: "GMAIL’DEN", not "GMAİL’DEN".
    const NAMES: [&str; 4] = ["Nimbra", "Gmail", "Microsoft", "iCloud"];
    let text = if language == Language::Turkish {
        text.split_inclusive(' ')
            .map(|word| match NAMES.iter().find(|n| word.starts_with(**n)) {
                Some(name) => format!("{name}{}", word[name.len()..].replace('i', "İ")),
                None => word.replace('i', "İ"),
            })
            .collect()
    } else {
        text.to_string()
    };
    let mut out = String::with_capacity(text.len());
    for c in text.to_uppercase().chars() {
        match c {
            'Ά' => out.push('Α'),
            'Έ' => out.push('Ε'),
            'Ή' => out.push('Η'),
            'Ί' => out.push('Ι'),
            'Ό' => out.push('Ο'),
            'Ύ' => out.push('Υ'),
            'Ώ' => out.push('Ω'),
            // The acute that `to_uppercase` leaves on ΐ and ΰ (as Ϊ́, Ϋ́), after a Greek
            // letter only: a Latin letter keeps its accent.
            '\u{301}'
                if out
                    .chars()
                    .last()
                    .is_some_and(|last| matches!(last, '\u{308}' | 'Ͱ'..='Ͽ')) => {}
            c => out.push(c),
        }
    }
    // What is left of ΐ and ΰ, as the single letters Ϊ and Ϋ.
    out.replace("Ι\u{308}", "Ϊ").replace("Υ\u{308}", "Ϋ")
}

/// `text` with its first letter a capital, as the start of a sentence.
pub fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| upper(first.encode_utf8(&mut [0; 4])) + chars.as_str())
        .unwrap_or_default()
}

/// A count with its thousands grouped the way the language shown writes them: 4120 is
/// "4,120" in English, "4.120" in German, "4 120" in French. Spanish, European
/// Portuguese and Polish leave a four-digit number whole, as their style guides (and CLDR)
/// do.
pub fn number(n: u64) -> String {
    number_in(language(), n)
}

/// A number to one decimal, with the mark the language shown writes: "353.9", "353,9".
pub fn tenths(n: f64) -> String {
    tenths_in(language(), n)
}

fn tenths_in(language: Language, n: f64) -> String {
    let shown = format!("{n:.1}");
    match language {
        Language::English
        | Language::Japanese
        | Language::Korean
        | Language::ChineseSimplified
        | Language::ChineseTraditional => shown,
        _ => shown.replace('.', ","),
    }
}

fn number_in(language: Language, n: u64) -> String {
    let (mark, from) = match language {
        Language::English => (",", 4),
        Language::German | Language::Italian | Language::PortugueseBrazil => (".", 4),
        Language::Spanish => (".", 5),
        Language::PortuguesePortugal => ("\u{a0}", 5),
        Language::French => ("\u{202f}", 4),
        Language::Albanian => ("\u{a0}", 4),
        Language::Dutch => (".", 4),
        Language::Danish => (".", 4),
        Language::Swedish => ("\u{a0}", 4),
        Language::Norwegian => ("\u{a0}", 4),
        Language::Polish => ("\u{a0}", 5),
        Language::Czech => ("\u{a0}", 4),
        Language::Turkish => (".", 4),
        Language::Russian => ("\u{a0}", 4),
        Language::Ukrainian => ("\u{a0}", 4),
        Language::Japanese => (",", 4),
        Language::Korean => (",", 4),
        Language::ChineseSimplified => (",", 4),
        Language::ChineseTraditional => (",", 4),
        Language::Finnish => ("\u{a0}", 4),
        Language::Hungarian => ("\u{a0}", 4),
        Language::Romanian => (".", 4),
        Language::Greek => (".", 4),
    };
    let digits = n.to_string();
    if digits.len() < from {
        return digits;
    }
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(mark);
        }
        out.push(digit);
    }
    out
}

/// The system Nimbra runs on, whose `platform/<os>.ftl` is loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

impl Os {
    #[cfg(test)]
    pub const ALL: [Os; 3] = [Os::Mac, Os::Windows, Os::Linux];

    pub const CURRENT: Os = if cfg!(target_os = "macos") {
        Os::Mac
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else {
        Os::Linux
    };

    fn file(self) -> &'static str {
        match self {
            Os::Mac => "platform/macos",
            Os::Windows => "platform/windows",
            Os::Linux => "platform/linux",
        }
    }
}

type Bundle = FluentBundle<FluentResource>;

/// Each language's messages for this system, parsed the first time they are needed: a run
/// parses the language shown and English.
static BUNDLES: [OnceLock<Bundle>; Language::ALL.len()] =
    [const { OnceLock::new() }; Language::ALL.len()];

/// Keys English lacks that were already reported, so a key drawn every frame says so once.
static UNKNOWN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// What `t!` fills a message with.
pub trait Value<'a> {
    fn value(self) -> FluentValue<'a>;
}

macro_rules! numbers {
    ($($kind:ty),*) => {
        $(impl<'a> Value<'a> for $kind {
            fn value(self) -> FluentValue<'a> {
                FluentValue::from(self)
            }
        })*
    };
}
numbers!(i32, i64, u16, u32, u64, usize, f32, f64);

impl<'a> Value<'a> for &'a str {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> Value<'a> for &'a String {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.as_str())
    }
}

impl<'a> Value<'a> for String {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> Value<'a> for &'a SharedString {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.as_ref())
    }
}

impl<'a> Value<'a> for SharedString {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.to_string())
    }
}

/// What every message is given as `$os` ("macos", "windows" or "linux"), for a sentence
/// that reads differently on each system: `{ $os -> [macos] … [windows] … *[linux] … }`.
pub fn os() -> &'static str {
    match Os::CURRENT {
        Os::Mac => "macos",
        Os::Windows => "windows",
        Os::Linux => "linux",
    }
}

/// The message `key` in the language shown (`t!`), else in English, else the key. One about
/// the star says flag where it is one (`flags`).
pub fn lookup(key: &str, args: Option<&FluentArgs>) -> SharedString {
    let key = crate::flags::said(key);
    let text = looked_up(key, args);
    #[cfg(test)]
    said::note(&text, key, args);
    text
}

/// What each text shown was made of, for the user flows (`flow_tests`): what the app keeps
/// as it was first said (a notice) can then be said in the other languages it is drawn in.
#[cfg(test)]
pub mod said {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// What each text was made of: several messages may read the same.
    type Said = HashMap<String, Vec<(String, Vec<(String, FluentValue<'static>)>)>>;
    thread_local! {
        static SAID: RefCell<Option<Said>> = const { RefCell::new(None) };
        static IN: std::cell::Cell<Option<Language>> = const { std::cell::Cell::new(None) };
    }

    /// Notes what is said in `language` on this thread from now on.
    pub fn listen(language: Language) {
        IN.set(Some(language));
        SAID.with_borrow_mut(|said| *said = Some(Said::new()));
    }

    pub(super) fn note(text: &str, key: &str, args: Option<&FluentArgs>) {
        if IN.get() != Some(language()) {
            return;
        }
        SAID.with_borrow_mut(|said| {
            let Some(said) = said else { return };
            if !said.contains_key(text) {
                said.insert(text.into(), Vec::new());
            }
            let Some(made) = said.get_mut(text) else {
                return;
            };
            if made.iter().all(|(known, _)| known != key) {
                let args = args.into_iter().flat_map(|args| args.iter());
                let args = args.map(|(name, value)| (name.to_string(), value.clone().into_owned()));
                made.push((key.into(), args.collect()));
            }
        });
    }

    /// `text`, said in the language noted (`listen`), in the one shown now.
    pub fn again(text: &str) -> SharedString {
        again_of(text, "")
    }

    /// The same, where several messages read as `text`: the one whose key starts so.
    pub fn again_of(text: &str, start: &str) -> SharedString {
        let made = SAID.with_borrow(|said| {
            let made = said.as_ref()?.get(text)?;
            let meant = made.iter().find(|(key, _)| key.starts_with(start));
            meant.or(made.first()).cloned()
        });
        let Some((key, args)) = made else {
            // Two sentences put one after the other.
            let is_said = |text: &str| {
                SAID.with_borrow(|said| said.as_ref().is_some_and(|said| said.contains_key(text)))
            };
            let two = text
                .match_indices(". ")
                .map(|(at, _)| (&text[..at + 1], &text[at + 2..]))
                .find(|(one, other)| is_said(one) && is_said(other));
            return match two {
                Some((one, other)) => format!("{} {}", again(one), again(other)).into(),
                None => text.to_string().into(),
            };
        };
        let mut given = FluentArgs::new();
        for (name, value) in args {
            let value = match value {
                FluentValue::String(words) => FluentValue::from(again(&words).to_string()),
                other => other,
            };
            given.set(name, value);
        }
        looked_up(&key, Some(&given))
    }
}

fn looked_up(key: &str, args: Option<&FluentArgs>) -> SharedString {
    let mut given = FluentArgs::new();
    given.set("os", FluentValue::from(os()));
    for (name, value) in args.into_iter().flat_map(|args| args.iter()) {
        given.set(name.to_string(), value.clone());
    }
    let args = Some(&given);
    let shown = language();
    if let Some(text) = format(shown, key, args) {
        return text;
    }
    if shown != Language::English
        && let Some(text) = format(Language::English, key, args)
    {
        return text;
    }
    if let Ok(mut unknown) = UNKNOWN.lock()
        && unknown.insert(key.to_string())
    {
        eprintln!("nimbra: no English for the message {key}");
    }
    SharedString::from(key.to_string())
}

/// The message `key` in `language` itself, without falling back to another; given `$os`,
/// as `lookup` gives every message.
pub fn lookup_in(language: Language, key: &str) -> Option<SharedString> {
    let mut given = FluentArgs::new();
    given.set("os", FluentValue::from(os()));
    format(language, key, Some(&given))
}

fn format(language: Language, key: &str, args: Option<&FluentArgs>) -> Option<SharedString> {
    let bundle = BUNDLES[language as usize].get_or_init(|| bundle(language, Os::CURRENT));
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, args, &mut errors);
    for error in &errors {
        eprintln!("nimbra: the message {key} in {}: {error}", language.id());
    }
    // The bundles live as long as the app: a message without arguments is shared as is.
    Some(match text {
        Cow::Borrowed(text) => SharedString::new_static(text),
        Cow::Owned(text) => SharedString::from(text),
    })
}

/// `language`'s files for `os`: every file outside `platform/`, and that system's.
fn files(language: Language, os: Os) -> impl Iterator<Item = (&'static str, &'static str)> {
    generated::sources(language.id())
        .iter()
        .copied()
        .filter(move |(name, _)| !name.starts_with("platform/") || *name == os.file())
}

fn bundle(language: Language, os: Os) -> Bundle {
    let mut bundle = FluentBundle::new_concurrent(vec![language.tag()]);
    // No invisible direction marks around what is filled in: none of these languages is
    // written right to left, and the marks would show in plain-text places (menus).
    bundle.set_use_isolating(false);
    for (name, text) in files(language, os) {
        let resource = match FluentResource::try_new(text.to_string()) {
            Ok(resource) => resource,
            Err((resource, errors)) => {
                for error in errors {
                    eprintln!("nimbra: {}/{name}.ftl: {error}", language.id());
                }
                resource
            }
        };
        if let Err(errors) = bundle.add_resource(resource) {
            for error in errors {
                eprintln!("nimbra: {}/{name}.ftl: {error}", language.id());
            }
        }
    }
    bundle
}

#[cfg(test)]
pub(crate) mod tests;

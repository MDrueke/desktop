//! A theme as JSON, to share the colours of Settings › Appearance › Colors: what Copy puts
//! on the clipboard, and what Paste reads back. It is the shape the custom colours are saved
//! in (`CustomColors`), with a name:
//!
//! ```json
//! { "name": "Nord", "light": { "background": "#eceff4", … }, "dark": { … } }
//! ```

use serde::Serialize;
use serde_json::{Map, Value};

use crate::settings::{CustomColors, CustomPalette, ThemeColors};

/// The most a pasted theme may weigh: many times a whole one, commented and indented.
const MOST_BYTES: usize = 64 * 1024;
/// The longest name (and wrong colour) shown, in characters.
const MOST_SHOWN: usize = 40;

/// A theme read from JSON.
#[derive(Debug, PartialEq)]
pub struct Pasted {
    pub name: Option<String>,
    pub colors: CustomColors,
}

/// Why a text is no theme.
#[derive(Debug, PartialEq)]
pub enum NotATheme {
    /// Not JSON, or without a single colour Nimbra knows.
    NoColors,
    /// `field` (`dark.accent`) is no `#rrggbb`.
    BadColor { field: String, value: String },
}

/// The colours chosen as JSON, every one written out: a preset's too, to start a theme from.
pub fn copy(colors: ThemeColors, custom: Option<&CustomColors>) -> String {
    #[derive(Serialize)]
    struct File {
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<&'static str>,
        light: CustomPalette,
        dark: CustomPalette,
    }
    let mut all = crate::theme::custom_from(colors);
    let own = colors == ThemeColors::Custom;
    if let Some(custom) = custom.filter(|_| own) {
        all.light.sidebar_icons_plain = custom.light.sidebar_icons_plain;
        all.dark.sidebar_icons_plain = custom.dark.sidebar_icons_plain;
    }
    let file = File {
        name: (!own).then(|| colors.name()),
        light: all.light,
        dark: all.dark,
    };
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

/// The theme in `text`, with whatever is around its braces left out (a message's code
/// fence). A colour it lacks, or a whole side, is Nimbra's own (`theme::custom_hexes`), so
/// a theme looks the same whoever pastes it; a field Nimbra doesn't know is passed over.
pub fn read(text: &str) -> Result<Pasted, NotATheme> {
    let json = text
        .find('{')
        .zip(text.rfind('}'))
        .and_then(|(from, to)| text.get(from..=to))
        .filter(|json| json.len() <= MOST_BYTES)
        .ok_or(NotATheme::NoColors)?;
    let Ok(Value::Object(file)) = serde_json::from_str(json) else {
        return Err(NotATheme::NoColors);
    };
    let mut found = false;
    let mut side = |name: &str| match file.get(name) {
        Some(Value::Object(fields)) => palette(name, fields, &mut found),
        _ => Ok(CustomPalette::default()),
    };
    let colors = CustomColors {
        light: side("light")?,
        dark: side("dark")?,
    };
    if !found {
        return Err(NotATheme::NoColors);
    }
    let name = file.get("name").and_then(Value::as_str).map(shown);
    Ok(Pasted {
        name: name.filter(|name| !name.is_empty()),
        colors,
    })
}

fn palette(
    side: &str,
    fields: &Map<String, Value>,
    found: &mut bool,
) -> Result<CustomPalette, NotATheme> {
    let mut color = |key: &str| match fields.get(key) {
        // Left empty is left out, as in the settings.
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(value)) if value.trim().is_empty() => Ok(String::new()),
        Some(value) => match value.as_str().and_then(hex) {
            Some(hex) => {
                *found = true;
                Ok(hex)
            }
            None => Err(NotATheme::BadColor {
                field: format!("{side}.{key}"),
                value: shown(&value.as_str().map_or_else(|| value.to_string(), Into::into)),
            }),
        },
    };
    Ok(CustomPalette {
        background: color("background")?,
        sidebar: color("sidebar")?,
        text: color("text")?,
        sidebar_text: color("sidebar_text")?,
        accent: color("accent")?,
        gradient_end: color("gradient_end")?,
        alert: color("alert")?,
        star: color("star")?,
        done: color("done")?,
        sidebar_icons_plain: fields
            .get("sidebar_icons_plain")
            .and_then(Value::as_bool)
            .unwrap_or_default(),
    })
}

/// `#rrggbb` from it, `rrggbb`, or the short `#rgb`.
fn hex(value: &str) -> Option<String> {
    let digits = value.trim().trim_start_matches('#');
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let digits = match digits.len() {
        6 => digits.to_string(),
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        _ => return None,
    };
    Some(format!("#{}", digits.to_ascii_lowercase()))
}

/// Words from a pasted text, short and on one line, to show in Settings.
fn shown(text: &str) -> String {
    let line: String = text.chars().filter(|c| !c.is_control()).collect();
    let line = line.trim();
    match line.char_indices().nth(MOST_SHOWN) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{custom_from, custom_hexes, preset_hexes};

    #[test]
    fn a_copied_preset_reads_back_as_its_colours() {
        for preset in ThemeColors::ALL {
            if preset == ThemeColors::Custom {
                continue;
            }
            let read = read(&copy(preset, None)).expect("a theme");
            assert_eq!(read.name.as_deref(), Some(preset.name()));
            assert_eq!(read.colors, custom_from(preset));
        }
    }

    #[test]
    fn a_theme_is_read_out_of_a_message_and_what_it_lacks_is_nimbras() {
        let read = read(
            "Try this:\n```json\n{\"name\": \" Night\\n \", \"by\": \"me\", \"dark\": \
             {\"background\": \"#ABC\", \"accent\": \"112233\", \"glow\": 3, \"star\": \"\"}}\n```",
        )
        .expect("a theme");
        assert_eq!(read.name.as_deref(), Some("Night"));
        assert_eq!(read.colors.light, CustomPalette::default());
        let hexes = custom_hexes(&read.colors.dark, true);
        let nimbra = preset_hexes(ThemeColors::Nimbra, true);
        assert_eq!((hexes[0], hexes[4]), (0xaabbcc, 0x112233));
        assert_eq!((hexes[1], hexes[7]), (nimbra[1], nimbra[7]));
    }

    #[test]
    fn what_is_no_theme_says_why() {
        for text in [
            "",
            "hello",
            "} {",
            "{\"dark\": ",
            "[{}]",
            "{\"name\": \"Empty\", \"light\": {}, \"dark\": {\"accent\": \"\"}}",
            "{\"dark\": \"#112233\"}",
        ] {
            assert_eq!(read(text), Err(NotATheme::NoColors), "{text}");
        }
        let long = format!(
            "{{\"dark\": {{\"accent\": \"#112233\"}}{}}}",
            " ".repeat(MOST_BYTES)
        );
        assert_eq!(read(&long), Err(NotATheme::NoColors));
        for (value, said) in [("\"teal\"", "teal"), ("12", "12"), ("\"#12é4\"", "#12é4")] {
            assert_eq!(
                read(&format!("{{\"light\": {{\"accent\": {value}}}}}")),
                Err(NotATheme::BadColor {
                    field: "light.accent".into(),
                    value: said.into()
                })
            );
        }
    }
}

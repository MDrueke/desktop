//! Settings › Appearance › Colors › Theme as JSON: Copy the colours shown to share them, and
//! Paste a theme someone shared (`crate::theme_json`), which becomes Custom.

use super::*;
use crate::settings::CustomColors;
use crate::theme_json::{self, NotATheme};

/// What Copy, Paste or Undo did last, in place of the row's explanation.
pub(super) enum ThemeNote {
    Copied,
    /// The theme `colors` was pasted, over what Undo puts back.
    Pasted {
        name: Option<String>,
        colors: Box<CustomColors>,
        was: Box<(Colors, Option<CustomColors>)>,
    },
    Refused(NotATheme),
}

/// Where people share the themes they made.
const COMMUNITY_THEMES: &str = "https://themes.nimbra.me/";

impl SettingsWindow {
    /// The gallery of themes to paste, in the browser: nothing is asked of it from here.
    pub(super) fn community_themes_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        self.setting_row(
            t,
            setting!(
                Appearance,
                "community-themes",
                "settings-community-themes",
                "settings-community-themes-detail",
                keywords = ["colors", "custom", "gallery", "share"]
            ),
            |id| {
                let words = t!("settings-community-themes-open");
                button(t, ButtonKind::Secondary, &words, None)
                    .id(id)
                    .map(|b| setting_button(b, id))
                    .stop(self.stops.get(id, cx), t)
                    .press_soft()
                    .on_click(|_, _, cx| cx.open_url(COMMUNITY_THEMES))
            },
        )
    }

    pub(super) fn theme_json_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        // A pasted theme changed since, or left for a preset: there is nothing to undo.
        let gone = matches!(&self.theme_note, Some(ThemeNote::Pasted { colors, .. }) if {
            let settings = &self.owner.read(cx).settings;
            settings.theme_colors != Colors::Custom || settings.custom_colors.as_ref() != Some(&**colors)
        });
        if gone {
            self.theme_note = None;
        }
        let undo = matches!(self.theme_note, Some(ThemeNote::Pasted { .. }));
        let note = self.theme_note.as_ref().map(|note| match note {
            ThemeNote::Copied => t!("settings-theme-json-copied"),
            ThemeNote::Pasted {
                name: Some(name), ..
            } => t!("settings-theme-json-pasted-name", name = name),
            ThemeNote::Pasted { name: None, .. } => t!("settings-theme-json-pasted"),
            ThemeNote::Refused(NotATheme::NoColors) => t!("settings-theme-json-none"),
            ThemeNote::Refused(NotATheme::BadColor { field, value }) => {
                t!(
                    "settings-theme-json-bad-color",
                    field = field,
                    value = value
                )
            }
        });
        let setting = setting!(
            Appearance,
            "theme-json",
            "settings-theme-json",
            "settings-theme-json-detail",
            keywords = ["custom", "share", "import", "export", "community", "paste"],
            target_id = |_| "theme-json-paste".into()
        );
        let detail = note.clone().unwrap_or_else(|| setting.detail());
        let press = |id: &'static str, words: SharedString, copied: bool| {
            copied_mark(button(t, ButtonKind::Secondary, &words, None), copied, t)
                .id(id)
                .debug_selector(move || id.into())
                .a11y_button(words)
        };
        let buttons = div()
            .id("theme-json-buttons")
            .role(Role::Group)
            .aria_label(setting.label())
            .aria_description(detail.clone())
            .flex()
            .flex_none()
            .gap(dp(8.))
            .when(undo, |d| {
                d.child(
                    press("theme-json-undo", t!("keyboard-undo"), false)
                        .stop(self.stops.get("theme-json-undo", cx), t)
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.undo_theme(cx))),
                )
            })
            .child(
                press(
                    "theme-json-copy",
                    t!("menu-edit-copy"),
                    self.just_copied("theme-json-copy"),
                )
                .stop(self.stops.get("theme-json-copy", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.copy_theme(cx))),
            )
            .child(
                press("theme-json-paste", t!("menu-edit-paste"), false)
                    .stop(self.stops.get("theme-json-paste", cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| this.paste_theme(cx))),
            )
            // Said as it happens: drawn as the row's explanation, this takes no room.
            .when_some(note, |d, note| {
                d.child(
                    div()
                        .id("theme-json-note")
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(note)
                        .absolute()
                        .size_0(),
                )
            });
        row(t, &setting.label(), &detail, buttons)
    }

    fn copy_theme(&mut self, cx: &mut Context<Self>) {
        let settings = &self.owner.read(cx).settings;
        let json = theme_json::copy(settings.theme_colors, settings.custom_colors.as_ref());
        self.theme_note = Some(ThemeNote::Copied);
        self.copy_text("theme-json-copy", json, cx);
    }

    fn paste_theme(&mut self, cx: &mut Context<Self>) {
        let text = cx.read_from_clipboard().and_then(|item| item.text());
        self.theme_note = Some(match theme_json::read(&text.unwrap_or_default()) {
            Ok(theme) => {
                let settings = &self.owner.read(cx).settings;
                let was = (settings.theme_colors, settings.custom_colors.clone());
                self.put_colors(Colors::Custom, Some(theme.colors.clone()), cx);
                ThemeNote::Pasted {
                    name: theme.name,
                    colors: Box::new(theme.colors),
                    was: Box::new(was),
                }
            }
            Err(why) => ThemeNote::Refused(why),
        });
        cx.notify();
    }

    fn undo_theme(&mut self, cx: &mut Context<Self>) {
        if let Some(ThemeNote::Pasted { was, .. }) = self.theme_note.take() {
            self.put_colors(was.0, was.1, cx);
        }
        cx.notify();
    }

    fn put_colors(&mut self, colors: Colors, custom: Option<CustomColors>, cx: &mut Context<Self>) {
        // The hex field follows the colours put in place.
        self.custom_hex_for = None;
        self.owner
            .update(cx, |n, cx| n.replace_colors(colors, custom, cx));
    }
}
